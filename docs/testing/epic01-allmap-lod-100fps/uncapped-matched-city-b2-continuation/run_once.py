#!/usr/bin/env python3
"""ONLY missing baseline City repeat2, preserving original16-case failure."""
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import signal
import subprocess
import sys
import time

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[3]
spec = importlib.util.spec_from_file_location('original_protocol', HERE.parent/'uncapped-matched-primary-attempt03/coordinator.py')
original = importlib.util.module_from_spec(spec)
spec.loader.exec_module(original)


def write(path, value):
    path.write_text(json.dumps(value, indent=2)+'\n')


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def main():
    assert '--execute' in sys.argv
    assert not (HERE/'BEFORE.json').exists()
    pair = json.loads((HERE.parent/'uncapped-launcher-private/LAUNCHER_PAIR.json').read_text())
    binary = Path(pair['launchers']['baseline']['binary'])
    assert sha(binary) == pair['launchers']['baseline']['binary_sha256']
    target = Path('/proc/2579')
    identity = dict(pid=2579, uid=target.stat().st_uid, executable=os.readlink(target/'exe'),
                    comm=(target/'comm').read_text().strip(), start_ticks=(target/'stat').read_text().split()[21])
    assert identity['uid'] == os.getuid()
    assert identity['executable'] == '/usr/libexec/kf6/baloo_file'
    assert identity['comm'] == 'baloo_file'
    session = dict(identity=identity, reason='Root-authorized pidfd SIGSTOP fallback after service-only suspension still yielded baloo_file R. Restore via pidfd SIGCONT and service API in finally.',
                   status_before=subprocess.check_output(['balooctl6','status'], text=True))
    assert 'Suspended' not in session['status_before']
    pidfd = os.pidfd_open(2579)
    process = None
    stopped = False
    began = time.monotonic()
    status = 'FAILED'
    try:
        session['suspend'] = subprocess.check_output(['balooctl6','suspend'], text=True)
        for _ in range(20):
            session['status_suspended'] = subprocess.check_output(['balooctl6','status'], text=True)
            if 'Suspended' in session['status_suspended']:
                break
            time.sleep(.5)
        assert 'Suspended' in session['status_suspended']
        assert (target/'stat').read_text().split()[21] == identity['start_ticks']
        signal.pidfd_send_signal(pidfd, signal.SIGSTOP)
        stopped = True
        for _ in range(20):
            session['stopped_state'] = (target/'stat').read_text().split()[2]
            if session['stopped_state'].startswith('T'):
                break
            time.sleep(.1)
        assert session['stopped_state'].startswith('T')
        assert not original.forbidden()
        output = HERE/'native'
        command = ['python3', str(HERE/'runner_bridge.py'), '--binary', str(binary),
                   '--output', str(output), '--track', 'city', '--scenario', 'race',
                   '--frames', '1800', '--runs', '1', '--fixed-executor', 'multi', '--load-jobs', '2']
        pins = {str(binary):sha(binary),str(Path(__file__).resolve()):sha(Path(__file__).resolve()),
                str(ROOT/'tools/run_performance_profiles.py'):sha(ROOT/'tools/run_performance_profiles.py'),
                str(ROOT/'tools/summarize_performance.py'):sha(ROOT/'tools/summarize_performance.py')}
        write(HERE/'BEFORE.json',dict(command=command, pins=pins, session=session,
              continuation_of=str(HERE.parent/'uncapped-matched-primary-attempt03'),
              original_coordinator_status='FAILED', original_individually_completed_cases=15,
              missing_case='baseline city logical repeat2 ONLY'))
        write(HERE/'INDEXER_SESSION.json',session)
        env = {key:value for key,value in os.environ.items() if not key.startswith('ROADDASH_')}
        (HERE/'tmp').mkdir()
        env['TMPDIR'] = str(HERE/'tmp')
        contaminants = []
        with (HERE/'stdout.log').open('w') as stream:
            process = subprocess.Popen(command,cwd=ROOT,env=env,stdout=stream,stderr=subprocess.STDOUT,start_new_session=True)
            deadline = time.monotonic()+640
            while process.poll() is None:
                contaminants = original.forbidden(binary)
                if contaminants or time.monotonic()>deadline:
                    os.killpg(process.pid,signal.SIGTERM)
                    try:process.wait(timeout=15)
                    except subprocess.TimeoutExpired:
                        os.killpg(process.pid,signal.SIGKILL);process.wait(timeout=5)
                    break
                time.sleep(.5)
        assert process.returncode == 0 and not contaminants, (process.returncode,contaminants)
        folder=output/'city-1'
        summary=json.loads((folder/'summary.json').read_text())
        assert summary['exit_code']==0 and not summary['contaminants']
        actual=[]
        for line in (folder/'native.txt').read_text().splitlines():
            if 'ROADDASH_UNCAPPED_ACTUAL_WINDOW ' in line:
                actual.append(json.loads(line.split('ROADDASH_UNCAPPED_ACTUAL_WINDOW ',1)[1]))
        assert len(actual)==1
        window=actual[0]
        assert window['window']['present_mode']=='AutoNoVsync'
        assert window['window']['physical_width']==1440 and window['window']['physical_height']==900
        assert window['window']['scale_factor']==1.0 and window['gpu_profile_requested']=='0'
        assert window['override']['other_preferences_identical']
        assert window['override']['preferences_after']['vsync'] is False
        assert window['override']['read_only'] and window['override']['path'] is None
        assert window['override']['profile_persistence'] is False
        assert window['race']['phase']=='Racing'
        assert summary['environment']['ROADDASH_RACE_SEED']=='25'
        assert summary['environment']['ROADDASH_FIXED_EXECUTOR']=='multi'
        assert summary['environment']['ROADDASH_LOAD_JOBS']=='2'
        assert summary['environment']['ROADDASH_GPU_PROFILE']=='0'
        mismatches=[path for path,digest in pins.items() if sha(Path(path))!=digest]
        assert not mismatches,mismatches
        write(folder/'ACTUAL_UNCAPPED_WINDOW.json',window)
        write(HERE/'CASE_RECEIPT.json',dict(binary_label='baseline',logical_repeat=2,order_block=4,
              continuation=True,folder=str(folder),summary=summary,actual_window=window))
        status='MISSING_CASE_CAPTURED'
    finally:
        if process is not None and process.poll() is None:
            os.killpg(process.pid,signal.SIGTERM)
            try:process.wait(timeout=15)
            except subprocess.TimeoutExpired:
                os.killpg(process.pid,signal.SIGKILL);process.wait(timeout=5)
        if stopped:
            signal.pidfd_send_signal(pidfd,signal.SIGCONT)
            session['sigcont_sent']=True
        os.close(pidfd)
        session['resume']=subprocess.check_output(['balooctl6','resume'],text=True)
        session['status_after']=subprocess.check_output(['balooctl6','status'],text=True)
        session['state_after']=(target/'stat').read_text().split()[2]
        write(HERE/'INDEXER_SESSION.json',session)
        write(HERE/'AFTER.json',dict(status=status,native_exit=process.returncode if process else None,
              wall_seconds=time.monotonic()-began,session=session))
    print(json.dumps(dict(status=status,wall_seconds=time.monotonic()-began)),flush=True)


if __name__ == '__main__':
    main()
