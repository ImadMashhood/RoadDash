#!/usr/bin/env python3
"""ONLY launch after explicit CPU handoff. Private build + two stop-on-failure gates."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import signal
import subprocess
import sys
import time

SOURCE = Path('/tmp/epic01-legacy-modern-tier')
TARGET = Path('/home/imad/Documents/ChatGPT/RoadRash/output/testing/epic01-common-min-target')
SELECTOR = 'biomechanics::tests::private_legacy_modern_tier_marks_actual16_without_hard_ccd_and_runs_heap'
ORIGINAL = 'biomechanics::tests::wall_impact_and_high_speed_ejection_remain_bounded'


def digest(path):
    h = hashlib.sha256()
    with path.open('rb') as stream:
        for chunk in iter(lambda: stream.read(1 << 20), b''):
            h.update(chunk)
    return h.hexdigest()


def source_snapshot():
    rows = {}
    for folder in ('src', 'crates', 'vendor'):
        for path in sorted((SOURCE / folder).rglob('*')):
            if path.is_file() and path.suffix in ('.rs', '.toml'):
                rows[str(path.relative_to(SOURCE))] = digest(path)
    for name in ('Cargo.toml', 'Cargo.lock', 'rust-toolchain.toml', 'MANIFEST.json', 'candidate.patch',
                 'content/biomechanics.json', 'content/velocity_muscles.json'):
        rows[name] = digest(SOURCE / name)
    return rows


def stop_group(process):
    if process.poll() is not None:
        return
    os.killpg(process.pid, signal.SIGTERM)
    try:
        process.wait(timeout=5)
    except subprocess.TimeoutExpired:
        os.killpg(process.pid, signal.SIGKILL)
        process.wait(timeout=5)


def run(command, stdout, stderr, env, deadline):
    print('START', command, flush=True)
    started = time.monotonic()
    with stdout.open('wb') as out:
        err = stderr.open('wb') if stderr else None
        try:
            process = subprocess.Popen(command, cwd=SOURCE, env=env,
                stdout=out, stderr=err if err else subprocess.STDOUT,
                start_new_session=True)
            try:
                while True:
                    remaining = deadline - time.monotonic()
                    if remaining <= 0:
                        stop_group(process)
                        return {'command': command, 'exit_code': process.returncode,
                                'timed_out': True, 'seconds': time.monotonic() - started}
                    try:
                        code = process.wait(timeout=min(30, remaining))
                        print('END', code, stdout, flush=True)
                        return {'command': command, 'exit_code': code,
                                'timed_out': False, 'seconds': time.monotonic() - started}
                    except subprocess.TimeoutExpired:
                        print('PROGRESS', round(time.monotonic() - started), 'seconds', flush=True)
            except BaseException:
                stop_group(process)
                raise
        finally:
            if err:
                err.close()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--artifact-dir', required=True, type=Path)
    parser.add_argument('--max-seconds', type=int, default=480)
    parser.add_argument('--cpu-handoff-confirmed', action='store_true')
    args = parser.parse_args()
    if not args.cpu_handoff_confirmed:
        parser.error('explicit CPU handoff is required; preparation is not permission to run')
    artifacts = args.artifact_dir.resolve()
    artifacts.mkdir(parents=True, exist_ok=True)
    receipt = artifacts / 'execution.json'
    if receipt.exists():
        parser.error('artifact directory already has an execution; choose a new unique directory')
    deadline = time.monotonic() + args.max_seconds
    manifest = json.loads((SOURCE / 'MANIFEST.json').read_text())
    result = {
        'status': 'starting_private_gate', 'source': str(SOURCE), 'target': str(TARGET),
        'base_label': manifest['base_main_head'],
        'base_limit': 'Private snapshot predates final main684c06f cached-pavement/public-type fixes; dirty source hashes, not HEAD alone, define this candidate. Not main acceptance.',
        'candidate_patch_sha256': manifest['candidate_patch_sha256'],
        'max_seconds': args.max_seconds, 'gpu_jobs': False, 'runs': [],
    }
    def save():
        receipt.write_text(json.dumps(result, indent=2) + '\n')
    try:
        for name, expected in manifest['candidate_files'].items():
            if digest(SOURCE / name) != expected:
                raise RuntimeError('candidate source changed before gate: ' + name)
        for name, expected in manifest['unchanged_inputs'].items():
            if digest(SOURCE / name) != expected:
                raise RuntimeError('pinned input changed before gate: ' + name)
        before = source_snapshot()
        (artifacts / 'source-before.json').write_text(json.dumps(before, indent=2) + '\n')
        env = os.environ.copy()
        # No diagnostic/compatibility behavior is selected by inherited env.
        # The single typed private factory selector determines candidate behavior.
        for key in list(env):
            if key.startswith('ROADDASH_'):
                env.pop(key)
        env['CARGO_BUILD_JOBS'] = '2'
        env['CARGO_TARGET_DIR'] = str(TARGET)
        build_command = ['nice', '-n', '10', 'cargo', 'test', '--locked',
            '--manifest-path', str(SOURCE / 'Cargo.toml'), '--lib', '--no-run',
            '--message-format=json']
        build = run(build_command, artifacts / 'compiler.jsonl', artifacts / 'compiler.stderr.txt', env, deadline)
        result['runs'].append(build)
        save()
        if build['exit_code'] != 0 or build['timed_out']:
            result['status'] = 'STOP_build_failure_or_timeout'
            return 1
        matches = []
        for line in (artifacts / 'compiler.jsonl').read_text().splitlines():
            event = json.loads(line)
            if (event.get('reason') == 'compiler-artifact' and event.get('executable')
                    and event['target']['name'] == 'road_dash' and event['profile']['test']
                    and Path(event['manifest_path']).resolve() == SOURCE / 'Cargo.toml'):
                matches.append(event)
        if len(matches) != 1 or matches[0].get('fresh') is not False:
            raise RuntimeError('require exactly one newly compiled private root test artifact (fresh=false)')
        executable = Path(matches[0]['executable']).resolve()
        if TARGET.resolve() not in executable.parents:
            raise RuntimeError('compiler artifact is outside the private research target')
        frozen = artifacts / 'candidate-road-dash-tests'
        checksum = hashlib.sha256()
        with executable.open('rb') as src, frozen.open('wb') as dst:
            for chunk in iter(lambda: src.read(1 << 20), b''):
                checksum.update(chunk)
                dst.write(chunk)
        frozen.chmod(0o755)
        result['compiler_artifact'] = matches[0]
        result['frozen_binary'] = str(frozen)
        result['binary_sha256'] = checksum.hexdigest()
        result['binary_bytes'] = frozen.stat().st_size
        save()
        # No later build, CLI, broad suite or GPU command is present in this runner.
        for case, exact in [('actual-selector-and-heap', SELECTOR), ('original-wall-high', ORIGINAL)]:
            if time.monotonic() >= deadline:
                result['status'] = 'STOP_window_expired_before_' + case
                return 1
            log = artifacts / (case + '.txt')
            row = run(['nice', '-n', '10', str(frozen), exact, '--exact', '--nocapture', '--test-threads=1'],
                      log, None, env, min(deadline, time.monotonic() + 90))
            text = log.read_text(errors='replace')
            row['case'] = case
            row['log'] = log.name
            row['log_sha256'] = digest(log)
            row['ran_exactly_one'] = bool(re.search(r'^running 1 test\s*$', text, re.M))
            row['completed_exactly_one'] = bool(re.search(r'test result: (?:ok|FAILED)\. \d+ passed; \d+ failed; 0 ignored;', text))
            row['actual_heap_witness'] = 'PRIVATE_LEGACY_HEAP_MODERN_TIER actual_heap_execution=' in text
            if case == 'actual-selector-and-heap':
                row['actual16_witness'] = bool(re.search(r'PRIVATE_SELECTOR_WITNESS anatomy=true bodies=16 marked=16 actual_heap_executions=[1-9]\d*', text))
                row['actual11_witness'] = 'PRIVATE_SELECTOR_WITNESS anatomy=false bodies=11 marked=0 actual_heap_executions=0' in text
            else:
                row['wall_report_present'] = 'scenario: "static_wall"' in text
                row['high_report_present'] = 'scenario: "ejection_high"' in text
            result['runs'].append(row)
            save()
            if row['exit_code'] != 0 or row['timed_out'] or not row['ran_exactly_one'] or not row['completed_exactly_one'] or not row['actual_heap_witness']:
                result['status'] = 'STOP_' + case + '_failure'
                return 1
            needed = ('actual16_witness', 'actual11_witness') if case == 'actual-selector-and-heap' else ('wall_report_present', 'high_report_present')
            if not all(row.get(key) for key in needed):
                result['status'] = 'STOP_' + case + '_missing_witness'
                return 1
        result['status'] = 'FIRST_GATE_PASSED_ONLY_STOP_FOR_ROOT_REVIEW_NO_BROADER_RUN'
        return 0
    except Exception as error:
        result['status'] = 'STOP_exception'
        result['error'] = str(error)
        print('STOP', error, flush=True)
        return 1
    finally:
        after = source_snapshot()
        (artifacts / 'source-after.json').write_text(json.dumps(after, indent=2) + '\n')
        before_path = artifacts / 'source-before.json'
        result['source_unchanged'] = before_path.exists() and json.loads(before_path.read_text()) == after
        result['runner_commands_finished'] = True
        result['broader_tests_or_gpu_started'] = False
        save()
        print('CPU RELEASED: all runner children ended; status=' + result['status'], flush=True)


if __name__ == '__main__':
    sys.exit(main())
