"""Quiet frozen-source native gates: strict queue -> City -> ordinary Hills0.
Preparation only unless --execute is explicitly supplied after GPU handoff.
"""
import argparse, datetime, hashlib, json, math, os, re, signal, subprocess, sys, time
from pathlib import Path

ROOT = Path('/home/imad/Documents/ChatGPT/RoadRash')

def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

def source_snapshot():
    paths = [ROOT/'Cargo.toml', ROOT/'Cargo.lock', ROOT/'assets/models/motion.json',
             ROOT/'docs/third_party/ASSETS.csv', ROOT/'tools/run_racer_ai_checks.py']
    paths += [p for parent in ('src', 'crates', 'vendor') for p in (ROOT/parent).rglob('*')
              if p.is_file() and (p.suffix in ('.rs', '.json', '.wesl', '.wgsl') or p.name == 'Cargo.toml')]
    paths += [p for p in (ROOT/'content').rglob('*') if p.is_file()]
    files = {str(p.relative_to(ROOT)): digest(p) for p in sorted(set(paths))}
    return files, hashlib.sha256(json.dumps(files, sort_keys=True).encode()).hexdigest()

def run_bounded(command, cwd, env, output, timeout):
    # Kill the whole native/runner process group on timeout; never leave a GPU child.
    with output.open('w') as stream:
        process = subprocess.Popen(command, cwd=cwd, env=env, stdout=stream,
                                   stderr=subprocess.STDOUT, start_new_session=True)
        try:
            return process.wait(timeout=timeout), False
        except subprocess.TimeoutExpired:
            os.killpg(process.pid, signal.SIGTERM)
            try:
                process.wait(timeout=10)
            except subprocess.TimeoutExpired:
                os.killpg(process.pid, signal.SIGKILL)
                process.wait()
            return 124, True

def load_json(path):
    try:
        return json.loads(path.read_text()), None
    except (OSError, json.JSONDecodeError) as error:
        return {}, str(error)

def last_by_id(rows, identity):
    return next((row for row in reversed(rows) if row.get('id') == identity), None)

def finite(value):
    return isinstance(value, (int, float)) and not isinstance(value, bool) and math.isfinite(value)

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('--binary', type=Path, required=True)
parser.add_argument('--sha256', required=True)
parser.add_argument('--tag', required=True)
parser.add_argument('--expected-source-sha256')
parser.add_argument('--execute', action='store_true')
a = parser.parse_args()
if not re.fullmatch(r'[A-Za-z0-9_.-]+', a.tag):
    parser.error('tag must be a simple unique evidence label')
binary = a.binary.resolve()
if digest(binary) != a.sha256:
    parser.error('binary SHA does not match the requested immutable artifact')
source_files, source_sha = source_snapshot()
plan = [dict(key=f'{track}-route{route}-timing', track=track, quality='high production default', case='race', route=route, frames=36000, timeout_seconds=1850, child_native_timeout_seconds=1800, timing_required=True, synthetic_segment=False) for track,route in [('metro',1),('valley',0),('city',0)]]
if not a.execute:
    print(json.dumps(dict(preparation_only=True, binary=str(binary), binary_sha256=a.sha256,
                         source_manifest_sha256=source_sha, source_file_count=len(source_files),
                         plan=plan, execution_requires='--execute --expected-source-sha256 '+source_sha), indent=2))
    sys.exit(0)
if not a.expected_source_sha256 or a.expected_source_sha256 != source_sha:
    parser.error('--execute requires the exact expected frozen source SHA from preparation')
out = ROOT/'docs/testing/epic01-completion/ai'/(a.tag+'-quiet-sequence')
out.mkdir(parents=True, exist_ok=False)
manifest = dict(binary=str(binary), binary_sha256=a.sha256, source_files=source_files,
                source_manifest_sha256=source_sha, git_head=subprocess.check_output(
                    ['git', 'rev-parse', 'HEAD'], cwd=ROOT, text=True).strip(),
                captured_utc=datetime.datetime.now(datetime.timezone.utc).isoformat(),
                sequence_script_sha256=digest(Path(__file__)), plan=plan, cases=[],
                inherited_roaddash_overrides='all removed before explicit case settings',
                failure_capture='terminal-only bounded foreign collider geometry; no immediate trace',
                performance_claim=False,
                limits='Source snapshot checked before/after each case; caller must pair it with the build provenance. No compiler attestation, human feel, full-world determinism or FPS claim.')
manifest['frozen_runtime_source_commit']='3ffb711141a6604fb578c6b209ae23ecdcdc5b52'
manifest_path = out/'provenance.json'
manifest_path.write_text(json.dumps(manifest, indent=2)+'\n')
base = {key:value for key,value in os.environ.items() if not key.startswith('ROADDASH_')}
base.update(ROADDASH_RACE_SEED='25', ROADDASH_CAPTURE_STANDUP_FAILURE='1',
            ROADDASH_DHT='0', ROADDASH_UPNP='0', ROADDASH_VEHICLE='dynamic',
            RUST_LOG='warn,bevy_render::renderer=info')

for spec in plan:
    key = spec['key']
    if digest(binary) != a.sha256 or source_snapshot()[1] != source_sha:
        manifest['stopped_before_case'] = key
        manifest['status'] = 'binary_or_source_changed'
        manifest_path.write_text(json.dumps(manifest, indent=2)+'\n')
        sys.exit(1)
    env = dict(base)
    label = 'epic01-'+a.tag+'-'+key
    if key == 'strict-queue':
        raw = ROOT/'output/testing/epic01-completion'/label
        raw.mkdir(parents=True, exist_ok=False)
        env.update(ROADDASH_NATIVE_ACCEPTANCE='escape-retry', ROADDASH_TRACK='hills',
                   ROADDASH_SAVE_DIR=str(raw/'save'), ROADDASH_SETTINGS=str(raw/'settings.json'),
                   ROADDASH_LOG_DIR=str(raw/'performance'))
        command = [str(binary), '--smoke-test']
        cwd, command_log = raw, raw/'native.txt'
    else:
        raw = ROOT/'docs/testing/issue26-racer-ai'/label
        command = [sys.executable, 'tools/run_racer_ai_checks.py', '--binary', str(binary),
                   '--case', spec['case'], '--track', spec['track'], '--label', label]
        if key == 'city-recovery-medium':
            env['ROADDASH_QUALITY'] = 'medium'
        else:
            command += ['--route', str(spec['route']), '--frames', '36000', '--timing-lines', '--require-complete']
        cwd, command_log = ROOT, out/(key+'-runner.log')
    print('START', key, flush=True)
    started = time.monotonic()
    code, timed_out = run_bounded(command, cwd, env, command_log, spec['timeout_seconds'])
    native_path = raw/'native.txt'
    native_text = native_path.read_text(errors='replace') if native_path.exists() else ''
    (out/(key+'-native.log')).write_text(native_text)
    errors = [line for line in native_text.splitlines()
              if re.search(r'\bERROR\b|panicked at|Shader compilation error', line)]
    receipt_path = raw/'receipt.json'
    receipt, receipt_error = load_json(receipt_path)
    if receipt_path.exists():
        (out/(key+'-runner-receipt.json')).write_bytes(receipt_path.read_bytes())
    # Retain full numeric reports, not screenshots or performance JSONL streams.
    reports = {}
    for path in (raw/'screenshots').rglob('*.json') if (raw/'screenshots').exists() else []:
        name = str(path.relative_to(raw/'screenshots')).replace('/', '-')
        target = out/(key+'-'+name)
        target.write_bytes(path.read_bytes())
        reports[name] = dict(path=target.name, sha256=digest(target))
    effective_child_overrides = {name:value for name,value in env.items() if name.startswith('ROADDASH_')}
    if key != 'strict-queue':
        effective_child_overrides.update(ROADDASH_TRACK=spec['track'], ROADDASH_VEHICLE='dynamic',
            ROADDASH_AI_SURVEY_ROUTE=str(spec['route']), ROADDASH_AI_SURVEY_TIMING='1',
            ROADDASH_AI_SURVEY_SEGMENT='0', ROADDASH_AI_SURVEY_FRAMES=str(spec.get('frames',21600)),
            ROADDASH_SAVE_DIR=str(raw/'save'), ROADDASH_SETTINGS=str(raw/'settings.json'),
            ROADDASH_LOG_DIR=str(raw/'performance'), ROADDASH_SMOKE_ROUTE='0')
    failures = []
    if code != 0: failures.append('process_exit_'+str(code))
    if timed_out: failures.append('outer_wall_timeout')
    if errors: failures.append('runtime_errors')
    summary = dict(key=key, command=command, cwd=str(cwd), process_returncode=code,
                   timed_out=timed_out, wall_seconds=time.monotonic()-started,
                   binary_sha256=a.sha256, source_manifest_sha256=source_sha,
                   native_log_sha256=digest(out/(key+'-native.log')),
                   raw_folder=str(raw.relative_to(ROOT)), runtime_errors=errors, reports=reports,
                   overrides={key:value for key,value in env.items() if key.startswith('ROADDASH_')},
                   effective_child_overrides=effective_child_overrides,
                   terminal_failure_capture='STANDUP terminal_failure' in native_text,
                   foreign_blocker_geometry_lines=[line for line in native_text.splitlines() if 'STANDUP blocker entity=' in line],
                   native_exit_is_not_semantic_acceptance=True, performance_claim=False)
    if key == 'strict-queue':
        report, parse_error = load_json(raw/'screenshots/native-acceptance.json')
        required_true = ['passed', 'sealed_safe', 'unavailable_escape_seen',
                         'released_by_cruise_request', 'progress_ok',
                         'trucks_moved_under_actual_traffic_drive']
        if parse_error: failures.append('missing_or_invalid_acceptance_json')
        if report.get('fixture') != 'escape-retry': failures.append('wrong_fixture')
        failures += ['false_or_missing_'+name for name in required_true if report.get(name) is not True]
        if report.get('invalid_rider') is not False: failures.append('invalid_rider')
        if report.get('physical_overlap_ticks') != 0: failures.append('nonzero_or_missing_shape_overlap')
        if report.get('active_contact_ticks') != 0: failures.append('nonzero_or_missing_active_contact')
        summary['last_riders'] = [last_by_id(report.get('samples', []), identity) for identity in (7,14)]
        summary['strict_flags'] = {name:report.get(name) for name in required_true+['invalid_rider','physical_overlap_ticks','active_contact_ticks']}
    elif key == 'city-recovery-medium':
        report, parse_error = load_json(raw/'screenshots/smoke-metrics.json')
        remounts = re.findall(r'Native remount ([12]): pickup error ([^ ]+) m', native_text)
        initialized = 'Native second crash initialized:' in native_text
        if receipt_error: failures.append('missing_or_invalid_runner_receipt')
        if receipt.get('binary_sha256') != a.sha256: failures.append('runner_binary_hash_mismatch')
        if receipt.get('completed') is not True: failures.append('native_smoke_incomplete')
        if parse_error: failures.append('missing_or_invalid_smoke_metrics')
        if [row[0] for row in remounts] != ['1','2']: failures.append('missing_exact_two_remounts')
        if not initialized: failures.append('missing_actual_second_crash_velocity_observation')
        if 'Render smoke test passed: City Run' not in native_text: failures.append('missing_city_completion')
        summary.update(remount_observations=remounts, second_crash_velocity_observed=initialized,
                       second_crash_velocity_lines=[line for line in native_text.splitlines() if 'Native second crash initialized:' in line])
    else:
        report, parse_error = load_json(raw/'screenshots/racer-ai.json')
        import ast
        validator_tree = ast.parse((ROOT/'tools/run_racer_ai_checks.py').read_text())
        validator = next(node for node in validator_tree.body if isinstance(node, ast.FunctionDef) and node.name == 'timing_verified')
        validator_namespace = dict(math=math)
        exec(compile(ast.Module(body=[validator], type_ignores=[]), '<timing_verified>', 'exec'), validator_namespace)
        verified_timing = validator_namespace['timing_verified'](report, spec['route'])
        if not verified_timing: failures.append('raw_authoritative_timing_proof_invalid_or_incomplete')
        if receipt.get('timing_complete') is not True: failures.append('runner_timing_proof_incomplete')
        summary.update(raw_timing_verified=verified_timing, timing_proof=report.get('timing_proof'), timing_complete=report.get('timing_complete'))
        if receipt_error: failures.append('missing_or_invalid_runner_receipt')
        if parse_error: failures.append('missing_or_invalid_race_report')
        if receipt.get('binary_sha256') != a.sha256: failures.append('runner_binary_hash_mismatch')
        if report.get('synthetic_segment') is not False: failures.append('synthetic_or_missing_segment_flag')
        if report.get('required_proof_incomplete') is True: failures.append('authoritative_required_proof_incomplete')
        if str(report.get('exit_reason', '')).startswith('slot_zero_wasted:'): failures.append('authoritative_wasted_exit_reason')
        slot_zero = [row for row in report.get('samples', []) if row.get('id') == 0]
        if any(row.get('wasted') is not None for row in slot_zero): failures.append('authoritative_slot_zero_wasted_sample')
        if not slot_zero: failures.append('missing_slot_zero_sample')
        completed = report.get('completed') is True or 0 in report.get('finished_ids', [])
        if not completed and not (finite(report.get('frames')) and report['frames'] >= 36000):
            failures.append('ordinary_window_incomplete_without_natural_finish')
        samples = report.get('samples', [])
        maxima = lambda field: sum(max((row.get(field, 0) for row in samples if row.get('id') == identity), default=0) for identity in range(16))
        attacks, hits = maxima('attack_serial'), maxima('confirmed_incidents')
        if attacks <= 0 or hits <= 0: failures.append('ordinary_engagement_missing')
        summary.update(last_slot_zero_sample=slot_zero[-1] if slot_zero else None,
                       slot_zero_wasted_samples=[row for row in slot_zero if row.get('wasted') is not None],
                       attack_maxima_sum=attacks, incident_maxima_sum=hits, natural_finish=completed,
                       frames=report.get('frames'), phase=report.get('phase'),
                       exit_reason=report.get('exit_reason'), required_proof_incomplete=report.get('required_proof_incomplete'))
    if digest(binary) != a.sha256 or source_snapshot()[1] != source_sha:
        failures.append('binary_or_source_changed_during_case')
    timing_failures = [failure for failure in failures if failure != 'ordinary_engagement_missing']
    summary['timing_contract_passed'] = not timing_failures
    summary['combat_contract_passed'] = attacks > 0 and hits > 0
    summary['combined_contract_passed'] = not failures
    summary['passed'] = not failures
    summary['semantic_failures'] = failures
    (out/(key+'-summary.json')).write_text(json.dumps(summary, indent=2)+'\n')
    manifest['cases'].append(summary)
    manifest['status'] = 'timing_passed_so_far_combat_recorded_separately' if not timing_failures else 'failed_stop'
    manifest_path.write_text(json.dumps(manifest, indent=2)+'\n')
    print('END', key, 'native_or_runner_exit', code, 'wrapper_passed', not failures, 'failures', failures, flush=True)
    if timing_failures:
        manifest['unrun_cases'] = [case['key'] for case in plan[len(manifest['cases']):]]
        manifest_path.write_text(json.dumps(manifest, indent=2)+'\n')
        sys.exit(1)
manifest['status'] = 'all_requested_timing_contracts_passed_combat_results_retained'
manifest_path.write_text(json.dumps(manifest, indent=2)+'\n')
print('REQUESTED TIMING GATES PASSED; COMBAT OUTCOMES RETAINED SEPARATELY', flush=True)
