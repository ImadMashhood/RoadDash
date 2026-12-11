#!/usr/bin/env python3
"""Join observed cast queries, accepted updates, winners and clamps; no new physics."""
import argparse
import json
from pathlib import Path
import struct
import sys
sys.dont_write_bytecode = True
import parse_joint_phases as phases


def f32_bits(value):
    try:
        return struct.unpack('<I', struct.pack('<f', float(value)))[0]
    except (TypeError, ValueError, OverflowError, struct.error):
        return None


def extend(report):
    for group in report['groups']:
        casts = {}
        no_candidate = []
        for row in group['all_raw_phase_records']:
            f = row['fields']
            phase = f.get('phase', '')
            if not phase.startswith('cast_'):
                continue
            if 'cast' not in f:
                no_candidate.append(row)
                continue
            cast = casts.setdefault(f['cast'], {
                'cast_id': f['cast'], 'query': [], 'target_pose': [],
                'output': [], 'accepted_update': [], 'final_winner': [],
            })
            key = {'cast_query':'query', 'cast_target_pose':'target_pose',
                   'cast_output':'output', 'cast_accepted_update':'accepted_update',
                   'cast_final_winner':'final_winner'}.get(phase)
            if key:
                cast[key].append(row)
        winners = []
        for cast in casts.values():
            for row in cast['final_winner']:
                fields = row['fields']
                bits = f32_bits(fields.get('fraction'))
                matching_outputs = [r for r in cast['output']
                    if f32_bits(r['fields'].get('fraction')) == bits]
                matching_updates = [r for r in cast['accepted_update']
                    if f32_bits(r['fields'].get('accepted_fraction')) == bits]
                matching_clamps = [r for r in group['actual_clamps']
                    if f32_bits(r.get('fraction')) == bits and
                    r['body'] == fields.get('body') and
                    r['adapter_substep'] == phases.integer(fields.get('adapter')) and
                    r['inner_pass'] == phases.integer(fields.get('inner')) and
                    r['tick'] == phases.integer(fields.get('tick'))]
                winners.append({
                    'cast_id': cast['cast_id'], 'winner_line': row['line'],
                    'tick': phases.integer(fields.get('tick')),
                    'adapter_substep': phases.integer(fields.get('adapter')),
                    'inner_pass': phases.integer(fields.get('inner')),
                    'body': fields.get('body'),
                    'collider1': fields.get('collider1'), 'collider2': fields.get('collider2'),
                    'fraction': phases.finite(fields.get('fraction')), 'fraction_f32_bits': bits,
                    'matching_output_rows': matching_outputs,
                    'matching_accepted_update_rows': matching_updates,
                    'matching_actual_clamps': matching_clamps,
                    'unique_output_update_and_changed_clamp': (
                        len(matching_outputs) == 1 and len(matching_updates) == 1 and
                        len(matching_clamps) == 1 and matching_clamps[0]['pose_changed'] is True),
                })
        group['cast_queries'] = list(casts.values())
        group['body_results_without_accepted_candidate'] = no_candidate
        group['correlated_final_winners'] = winners
    report['cast_interpretation_limit'] = (
        'Matching uses explicit cast ordinal/body/window and identical f32 fraction bits. '
        'Hit is the existing query status, not independent geometric validation. '
        'Undefined-status witnesses and queried-but-unaccepted outputs are not final hits. '
        'Current-thread scope/truncation constraints remain binding; no repair is inferred.')
    return report


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('log', type=Path)
    parser.add_argument('-o', '--output', type=Path, required=True)
    args = parser.parse_args()
    if args.output.resolve() == args.log.resolve():
        parser.error('output must differ from complete raw log')
    raw = args.log.read_bytes()
    report = extend(phases.parse(raw.decode(errors='replace'), args.log, raw))
    args.output.write_text(json.dumps(report, indent=2, allow_nan=False) + '\n')


if __name__ == '__main__':
    main()
