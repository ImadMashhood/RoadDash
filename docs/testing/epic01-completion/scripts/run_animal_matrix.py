#!/usr/bin/env python3
"""Prepare, or explicitly execute, exactly16 independent frozen animal cases."""
import argparse
import datetime
import hashlib
import json
import os
from pathlib import Path
import runpy
import signal
import subprocess
import sys
import time

ROOT = Path(__file__).resolve().parents[4]
PILOT = ROOT / 'docs/testing/epic01-completion/scripts/run_animal_pilot.py'
HELPER = ROOT / 'docs/testing/epic01-completion/scripts/run_native14.py'
CASE_SECONDS = 200
CLEANUP_SECONDS = 10


def utc():
    return datetime.datetime.now(datetime.timezone.utc).isoformat()


def digest(path):
    with Path(path).open('rb') as stream:
        return hashlib.file_digest(stream, 'sha256').hexdigest()


def save(path, value):
    Path(path).write_text(json.dumps(value, indent=2, allow_nan=False) + '\n')


def plan(tag, receipt):
    # Original four hit60 controls first; every other case remains independent.
    return [dict(key=f'{species}-{mode}{speed}-{rig}',
                 case=f'animal-{species}-{mode}{speed}', species=species,
                 mode=mode, speed=speed, rig=rig, baseline=rig == 'baseline',
                 tag=f'{tag}-{species}-{mode}{speed}-{rig}',
                 receipt=str(receipt), timeout_seconds=CASE_SECONDS)
            for speed in (60, 120) for mode in ('hit', 'near')
            for species in ('mount', 'cow') for rig in ('default', 'baseline')]


def exact_case_set(rows):
    expected = {(f'animal-{species}-{mode}{speed}', rig == 'baseline')
                for species in ('mount', 'cow') for mode in ('hit', 'near')
                for speed in (60, 120) for rig in ('default', 'baseline')}
    identities = [(row.get('case'), row.get('baseline')) for row in rows]
    return (len(rows) == 16 and len(set(identities)) == 16
            and set(identities) == expected
            and all(type(row.get('baseline')) is bool for row in rows))


def group_exists(group):
    try:
        os.killpg(group, 0)
        return True
    except ProcessLookupError:
        return False


def start_time(pid):
    try:
        # Field22; account for spaces/parentheses inside the comm field.
        return Path(f'/proc/{pid}/stat').read_text().rsplit(')', 1)[1].split()[19]
    except (OSError, IndexError):
        return None


def signal_owned(group, generation, number):
    if not group_exists(group):
        return
    current = start_time(group)
    if current is not None and (generation is None or current != generation):
        raise RuntimeError(f'refusing signal to reused/unverified process group {group}')
    if generation is None:
        raise RuntimeError(f'ownership generation unavailable for live group {group}')
    try:
        os.killpg(group, number)
    except ProcessLookupError:
        pass


def native_registration(log, row, binary, raw, wrapper_pid=None):
    candidates = []
    if log.exists():
        for line in log.read_text(errors='replace').splitlines():
            fields = line.split()
            if (len(fields) == 4 and fields[0] == 'ANIMAL_START'
                    and fields[1] == row['case']
                    and fields[2] == str(row['baseline']) and fields[3].isdigit()):
                candidates.append((int(fields[3]), True))
    # Close the small spawn-before-ANIMAL_START interruption window. Only a
    # direct child with the exact executable, cwd and own session group qualifies.
    if wrapper_pid is not None:
        try:
            candidates += [(int(pid), False) for pid in Path(
                f'/proc/{wrapper_pid}/task/{wrapper_pid}/children').read_text().split()]
        except OSError:
            pass
    for pid, announced in candidates:
        generation = start_time(pid)
        if generation is None:
            if announced:
                return pid, None
            continue
        try:
            valid = (os.getpgid(pid) == pid
                     and Path(f'/proc/{pid}/exe').resolve() == binary
                     and Path(f'/proc/{pid}/cwd').resolve() == raw)
        except ProcessLookupError:
            if announced:
                return pid, None
            continue
        if valid:
            return pid, generation
        if announced and start_time(pid) is not None:
            raise RuntimeError('native PID/window process provenance mismatch')
    return None


def cleanup(wrapper, wrapper_generation, native):
    errors = []
    for group, generation in ([native] if native else []) + [(wrapper.pid, wrapper_generation)]:
        try:
            signal_owned(group, generation, signal.SIGTERM)
        except RuntimeError as error:
            errors.append(str(error))
    deadline = time.monotonic() + CLEANUP_SECONDS / 2
    while time.monotonic() < deadline:
        wrapper.poll()
        if not any(group_exists(group) for group in
                   ([native[0]] if native else []) + [wrapper.pid]):
            break
        time.sleep(.1)
    for group, generation in ([native] if native else []) + [(wrapper.pid, wrapper_generation)]:
        try:
            signal_owned(group, generation, signal.SIGKILL)
        except RuntimeError as error:
            errors.append(str(error))
    try:
        wrapper.wait(timeout=CLEANUP_SECONDS / 2)
    except subprocess.TimeoutExpired:
        errors.append('owned wrapper did not reap within cleanup bound')
    for group in ([native[0]] if native else []) + [wrapper.pid]:
        if group_exists(group):
            errors.append(f'owned process group remains {group}')
    return errors


def observational_numerics(report, baseline, case):
    approaches = []
    for sample in report.get('actual_backend_approach', []):
        for collider in sample.get('actual_backend_colliders', []):
            approaches.append(dict(tick=sample.get('tick'), entity=collider.get('entity'),
                                   root=collider.get('root'), speed_mps=collider.get('speed_mps'),
                                   velocity=collider.get('actual_linear_velocity_at_collider')))
    return dict(case=case, baseline=baseline,
                requested_speed_kmh=report.get('requested_speed_kmh'),
                actual_approach_samples=approaches,
                actual_postphysics_carry=report.get('actual_postphysics_animal_carry', []),
                interpretation='observations only: no required120/60 ratio, conservation, moving-car gate, human or performance claim')


def identity_checks(row, summary, execution, report):
    errors = []
    if (summary.get('case') != row['case']
            or summary.get('baseline') is not row['baseline']
            or summary.get('mode') != row['mode']
            or summary.get('speed_kmh') != row['speed']):
        errors.append('individual summary case/rig/mode/speed mismatch')
    if execution.get('case') != row['case'] or execution.get('baseline') is not row['baseline']:
        errors.append('individual execution identity mismatch')
    if report.get('case') != row['case']:
        errors.append('individual raw report case mismatch')
    if report.get('setup', {}).get('baseline') is not row['baseline']:
        errors.append('individual raw report rig mismatch')
    return errors


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--receipt', type=Path, required=True)
    parser.add_argument('--tag', required=True)
    parser.add_argument('--execute', action='store_true', help='explicitly run native; default only prepares')
    args = parser.parse_args()
    if not args.tag or any(c not in 'abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789-_.' for c in args.tag):
        parser.error('tag must be a simple unique label')
    receipt_path = args.receipt.resolve()
    receipt = json.loads(receipt_path.read_text())
    binary = Path(receipt['binary']).resolve()
    helpers = runpy.run_path(str(HELPER), run_name='animal_matrix_source_import')
    source_snapshot = helpers['source_snapshot']
    expected_source = receipt['source_manifest_sha256']
    expected_binary = receipt['binary_sha256']
    runners = {str(p): digest(p) for p in (Path(__file__).resolve(), PILOT, HELPER)}

    def fence():
        actual_source = source_snapshot(ROOT)[1]
        actual_binary = digest(binary)
        if actual_source != expected_source or actual_binary != expected_binary:
            raise RuntimeError('HARD STOP: frozen source/binary mutation or mismatched receipt')
        if any(digest(p) != sha for p, sha in runners.items()):
            raise RuntimeError('HARD STOP: orchestration/individual runner mutation')
        return dict(source_manifest_sha256=actual_source, binary_sha256=actual_binary)

    original_fence = fence()
    rows = plan(args.tag, receipt_path)
    assert exact_case_set(rows)
    out = ROOT / 'docs/testing/epic01-completion/animal-contact-matrix' / args.tag
    out.mkdir(parents=True, exist_ok=False)
    for row in rows:
        row['summary_folder'] = str(ROOT / 'docs/testing/epic01-completion/animal-contact-pilot' / row['tag'])
        row['raw_folder'] = str(ROOT / 'output/testing' / ('epic01-animal-' + row['tag']))
        if Path(row['summary_folder']).exists() or Path(row['raw_folder']).exists():
            raise FileExistsError('case output already exists: ' + row['tag'])
    manifest = dict(schema=1, status='prepared-only', prepared_utc=utc(),
                    executed=False, receipt=str(receipt_path), receipt_sha256=digest(receipt_path),
                    frozen=original_fence, runner_sha256=runners, cases=rows,
                    per_case_outer_seconds=CASE_SECONDS, cleanup_bound_seconds=CLEANUP_SECONDS,
                    independent_semantic_failures_continue=True,
                    hard_stop_on='source/binary/runner mutation or missing/provenance-invalid receipts/process cleanup failure',
                    inherited_roaddash_keys_removed=sorted(k for k in os.environ if k.startswith('ROADDASH_')),
                    human_performance_roadmap_claim=False)
    save(out / 'plan.json', manifest)
    if not args.execute:
        print('ANIMAL_MATRIX_PREPARED_ONLY', out, 'cases', len(rows), flush=True)
        return 0
    manifest.update(status='running', executed=True, started_utc=utc())
    save(out / 'plan.json', manifest)
    results = []
    launched = []
    hard_failure = None
    current = None
    interrupted = False

    def stop(number, _frame):
        raise KeyboardInterrupt(f'signal{number}')
    signal.signal(signal.SIGINT, stop)
    signal.signal(signal.SIGTERM, stop)
    try:
        for row in rows:
            before = fence()
            command = [sys.executable, str(PILOT), '--receipt', str(receipt_path),
                       '--species', row['species'], '--mode', row['mode'],
                       '--speed', str(row['speed']), '--tag', row['tag']]
            if row['baseline']:
                command.append('--baseline')
            log = out / (row['key'] + '-runner.txt')
            started = time.monotonic()
            native = None
            with log.open('x') as stream:
                launched.append(dict(case=row['case'], baseline=row['baseline'], key=row['key'], started_utc=utc()))
                save(out / 'launched-cases.json', launched)
                wrapper = subprocess.Popen(command, cwd=ROOT,
                                           env={k: v for k, v in os.environ.items() if not k.startswith('ROADDASH_')},
                                           stdout=stream, stderr=subprocess.STDOUT, start_new_session=True)
                wrapper_generation = start_time(wrapper.pid)
                current = (wrapper, wrapper_generation, native)
                timeout = False
                while wrapper.poll() is None:
                    if native is None or native[1] is None:
                        native = native_registration(log, row, binary, Path(row['raw_folder']), wrapper.pid) or native
                        current = (wrapper, wrapper_generation, native)
                    if time.monotonic() - started >= CASE_SECONDS:
                        timeout = True
                        break
                    time.sleep(.25)
                if timeout:
                    errors = cleanup(wrapper, wrapper_generation, native)
                    if errors:
                        raise RuntimeError('HARD STOP: cleanup failed: ' + '; '.join(errors))
                else:
                    wrapper.wait()
                # A normal exit must also retire BOTH exact owned groups.
                native = native or native_registration(log, row, binary, Path(row['raw_folder']), wrapper.pid)
                leftovers = [group for group in ([native[0]] if native else []) + [wrapper.pid]
                             if group_exists(group)]
                if leftovers:
                    errors = cleanup(wrapper, wrapper_generation, native)
                    raise RuntimeError(f'HARD STOP: groups survived normal completion {leftovers}; cleanup={errors}')
                current = None
            after = fence()
            folder = Path(row['summary_folder'])
            execution_path, summary_path = folder / 'execution.json', folder / 'summary.json'
            report_path = folder / 'animal-native-pilot.json'
            # Missing report/summary is a semantic incomplete case if an actual
            # fenced process receipt exists; missing execution receipt is hard.
            if not execution_path.exists():
                raise RuntimeError('HARD STOP: individual execution receipt missing')
            execution = json.loads(execution_path.read_text())
            if any(execution.get(field) != expected for field, expected in
                   [('source_manifest_sha256_before', expected_source), ('source_manifest_sha256_after', expected_source),
                    ('binary_sha256_before', expected_binary), ('binary_sha256_after', expected_binary)]):
                raise RuntimeError('HARD STOP: individual receipt source/binary fence mismatch')
            summary = json.loads(summary_path.read_text()) if summary_path.exists() else {}
            report = json.loads(report_path.read_text()) if report_path.exists() else {}
            checks = identity_checks(row, summary, execution, report)
            if timeout:
                checks.append('matrix200s outer watchdog reached; individual raw timeout preserved')
            if wrapper.returncode not in (0, 1):
                checks.append('individual runner abnormal exit')
            for image in summary.get('decoded_images', []):
                image_path = Path(image.get('path', ''))
                if not image_path.is_file() or digest(image_path) != image.get('sha256'):
                    checks.append('decoded capture file/hash changed after individual validation')
            passed = wrapper.returncode == 0 and summary.get('passed') is True and not checks
            result = dict(case=execution.get('case'), baseline=execution.get('baseline'),
                          planned_case=row['case'], planned_baseline=row['baseline'], key=row['key'], mode=row['mode'], speed=row['speed'],
                          passed=passed, wrapper_exit=wrapper.returncode, timeout=timeout,
                          case_checks=checks, individual_summary=summary,
                          decoded_capture_hashes=summary.get('decoded_images', []),
                          before=before, after=after, execution_receipt=str(execution_path),
                          file_hashes={str(p): digest(p) for p in (log, execution_path, summary_path, report_path) if p.exists()},
                          numeric_observations=observational_numerics(report, row['baseline'], row['case']))
            results.append(result)
            save(out / 'results-so-far.json', results)
            print('ANIMAL_MATRIX_CASE', row['key'], passed, 'completed', len(results), flush=True)
    except (KeyboardInterrupt, RuntimeError, OSError, json.JSONDecodeError) as error:
        interrupted = isinstance(error, KeyboardInterrupt)
        hard_failure = str(error)
        if current:
            cleanup_errors = cleanup(*current)
            if cleanup_errors:
                hard_failure += '; ' + '; '.join(cleanup_errors)
    finally:
        try:
            final_fence = fence()
        except (RuntimeError, OSError) as error:
            final_fence = None
            hard_failure = str(error) if hard_failure is None else hard_failure + '; ' + str(error)
        exact = exact_case_set(results)
        full_pass = not hard_failure and exact and all(row['passed'] for row in results)
        save(out / 'summary.json', dict(status='interrupted' if interrupted else 'finished',
             finished_utc=utc(), full_matrix_passed=full_pass, exact_case_rig_set=exact,
             expected_cases=16, attempted_cases=len(launched), completed_receipts=len(results),
             launched_cases=launched, hard_failure=hard_failure,
             frozen_before=original_fence, frozen_after=final_fence,
             case_results=results, original_failures_preserved=True,
             comparison_scope='actual approach/carry observations only; no moving-car/conservation/performance/human/roadmap closure claim'))
    print('ANIMAL_MATRIX_END', full_pass, 'cases', len(results), 'hard_failure', hard_failure, flush=True)
    return 0 if full_pass else 1


if __name__ == '__main__':
    raise SystemExit(main())
