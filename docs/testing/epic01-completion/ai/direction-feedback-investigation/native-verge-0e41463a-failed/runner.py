#!/usr/bin/env python3
"""Prepare/run one immutable native Hills831m reconstruction; never retry a case.

Default is preparation only. --execute requires root's exclusive native window.
The receipt uses binary, binary_sha256 and source_manifest_sha256 fields from the
integrated build; invoke the script INSIDE that matching source checkout.
"""
import argparse
import datetime
import hashlib
import json
import math
import os
from pathlib import Path
import re
import signal
import subprocess
import time

ROOT = Path(__file__).resolve().parents[4]
WALL_BOUND = 400


def sha(path):
    result = hashlib.sha256()
    with path.open('rb') as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b''):
            result.update(chunk)
    return result.hexdigest()


def source_snapshot():
    paths = [ROOT / p for p in ('Cargo.toml', 'Cargo.lock',
             'assets/models/motion.json', 'docs/third_party/ASSETS.csv',
             'tools/run_racer_ai_checks.py')]
    paths += [p for parent in ('src', 'crates', 'vendor')
              for p in (ROOT / parent).rglob('*') if p.is_file()
              and (p.suffix in ('.rs', '.json', '.wesl', '.wgsl') or p.name == 'Cargo.toml')]
    paths += [p for p in (ROOT / 'content').rglob('*') if p.is_file()]
    files = {str(p.relative_to(ROOT)): sha(p) for p in sorted(set(paths))}
    return files, hashlib.sha256(json.dumps(files, sort_keys=True).encode()).hexdigest()


def ref(path):
    return {'path': str(path.resolve()), 'bytes': path.stat().st_size, 'sha256': sha(path)}


def finite(value):
    if type(value) is float:
        return math.isfinite(value)
    if isinstance(value, dict):
        return all(finite(v) for v in value.values())
    if isinstance(value, list):
        return all(finite(v) for v in value)
    return True


def obstruction_query_clear(preflight):
    # Unsupported or missing queries never certify initial chassis clearance.
    # The debug enum representation is diagnostic only.
    return (isinstance(preflight, dict)
            and preflight.get('planned_obstruction_query_supported') is True
            and preflight.get('planned_obstruction_intersecting') is False)


def cleanup(child):
    if child is None:
        return
    try:
        os.killpg(child.pid, signal.SIGTERM)
    except ProcessLookupError:
        child.wait()
        return
    deadline = time.monotonic() + 5
    while time.monotonic() < deadline:
        child.poll()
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


def ordinary_activation_valid(setup):
    a = setup.get('ordinary_race_activation') or {}
    def number(value):
        return type(value) in (float, int) and math.isfinite(value)
    before_tick, after_tick = a.get('before_tick'), a.get('after_tick')
    before_fixed, after_fixed = a.get('before_fixed_elapsed'), a.get('after_fixed_elapsed')
    elapsed, initial = a.get('after_race_elapsed'), setup.get('initial_race_elapsed')
    flags = a.get('after_flags') or {}
    warmup = setup.get('preparation_query_warmup') or {}
    return (a.get('requests') == 1 and a.get('elapsed_assignment_count') == 1
            and a.get('reference_elapsed') == 46.5 and setup.get('reference_race_elapsed') == 46.5
            and type(before_tick) is int and type(after_tick) is int and after_tick > before_tick
            and number(before_fixed) and number(after_fixed) and after_fixed > before_fixed
            and number(elapsed) and number(initial) and initial >= elapsed >= 46.5
            and a.get('before_race_elapsed') == 0
            and warmup.get('ready') is True
            and type(warmup.get('completed_sim_tick')) is int
            and warmup['completed_sim_tick'] <= before_tick
            and number(warmup.get('completed_fixed_elapsed'))
            and warmup['completed_fixed_elapsed'] <= before_fixed
            and a.get('backend_dynamic_enabled_ccd') is True
            and type(a.get('active_physics_contexts')) is int and a['active_physics_contexts'] > 0
            and flags.get('rigid_body') == 'Dynamic' and flags.get('ccd_enabled') is True
            and flags.get('sensor') is False and flags.get('collider_disabled') is False
            and flags.get('rigid_body_disabled') is False)


def validate(report, baseline):
    failures = []
    if not finite(report):
        failures.append('nonfinite_report')
    for key in ('passed', 'old_goal_unreachable', 'paved_goal_reachable', 'finite',
                'healthy_riding', 'original_actors_retained', 'capture_requirements_met'):
        if report.get(key) is not True:
            failures.append('false_or_missing_' + key)
    for key in ('gaps', 'foreign_overlap_ticks', 'nonsupport_contact_ticks'):
        if report.get(key) != 0:
            failures.append('nonzero_or_missing_' + key)
    if report.get('errors') != []:
        failures.append('native_errors')
    if (report.get('requirement') != 'HILLS-VERGE-ESCAPE-01'
            or report.get('fixture') != 'verge-escape'
            or report.get('synthetic_initial_state') is not True
            or report.get('historical_exact_replay') is not False
            or report.get('ongoing_authoritative_writes') is not False):
        failures.append('reconstruction_scope_mismatch')
    count = report.get('observed_fixed_ticks')
    if (type(count) is not int or count < 2400 or report.get('required_bound_ticks') != 2400
            or report.get('body_present_ticks') != count):
        failures.append('incomplete_fixed_body_observations')
    if (type(report.get('paved_sustained_ticks')) is not int
            or report['paved_sustained_ticks'] < 120
            or report.get('required_sustained_ticks') != 120
            or not isinstance(report.get('physical_distance'), (int, float))
            or report['physical_distance'] < 40):
        failures.append('insufficient_physical_paved_progress')
    setup = report.get('setup') or {}
    if (setup.get('setup_written') is not True or setup.get('racer_id') != 4
            or setup.get('roster_slot') != 4 or setup.get('name') != 'Diamond'
            or setup.get('route') != 0 or setup.get('baseline') is not baseline
            or not setup.get('stable_rider_id')
            or abs(setup.get('station', -1) - 831.19) > .0001
            or abs(setup.get('lane', -1) - 8.62) > .0001
            or abs(setup.get('old_plan_lane', -1) - 8.05) > .0001
            or setup.get('initial_speed') != 0
            or setup.get('historical_exact_replay') is not False):
        failures.append('initial_target_or_rig_provenance_mismatch')
    if not ordinary_activation_valid(setup):
        failures.append('ordinary_race_activation_step_or_clock_provenance_rejected')
    preflight = setup.get('preflight') or {}
    if (preflight.get('resident_intersection_count') != 0
            or preflight.get('resident_intersections_max8') != []
            or not obstruction_query_clear(preflight)
            or preflight.get('original_collider_unchanged') is not True
            or preflight.get('both_wheels_supported') is not True
            or preflight.get('route_controls_valid') is not True
            or preflight.get('planned_old_goal_path') is not None
            or not preflight.get('planned_paved_goal_path')):
        failures.append('preflight_clearance_support_or_routes_rejected')
    witness = setup.get('actual_backend_route_witness') or {}
    if (witness.get('old_goal_path') is not None or not witness.get('paved_goal_path')
            or witness.get('production_radius') != 1.1
            or witness.get('observer_only_not_fed_to_planner') is not True):
        failures.append('post_sync_actual_route_controls_rejected')
    roster = setup.get('original_roster') or []
    if len(roster) != 15 or {row[0] for row in roster} != set(range(15)):
        failures.append('original_roster_mismatch')
    samples = report.get('samples') or []
    if (not samples or len(samples) > 164
            or samples[-1].get('progress', 0) < 831.19 + 60
            or samples[-1].get('inside_paved_corridor') is not True):
        failures.append('missing_final_paved_progress_sample')
    captures = report.get('captures') or []
    for label in ('verge-approach', 'paved-reentry', 'bounded-final-progress'):
        valid = [c for c in captures if c.get('label') == label and c.get('valid') is True]
        if len(valid) != 1:
            failures.append('capture_missing_or_duplicate_' + label)
    if len(report.get('foreign_details_max32') or []) > 32 or len(report.get('actual_escape_goals') or []) > 24:
        failures.append('observation_buffer_bound_exceeded')
    return failures


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--receipt', type=Path, required=True)
    parser.add_argument('--tag', required=True)
    parser.add_argument('--baseline', action='store_true')
    parser.add_argument('--execute', action='store_true')
    args = parser.parse_args()
    if re.fullmatch('[A-Za-z0-9_-]+', args.tag) is None:
        parser.error('tag must be a fresh letters/digits/-/_ label')
    frozen = json.loads(args.receipt.read_text())
    binary = Path(frozen['binary']).resolve()
    source_expected = frozen['source_manifest_sha256']
    binary_expected = frozen['binary_sha256']
    files, source = source_snapshot()
    actual_binary = sha(binary)
    script_expected = sha(Path(__file__))
    plan = {'requirement': 'HILLS-VERGE-ESCAPE-01', 'fixture': 'verge-escape',
            'baseline': args.baseline, 'binary': str(binary),
            'binary_sha256': actual_binary, 'source_manifest_sha256': source,
            'source_file_count': len(files), 'per_case_outer_seconds': WALL_BOUND,
            'native_maximum_fixed_ticks': 2400, 'retry_policy': 'none',
            'source_matches_receipt': source == source_expected,
            'binary_matches_receipt': actual_binary == binary_expected,
            'preparation_only': not args.execute}
    if source != source_expected or actual_binary != binary_expected:
        parser.error('current checkout/binary do not match explicit frozen build receipt')
    if not args.execute:
        print(json.dumps(plan, indent=2))
        return 0
    out = ROOT / 'docs/testing/epic01-completion/verge-native' / args.tag
    raw = ROOT / 'output/testing/epic01-completion' / ('verge-' + args.tag)
    if out.exists() or raw.exists():
        parser.error('original case output exists; no overwrite/retry')
    out.mkdir(parents=True, exist_ok=False)
    raw.mkdir(parents=True, exist_ok=False)
    (out / 'source-files.json').write_text(json.dumps(files, sort_keys=True, indent=2) + '\n')
    env = {k: v for k, v in os.environ.items() if not k.startswith('ROADDASH_')}
    env.update(ROADDASH_NATIVE_ACCEPTANCE='verge-escape', ROADDASH_TRACK='hills',
               ROADDASH_VEHICLE='dynamic', ROADDASH_QUALITY='high', ROADDASH_RACE_SEED='25',
               ROADDASH_DHT='0', ROADDASH_UPNP='0', ROADDASH_SAVE_DIR=str(raw / 'save'),
               ROADDASH_SETTINGS=str(raw / 'settings.json'), ROADDASH_LOG_DIR=str(raw / 'performance'),
               RUST_LOG='warn,bevy_render::renderer=info')
    command = [str(binary), '--smoke-test'] + (['--ragdoll-baseline'] if args.baseline else [])
    record = dict(plan, command=command, cwd=str(raw), raw_directory=str(raw),
                  preparation_only=False, runner=ref(Path(__file__)), frozen_receipt=ref(args.receipt),
                  overrides={k: v for k, v in env.items() if k.startswith('ROADDASH_')},
                  started_utc=datetime.datetime.now(datetime.timezone.utc).isoformat(),
                  passed=False, failures=[], native_run=True,
                  limits='Synthetic initial-state reconstruction. No historical exact replay, full-course human balance or performance claim. Raw failures remain failed.')
    def persist():
        (out / 'receipt.json').write_text(json.dumps(record, indent=2, allow_nan=False) + '\n')
    def stop(number, _frame):
        record['signal'] = number
        raise KeyboardInterrupt
    signal.signal(signal.SIGINT, stop)
    signal.signal(signal.SIGTERM, stop)
    persist()
    child = None
    started = time.monotonic()
    try:
        with (raw / 'native.txt').open('w') as log:
            child = subprocess.Popen(command, cwd=raw, env=env, stdout=log,
                                     stderr=subprocess.STDOUT, start_new_session=True)
            record['owned_session_pgid'] = child.pid
            print('VERGE_START', args.tag, child.pid, flush=True)
            while child.poll() is None:
                if time.monotonic() - started >= WALL_BOUND - 10:
                    raise subprocess.TimeoutExpired(command, WALL_BOUND)
                time.sleep(.25)
            record['native_exit'] = child.returncode
    except (KeyboardInterrupt, subprocess.TimeoutExpired, OSError) as error:
        record['failures'].append(type(error).__name__ + ': ' + str(error))
    finally:
        cleanup(child)
        record['wall_seconds_functional_only'] = time.monotonic() - started
        record['after_source_manifest_sha256'] = source_snapshot()[1]
        record['after_binary_sha256'] = sha(binary)
        if record['after_source_manifest_sha256'] != source_expected or record['after_binary_sha256'] != binary_expected:
            record['failures'].append('after_source_or_binary_fence_mismatch')
        if sha(Path(__file__)) != script_expected:
            record['failures'].append('runner_mutated')
        if record.get('native_exit') != 0:
            record['failures'].append('nonzero_or_missing_native_exit')
        log_path = raw / 'native.txt'
        text = log_path.read_text(errors='replace') if log_path.exists() else ''
        record['runtime_errors'] = [line for line in text.splitlines() if re.search(r'\bERROR\b|panicked at|Shader compilation error', line)]
        if record['runtime_errors']:
            record['failures'].append('runtime_errors')
        if 'Verge native acceptance completed: passed=true' not in text:
            record['failures'].append('completion_marker_missing')
        report_path = raw / 'screenshots/verge-escape.json'
        try:
            report = json.loads(report_path.read_text())
            record['failures'].extend(validate(report, args.baseline))
            (out / 'verge-escape.json').write_bytes(report_path.read_bytes())
            record['captures'] = []
            for capture in report.get('captures') or []:
                if 'file' in capture:
                    path = raw / capture['file']
                    if path.is_file() and path.stat().st_size > 0:
                        record['captures'].append(ref(path))
                    else:
                        record['failures'].append('capture_file_missing_' + str(path))
            record['original_report'] = ref(report_path)
        except (OSError, ValueError, TypeError, KeyError) as error:
            record['failures'].append('invalid_original_report: ' + str(error))
        if log_path.exists():
            record['original_native_log'] = ref(log_path)
            (out / 'native.txt').write_bytes(log_path.read_bytes())
        record['finished_utc'] = datetime.datetime.now(datetime.timezone.utc).isoformat()
        record['passed'] = not record['failures']
        persist()
    print('VERGE_RECEIPT', out / 'receipt.json', 'passed', record['passed'], flush=True)
    return 0 if record['passed'] else 1


if __name__ == '__main__':
    raise SystemExit(main())
