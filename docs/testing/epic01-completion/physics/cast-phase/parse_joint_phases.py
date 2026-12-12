#!/usr/bin/env python3
"""Summarize diagnostic output without modifying its complete original log.

Group preceding phase records by the next RAGDOLL_LAB_ANCHOR_PEAK JSON marker.
No stage-difference/causal conclusion is inferred. Raw field strings and source
line references remain available alongside parsed finite errors.
"""
import argparse
import hashlib
import json
import math
from pathlib import Path
import re

PHASE = 'RAGDOLL_JOINT_PHASE '
PEAK = 'RAGDOLL_LAB_ANCHOR_PEAK '
KEY = re.compile(r'(?:^|\s)([A-Za-z_][A-Za-z_0-9]*)=')
STAGES = ('pre_solver', 'post_solver_pre_ccd', 'post_ccd', 'post_advance')


def fields(text):
    matches = list(KEY.finditer(text))
    result = {}
    for i, match in enumerate(matches):
        end = matches[i + 1].start() if i + 1 < len(matches) else len(text)
        result[match.group(1)] = text[match.end():end].strip()
    return result


def integer(value):
    try:
        return int(value)
    except (TypeError, ValueError):
        return None


def finite(value):
    try:
        number = float(value)
        return number if math.isfinite(number) else None
    except (TypeError, ValueError):
        return None


def summarize(rows, peak, peak_line):
    # One joint-row has current_error/next_error. Body/contact rows retain
    # independent records; they must not overwrite those measurements.
    measurements = []
    clamps = []
    warnings = []
    contacts = []
    groups = {}
    for row in rows:
        f = row['fields']
        if 'current_error' in f and 'next_error' in f:
            phase = f.get('phase')
            adapter = integer(f.get('adapter', '').split('/')[0])
            tick = integer(f.get('tick'))
            inner = integer(f.get('inner'))
            measurement = {
                'line': row['line'], 'phase': phase, 'tick': tick,
                'adapter_substep': adapter, 'adapter_label': f.get('adapter'),
                'inner_pass': inner, 'dt': finite(f.get('dt')),
                'current_error_m': finite(f.get('current_error')),
                'next_error_m': finite(f.get('next_error')),
                'joint': f.get('joint'), 'body1': f.get('body1'),
                'body2': f.get('body2'), 'coordinate': f.get('coordinate'),
                'raw_fields': f,
            }
            measurements.append(measurement)
            key = (tick, adapter, inner)
            group = groups.setdefault(key, {
                'tick': tick, 'adapter_substep': adapter,
                'inner_pass': inner, 'phases': {},
            })
            # Keep repeated records explicitly rather than silently replacing.
            group['phases'].setdefault(phase, []).append({
                'line': row['line'],
                'current_error_m': measurement['current_error_m'],
                'next_error_m': measurement['next_error_m'],
            })
        elif f.get('phase') == 'actual_ccd_clamp':
            clamps.append({
                'line': row['line'], 'tick': integer(f.get('tick')),
                'adapter_substep': integer(f.get('adapter')),
                'inner_pass': integer(f.get('inner')), 'body': f.get('body'),
                'fraction': finite(f.get('fraction')),
                'pose_changed': {'true': True, 'false': False}.get(f.get('pose_changed')),
                'before': f.get('before'), 'after': f.get('after'),
                'raw_fields': f,
            })
        explicit_truncation = any(
            (key == 'truncated' or key.endswith('_truncated')) and value not in ('0', 'false')
            for key, value in f.items()
        )
        bounded_truncation = any(
            integer(f.get(stem + '_total')) is not None and
            integer(f.get(stem + '_emitted')) is not None and
            integer(f[stem + '_total']) > integer(f[stem + '_emitted'])
            for stem in ('pairs', 'manifolds', 'solver_points')
        )
        if (explicit_truncation or bounded_truncation or
                f.get('missing') == 'true' or f.get('missing_body') == 'true'):
            warnings.append(row)
        if ('normal_impulse' in f or 'solver_points_total' in f or
                'pairs_total' in f or 'manifolds_total' in f):
            contacts.append(row)
    adapter_rows = []
    for group in groups.values():
        present = group['phases']
        group['missing_phases'] = [phase for phase in STAGES if phase not in present]
        group['duplicate_phases'] = [phase for phase, values in present.items() if len(values) > 1]
        adapter_rows.append(group)
    return {
        'scenario': peak.get('scenario') if peak else None,
        'mode': peak.get('mode') if peak else None,
        'fixed_executor': peak.get('fixed_executor') if peak else None,
        'peak_marker_line': peak_line,
        'grouping': ('preceding rows assigned by following peak marker' if peak else
                     'UNASSIGNED: no following peak marker; no scenario inferred'),
        'peak_marker': peak, 'phase_row_count': len(rows),
        'joint_phase_measurements': measurements,
        'adapter_pass_summary': adapter_rows,
        'actual_clamps': clamps, 'contact_observations': contacts,
        'truncation_or_missing_records': warnings,
        'all_raw_phase_records': rows,
    }


def parse(raw, source, source_bytes):
    pending = []
    groups = []
    errors = []
    marker_count = 0
    for number, line in enumerate(raw.splitlines(), 1):
        if PHASE in line:
            text = line.split(PHASE, 1)[1]
            pending.append({'line': number, 'raw': text, 'fields': fields(text)})
        if PEAK in line:
            marker_count += 1
            text = line.split(PEAK, 1)[1]
            try:
                peak, _ = json.JSONDecoder().raw_decode(text.lstrip())
                if not isinstance(peak, dict):
                    raise ValueError('peak marker is not an object')
            except (ValueError, json.JSONDecodeError) as error:
                errors.append({'line': number, 'error': str(error), 'raw': text})
                # A damaged delimiter cannot safely attribute pending rows.
                groups.append(summarize(pending, None, number))
                pending = []
                continue
            groups.append(summarize(pending, peak, number))
            pending = []
    if pending:
        groups.append(summarize(pending, None, None))
    return {
        'schema': 1, 'source_log': str(source.resolve()),
        'source_sha256': hashlib.sha256(source_bytes).hexdigest(),
        'source_bytes': len(source_bytes),
        'source_log_unmodified_by_parser': True,
        'peak_marker_count': marker_count,
        'phase_record_count': sum(group['phase_row_count'] for group in groups),
        'parse_errors': errors, 'groups': groups,
        'interpretation_limit': 'Observations only. No claim that clamp/contacts caused a gap. '
            'Unassigned, missing, duplicated or truncated rows cannot prove absent stages. '
            'Grouping assumes the serial exact-test stream emits its own following peak marker; '
            'interleaved parallel fixtures require separate logs.',
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('log', type=Path)
    parser.add_argument('-o', '--output', type=Path)
    args = parser.parse_args()
    if args.output and args.output.resolve() == args.log.resolve():
        parser.error('output must differ from complete original log')
    source_bytes = args.log.read_bytes()
    report = parse(source_bytes.decode(errors='replace'), args.log, source_bytes)
    output = json.dumps(report, indent=2, allow_nan=False) + '\n'
    if args.output:
        args.output.write_text(output)
    else:
        print(output, end='')


if __name__ == '__main__':
    main()
