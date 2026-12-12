"""Original historical CPU fixtures only; no window/GPU or compatibility repairs."""
from pathlib import Path
import argparse, datetime, hashlib, json, os, shutil, signal, subprocess, time

OUT = Path(__file__).resolve().parent
FILTERS = [
    'biomechanics::tests::native_drop_settles_and_hinges_resist_torque_without_exploding',
    'biomechanics::tests::wall_impact_and_high_speed_ejection_remain_bounded',
    'models::tests::authored_skin_does_not_change_any_ragdoll_body_joint_or_180_tick_trajectory',
    'models::tests::visual_replacement_preserves_full_crash_run_remount_and_cleans_up_skin',
]

def digest(path):
    h = hashlib.sha256()
    with path.open('rb') as f:
        for block in iter(lambda: f.read(1024 * 1024), b''):
            h.update(block)
    return h.hexdigest()

def manifest(root):
    files, links = {}, {}
    for folder in ['src', 'crates', 'content', 'art', 'assets', 'vendor']:
        for path in sorted((root / folder).rglob('*')):
            if path.is_symlink():
                if not path.resolve().is_relative_to(root):
                    raise ValueError('external source shortcut: ' + str(path))
                links[str(path.relative_to(root))] = os.readlink(path)
            if path.is_file():
                files[str(path.relative_to(root))] = digest(path)
    for name in ['Cargo.toml', 'Cargo.lock', 'rust-toolchain.toml']:
        path = root / name
        if path.exists():
            files[name] = digest(path)
    return {'files_sha256': files, 'internal_symlinks': links,
            'source_manifest_sha256': hashlib.sha256(json.dumps(files, sort_keys=True, separators=(',', ':')).encode()).hexdigest()}

def write(path, value):
    path.write_text(json.dumps(value, indent=2) + '\n')

def run(command, root, env, log, timeout):
    start = time.monotonic()
    with log.open('w') as output:
        child = subprocess.Popen(command, cwd=root, env=env, stdout=output,
                                 stderr=subprocess.STDOUT, start_new_session=True)
        timed_out = False
        try:
            code = child.wait(timeout=timeout)
        except subprocess.TimeoutExpired:
            timed_out = True
            # Only our freshly created session/process group, never a reused PID.
            if child.poll() is None:
                os.killpg(child.pid, signal.SIGTERM)
                try:
                    child.wait(timeout=3)
                except subprocess.TimeoutExpired:
                    os.killpg(child.pid, signal.SIGKILL)
                    child.wait(timeout=3)
            code = child.returncode
        except BaseException:
            if child.poll() is None:
                os.killpg(child.pid, signal.SIGTERM)
                try:
                    child.wait(timeout=3)
                except subprocess.TimeoutExpired:
                    os.killpg(child.pid, signal.SIGKILL)
                    child.wait(timeout=3)
            raise
    return {'command': command, 'pid': child.pid, 'exit_code': code,
            'timeout_seconds': timeout, 'timed_out': timed_out,
            'wall_seconds': time.monotonic() - start, 'log_sha256': digest(log)}

def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('--label', required=True, choices=['old3732', 'new9a', 'new9a-stage-a-simplex', 'new9a-stage-b-chart','new9a-stage-c-body-order','new9a-stage-d-collider-order','new9a-stage-e-joint-order','new9a-stage-f-ccd-witness','new9a-stage-g-main-policy'])
    p.add_argument('--attempt', required=True)
    a = p.parse_args()
    root = OUT / a.label
    folder = OUT / 'checks' / a.attempt
    folder.mkdir(parents=True, exist_ok=False)
    shutil.copyfile(__file__, folder / 'runner.py')
    seal = json.loads((OUT / 'frozen' / a.label / 'attestation.json').read_text())
    binary = Path(seal['binary'])
    if digest(binary) != seal['binary_sha256']:
        raise ValueError('frozen binary mismatch')
    print('hashing original physical source', a.label, flush=True)
    before = manifest(root)
    write(folder / 'source-before.json', before)
    if before['source_manifest_sha256'] != seal['exact_source_manifest_sha256']:
        raise ValueError('physical source differs from frozen release')
    env = {k: v for k, v in os.environ.items() if not k.startswith('ROADDASH_')}
    env.update(CARGO_TARGET_DIR=str(OUT / 'targets' / a.label), CARGO_BUILD_JOBS='1',
               CARGO_INCREMENTAL='0', RUSTFLAGS='-C target-cpu=x86-64',
               BEVY_ASSET_ROOT=str(root), ROADDASH_FIXED_EXECUTOR='single')
    record = {'label': a.label, 'status': 'running', 'scope': 'original physical fixtures and headless lab, no native/GPU/performance',
              'runner_sha256': digest(Path(__file__)), 'binary_sha256': seal['binary_sha256'],
              'source_manifest_sha256_before': before['source_manifest_sha256'],
              'compiler': subprocess.check_output(['rustup', 'run', '1.97.1', 'rustc', '--version'], text=True).strip(),
              'build_flags': {k: env[k] for k in ['CARGO_BUILD_JOBS', 'CARGO_INCREMENTAL', 'RUSTFLAGS']},
              'started_utc': datetime.datetime.now(datetime.timezone.utc).isoformat(), 'cases': []}
    write(folder / 'execution.json', record)
    for i, name in enumerate(FILTERS):
        command = ['cargo', '+1.97.1', 'test', '--locked', '--release', '--lib', name, '--jobs', '1']
        if a.label == 'old3732':
            command += ['--features', 'engine_pair_17']
        command += ['--', '--exact']
        print('original test', name, flush=True)
        log = folder / f'{i:02d}-test.txt'
        result = run(command, root, env, log, 1200)
        result.update(filter=name, exactly_one_test_ran='running 1 test' in log.read_text())
        record['cases'].append(result)
        write(folder / 'execution.json', record)
    print('original18row headless lab', a.label, flush=True)
    report = folder / 'ragdoll-lab.json'
    result = run([str(binary), '--ragdoll-lab', '--output', str(report)], root, env,
                 folder / '04-lab.txt', 180)
    if report.exists():
        rows = json.loads(report.read_text())
        result.update(report_sha256=digest(report), rows=len(rows),
                      finite_rows=sum(row.get('finite') is True for row in rows),
                      scenario_mode_keys=[[r['scenario'], r['mode']] for r in rows])
    record['lab'] = result
    print('hashing physical post-source', flush=True)
    after = manifest(root)
    write(folder / 'source-after.json', after)
    record.update(source_manifest_sha256_after=after['source_manifest_sha256'], source_unchanged=before == after,
                  binary_unchanged=digest(binary) == seal['binary_sha256'],
                  finished_utc=datetime.datetime.now(datetime.timezone.utc).isoformat())
    good = all(r['exit_code'] == 0 and r['exactly_one_test_ran'] and not r['timed_out'] for r in record['cases'])
    good &= result['exit_code'] == 0 and not result['timed_out'] and result.get('rows') == 18 and result.get('finite_rows') == 18
    good &= record['source_unchanged'] and record['binary_unchanged']
    record['status'] = 'original_controls_passed' if good else 'original_failures_retained'
    record['performance_or_complete_no_regression_claim'] = False
    write(folder / 'execution.json', record)
    print(json.dumps({k: record[k] for k in ['label', 'status', 'source_unchanged', 'binary_unchanged']}), flush=True)

if __name__ == '__main__':
    main()
