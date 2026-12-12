#!/usr/bin/env python3
"""Once-only GPU-OFF matched all-map opening-race benchmark, fixed frozen pair."""
import hashlib
import json
import os
from pathlib import Path
import signal
import subprocess
import sys
import time

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[3]
PAIR_ROOT = HERE.parent/'uncapped-launcher-private'
PAIR = json.loads((PAIR_ROOT/'LAUNCHER_PAIR.json').read_text())


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def write(path, value):
    path.write_text(json.dumps(value, indent=2)+'\n')


def forbidden(expected=None):
    found = []
    for folder in Path('/proc').iterdir():
        if not folder.name.isdecimal() or int(folder.name) == os.getpid():
            continue
        try:
            comm = (folder/'comm').read_text().strip()
            state = (folder/'stat').read_text().split()[2]
            executable = os.readlink(folder/'exe')
            arguments = (folder/'cmdline').read_bytes().replace(b'\0', b' ').decode(errors='replace')
        except (FileNotFoundError, ProcessLookupError, PermissionError):
            continue
        if state == 'Z' or (expected and executable == str(expected)):
            continue
        compile_or_test = comm in ('cargo', 'rustc', 'clippy-driver', 'rust-lld', 'ld.lld', 'clang', 'gcc', 'cc') or comm.startswith(('road-dash', 'road_dash-', 'rr_core-', 'rr_content-', 'issue25-'))
        private_executable = executable.startswith(str(ROOT/'output/testing')+'/') and not executable.endswith(('.py', '.sh'))
        python_test = comm.startswith('python') and any(text in arguments for text in ('-m unittest', '-m pytest', '/tools/test_', 'test_classify.py'))
        indexer = comm == 'baloo_file_extr' and not state.startswith('T') or comm == 'baloo_file' and state.startswith('R')
        if compile_or_test or private_executable or python_test or indexer:
            found.append(dict(pid=int(folder.name), comm=comm, state=state, executable=executable, arguments=arguments))
    return found


def extract_receipts(output):
    rows = []
    for folder in sorted(output.glob('*-1')):
        summary_path = folder/'summary.json'
        if not summary_path.exists():
            continue
        summary = json.loads(summary_path.read_text())
        actual = []
        marker = 'ROADDASH_UNCAPPED_ACTUAL_WINDOW '
        for line in (folder/'native.txt').read_text().splitlines():
            if marker in line:
                actual.append(json.loads(line.split(marker, 1)[1]))
        assert len(actual) == 1, (folder, 'missing/nonunique actual Racing window receipt', len(actual))
        receipt = actual[0]
        assert receipt['status'] == 'ACTUAL_RACING_WINDOW_UNCAPPED'
        assert receipt['window']['present_mode'] == 'AutoNoVsync'
        assert receipt['window']['physical_width'] == 1440 and receipt['window']['physical_height'] == 900
        assert receipt['window']['scale_factor'] == 1.0
        assert receipt['override']['other_preferences_identical'] is True
        assert receipt['override']['preferences_after']['vsync'] is False
        assert receipt['override']['read_only'] is True and receipt['override']['path'] is None
        assert receipt['override']['profile_persistence'] is False
        assert receipt['race']['phase'] == 'Racing'
        assert receipt['gpu_profile_requested'] == '0'
        assert summary['environment']['ROADDASH_GPU_PROFILE'] == '0'
        assert summary['environment']['ROADDASH_RACE_SEED'] == '25'
        assert summary['environment']['ROADDASH_LOAD_JOBS'] == '2'
        assert summary['environment']['ROADDASH_FIXED_EXECUTOR'] == 'multi'
        assert summary['exit_code'] == 0 and not summary['contaminants']
        write(folder/'ACTUAL_UNCAPPED_WINDOW.json', receipt)
        rows.append(dict(folder=str(folder), summary=summary, actual_window=receipt))
    assert len(rows) == 4, (output, len(rows))
    return rows


def main():
    assert '--execute' in sys.argv
    assert not (HERE/'BEFORE.json').exists(), 'preserve original once-only coordinator attempt'
    initial = forbidden()
    assert not initial, initial
    order = [('baseline', 1), ('source04', 1), ('source04', 2), ('baseline', 2)]
    pins = {str(Path(__file__).resolve()): sha(Path(__file__).resolve()),
            str(ROOT/'tools/run_performance_profiles.py'): sha(ROOT/'tools/run_performance_profiles.py'),
            str(ROOT/'tools/summarize_performance.py'): sha(ROOT/'tools/summarize_performance.py'),
            str(PAIR_ROOT/'launcher.rs'): sha(PAIR_ROOT/'launcher.rs'),
            str(PAIR_ROOT/'LAUNCHER_PAIR.json'): sha(PAIR_ROOT/'LAUNCHER_PAIR.json'),
            str(HERE/'runner_bridge.py'):sha(HERE/'runner_bridge.py')}
    for record in PAIR['launchers'].values():
        pins[record['binary']] = record['binary_sha256']
        pins[record['graph']] = sha(Path(record['graph']))
        graph = json.loads(Path(record['graph']).read_text())
        for entry in graph['files']:
            if 'pinned' in entry:
                pins[entry['pinned']] = entry['sha256']
    for path, digest in pins.items():
        assert sha(Path(path)) == digest, path
    before = dict(order=order, tracks=['hills', 'metro', 'valley', 'city'], frames=1800,
                  seed=25, runs_per_binary_map=2, gpu_profile=False, pins=pins,
                  preflight_contaminants=initial,
                  cache='fresh processes, OS/driver caches retained; not certified cold',
                  acceptance='Per-run raw p95 <=10ms assessed literally; short opening not full-course/hardware certification',
                  started_utc=time.strftime('%Y-%m-%dT%H:%M:%SZ', time.gmtime()))
    write(HERE/'BEFORE.json', before)
    started = time.monotonic()
    all_receipts = []
    block_receipts = []
    status = 'RUNNING'
    try:
        for index, (label, repeat) in enumerate(order):
            assert not forbidden(), 'host must be quiet before each block'
            binary = Path(PAIR['launchers'][label]['binary'])
            output = HERE/f'{index+1:02d}-{label}-repeat{repeat}'
            assert not output.exists()
            command = ['python3', str(HERE/'runner_bridge.py'),
                       '--binary', str(binary), '--output', str(output), '--track', 'all',
                       '--scenario', 'race', '--frames', '1800', '--runs', '1',
                       '--fixed-executor', 'multi', '--load-jobs', '2']
            child_env = {key: value for key, value in os.environ.items() if not key.startswith('ROADDASH_')}
            temp = HERE/'tmp'
            temp.mkdir(exist_ok=True)
            child_env['TMPDIR'] = str(temp)
            block = dict(index=index+1, label=label, repeat=repeat, command=command,
                         started_utc=time.strftime('%Y-%m-%dT%H:%M:%SZ', time.gmtime()))
            contaminants = []
            output_log = HERE/f'block{index+1:02d}.stdout.log'
            with output_log.open('w') as stream:
                process = subprocess.Popen(command, cwd=ROOT, env=child_env, stdout=stream,
                                           stderr=subprocess.STDOUT, start_new_session=True)
                deadline = time.monotonic()+2700
                while process.poll() is None:
                    contaminants = forbidden(binary)
                    if contaminants or time.monotonic() > deadline:
                        os.killpg(process.pid, signal.SIGTERM)
                        try:
                            process.wait(timeout=15)
                        except subprocess.TimeoutExpired:
                            os.killpg(process.pid, signal.SIGKILL)
                            process.wait(timeout=5)
                        break
                    time.sleep(0.5)
            block['exit'] = process.returncode
            block['contaminants'] = contaminants
            block['finished_utc'] = time.strftime('%Y-%m-%dT%H:%M:%SZ', time.gmtime())
            block_receipts.append(block)
            write(HERE/'BLOCKS.json', block_receipts)
            assert process.returncode == 0 and not contaminants, block
            receipts = extract_receipts(output)
            for receipt in receipts:
                receipt.update(binary_label=label, logical_repeat=repeat, order_block=index+1)
            all_receipts += receipts
            write(HERE/'ALL_RECEIPTS.json', all_receipts)
            print(json.dumps(dict(block=index+1, label=label, repeat=repeat, cases=len(receipts), status='BLOCK_CAPTURED')), flush=True)
        assert len(all_receipts) == 16
        status = 'CAPTURED_PENDING_ANALYSIS'
    except BaseException:
        status = 'FAILED'
        raise
    finally:
        mismatches = [path for path, digest in pins.items() if sha(Path(path)) != digest]
        write(HERE/'AFTER.json', dict(status=status if not mismatches else 'FAILED_PIN_MISMATCH',
              completed_cases=len(all_receipts), blocks=block_receipts, pin_mismatches=mismatches,
              wall_seconds=time.monotonic()-started,
              finished_utc=time.strftime('%Y-%m-%dT%H:%M:%SZ', time.gmtime())))


def run_with_suspended_indexer():
    session=dict(started_utc=time.strftime('%Y-%m-%dT%H:%M:%SZ',time.gmtime()),status_before=subprocess.check_output(['balooctl6','status'],text=True),reason='Root-authorized service API suspension for uncontaminated16run benchmark; always resume in finally')
    assert 'Suspended' not in session['status_before'], 'Do not resume an already-suspended indexer owned by another task'
    session['suspend']=subprocess.check_output(['balooctl6','suspend'],text=True)
    try:
        session['suspension_status_observations']=[]
        for _ in range(20):
            session['status_suspended']=subprocess.check_output(['balooctl6','status'],text=True)
            session['suspension_status_observations'].append(session['status_suspended'])
            if 'Suspended' in session['status_suspended']:break
            time.sleep(.5)
        assert 'Suspended' in session['status_suspended'], session
        write(HERE/'INDEXER_SESSION.json',session)
        # Allow the service's own short control transaction to settle, not any game warmup.
        for _ in range(10):
            if not forbidden():break
            time.sleep(.5)
        main()
        session['benchmark_exit']=0
    except BaseException:
        session['benchmark_exit']=1
        raise
    finally:
        session['resume']=subprocess.check_output(['balooctl6','resume'],text=True)
        session['status_after']=subprocess.check_output(['balooctl6','status'],text=True)
        session['finished_utc']=time.strftime('%Y-%m-%dT%H:%M:%SZ',time.gmtime())
        write(HERE/'INDEXER_SESSION.json',session)

if __name__ == '__main__':
    run_with_suspended_indexer()
