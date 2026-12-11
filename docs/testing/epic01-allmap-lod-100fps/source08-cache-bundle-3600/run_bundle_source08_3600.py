#!/usr/bin/env python3
"""Run one predeclared Source08 default cached-bundle/exhaustive 3600-tick functional pair; never retry or repair a case.

Usage: python3 output/testing/epic01-ai-production-attribution-private/run_bundle_source08_3600.py
       --receipt SOURCE08_RELEASE_ATTESTATION.json --tag UNIQUE_LABEL
Requires an exclusive native window. Preparation does not execute this script.
"""
import argparse
import datetime
import hashlib
import itertools
import json
import math
import os
import re
from pathlib import Path
import signal
import subprocess
import sys
import time

ROOT = Path('/home/imad/Documents/ChatGPT/RoadRash')
TICKS = 3600
BOUND = 610
COMMON = {
    'ROADDASH_QUALITY': 'high', 'ROADDASH_FIXED_EXECUTOR': 'single',
    'ROADDASH_RACE_SEED': '25',
    'ROADDASH_AI_SHARED_SCAN': '1', 'ROADDASH_AI_POSITION_CACHE':'0', 'ROADDASH_AI_BLOCKED_CACHE': '1',
    'ROADDASH_AI_REPLAN_HZ': '10', 'ROADDASH_AI_SURVEY_START_TICK': '1800',
}


def sha(path):
    h = hashlib.sha256()
    with path.open('rb') as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b''):
            h.update(chunk)
    return h.hexdigest()


def snapshot():
    # Same manifest contract as run_native14.py/source_snapshot; no engine work.
    paths = [ROOT / p for p in ('Cargo.toml', 'Cargo.lock',
             'assets/models/motion.json', 'docs/third_party/ASSETS.csv',
             'tools/run_racer_ai_checks.py')]
    paths += [p for parent in ('src', 'crates', 'vendor')
              for p in (ROOT / parent).rglob('*') if p.is_file()
              and (p.suffix in ('.rs', '.json', '.wesl', '.wgsl') or p.name == 'Cargo.toml')]
    paths += [p for p in (ROOT / 'content').rglob('*') if p.is_file()]
    files = {str(p.relative_to(ROOT)): sha(p) for p in sorted(set(paths))}
    return files, hashlib.sha256(json.dumps(files, sort_keys=True).encode()).hexdigest()


def read_json(path):
    return json.loads(path.read_text())


def reference(path):
    return {'path': str(path), 'bytes': path.stat().st_size, 'sha256': sha(path)}


def finite(value):
    if type(value) is float:
        return math.isfinite(value)
    if isinstance(value, dict):
        return all(finite(v) for v in value.values())
    if isinstance(value, list):
        return all(finite(v) for v in value)
    return True


def cleanup_group(child):
    """Own only the new session group, including grandchildren after parent exit."""
    if child is None:
        return
    try:
        os.killpg(child.pid, signal.SIGTERM)
    except ProcessLookupError:
        child.wait()
        return
    deadline = time.monotonic() + 5
    while time.monotonic() < deadline:
        child.poll()  # Reap direct child; do not mistake its zombie for live work.
        try:
            os.killpg(child.pid, 0)
        except ProcessLookupError:
            break
        time.sleep(.1)
    try:
        os.killpg(child.pid, signal.SIGKILL)
    except ProcessLookupError:
        pass
    child.wait(timeout=5)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--receipt', type=Path, required=True)
    parser.add_argument('--tag', required=True)
    parser.add_argument('--execute', action='store_true', help='Only after Root native lease')
    args = parser.parse_args()
    if not args.tag or any(c not in 'abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789-_' for c in args.tag):
        parser.error('tag must be a fresh simple label (letters/digits/-/_)')
    frozen = read_json(args.receipt)
    binary = Path(frozen['binary']).resolve()
    expected_source = frozen['source_manifest_sha256']
    expected_binary = frozen['binary_sha256']
    expected_driver = sha(Path(__file__))
    assert expected_source=='14a92f2abf1b6ec33ce6ec0a5c60622f0e55bc00e45651c0c79000b92bde6e84'
    assert expected_binary=='bf2fc80f020a79b87e22712abb9d0b447b3ed10480089a21fb31e4f62f3576b8'
    canonical=read_json(Path(frozen['source_receipt']))
    auxiliary=dict(canonical['source_files']);auxiliary.update(canonical['other_inputs'])
    assert len(canonical['source_files'])==1224 and len(auxiliary)==1424
    art_before={str(p.relative_to(ROOT)):[p.stat().st_size,p.stat().st_mtime_ns,p.stat().st_ino]for parent in ['art/props/mesh_assets','art/buildings/mesh_assets','art/animation','assets']for p in(ROOT/parent).rglob('*')if p.is_file()}
    out = ROOT / 'output/testing/epic01-ai-production-attribution-private/perf-start-source08-3600' / args.tag
    labels = [args.tag + '-bundle-on', args.tag + '-bundle-off']
    raw_dirs = [ROOT / 'docs/testing/issue26-racer-ai' / label for label in labels]
    if out.exists() or any(p.exists() for p in raw_dirs):
        parser.error('pair or original validator output already exists; no overwrite/retry')
    out.mkdir(parents=True, exist_ok=False)
    results = []
    failures = []
    record = {
        'started_utc': datetime.datetime.now(datetime.timezone.utc).isoformat(),
        'frozen_receipt': reference(args.receipt.resolve()),
        'runner': reference(Path(__file__)), 'binary': str(binary),
        'predeclared_order': ['bundle-on', 'bundle-off'], 'common_overrides': COMMON,
        'per_case_outer_seconds': BOUND, 'per_case_operational_seconds': 600, 'owned_cleanup_seconds': 10, 'render_frame_cap': 36000, 'runs': results,
        'failures': failures, 'passed': False, 'first_mismatch': None,
        'scope': 'Same frozen Linux binary; all indexed listed-field hashes/record counts only.',
        'limits': 'Not full state, FPS, isolated performance, human approval or cross-platform determinism. Prior unmatched-phase receipts remain unchanged.',
    }
    interrupted = False

    def persist():
        (out / 'pair.json').write_text(json.dumps(record, indent=2, allow_nan=False) + '\n')

    def stop(number, _frame):
        record['wrapper_signal'] = number
        raise KeyboardInterrupt

    def fence():
        files, source = snapshot()
        return {'source_manifest_sha256': source, 'binary_sha256': sha(binary),
                'driver_sha256': sha(Path(__file__)),
                'canonical_aux_mismatches':[n for n,v in auxiliary.items()if sha(ROOT/n)!=v],
                'art_stat_mismatches':[n for n,v in art_before.items()if not(ROOT/n).is_file()or[(ROOT/n).stat().st_size,(ROOT/n).stat().st_mtime_ns,(ROOT/n).stat().st_ino]!=v]}, files

    def fence_ok(value):
        return (value['source_manifest_sha256'] == expected_source
                and value['binary_sha256'] == expected_binary
                and value['driver_sha256'] == expected_driver and not value['canonical_aux_mismatches']and not value['art_stat_mismatches'])

    if not args.execute:
        record['status']='PREPARED_ONLY_NO_NATIVE';record['canonical_source_files']=1224;record['canonical_source_plus_auxiliary_files']=1424;record['initial_fence'],_=fence();assert fence_ok(record['initial_fence']);persist();print('PREPARED_ONLY',out/'pair.json');return 0

    signal.signal(signal.SIGTERM, stop)
    signal.signal(signal.SIGINT, stop)
    reports = []
    try:
        initial, files = fence()
        record['initial_fence'] = initial
        (out / 'source-files.json').write_text(json.dumps(files, sort_keys=True, indent=2) + '\n')
        if not fence_ok(initial):
            raise ValueError('initial source/binary fence does not match frozen receipt')
        persist()
        for enabled, label, raw in zip((True, False), labels, raw_dirs):
            run = {'static_cache_bundle': enabled, 'label': label, 'raw_directory': str(raw)}
            results.append(run)
            run['before'], _ = fence()
            if not fence_ok(run['before']):
                failures.append(label + ': before fence mismatch; not launched')
                break
            env = {k: v for k, v in os.environ.items() if not k.startswith('ROADDASH_')}
            env.update(COMMON)
            env['ROADDASH_AI_STATIC_CACHE'] = '1' if enabled else '0'
            assert 'ROADDASH_AI_ORDERED_SEARCH' not in env, 'ordered override must remain absent'
            command = [sys.executable, str(ROOT / 'tools/run_racer_ai_checks.py'),
                       '--binary', str(binary), '--case', 'race', '--track', 'hills',
                       '--route', '0', '--authority-ticks', str(TICKS), '--frames', '36000',
                       '--label', label]
            run['command'] = command
            run['overrides'] = dict(COMMON, ROADDASH_AI_STATIC_CACHE=env['ROADDASH_AI_STATIC_CACHE'])
            child = None
            start = time.monotonic()
            try:
                with (out / (label + '-validator.txt')).open('w') as log:
                    child = subprocess.Popen(command, cwd=ROOT, env=env, stdout=log,
                                             stderr=subprocess.STDOUT, start_new_session=True)
                    run['owned_session_pgid'] = child.pid
                    print('CACHE_BUNDLE_3600_PAIR_START', label, child.pid, flush=True)
                    while child.poll() is None:
                        if time.monotonic() - start >= BOUND - 10:
                            raise subprocess.TimeoutExpired(command, BOUND)
                        time.sleep(.25)
                    run['validator_exit'] = child.returncode
            except (KeyboardInterrupt, subprocess.TimeoutExpired) as error:
                run['interruption'] = type(error).__name__
                interrupted = isinstance(error, KeyboardInterrupt)
                failures.append(label + ': ' + type(error).__name__)
            finally:
                cleanup_group(child)
                run['elapsed_wall_seconds_functional_only'] = time.monotonic() - start
                run['after'], _ = fence()
                if not fence_ok(run['after']):
                    failures.append(label + ': after source/binary fence mismatch')
                run['raw_references'] = [reference(p) for p in
                    (raw / 'receipt.json', raw / 'native.txt', raw / 'screenshots/racer-ai.json') if p.is_file()]
                persist()
            try:
                validator = read_json(raw / 'receipt.json')
                report = read_json(raw / 'screenshots/racer-ai.json')
                # Honor original validator, including its version/length/gap/record/finite guards.
                if (run.get('validator_exit') != 0 or validator.get('authority_complete') is not True
                        or validator.get('survey_finished') is not True or validator.get('render_errors') is not False
                        or validator.get('exit_code') != 0 or validator.get('binary_sha256') != expected_binary):
                    failures.append(label + ': original validator rejected/incomplete')
                if not finite(report):
                    raise ValueError('nonfinite receipt value')
                trace = report.get('authority_digest') or {}
                ticks = trace.get('ticks') or []
                first_trace = trace.get('first_tick')
                if (trace.get('version') != 1 or trace.get('requested_ticks') != TICKS
                        or trace.get('complete') is not True or trace.get('truncated') is not False
                        or trace.get('simulation_stopped') is not False
                        or any(trace.get(k) != 0 for k in ('gaps', 'duplicate_keys', 'missing_ids_or_bodies', 'nonfinite_fields'))
                        or trace.get('work_observed_ticks') != TICKS or len(ticks) != TICKS
                        or type(first_trace) is not int
                        or trace.get('last_tick') != first_trace + TICKS - 1
                        or not trace.get('field_coverage') or not trace.get('exclusions')
                        or not str(trace.get('algorithm', '')).startswith('FNV-1a64;')
                        or any(not isinstance(t, dict) or t.get('index') != i
                               or t.get('tick') != first_trace + i
                               or type(t.get('records')) is not int or t['records'] <= 0
                               or re.fullmatch('[0-9a-f]{16}', str(t.get('digest', ''))) is None
                               for i, t in enumerate(ticks))):
                    failures.append(label + ': independent full 3600/gapfree metadata check failed')
                expected_config = {'static_cache': enabled, 'ordered_search': enabled,
                    'ordered_search_override': None, 'blocked_cache': True,
                    'shared_scan': True, 'forecast_cache':False, 'replan_period_ticks': 6}
                if (trace.get('ai_launch_configuration') != expected_config
                        or any(type(trace.get('ai_launch_configuration',{}).get(k))is not bool for k,v in expected_config.items()if type(v)is bool)):
                    failures.append(label + ': effective configuration mismatch')
                gate = report.get('authority_start') or {}
                first = report.get('first_racing_tick')
                if (gate.get('requested') != '1800' or gate.get('requested_tick') != 1800
                        or gate.get('actual_setup_tick') != 1800 or gate.get('failure') is not None
                        or type(first) is not int or first != trace.get('first_tick') or first <= 1800
                        or report.get('synthetic_segment') is not False or report.get('timing_required') is not False
                        or report.get('required_proof_incomplete') is not False):
                    failures.append(label + ': setup/Racing provenance rejected')
                run['provenance'] = {'authority_start': gate, 'first_racing_tick': first,
                    'first_racing_tick_mod6': first % 6 if type(first) is int else None,
                    'ai_launch_configuration': trace.get('ai_launch_configuration')}
                run['covered_fields'] = trace.get('field_coverage')
                run['exclusions'] = trace.get('exclusions')
                # Aggregate over work_observed_ticks, separate from hash correctness.
                run['observed_work_aggregate'] = trace.get('work')
                run['work_observed_ticks'] = trace.get('work_observed_ticks')
                run['static_cast_count_sum'] = (trace.get('work') or {}).get('static_casts')
                reports.append(report)
            except (OSError, ValueError, TypeError, AttributeError) as error:
                failures.append(label + ': missing/invalid original report: ' + str(error))
            persist()
            print('CACHE_BUNDLE_3600_PAIR_END', label, 'validator_exit', run.get('validator_exit'), flush=True)
            if interrupted or not fence_ok(run['after']):
                break
        if len(reports) == 2:
            a, b = [r.get('authority_digest') or {} for r in reports]
            if reports[0].get('first_racing_tick') != reports[1].get('first_racing_tick'):
                failures.append('actual first Racing ticks differ (no phase-based retry)')
            if a.get('field_coverage') != b.get('field_coverage') or a.get('exclusions') != b.get('exclusions'):
                failures.append('digest coverage/exclusions differ')
            mismatch_count = 0
            for index, (left, right) in enumerate(itertools.zip_longest(a.get('ticks', []), b.get('ticks', []))):
                keys = ('index', 'tick', 'digest', 'records')
                if not isinstance(left, dict) or not isinstance(right, dict) or any(left.get(k) != right.get(k) for k in keys):
                    mismatch_count += 1
                    if record['first_mismatch'] is None:
                        record['first_mismatch'] = {'index': index, 'bundle_on': left, 'bundle_off': right}
            record['indexed_mismatches'] = mismatch_count
            record['compared_ticks'] = min(len(a.get('ticks', [])), len(b.get('ticks', [])))
            if mismatch_count or record['compared_ticks'] != TICKS:
                failures.append('indexed listed-state hashes/record counts are not all equal')
        else:
            failures.append('two full decoded authority reports unavailable')
    except (KeyboardInterrupt, OSError, ValueError, KeyError) as error:
        failures.append(type(error).__name__ + ': ' + str(error))
    finally:
        try:
            record['final_fence'], _ = fence()
            if not fence_ok(record['final_fence']):
                failures.append('final source/binary fence mismatch')
        except OSError as error:
            failures.append('final fence unavailable: ' + str(error))
        record['finished_utc'] = datetime.datetime.now(datetime.timezone.utc).isoformat()
        if len(reports) == 2:
            on, off = [report.get('authority_digest', {}).get('work', {}) for report in reports]
            record['bundle_work_counts_functional_only'] = {'on':on, 'off':off}
        record['passed'] = not failures and len(results) == 2 and len(reports) == 2
        persist()
    print('CACHE_BUNDLE_3600_PAIR_RECEIPT', out / 'pair.json', 'passed', record['passed'], flush=True)
    return 0 if record['passed'] else 1


if __name__ == '__main__':
    raise SystemExit(main())
