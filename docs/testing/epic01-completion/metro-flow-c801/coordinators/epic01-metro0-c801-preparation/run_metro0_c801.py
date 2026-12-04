#!/usr/bin/env python3
"""Original Metro0 timing/finish validator, source-fenced. Prepare only by default."""
import argparse
import datetime
import hashlib
import json
import os
from pathlib import Path
import re
import runpy
import signal
import subprocess
import sys
import time

F = Path('/home/imad/Documents/ChatGPT/RoadRash/output/testing/epic01-native-source-c8010d9b')
SOURCE = 'c8010d9b0e06517afce1d8d962d2f6f3990929e06089236ee02f284ffafbb557'
BINARY = 'd49faff1e5c7c28030165cd0ee9d4c7f9cfb5a049f68a927732ecd67595daf65'
RUNNER = '5a2a7dee4b9ae057ca91845b49e2f50433cec2e73ff718837cd78125eea882b2'
HELPER = 'f1a17fe6bea70b138f5609b2595b66f302ec648089a3f627c37140c9fcf71489'
A = F/'docs/testing/epic01-completion/completion-corrections-standing-skin-local-binary.json'
C = F/'docs/testing/epic01-completion/completion-corrections-attempt13-phase2/checks.json'
H = F/'docs/testing/epic01-completion/scripts/run_recovery_acceptance.py'
R = F/'tools/run_racer_ai_checks.py'
B = F/'road-dash'

def sha(path):
    with path.open('rb') as stream:
        return hashlib.file_digest(stream, 'sha256').hexdigest()

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--tag', default='epic01-current-c801-metro0-timing-attempt01')
    parser.add_argument('--execute', action='store_true')
    args = parser.parse_args()
    if re.fullmatch(r'[A-Za-z0-9][A-Za-z0-9_.-]*', args.tag) is None:
        parser.error('unique simple tag required')
    if sha(R) != RUNNER or sha(H) != HELPER:
        parser.error('original source helper/validator hash mismatch')
    # Definitions only; the imported original main is never called.
    original = runpy.run_path(str(H), run_name='original_fence_and_cleanup')
    build, attestation = json.loads(C.read_text()), json.loads(A.read_text())
    def fence():
        files, source = original['source_snapshot']()
        if (files != build['source_files'] or source != SOURCE
                or source != build['source_manifest_sha256']
                or source != attestation['source_manifest_sha256']
                or sha(B) != BINARY or attestation['binary_sha256'] != BINARY
                or sha(R) != RUNNER or sha(H) != HELPER):
            raise ValueError('source/binary/runner fence mismatch')
        return files
    files = fence()
    raw = F/'docs/testing/issue26-racer-ai'/args.tag
    out = Path(__file__).resolve().parent/(args.tag+'-evidence')
    if raw.exists() or out.exists():
        parser.error('fresh raw and coordinator output required; no overwrite')
    command = [sys.executable, str(R), '--binary', str(B), '--case', 'race',
               '--track', 'metro', '--route', '0', '--frames', '36000',
               '--timing-lines', '--require-complete', '--label', args.tag]
    overrides = {'ROADDASH_TRACK':'metro','ROADDASH_VEHICLE':'dynamic',
                 'ROADDASH_RACE_SEED':'25','ROADDASH_DHT':'0','ROADDASH_UPNP':'0',
                 'ROADDASH_CAPTURE_STANDUP_FAILURE':'1',
                 'ROADDASH_CAPTURE_RECOVERY_CONTACTS':'1','ROADDASH_AI_STOP_OBSERVER':'1'}
    record = {'preparation_only':not args.execute,'source_manifest_sha256':SOURCE,
              'binary_sha256':BINARY,'source_file_count':len(files),'command':command,
              'original_runner_sha256':RUNNER,'original_helper_sha256':HELPER,
              'attestation_sha256':sha(A),'build_receipt_sha256':sha(C),
              'coordinator_sha256':sha(Path(__file__).resolve()),'overrides':overrides,
              'inherited_roaddash_environment':'all removed',
              'production_defaults':'quality/executor/cache/loading unset',
              'original_child_timeout_seconds':1800,'outer_timeout_seconds':1850,
              'cleanup':'original pinned helper cleanup_owned_group: own fresh session/group only; TERM10s then KILL/reap10s',
              'raw_folder':str(raw),'output_folder':str(out),
              'scope':'One original unteleported Metro0 timing/finish/recovery case; no synthetic segment, new criteria, performance or human approval.'}
    print(json.dumps(record,indent=2),flush=True)
    if not args.execute:
        return 0
    out.mkdir(parents=True,exist_ok=False)
    record.update(started_utc=datetime.datetime.now(datetime.timezone.utc).isoformat(),
                  source_files=files,status='running')
    def persist():
        (out/'execution.json').write_text(json.dumps(record,indent=2)+'\n')
    persist()
    child = None
    previous = {}
    started = time.monotonic()
    def interrupted(number, _frame):
        record['interruption_signal']=number
        raise KeyboardInterrupt
    try:
        for sig in (signal.SIGINT,signal.SIGTERM):
            previous[sig]=signal.signal(sig,interrupted)
        env={k:v for k,v in os.environ.items() if not k.startswith('ROADDASH_')}
        env.update(overrides)
        env['RUST_LOG']='warn,bevy_render::renderer=info'
        with (out/'runner.log').open('w') as log:
            child=subprocess.Popen(command,cwd=F,env=env,stdout=log,
                                   stderr=subprocess.STDOUT,start_new_session=True)
            record['child_pid']=record['owned_process_group']=child.pid
            persist()
            print('METRO0_START',child.pid,flush=True)
            next_progress=time.monotonic()+20
            while child.poll() is None:
                if time.monotonic()-started>=1850:
                    record['outer_timeout']=True
                    break
                if time.monotonic()>=next_progress:
                    print('METRO0_PROGRESS',round(time.monotonic()-started),flush=True)
                    next_progress=time.monotonic()+20
                time.sleep(.2)
    except KeyboardInterrupt:
        record['interrupted']=True
    except Exception as error:
        record['launcher_error']=repr(error)
    finally:
        # Shield bounded owned cleanup/reap; restore caller handlers afterward.
        for sig in previous:
            signal.signal(sig, signal.SIG_IGN)
        if child is not None:
            record['cleanup']=original['cleanup_owned_group'](child)
            record['launcher_exit_code']=child.returncode
        for sig,handler in previous.items():
            signal.signal(sig,handler)
    failures=[]
    if record.get('launcher_exit_code')!=0:failures.append('original_runner_nonzero_or_absent')
    if record.get('outer_timeout'):failures.append('outer_timeout')
    if record.get('interrupted'):failures.append('interrupted')
    if record.get('launcher_error'):failures.append('launcher_error')
    if record.get('cleanup',{}).get('group_still_present'):failures.append('owned_group_not_quiescent')
    for name in ['receipt.json','screenshots/racer-ai.json']:
        if not (raw/name).is_file():failures.append('missing_'+name)
    try:
        if (raw/'receipt.json').is_file():
            receipt=json.loads((raw/'receipt.json').read_text())
            record['original_runner_receipt']=receipt
            if receipt.get('binary_sha256')!=BINARY:failures.append('runner_binary_sha_mismatch')
            if receipt.get('timing_complete') is not True:failures.append('original_timing_not_passed')
        if (raw/'screenshots/racer-ai.json').is_file():
            report=json.loads((raw/'screenshots/racer-ai.json').read_text())
            rows=[r for r in report.get('samples',[]) if r.get('id')==0]
            record.update(exit_reason=report.get('exit_reason'),timing_proof=report.get('timing_proof'),
                          final_slot_zero_sample=rows[-1] if rows else None)
            if not rows:failures.append('missing_slot_zero_sample')
            if report.get('required_proof_incomplete'):failures.append('required_proof_incomplete')
            if str(report.get('exit_reason','')).startswith('slot_zero_wasted:') or any(r.get('wasted') for r in rows):
                failures.append('authoritative_slot_zero_wasted')
    except (OSError, ValueError, TypeError, AttributeError) as error:
        record['original_result_parse_error']=repr(error)
        failures.append('invalid_original_result_json_or_schema')
    native=raw/'native.txt'
    errors=[l for l in native.read_text(errors='replace').splitlines()
            if re.search(r'\bERROR\b|panicked at|Shader compilation error',l)] if native.exists() else ['native_log_missing']
    record['runtime_error_lines']=errors
    if errors:failures.append('runtime_error_or_missing_log')
    try:
        fence()
        record['source_and_binary_after_match']=True
    except Exception as error:
        record['after_fence_error']=repr(error)
        failures.append('after_fence_mismatch')
    record.update(finished_utc=datetime.datetime.now(datetime.timezone.utc).isoformat(),
                  failures=failures,status='passed' if not failures else 'failed_evidence_retained')
    record['raw_manifest']=[{'path':str(p.relative_to(raw)),'sha256':sha(p),'bytes':p.stat().st_size}
                            for p in sorted(raw.rglob('*')) if p.is_file()] if raw.exists() else []
    persist()
    print('METRO0_END',record['status'],failures,flush=True)
    return int(bool(failures))

if __name__=='__main__':
    raise SystemExit(main())
