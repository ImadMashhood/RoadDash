#!/usr/bin/env python3
"""One receipt-driven arrival observation; no retries, no automatic roadmap closure."""
import argparse
import json
import os
from pathlib import Path
import re
import signal
import subprocess
import sys
import time
import traceback
from fences import sha, source_snapshot, asset_snapshot
from owned_process import RunnerState, RunnerInterrupted, spawn_native, cleanup_owned, atomic_json
from validate_player_arrival_v1 import ref
from validate_player_arrival_v1 import validate as validate_v1
from validate_fixed_opening_v2 import validate as validate_v2

COMMON = {'ROADDASH_TRACK':'hills','ROADDASH_VEHICLE':'dynamic','ROADDASH_QUALITY':'high',
          'ROADDASH_RACE_SEED':'25','ROADDASH_FIXED_EXECUTOR':'single',
          'ROADDASH_AI_SURVEY_ROUTE':'0','ROADDASH_AI_SURVEY_HOLD_W':'1','ROADDASH_AI_SURVEY_FRAMES':'4200',
          'ROADDASH_TRAFFIC_ARRIVAL_OBSERVE':'1','ROADDASH_DHT':'0','ROADDASH_UPNP':'0'}

def run(args, state):
    root = args.root.resolve(); receipt_path = args.receipt.resolve()
    folder = root/'output/testing/epic01-completion'/('traffic-arrival-v2-'+args.tag)
    binary = root/'road-dash'
    scripts = [Path(__file__).resolve().with_name(n) for n in
               ('run_arrival_v2.py','owned_process.py','fences.py','validate_player_arrival_v1.py','validate_fixed_opening_v2.py')]
    if not args.execute:
        print(json.dumps({'preparation_only':True,'native_invoked':False,'mode':args.mode,'root':str(root),'receipt':str(receipt_path),
                          'folder':str(folder),'command':[str(binary),'--racer-ai-survey'],
                          'native_timeout_seconds':600,'unchanged_frames':4200,'observer_maximum_racing_ticks':3600,
                          'common':COMMON,'approval':'--execute only after coordinator native window grant'},indent=2))
        return 0
    if os.name != 'posix': raise RuntimeError('POSIX owned-PGID runner; no Windows claim')
    if folder.exists(): raise RuntimeError('unique tag required; never overwrite, resume or rerun')
    folder.mkdir(parents=True)
    record = {'requirement':'RFU-HILLS-06','mode':args.mode,'scope':'fixed-camera opening cohort observation; NOT player-arrival replay' if args.mode=='fixed-opening-v2' else 'original player-arrival observation','native_invoked':False,'status':'preparing','data_integrity_passed':False,
              'row_closed':False,'pixel_review_status':'pending root view_image review','runner_PID':os.getpid(),
              'received_signals':state.received,'native_timeout_seconds':600,'cleanup_maximum_additional_seconds':30,
              'frames':4200,'observer_maximum_racing_ticks':3600,'retry_policy':'none',
              'control_scope':'HOLD_W sets existing VehicleIntent buffer.held; no OS keyboard edges or teleports',
              'performance_claim':False,'errors':[],'source_root':str(root),'binary':str(binary)}
    child = None; expected_assets = None; expected_helpers = {str(p):sha(p) for p in scripts}
    receipt = None; intended_exit = 1; started=time.monotonic()
    def persist(): atomic_json(folder/'execution.json',record)
    def fence():
        sources, source_hash = source_snapshot(root)
        assets, asset_hash = asset_snapshot(root)
        return {'source_manifest_sha256':source_hash,'source_file_count':len(sources),'binary_sha256':sha(binary),
                'assets_sha256':asset_hash,'receipt_sha256':sha(receipt_path),'helpers':{str(p):sha(p) for p in scripts}}, sources, assets
    def valid(value):
        return (receipt is not None and value['source_manifest_sha256']==receipt['source_manifest_sha256']
                and value['source_file_count']==receipt['source_file_count'] and value['binary_sha256']==receipt['binary_sha256']
                and value['receipt_sha256']==record['frozen_receipt']['sha256'] and value['helpers']==expected_helpers
                and (expected_assets is None or value['assets_sha256']==expected_assets))
    try:
        receipt=json.loads(receipt_path.read_text())
        for key in ('source_manifest_sha256','source_file_count','binary_sha256'):
            if key not in receipt: raise RuntimeError('frozen receipt missing '+key)
        if receipt.get('frozen_checkout') and Path(receipt['frozen_checkout']).resolve()!=root:
            raise RuntimeError('--root disagrees with frozen receipt checkout')
        record['frozen_receipt']=ref(receipt_path);record['helpers']={str(p):ref(p) for p in scripts}
        record['before'],sources,assets=fence()
        atomic_json(folder/'source-files.json',sources);atomic_json(folder/'asset-files.json',assets)
        if not valid(record['before']):raise RuntimeError('initial source/binary/receipt/helper fence mismatch')
        expected_assets=record['before']['assets_sha256']
        env={k:v for k,v in os.environ.items() if not k.startswith('ROADDASH_')}
        overrides=dict(COMMON,ROADDASH_TRAFFIC_ARRIVAL_OUT=str(folder/'traffic-arrival.jsonl'),
                       ROADDASH_SAVE_DIR=str(folder/'save'),ROADDASH_SETTINGS=str(folder/'settings.json'),
                       ROADDASH_LOG_DIR=str(folder/'performance'))
        if args.mode=='fixed-opening-v2':overrides['ROADDASH_TRAFFIC_ARRIVAL_MODE']='fixed-opening-v2'
        env.update(overrides);command=[str(binary),'--racer-ai-survey']
        record.update(command=command,cwd=str(folder),environment_overrides=overrides,status='running',timed_out=False)
        persist();state.phase='arrival:spawn'
        with (folder/'native.txt').open('w') as log:
            child=spawn_native(command,folder,env,log,state)
            record.update(native_invoked=True,pid=child.pid,owned_PGID=child.pid,owned_process_start_tick=state.identity)
            persist();state.phase='arrival:native-wait'
            try:record['native_exit_code']=child.wait(timeout=600)
            except subprocess.TimeoutExpired:
                record['timed_out']=True;record['errors'].append('native600second watchdog expired; no retry')
    except RunnerInterrupted as error:
        record.update(status='interrupted');record['errors'].append(str(error))
    except BaseException as error:
        record.update(status='failed');record['errors'].append(f'{type(error).__name__}: {error}')
        (folder/'runner-error.txt').write_text(traceback.format_exc())
    finally:
        state.cleaning=True
        owned=child if child is not None else state.active_child
        if owned is not None:
            record.update(native_invoked=True,pid=owned.pid,owned_PGID=owned.pid,owned_process_start_tick=state.identity)
            try:
                record['cleanup']=cleanup_owned(owned,state.identity,'interruption' if state.interrupted else 'timeout' if record.get('timed_out') else 'normal finalization')
                if record['cleanup'].get('live_owned_group_after') or record['cleanup'].get('ownership_refused'):
                    record['errors'].append('owned group cleanup incomplete/refused; retain exact identity evidence')
            except BaseException as error:record['errors'].append('cleanup: '+str(error))
            if owned.returncode is not None:record['native_exit_code']=owned.returncode
        state.active_child=None;state.cleaning=False;state.finalizing=True;state.phase='arrival:finalization'
        try:
            record['after'],_,_=fence()
            if not valid(record['after']):record['errors'].append('final source/assets/binary/receipt/helpers fence mismatch')
        except BaseException as error:record['errors'].append('final fence unavailable: '+str(error))
        try:
            # Independent validator always runs even on interrupted/partial evidence.
            result=(validate_v2 if args.mode=='fixed-opening-v2' else validate_v1)(folder);atomic_json(folder/'validation.json',result)
            record['validation']=ref(folder/'validation.json')
            record['data_integrity_passed']=result['data_integrity_passed']
            record['warnings']=result['warnings']
        except BaseException as error:record['errors'].append('independent validation unavailable: '+str(error))
        if (folder/'native.txt').exists():
            record['runtime_error_lines']=[line for line in (folder/'native.txt').read_text(errors='replace').splitlines()
                if re.search(r'\bERROR\b|panicked at|Shader compilation error',line)]
            if record['runtime_error_lines']:record['errors'].append('native error/panic lines retained')
            record['native_log']=ref(folder/'native.txt')
        if record.get('native_exit_code')!=0:record['errors'].append('native did not exit0')
        passed=not record['errors'] and record['data_integrity_passed'] and not state.interrupted
        record['status']='data_validated_pending_pixel_review' if passed else 'interrupted' if state.interrupted else 'failed'
        record['runner_received_signals']=list(state.received);record['functional_wall_seconds']=time.monotonic()-started
        intended_exit=0 if passed else 128+state.received[0]['number'] if state.interrupted else 1
        record['runner_intended_exit_code']=intended_exit;persist()
    print('ARRIVAL_RECEIPT',folder/'execution.json',record['status'],flush=True)
    return intended_exit

def main(argv=None):
    parser=argparse.ArgumentParser(description=__doc__);parser.add_argument('--root',type=Path,required=True);parser.add_argument('--receipt',type=Path,required=True);parser.add_argument('--tag',required=True);parser.add_argument('--mode',choices=['player-arrival-v1','fixed-opening-v2'],required=True);parser.add_argument('--execute',action='store_true');args=parser.parse_args(argv)
    if not args.tag or any(c not in 'abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789-_' for c in args.tag):parser.error('fresh simple tag required')
    state=RunnerState();prior={s:signal.signal(s,state.handle_signal)for s in (signal.SIGTERM,signal.SIGINT)}
    try:return run(args,state)
    finally:
        for sig,handler in prior.items():signal.signal(sig,handler)
if __name__=='__main__':raise SystemExit(main())
