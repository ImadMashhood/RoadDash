#!/usr/bin/env python3
"""One frozen-source recovery smoke or original Metro1 timing case. No cost claim.
Preparation is read-only unless --execute follows the root CPU/GPU handoff.
"""
import argparse
import datetime
import hashlib
import json
import math
import os
from pathlib import Path
import re
import shutil
import signal
import subprocess
import sys
import time

ROOT = Path('/home/imad/Documents/ChatGPT/RoadRash/output/testing/epic01-city-recovery-private-eval/source08-supported-candidate')
EVIDENCE = Path('/home/imad/Documents/ChatGPT/RoadRash/output/testing/epic01-city-recovery-private-eval/native-evidence-source08')


def digest(path):
    value = hashlib.sha256()
    with path.open('rb') as stream:
        for block in iter(lambda: stream.read(1024 * 1024), b''):
            value.update(block)
    return value.hexdigest()


def source_snapshot():
    # Exact census/canonical serialization used by the integrated build receipt.
    paths = [ROOT/'Cargo.toml', ROOT/'Cargo.lock', ROOT/'assets/models/motion.json',
             ROOT/'docs/third_party/ASSETS.csv', ROOT/'tools/run_racer_ai_checks.py']
    paths += [p for parent in ('src', 'crates', 'vendor') for p in (ROOT/parent).rglob('*')
              if p.is_file() and (p.suffix in ('.rs', '.json', '.wesl', '.wgsl')
                                 or p.name == 'Cargo.toml')]
    paths += [p for p in (ROOT/'content').rglob('*') if p.is_file()]
    files = {str(p.relative_to(ROOT)): digest(p) for p in sorted(set(paths))}
    return files, hashlib.sha256(json.dumps(files, sort_keys=True).encode()).hexdigest()


def json_read(path):
    try:
        return json.loads(path.read_text()), None
    except (OSError, ValueError) as error:
        return {}, str(error)


def group_alive(group):
    try:
        os.killpg(group, 0)
        return True
    except ProcessLookupError:
        return False


def cleanup_owned_group(process):
    """Only the new session/group created by this invocation; no name matching."""
    receipt = {'owned_process_group': process.pid, 'term_sent': False, 'kill_sent': False}
    if group_alive(process.pid):
        try:
            os.killpg(process.pid, signal.SIGTERM)
            receipt['term_sent'] = True
        except ProcessLookupError:
            pass
        deadline = time.monotonic() + 10
        while group_alive(process.pid) and time.monotonic() < deadline:
            process.poll()  # Reap the owned leader, including after an interrupt.
            time.sleep(.1)
    if group_alive(process.pid):
        try:
            os.killpg(process.pid, signal.SIGKILL)
            receipt['kill_sent'] = True
        except ProcessLookupError:
            pass
    try:
        process.wait(timeout=10)
    except subprocess.TimeoutExpired:
        receipt['leader_reap_timeout'] = True
    receipt['group_still_present'] = group_alive(process.pid)
    return receipt


def runtime_package_fence(manifest, binary, cwd):
    if Path(manifest['compiled_manifest']).resolve() != ROOT.resolve():
        raise ValueError('compiled manifest path differs')
    if digest(binary) != manifest['binary_sha256']:
        raise ValueError('runtime package bound to a different ELF')
    beside=binary.resolve().parent
    candidates={
        'default':[beside/'assets',ROOT/'assets',cwd/'assets'],
        'props':[beside/'assets/props',ROOT/'art/props/mesh_assets'],
        'architecture':[beside/'assets/architecture',ROOT/'art/buildings/mesh_assets'],
    }
    selected={}
    for key, paths in candidates.items():
        chosen=next((p for p in paths if p.is_dir()),None)
        if chosen is None or str(chosen) != manifest['actual_path_selections'][key]['selected']:
            raise ValueError('actual executable-sibling/fallback selection changed:'+key)
        selected[key]=str(chosen)
    expected=manifest['files']
    if hashlib.sha256(json.dumps(expected,sort_keys=True).encode()).hexdigest()!=manifest['runtime_files_sha256']:
        raise ValueError('invalid complete runtime manifest digest')
    actual_names={str(p.relative_to(ROOT))for folder in ['assets','art','local-media']for p in(ROOT/folder).rglob('*')if p.is_file()}
    if actual_names!=set(expected):
        raise ValueError('complete runtime media file inventory changed')
    stats={r['path']:r for r in manifest['file_stat_records']}
    for name,sha in expected.items():
        p=ROOT/name;stat=p.stat();row=stats[name]
        if stat.st_size!=row['bytes'] or stat.st_mtime_ns!=row['package_mtime_ns'] or stat.st_mode!=row['package_mode'] or digest(p)!=sha:
            raise ValueError('runtime asset byte/stat fence mismatch:'+name)
    return dict(status='PASS',files=len(expected),runtime_files_sha256=manifest['runtime_files_sha256'],actual_selected_sources=selected)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--mode', choices=('smoke', 'metro1'), required=True)
    parser.add_argument('--track', choices=('hills', 'metro', 'city', 'valley'), default='metro')
    parser.add_argument('--baseline', action='store_true')
    parser.add_argument('--tag', required=True)
    parser.add_argument('--attestation', type=Path, default=EVIDENCE/'integrated-binary.json')
    parser.add_argument('--source-receipt', type=Path,
                        default=EVIDENCE/'integrated-physics-recovery-checks-retry/checks.json')
    parser.add_argument('--binary', type=Path, help='Optional identical frozen copy; SHA must match attestation.')
    parser.add_argument('--private-pilot-trace', action='store_true', help='Read-only private Pilot observer, explicitly outside original uninstrumented protocol.')
    parser.add_argument('--private-joint-only', action='store_true', help='Explicit bounded PRIVATE candidate; requires separate Root approval after physical gates.')
    parser.add_argument('--runtime-package', type=Path, required=True, help='Complete Root runtime art/assets/media audit bound to this exact ELF.')
    parser.add_argument('--execute', action='store_true', help='Only after exclusive CPU/GPU handoff.')
    args = parser.parse_args()
    if args.private_pilot_trace:
        parser.error("Source08 rebase intentionally excludes the old Source06 observer; no pilot trace is installed.")
    if not re.fullmatch(r'[A-Za-z0-9][A-Za-z0-9_.-]*', args.tag):
        parser.error('tag must be a simple unique evidence component')
    if args.mode == 'metro1' and (args.baseline or args.track != 'metro'):
        parser.error('metro1 is the original default-rig Metropolis route1 timing case')
    attestation = json.loads(args.attestation.read_text())
    build = json.loads(args.source_receipt.read_text())
    files, source_sha = source_snapshot()
    expected_aux = build.get('other_inputs', {})
    if digest(args.source_receipt) != attestation.get('source_receipt_sha256') or hashlib.sha256(json.dumps(expected_aux, sort_keys=True).encode()).hexdigest() != attestation.get('other_inputs_sha256'):
        parser.error('binary attestation does not bind this exact source and auxiliary receipt')
    if not expected_aux or any(digest(ROOT/name) != value for name, value in expected_aux.items()):
        parser.error('required auxiliary inputs differ from frozen build receipt')
    expected = attestation['source_manifest_sha256']
    canonical = hashlib.sha256(json.dumps(build['source_files'], sort_keys=True).encode()).hexdigest()
    if canonical != build['source_manifest_sha256'] or canonical != expected:
        parser.error('build source receipt and binary attestation disagree')
    if files != build['source_files'] or source_sha != expected:
        parser.error('current complete source census differs from the frozen build receipt')
    binary = (args.binary or Path(attestation['binary'])).resolve()
    binary_sha = digest(binary)
    if binary_sha != attestation['binary_sha256']:
        parser.error('binary differs from its frozen attestation')
    key = ('metro-route1-timing' if args.mode == 'metro1' else
           args.track + ('-recovery-baseline' if args.baseline else '-recovery-default'))
    label = 'epic01-' + args.tag + '-' + key
    out = EVIDENCE/'recovery-native'/label
    raw = (ROOT/'docs/testing/issue26-racer-ai'/label if args.mode == 'metro1' else
           ROOT/'output/testing'/label)
    route = 1 if args.mode == 'metro1' or (args.track == 'hills' and args.baseline) else 0
    env = {k: v for k, v in os.environ.items() if not k.startswith('ROADDASH_')}
    overrides = dict(ROADDASH_TRACK=args.track, ROADDASH_VEHICLE='dynamic',
                     ROADDASH_RACE_SEED='25', ROADDASH_DHT='0', ROADDASH_UPNP='0',
                     ROADDASH_CAPTURE_STANDUP_FAILURE='1', ROADDASH_CAPTURE_RECOVERY_CONTACTS='1')
    if args.mode == 'smoke':
        # Exact route/rescue choices from run_performance_recovery.py; leave
        # executor/loading/cache/quality on production defaults.
        overrides.update(ROADDASH_SMOKE_ROUTE=str(route),
                         ROADDASH_VERIFY_HILLS_RESCUE='1' if args.track == 'hills' else '0',
                         ROADDASH_SAVE_DIR=str(raw/'save'), ROADDASH_SETTINGS=str(raw/'settings.json'),
                         ROADDASH_LOG_DIR=str(raw/'logs'))
        command = [str(binary), '--smoke-test'] + (['--ragdoll-baseline'] if args.baseline else [])
        timeout = 900
        cwd = raw
    else:
        overrides['ROADDASH_AI_STOP_OBSERVER'] = '1'
        # Existing original validation is executed by its original runner.
        command = [sys.executable, str(ROOT/'tools/run_racer_ai_checks.py'), '--binary', str(binary),
                   '--case', 'race', '--track', 'metro', '--route', '1', '--frames', '36000',
                   '--timing-lines', '--require-complete', '--label', label]
        timeout = 1850  # Existing child race timeout1800s, plus bounded runner finalization.
        cwd = ROOT
    if args.private_pilot_trace:
        if args.mode != 'smoke':
            parser.error('private observer supports original smoke only')
        overrides['ROADDASH_PRIVATE_RECOVERY_TRACE'] = str(raw/'pilot-trace.jsonl')
    if args.private_joint_only:
        overrides['ROADDASH_PRIVATE_JOINT_ONLY'] = '1'
    env.update(overrides)
    env['RUST_LOG'] = 'warn,bevy_render::renderer=info'
    plan = dict(mode=args.mode, case=key, command=command, native_cwd=str(cwd),
                binary=str(binary), binary_sha256=binary_sha, source_manifest_sha256=source_sha,
                source_file_count=len(files), route=route, baseline=args.baseline,
                overrides=overrides, outer_timeout_seconds=timeout,
                child_timeout_seconds=1800 if args.mode == 'metro1' else None,
                inherited_roaddash_overrides='all removed',
                production_defaults='quality, dispatch, loading and terrain cache unset',
                rust_log='warn,bevy_render::renderer=info',
                performance_claim=False, screenshot_review_claim=False,
                private_observer=args.private_pilot_trace, private_joint_only=args.private_joint_only,
                original_uninstrumented_protocol=not args.private_pilot_trace and not args.private_joint_only,
                raw_folder=str(raw), output_folder=str(out))
    runtime_manifest=json.loads(args.runtime_package.read_text())
    if runtime_manifest.get('source_manifest_sha256') != source_sha or runtime_manifest.get('other_inputs_sha256') != attestation['other_inputs_sha256']:
        parser.error('runtime package source/compile-aux identity mismatch')
    try:
        runtime_before=runtime_package_fence(runtime_manifest,binary,cwd)
    except (OSError,ValueError,KeyError) as error:
        parser.error('full actual runtime preflight failed:'+str(error))
    plan['runtime_package_receipt']=str(args.runtime_package.resolve())
    plan['runtime_package_receipt_sha256']=digest(args.runtime_package)
    plan['runtime_package_before']=runtime_before
    if not args.execute:
        print(json.dumps({'preparation_only': True, 'plan': plan,
                          'execution_requires': 'exclusive root handoff then --execute'}, indent=2))
        return 0
    if raw.exists() or out.exists():
        parser.error('fresh case required: raw/output folder already exists; choose a new tag')
    out.mkdir(parents=True, exist_ok=False)
    if args.mode == 'smoke':
        raw.mkdir(parents=True, exist_ok=False)
        (raw/'screenshots').mkdir()
    # Metro runner must create its own fresh raw folder. Never precreate it.
    record = dict(plan, other_inputs=expected_aux, started_utc=datetime.datetime.now(datetime.timezone.utc).isoformat(),
                  source_files=files, git_head=subprocess.check_output(
                      ['git', 'rev-parse', 'HEAD'], cwd=ROOT, text=True).strip(),
                  attestation_path=str(args.attestation.resolve()), attestation_sha256=digest(args.attestation),
                  source_receipt_path=str(args.source_receipt.resolve()),
                  source_receipt_sha256=digest(args.source_receipt),
                  wrapper_sha256=digest(Path(__file__)), status='running')
    receipt = out/'execution.json'
    receipt.write_text(json.dumps(record, indent=2)+'\n')
    process = None
    interrupted = None
    started = time.monotonic()
    def on_signal(number, _frame):
        nonlocal interrupted
        interrupted = number
        raise KeyboardInterrupt
    previous_handlers = {s: signal.signal(s, on_signal) for s in (signal.SIGINT, signal.SIGTERM)}
    log_path = raw/'native.txt' if args.mode == 'smoke' else out/'runner.log'
    try:
        with log_path.open('w') as log:
            process = subprocess.Popen(command, cwd=cwd, env=env, stdout=log,
                                       stderr=subprocess.STDOUT, start_new_session=True)
            record.update(child_pid=process.pid, owned_process_group=process.pid)
            receipt.write_text(json.dumps(record, indent=2)+'\n')
            print('RECOVERY_CASE_START', key, 'owned_group', process.pid, flush=True)
            next_progress = time.monotonic()+20
            while process.poll() is None:
                elapsed = time.monotonic()-started
                if elapsed > timeout:
                    record['outer_timeout'] = True
                    break
                if time.monotonic() >= next_progress:
                    print('RECOVERY_CASE_PROGRESS', key, 'functional_wall_seconds', round(elapsed), flush=True)
                    next_progress = time.monotonic()+20
                time.sleep(.25)
    except KeyboardInterrupt:
        record['interruption_signal'] = interrupted
    except OSError as error:
        record['launcher_error'] = str(error)
    finally:
        for sig in previous_handlers:
            signal.signal(sig, signal.SIG_IGN)
        if process is not None:
            record['cleanup'] = cleanup_owned_group(process)
            record['launcher_exit_code'] = process.returncode
        for sig, handler in previous_handlers.items():
            signal.signal(sig, handler)
    failures = []
    if record.get('outer_timeout'): failures.append('outer_timeout')
    if record.get('interruption_signal') is not None: failures.append('wrapper_interrupted')
    if record.get('launcher_error'): failures.append('launcher_error')
    if record.get('launcher_exit_code') != 0: failures.append('native_or_original_runner_nonzero_exit')
    if record.get('cleanup', {}).get('group_still_present'): failures.append('owned_group_not_quiescent')
    native = raw/'native.txt'
    log_text = native.read_text(errors='replace') if native.exists() else ''
    errors = [line for line in log_text.splitlines()
              if re.search(r'\bERROR\b|panicked at|Shader compilation error', line)]
    record['runtime_error_lines'] = errors
    if errors: failures.append('runtime_error_or_panic')
    if not native.exists(): failures.append('missing_native_log')
    else: shutil.copyfile(native, out/'native.txt')
    if args.mode == 'smoke':
        if 'Render smoke test passed:' not in log_text: failures.append('original_smoke_pass_marker_missing')
        metrics_path = raw/'screenshots/smoke-metrics.json'
        metrics, error = json_read(metrics_path)
        if error: failures.append('missing_or_invalid_original_smoke_metrics')
        else:
            shutil.copyfile(metrics_path, out/'smoke-metrics.json')
            record['smoke_route'] = metrics.get('route')
            record['fixed_recovery_stages'] = metrics.get('fixed_recovery_stages')
            record['exceptional_recovery'] = metrics.get('exceptional_recovery')
    else:
        runner_receipt, receipt_error = json_read(raw/'receipt.json')
        report_path = raw/'screenshots/racer-ai.json'
        report, report_error = json_read(report_path)
        if receipt_error: failures.append('missing_or_invalid_original_runner_receipt')
        else:
            shutil.copyfile(raw/'receipt.json', out/'runner-receipt.json')
            if runner_receipt.get('binary_sha256') != binary_sha: failures.append('runner_binary_sha_mismatch')
            if runner_receipt.get('timing_complete') is not True: failures.append('original_timing_validation_not_passed')
        if report_error: failures.append('missing_or_invalid_full_racer_report')
        else:
            shutil.copyfile(report_path, out/'racer-ai.json')
            rows = [r for r in report.get('samples', []) if r.get('id') == 0]
            record['final_slot_zero_sample'] = rows[-1] if rows else None
            record['exit_reason'] = report.get('exit_reason')
            record['required_proof_incomplete'] = report.get('required_proof_incomplete')
            record['timing_proof'] = report.get('timing_proof')
            if not rows: failures.append('missing_slot_zero_sample')
            if report.get('required_proof_incomplete'): failures.append('required_proof_incomplete')
            if str(report.get('exit_reason', '')).startswith('slot_zero_wasted:'):
                failures.append('authoritative_slot_zero_wasted')
            if any(r.get('wasted') for r in rows): failures.append('slot_zero_wasted_sample')
    record['original_game_validation_failures_before_fences']=list(failures)
    try:
        after_files, after_source = source_snapshot()
        record['source_manifest_sha256_after'] = after_source
        if any(digest(ROOT/name) != value for name, value in expected_aux.items()):
            failures.append('auxiliary_inputs_changed_during_case')
        if after_files != files or after_source != source_sha:
            failures.append('source_changed_during_case')
            record['changed_source_paths'] = sorted(k for k in files.keys() | after_files.keys()
                                                    if files.get(k) != after_files.get(k))
    except OSError as error:
        record['source_check_after_error'] = str(error)
        failures.append('source_unavailable_after_case')
    try:
        record['binary_sha256_after'] = digest(binary)
        if record['binary_sha256_after'] != binary_sha: failures.append('binary_changed_during_case')
    except OSError as error:
        record['binary_check_after_error'] = str(error)
        failures.append('binary_unavailable_after_case')
    try:
        if digest(args.runtime_package)!=plan['runtime_package_receipt_sha256']:
            failures.append('runtime_package_receipt_changed_during_case')
        record['runtime_package_after']=runtime_package_fence(runtime_manifest,binary,cwd)
    except (OSError,ValueError,KeyError) as error:
        record['runtime_package_after_error']=str(error)
        failures.append('full_runtime_asset_fence_changed_during_case')
    # Separate original case/evidence from the additional private coverage gate.
    record['original_validation_failures_before_candidate_coverage'] = list(failures)
    record['original_native_process_exit'] = record.get('launcher_exit_code')
    record['original_smoke_pass_marker'] = 'Render smoke test passed:' in log_text
    if args.private_joint_only:
        events = []
        coverage_errors = []
        for line in log_text.splitlines():
            if not line.startswith('PRIVATE_SUPPORTED_CONTINUATION '):
                continue
            try:
                event = json.loads(line.split(' ', 1)[1])
                work_before = event['work_before']
                work_after = event['work_after']
                dt = event['fixed_dt']
                numeric = [work_before, work_after, dt, event['positive_work_j'], event['age'], event['original_max_work_j'], event['original_power_w']]
                valid = all(isinstance(v, (int, float)) and math.isfinite(v) for v in numeric)
                valid = valid and event['rider_id'] == 0 and event['original_supported'] is True and event['root_guide_blocked'] is True
                valid = valid and event['phase'] == 'Roll' and event['veto_reason'] == 'fresh_prospective_root_guide_shape_intersection'
                valid = valid and 0 <= work_before < work_after <= event['original_max_work_j']
                valid = valid and event['positive_work_j'] == work_after - work_before
                valid = valid and event['joint_after'] > event['joint_before'] and event['joint_delta'] == event['joint_after'] - event['joint_before']
                valid = valid and event['guide_before'] == event['guide_after'] and event['guide_delta'] == 0
                valid = valid and 0 < dt <= 0.05 and 0 < event['attempts'] <= event['original_max_attempts']
                roundoff = math.ulp(1.) * max(work_after, 1.) * 16
                valid = valid and event['positive_work_j'] <= event['original_power_w'] * dt + roundoff
                valid = valid and event['event_index'] == len(events) + 1 and event['event_cap'] == 64 and event['event_index'] <= 64
                if not valid:
                    coverage_errors.append('invalid_supported_continuation_event')
                events.append(event)
            except (KeyError, TypeError, ValueError) as error:
                coverage_errors.append('invalid_supported_continuation_json:' + str(error))
        if args.baseline:
            if events:
                coverage_errors.append('legacy_baseline_must_not_enter_supported_candidate')
            scope = 'eleven-body baseline control: no candidate events permitted'
        else:
            if not events:
                coverage_errors.append('actual_positive_supported_continuation_missing')
            scope = 'default-rig private qualification additionally requires a real positive event; original native verdict remains separately recorded'
        record['private_supported_coverage'] = dict(scope=scope, events=events, errors=coverage_errors, passed=not coverage_errors)
        failures.extend('private_coverage:' + error for error in coverage_errors)
    record.update(finished_utc=datetime.datetime.now(datetime.timezone.utc).isoformat(),
                  functional_wall_seconds=time.monotonic()-started, failures=failures,
                  status='passed' if not failures else 'failed_evidence_retained')
    artifacts = []
    if raw.exists():
        for path in sorted(raw.rglob('*')):
            if path.is_file():
                artifacts.append({'path': str(path.relative_to(raw)), 'bytes': path.stat().st_size,
                                  'sha256': digest(path)})
    (out/'raw-manifest.json').write_text(json.dumps(artifacts, indent=2)+'\n')
    receipt.write_text(json.dumps(record, indent=2)+'\n')
    print('RECOVERY_CASE_END', key, record['status'], failures, flush=True)
    return 0 if not failures else 1


if __name__ == '__main__':
    raise SystemExit(main())
