#!/usr/bin/env python3
"""Prepare or run fourteen isolated native fixture processes; fail fast.
No execution occurs without --execute and explicit frozen release/source hashes.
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
import struct
import subprocess
import sys
import time

PREPARATION_REVISION = 3
DEFAULT_ROOT = Path('/home/imad/Documents/ChatGPT/RoadRash')
CASES = ['human-hit60', 'human-hit120', 'human-near60', 'human-near120',
         'health-bike', 'health-rider', 'health-river']
STOP_SIGNAL = None


def stop_signal(number, _frame):
    global STOP_SIGNAL
    STOP_SIGNAL = number
    raise KeyboardInterrupt


PLAN = [dict(key=f'{case}-{rig}', case=case, baseline=rig == 'baseline',
             rig=rig, expected_parts=11 if rig == 'baseline' else 16,
             timeout_seconds=120, flags=['--smoke-test'] +
             (['--ragdoll-baseline'] if rig == 'baseline' else []))
        for case in CASES for rig in ('default', 'baseline')]


def utc():
    return datetime.datetime.now(datetime.timezone.utc).isoformat()


def digest(path):
    with path.open('rb') as stream:
        return hashlib.file_digest(stream, 'sha256').hexdigest()


def save(path, value):
    path.write_text(json.dumps(value, indent=2, allow_nan=False) + '\n')


def source_snapshot(root):
    paths = [root/'Cargo.toml', root/'Cargo.lock', root/'assets/models/motion.json',
             root/'docs/third_party/ASSETS.csv', root/'tools/run_racer_ai_checks.py']
    paths += [p for parent in ('src', 'crates', 'vendor') for p in (root/parent).rglob('*')
              if p.is_file() and (p.suffix in ('.rs', '.json', '.wesl', '.wgsl')
                                 or p.name == 'Cargo.toml')]
    paths += [p for p in (root/'content').rglob('*') if p.is_file()]
    files = {str(p.relative_to(root)): digest(p) for p in sorted(set(paths))}
    return files, hashlib.sha256(json.dumps(files, sort_keys=True).encode()).hexdigest()


def number(value):
    return type(value) in (int, float) and math.isfinite(value)


def integer(value):
    return type(value) is int and value >= 0


def vector(value):
    return isinstance(value, list) and len(value) == 3 and all(number(v) for v in value)


def f32(value):
    return struct.unpack('f', struct.pack('f', value))[0]


def acknowledge(report, expected, failures):
    acks = report.get('screenshot_acknowledgements')
    if not isinstance(acks, list) or len(acks) != expected:
        failures.append('missing_expected_screenshot_acknowledgements')
        return []
    entities = [ack.get('entity') for ack in acks]
    if not all(integer(entity) for entity in entities) or len(set(entities)) != expected:
        failures.append('invalid_or_duplicate_screenshot_ack_entities')
    for ack in acks:
        if not all(integer(ack.get(key)) and ack[key] > 0 for key in ('width', 'height')):
            failures.append('invalid_screenshot_ack_dimensions')
        if not integer(ack.get('tick')):
            failures.append('invalid_screenshot_ack_tick')
    wait = report.get('capture_wait_render_frames')
    if not integer(wait) or wait > 120:
        failures.append('unbounded_or_missing_capture_wait')
    return acks


def check_preparation(report, human, failures):
    """Independently validate exported warm-up evidence; never invent counts."""
    warmup = report.get('preparation_query_warmup')
    if not isinstance(warmup, dict):
        failures.append('missing_preparation_query_warmup')
        return
    require = lambda condition, name: failures.append(name) if not condition else None
    require(warmup.get('ready') is True and warmup.get('error') is None,
            'query_warmup_not_ready_or_error')
    require(type(warmup.get('countdown_start_requests')) is int
            and warmup['countdown_start_requests'] == 1, 'countdown_not_started_exactly_once')
    require(integer(warmup.get('render_polls')) and warmup['render_polls'] >= 2,
            'missing_separate_preparation_wait_poll')
    before, after = warmup.get('requested_fixed_elapsed'), warmup.get('completed_fixed_elapsed')
    require(number(before) and before >= 0 and number(after) and after > before,
            'completed_fixed_time_did_not_advance')
    requested, completed = warmup.get('requested_sim_tick'), warmup.get('completed_sim_tick')
    require(integer(requested) and integer(completed) and completed > requested,
            'completed_native_sim_tick_did_not_advance')
    require(number(warmup.get('initial_race_elapsed')) and warmup['initial_race_elapsed'] == 0
            and number(warmup.get('completed_race_elapsed')) and warmup['completed_race_elapsed'] == 0,
            'preparation_did_not_preserve_race_elapsed_zero')
    initial, final = warmup.get('initial_countdown'), warmup.get('completed_countdown')
    require(number(initial) and initial > 0 and number(final) and 0 < final <= initial,
            'normal_countdown_not_preserved')
    require(integer(warmup.get('active_physics_contexts')) and warmup['active_physics_contexts'] > 0,
            'no_active_physics_context_after_preparation')
    if human:
        isolation = report.get('preparation_actor_isolation')
        if not isinstance(isolation, dict):
            failures.append('missing_actor_preparation_isolation')
            return
        tick = isolation.get('tick')
        require(integer(tick) and integer(requested) and tick == requested,
                'isolation_not_before_same_countdown_request')
        roots, total = isolation.get('retired_roots'), isolation.get('retired_entities_including_descendants')
        require(integer(roots) and roots > 0 and integer(total) and total >= roots,
                'invalid_or_missing_retired_actor_counts')
        ids = isolation.get('first32_retired_entity_ids')
        require(isinstance(ids, list) and integer(total) and len(ids) == min(32, total)
                and all(integer(entity) for entity in ids) and len(set(ids)) == len(ids),
                'invalid_bounded_retired_entity_witness')
        require(isolation.get('ordinary_backend_removals_synced') is True,
                'retired_backend_handles_not_reported_removed')
        samples = [row for row in report.get('samples', []) if integer(row.get('tick'))]
        require(bool(samples) and integer(completed) and samples[0]['tick'] >= completed,
                'human_measurement_precedes_completed_preparation')
    else:
        captures = report.get('captures')
        initial_capture = next((row for row in captures if row.get('label') == 'initial'), None) if isinstance(captures, list) else None
        require(isinstance(initial_capture, dict) and integer(initial_capture.get('tick'))
                and integer(completed) and initial_capture['tick'] >= completed,
                'health_initial_setup_precedes_completed_preparation')
        require(integer(report.get('terminal_tick')) and integer(completed)
                and report['terminal_tick'] > completed, 'health_terminal_precedes_armed_experiment')


def check_body_preflight(report, failures):
    """Validate exported endpoint witnesses; full-path enforcement stays in Rust."""
    rows = report.get('preflight')
    if not isinstance(rows, list) or not rows or not all(isinstance(row, dict) for row in rows):
        failures.append('missing_or_malformed_body_preflight')
        return
    require = lambda condition, name: failures.append(name) if not condition else None
    require(not any(any(key in row for key in ('failed_preflight', 'walking_volume_segment',
                'static_intersections_max8', 'support_ray_origin')) for row in rows),
            'preflight_contains_failure_diagnostics')
    volumes = [row for row in rows if 'walking_volume_sample' in row]
    require(len(volumes) == 2 and {row.get('walking_volume_sample') for row in volumes
            if integer(row.get('walking_volume_sample'))} == {0, 60},
            'missing_full_factory_body_endpoint_witnesses')
    bounds = []
    for row in volumes:
        require(row.get('full_factory_body_static_clear') is True and row.get('supported') is True,
                'full_factory_body_endpoint_not_clear_and_supported')
        require(vector(row.get('position')), 'invalid_full_factory_body_endpoint_position')
        value = row.get('actual_factory_local_bounds')
        valid = (isinstance(value, list) and len(value) == 2 and all(vector(v) for v in value)
                 and all(value[0][i] < value[1][i] for i in range(3)))
        require(valid, 'invalid_actual_factory_bounds')
        if valid:
            bounds.append(value)
    require(len(bounds) == 2 and bounds[0] == bounds[1], 'inconsistent_actual_factory_bounds')
    normal_min = f32(1 / math.sqrt(2))
    for kind, key, endpoints in [('bike', 'sample', None), ('walking', 'walking_sample', {0, 60})]:
        witnesses = [row for row in rows if key in row]
        indices = {row[key] for row in witnesses if integer(row[key])}
        expected = endpoints if endpoints is not None else ({0, max(indices)} if indices else set())
        require(len(witnesses) == 8 and len(indices) == 2 and indices == expected,
                'missing_'+kind+'_endpoint_support_witnesses')
        for index in expected:
            group = [row for row in witnesses if row.get(key) == index]
            require(len(group) == 4 and all(integer(row.get('support')) and vector(row.get('point'))
                    and vector(row.get('normal')) and row['normal'][1] >= normal_min for row in group),
                    'invalid_'+kind+'_support_witnesses')
            if kind == 'bike':
                corners = [row.get('corner') for row in group]
                require(all(isinstance(corner, list) and len(corner) == 2 and all(number(v) for v in corner)
                            for corner in corners)
                        and len({tuple(corner) for corner in corners if isinstance(corner, list)
                                 and len(corner) == 2 and all(number(v) for v in corner)}) == 4,
                        'invalid_or_duplicate_bike_support_corners')


def check_human(report, spec):
    failures = []
    check_preparation(report, True, failures)
    expected_near = 'near' in spec['case']
    expected_speed = f32(f32(120 if spec['case'].endswith('120') else 60) / f32(3.6))
    require = lambda condition, name: failures.append(name) if not condition else None
    require(report.get('scenario') == 'synthetic native walking-human drive-through', 'wrong_human_scenario')
    require(report.get('near_miss') is expected_near, 'wrong_near_miss_flag')
    require(report.get('initial_speed_mps') == expected_speed, 'wrong_initial_nominal_speed')
    require(report.get('passed') is True and report.get('error') is None, 'module_predicate_failed')
    require(report.get('finite') is True, 'nonfinite_module_state')
    require(report.get('foreign_count') == 0, 'foreign_contact_attribution')
    check_body_preflight(report, failures)
    require(number(report.get('walked_m')) and report['walked_m'] > 0, 'no_real_target_walking')
    require(integer(report.get('actual_supported_ticks')) and report['actual_supported_ticks'] > 0, 'no_supported_bike_ticks')
    require(report.get('clearance_query_error') is None, 'clearance_query_error')
    require(integer(report.get('measurement_end_tick')) and report['measurement_end_tick'] > 0, 'missing_measurement_endpoint')
    requests = report.get('screenshot_request_ticks')
    require(isinstance(requests, list) and len(requests) == 3 and all(integer(t) for t in requests), 'missing_three_screenshot_requests')
    acks = acknowledge(report, 3, failures)
    if expected_near:
        for field in ('production_npc_hit_messages', 'knockdowns', 'actual_segment_probe_witnesses',
                      'production_collision_events', 'production_swept_events'):
            require(field in report and report[field] == 0, 'nonzero_or_missing_'+field)
        require('parts' in report and report['parts'] in (None, 0), 'unexpected_near_miss_ragdoll_batch')
        require(report.get('completed_longitudinal_pass') is True and integer(report.get('passed_tick')), 'near_pass_not_completed')
        require(integer(report.get('near_approach_ticks')) and report['near_approach_ticks'] > 0
                and report.get('near_approach_supported') is True, 'unsupported_near_approach')
        low, high = report.get('swept_clearance_lower_m'), report.get('swept_clearance_upper_m')
        require(number(low) and low > 0 and number(high) and high >= low, 'nonpositive_or_invalid_full_segment_clearance')
        samples = [row for row in report.get('samples', []) if 'tick' in row]
        require(bool(samples) and samples[-1].get('stage') == 'Riding', 'near_owner_not_recorded_riding')
    else:
        require(report.get('knockdowns') == 1, 'wrong_knockdown_count')
        require(report.get('parts') == spec['expected_parts'], 'wrong_actual_ragdoll_part_count')
        require(report.get('batch_stable') is True and report.get('current_batch_live_at_measurement_end') is True,
                'current_owned_dynamic_batch_not_live_and_stable')
        ticks, supported, knockdown = (report.get('pair_witness_ticks'), report.get('supported_pair_ticks'), report.get('knockdown_tick'))
        require(isinstance(ticks, list) and integer(knockdown) and any(integer(t) and abs(t-knockdown) <= 1 for t in ticks), 'knockdown_not_tied_to_actual_pair')
        require(isinstance(supported, list) and integer(knockdown) and any(integer(t) and abs(t-knockdown) <= 1 for t in supported), 'unsupported_actual_pre_pair_approach')
        fields = ['actual_segment_probe_witnesses', 'production_collision_events', 'production_swept_events']
        require(all(integer(report.get(field)) for field in fields) and sum(report[field] for field in fields) > 0, 'missing_actual_pair_witness')
    return failures, acks


def check_health(report, spec):
    failures = []
    check_preparation(report, False, failures)
    require = lambda condition, name: failures.append(name) if not condition else None
    cause = spec['case'].split('-')[1].title()
    initial = report.get('initial') or {}
    expected = {'Bike': [0., 100.], 'Rider': [100., 0.], 'River': [100., 100.]}[cause]
    require(report.get('case') == cause, 'wrong_condition_case')
    require(report.get('passed') is True and report.get('error') is None, 'module_predicate_failed')
    require(report.get('finite') is True, 'nonfinite_module_state')
    require(initial.get('health') == expected, 'independent_initial_condition_boundary_failed')
    require(initial.get('rig_enabled') is (not spec['baseline']), 'wrong_actual_rig_selection')
    require(initial.get('velocity') == [0., 0., 0.] and vector(initial.get('position')), 'invalid_initial_pose_or_velocity')
    for name in ('wasted_text_seen', 'normal_results_seen', 'retry_release', 'reset100_100_and_cleanup', 'final_retry_clean'):
        require(report.get(name) is True, 'false_or_missing_'+name)
    require(integer(report.get('real_keyboard_retry_render')), 'missing_real_keyboard_retry')
    require(integer(report.get('terminal_tick')), 'missing_production_terminal_tick')
    require(integer(report.get('post_retry_clean_checks')) and report['post_retry_clean_checks'] > 0, 'missing_stable_retry_observations')
    require(report.get('expected_rig_parts') == spec['expected_parts']
            and report.get('max_actual_rig_parts') == spec['expected_parts'], 'wrong_actual_ragdoll_part_count')
    actors = report.get('terminal_actor_ids')
    require(isinstance(actors, list) and len(actors) > 0 and all(integer(v) for v in actors)
            and len(set(actors)) == len(actors), 'missing_or_duplicate_terminal_actor_ids')
    captures = report.get('captures')
    require(isinstance(captures, list) and [item.get('label') for item in captures] == ['initial', 'wasted', 'results', 'retry'], 'wrong_capture_labels_or_order')
    acks = acknowledge(report, 4, failures)
    if isinstance(captures, list) and len(captures) == 4 and len(acks) == 4:
        require({item.get('entity') for item in captures} == {item.get('entity') for item in acks}, 'capture_ack_entity_mismatch')
    splashes = report.get('splash_positions')
    if cause == 'River':
        water = initial.get('real_waterline')
        require(vector(water) and vector(initial.get('position')) and initial['position'][1] > water[1], 'initial_river_pose_not_above_real_water')
        require(report.get('above_before_contact') is True and report.get('natural_descent_before_contact') is True
                and integer(report.get('descending_airborne_fixed_ticks')) and report['descending_airborne_fixed_ticks'] >= 3,
                'missing_natural_airborne_gravity_entry')
        require(isinstance(splashes, list) and len(splashes) == 1 and vector(splashes[0]), 'wrong_splash_count_or_position')
        if vector(water) and isinstance(splashes, list) and len(splashes) == 1 and vector(splashes[0]):
            require(splashes[0][1] == water[1], 'splash_not_on_recorded_real_water_level')
    else:
        require(splashes == [], 'unexpected_nonriver_splash')
    samples = report.get('samples') or []
    require(any(row.get('wasted') == cause for row in samples), 'production_expected_outcome_not_recorded')
    return failures, acks


def process(command, cwd, env, log):
    cleanup = []
    with log.open('wb') as stream:
        child = subprocess.Popen(command, cwd=cwd, env=env, stdout=stream,
                                 stderr=subprocess.STDOUT, start_new_session=True)
        timed_out = False
        interrupted = False
        try:
            try:
                code = child.wait(timeout=120)
            except subprocess.TimeoutExpired:
                timed_out = True
                os.killpg(child.pid, signal.SIGTERM)
                cleanup.append('timeout_SIGTERM_entire_owned_process_group')
                try:
                    code = child.wait(timeout=5)
                except subprocess.TimeoutExpired:
                    os.killpg(child.pid, signal.SIGKILL)
                    cleanup.append('timeout_SIGKILL_entire_owned_process_group')
                    code = child.wait(timeout=5)
        except KeyboardInterrupt:
            interrupted = True
        finally:
            if child.poll() is None:
                os.killpg(child.pid, signal.SIGKILL)
                cleanup.append('exception_cleanup_SIGKILL_entire_owned_process_group')
                child.wait(timeout=5)
            try:
                os.killpg(child.pid, 0)
            except ProcessLookupError:
                pass
            else:
                os.killpg(child.pid, signal.SIGKILL)
                cleanup.append('remaining_owned_group_cleanup_SIGKILL')
    return child.returncode, timed_out, cleanup, interrupted


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--root', type=Path, default=DEFAULT_ROOT)
    parser.add_argument('--tag', default='native14-preparation')
    parser.add_argument('--binary', type=Path)
    parser.add_argument('--sha256')
    parser.add_argument('--expected-source-sha256')
    parser.add_argument('--source-commit')
    parser.add_argument('--execute', action='store_true')
    parser.add_argument('--snapshot-only', action='store_true')
    parser.add_argument('--preparation-output', type=Path)
    args = parser.parse_args()
    root = args.root.resolve()
    if not re.fullmatch(r'[A-Za-z0-9_.-]+', args.tag):
        parser.error('simple unique tag required')
    preparation = dict(preparation_revision=PREPARATION_REVISION, runner_sha256=digest(Path(__file__)), all_native_cases_pending_for_revision=True, preparation_only=True, release_status='not built/frozen by this runner', plan=PLAN,
                       native_processes=14, per_case_timeout_seconds=120, fail_fast=True,
                       preparation_contract=dict(warmup='ready; exactly one Countdown start; advancing fixed time/native sim tick; elapsed0 before/after; active context; completed before armed setup',
                           human_isolation='same request tick; positive coherent retired counts; bounded unique ID witness; ordinary backend removals synced',
                           human_body_preflight='Two clear/supported full factory endpoint volumes with finite consistent bounds, plus bike/walker endpoint support witnesses; reject failure diagnostics',
                           body_preflight_limit='Frozen source enforces all61 walking poses and every full-shape segment; wrapper validates exported endpoints and cannot replay backend geometry.',
                           source_enforced_limits='Exactly-once isolation is enforced by frozen producer Option guard. No isolation-call count or per-handle backend snapshot is exported; wrapper does not fabricate either.'),
                       inherited_roaddash_overrides='all removed',
                       explicit_settings=dict(track='hills', vehicle='dynamic', seed=25, quality='high', DHT=False, UPNP=False, terminal_only_failure_capture=True),
                       isolation='unique per-process raw working directory, save directory, settings file and performance log directory',
                       timeout_cleanup='owned process group SIGTERM at 120s; 5s grace then SIGKILL; outer SIGTERM/SIGINT/SIGHUP also clean owned group',
                       source_hash_convention='same source-file selection as tools/run_epic01_native_sequence.py; actual count/hash acquired only from caller-approved frozen source',
                       invocation='--execute --binary <frozen-binary> --sha256 <binary-sha> --expected-source-sha256 <source-manifest-sha> --source-commit <runtime-commit> --tag <unique-tag>',
                       images=dict(human=['human-contact-1.png', 'human-contact-2.png', 'human-contact-3.png'],
                                   health=[f'race-health-{label}.png' for label in ['initial', 'wasted', 'results', 'retry']]),
                       execution_requires=['--execute', '--binary', '--sha256', '--expected-source-sha256', '--source-commit'],
                       limits='Synthetic one-time module setup only; production physics/events/frontend/retry afterward. No performance, hardware, human acceptance or ordinary-race claim.')
    if args.snapshot_only:
        files, sha = source_snapshot(root)
        print(json.dumps(dict(preparation_only=True, current_source_not_automatically_frozen=True,
                              source_files=files, source_manifest_sha256=sha), indent=2))
        return 0
    if not args.execute:
        if args.preparation_output:
            save(args.preparation_output, preparation)
        print(json.dumps(preparation, indent=2))
        return 0
    if not all((args.binary, args.sha256, args.expected_source_sha256, args.source_commit)):
        parser.error('execution requires the explicit frozen binary, both hashes and runtime source commit')
    from PIL import Image, __version__ as pillow_version  # Decode actual pixels, not just headers.
    binary = args.binary.resolve()
    files, source_sha = source_snapshot(root)
    if digest(binary) != args.sha256 or source_sha != args.expected_source_sha256:
        parser.error('frozen binary/source hash mismatch before sequence')
    out = root/'docs/testing/epic01-completion/ai'/(args.tag+'-native14')
    out.mkdir(parents=True, exist_ok=False)
    script = Path(__file__).resolve()
    (out/'runner.py').write_bytes(script.read_bytes())
    manifest = dict(preparation_revision=PREPARATION_REVISION, preparation_contract=preparation['preparation_contract'], source_commit=args.source_commit, observed_git_head=subprocess.check_output(
                        ['git', 'rev-parse', 'HEAD'], cwd=root, text=True).strip(),
                    source_files=files, source_manifest_sha256=source_sha,
                    binary=str(binary), binary_sha256=args.sha256, runner_sha256=digest(script),
                    started_utc=utc(), plan=PLAN, cases=[], status='running', performance_claim=False,
                    screenshot_decoder=dict(name='Pillow.Image.load', version=pillow_version),
                    independent_check_limits='Module-internal assertions not exported (e.g. exact CrashStarted count/OwnedBody cleanup query) remain covered by module passed; wrapper does not fabricate them. Near cases spawn no rig, so baseline selection there is command provenance.',
                    limits=preparation['limits'])
    for name in (signal.SIGTERM, signal.SIGINT, signal.SIGHUP):
        signal.signal(name, stop_signal)
    manifest_path = out/'provenance.json'
    save(manifest_path, manifest)
    for spec in PLAN:
        if source_snapshot(root)[1] != source_sha or digest(binary) != args.sha256:
            manifest.update(status='frozen_source_or_binary_changed', stopped_before_case=spec['key'])
            save(manifest_path, manifest)
            return 1
        raw = root/'output/testing/epic01-completion'/f'epic01-{args.tag}-{spec["key"]}'
        raw.mkdir(parents=True, exist_ok=False)
        env = {key: value for key, value in os.environ.items() if not key.startswith('ROADDASH_')}
        env.update(ROADDASH_NATIVE_ACCEPTANCE=spec['case'], ROADDASH_TRACK='hills',
                   ROADDASH_VEHICLE='dynamic', ROADDASH_RACE_SEED='25', ROADDASH_QUALITY='high',
                   ROADDASH_DHT='0', ROADDASH_UPNP='0', ROADDASH_CAPTURE_STANDUP_FAILURE='1',
                   ROADDASH_SAVE_DIR=str(raw/'save'), ROADDASH_SETTINGS=str(raw/'settings.json'),
                   ROADDASH_LOG_DIR=str(raw/'performance'), RUST_LOG='warn,bevy_render::renderer=info')
        command = [str(binary), *spec['flags']]
        print('START', spec['key'], flush=True)
        started = time.monotonic()
        interrupted = False
        launch_error = None
        try:
            code, timed_out, cleanup, interrupted = process(command, raw, env, raw/'native.txt')
        except KeyboardInterrupt:
            code, timed_out, cleanup = None, False, ['interrupted outside completed process wait; native status unavailable']
            interrupted = True
        except (OSError, subprocess.SubprocessError) as error:
            code, timed_out, cleanup = 127, False, ['launch/wait exception; process() finally cleans any started group']
            launch_error = repr(error)
        log = (raw/'native.txt').read_bytes()
        (out/(spec['key']+'-native.log')).write_bytes(log)
        errors = [line for line in log.decode(errors='replace').splitlines()
                  if re.search(r'\bERROR\b|panicked at|Shader compilation error', line)]
        failures = ([] if code == 0 else ['native_exit_'+str(code)]) + (['case_timeout_120s'] if timed_out else [])
        quality_lines = [line.split('Presentation quality: ',1)[1] for line in log.decode(errors='replace').splitlines() if 'Presentation quality: ' in line]
        try:
            quality_verified = bool(quality_lines) and all(json.loads(line).get('preset') == 'high' for line in quality_lines)
        except ValueError:
            quality_verified = False
        if not quality_verified:
            failures.append('actual_high_quality_not_verified')
        if errors:
            failures.append('runtime_errors')
        if interrupted:
            failures.append('runner_interrupted')
        if launch_error:
            failures.append('native_launch_or_wait_error:'+launch_error)
        report_name = 'human-contact-native.json' if spec['case'].startswith('human-') else 'race-health-native.json'
        report_path = raw/report_name
        try:
            report = json.loads(report_path.read_text())
            if not isinstance(report, dict):
                raise ValueError('report must be an object')
            (out/(spec['key']+'-'+report_name)).write_bytes(report_path.read_bytes())
            checks, acks = (check_human if spec['case'].startswith('human-') else check_health)(report, spec)
            failures.extend(checks)
        except (OSError, ValueError, TypeError, KeyError) as error:
            report, acks = {}, []
            failures.append('missing_invalid_or_uncheckable_report:'+repr(error))
        names = preparation['images']['human' if spec['case'].startswith('human-') else 'health']
        images = []
        for name in names:
            image_path = raw/name
            entry = dict(file=str(image_path.relative_to(root)))
            try:
                if image_path.stat().st_size <= 0:
                    raise ValueError('empty image')
                with Image.open(image_path) as image:
                    if image.format != 'PNG':
                        raise ValueError('wrong image format')
                    image.load()
                    width, height = image.size
                    if width <= 0 or height <= 0:
                        raise ValueError('empty dimensions')
                entry.update(decoded=True, width=width, height=height,
                             bytes=image_path.stat().st_size, sha256=digest(image_path))
            except Exception as error:
                entry.update(decoded=False, error=repr(error))
                failures.append('missing_or_undecodable_'+name)
            images.append(entry)
        if len(acks) == len(names) and all(image.get('decoded') for image in images) and all(integer(ack.get('width')) and integer(ack.get('height')) for ack in acks):
            if sorted((ack['width'], ack['height']) for ack in acks) != sorted((image['width'], image['height']) for image in images):
                failures.append('image_dimensions_do_not_match_acknowledgements')
        after_source, after_binary = source_snapshot(root)[1], digest(binary)
        if after_source != source_sha or after_binary != args.sha256:
            failures.append('frozen_source_or_binary_changed_during_case')
        preparation_failures = []
        check_preparation(report, spec['case'].startswith('human-'), preparation_failures)
        receipt = dict(preparation_contract_passed=not preparation_failures, preparation_validation_failures=preparation_failures, preparation_revision=PREPARATION_REVISION, preparation_query_warmup=report.get('preparation_query_warmup'), preparation_actor_isolation=report.get('preparation_actor_isolation'), case=spec['case'], rig=spec['rig'], key=spec['key'], command=command,
                       source_commit=args.source_commit, source_manifest_sha256_before=source_sha,
                       source_manifest_sha256_after=after_source, binary_sha256_before=args.sha256,
                       binary_sha256_after=after_binary, raw_folder=str(raw.relative_to(root)),
                       native_exit_code=code, timed_out=timed_out, interrupted=interrupted, wrapper_interrupt_signal=STOP_SIGNAL, launch_or_wait_error=launch_error, process_group_cleanup=cleanup,
                       wall_seconds=time.monotonic()-started, native_log_sha256=hashlib.sha256(log).hexdigest(),
                       runtime_errors=errors, actual_high_quality_verified=quality_verified, raw_report_sha256=digest(report_path) if report_path.exists() else None,
                       module_passed=report.get('passed'), semantic_failures=failures, passed=not failures,
                       images=images, inherited_roaddash_overrides='all removed before explicit settings',
                       overrides={key: value for key, value in env.items() if key.startswith('ROADDASH_')},
                       captured_utc=utc(), performance_claim=False)
        save(out/(spec['key']+'-receipt.json'), receipt)
        manifest['cases'].append(receipt)
        manifest['status'] = 'failed_stop' if failures else 'passed_so_far'
        save(manifest_path, manifest)
        print('END', spec['key'], 'exit', code, 'passed', not failures, 'failures', failures, flush=True)
        if failures:
            manifest['unrun_cases'] = [case['key'] for case in PLAN[len(manifest['cases']):]]
            save(manifest_path, manifest)
            return 1
    manifest.update(status='all_fourteen_passed', finished_utc=utc())
    save(manifest_path, manifest)
    return 0


if __name__ == '__main__':
    sys.exit(main())
