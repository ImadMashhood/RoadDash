#!/usr/bin/env python3
"""Native runner, opt-in only; this file has NOT been executed against any binary."""
import argparse,hashlib,json,os,signal,subprocess,time
from pathlib import Path
from validate_run import validate
p=argparse.ArgumentParser();p.add_argument('--binary',type=Path,required=True);p.add_argument('--sha256',required=True);p.add_argument('--cwd',type=Path,required=True);p.add_argument('--output',type=Path,required=True);p.add_argument('--source-receipt',type=Path,required=True);p.add_argument('--execute',action='store_true');a=p.parse_args()
if not a.execute:raise SystemExit('source-only plan: pass --execute only in an authorized native window')
binary=a.binary.resolve();output=a.output.resolve()
source_receipt=json.loads(a.source_receipt.read_text())
if not source_receipt.get('source_files') or not source_receipt.get('source_manifest_sha256'):raise SystemExit('actual private build source receipt required')
def verify_sources():
 for relative,expected in source_receipt['source_files'].items():
  p=(a.cwd/relative).resolve()
  if not p.is_file() or hashlib.sha256(p.read_bytes()).hexdigest()!=expected:raise SystemExit('source attestation mismatch: '+relative)
verify_sources()
if hashlib.sha256(binary.read_bytes()).hexdigest()!=a.sha256:raise SystemExit('binary attestation mismatch')
if output.exists():raise SystemExit('fresh unique output folder required; historical evidence never overwritten')
output.mkdir(parents=True);receipts=[]
for hz in [120,144]:
 for case in ['turn','impact','jump']:
  folder=output/f'{case}-{hz}';folder.mkdir();probe=folder/'camera.json'
  env={k:v for k,v in os.environ.items() if not k.startswith('ROADDASH_')}
  env.update(ROADDASH_TRACK='hills',ROADDASH_VEHICLE='dynamic',ROADDASH_RACE_SEED='25',ROADDASH_DHT='0',ROADDASH_UPNP='0',ROADDASH_CAMERA_PROBE=str(probe),ROADDASH_CAMERA_CASE=case,ROADDASH_CAMERA_PROBE_CLOCK_HZ=str(hz),ROADDASH_SAVE_DIR=str(folder/'save'),ROADDASH_SETTINGS=str(folder/'settings.json'),ROADDASH_LOG_DIR=str(folder/'logs'))
  verify_sources()
  started=time.time();timed_out=False;cleanup=[]
  with (folder/'native.txt').open('w') as log:
   child=subprocess.Popen([str(binary)],cwd=a.cwd,env=env,stdout=log,stderr=subprocess.STDOUT,start_new_session=True)
   try:code=child.wait(timeout=900)
   except subprocess.TimeoutExpired:
    timed_out=True;os.killpg(child.pid,signal.SIGTERM);cleanup.append('owned process group TERM')
    try:code=child.wait(timeout=20)
    except subprocess.TimeoutExpired:os.killpg(child.pid,signal.SIGKILL);cleanup.append('owned process group KILL');code=child.wait()
  verify_sources()
  result={'source_manifest_sha256':source_receipt['source_manifest_sha256'],'source_receipt_sha256':hashlib.sha256(a.source_receipt.read_bytes()).hexdigest(),'case':case,'software_clock_hz':hz,'pid':child.pid,'command':[str(binary)],'exit_code':code,'timed_out':timed_out,'cleanup':cleanup,'functional_wall_seconds':time.time()-started,'environment_overrides':{k:v for k,v in env.items() if k.startswith('ROADDASH_')},'binary_sha256_after':hashlib.sha256(binary.read_bytes()).hexdigest(),'runtime_ERROR_lines':[line for line in (folder/'native.txt').read_text(errors='replace').splitlines() if ' ERROR ' in line]}
  case_path=Path(str(probe)+'.case.json')
  if probe.exists() and case_path.exists():result['validation']=validate(json.loads(probe.read_text()),json.loads(case_path.read_text()))
  else:result['validation']={'functional_observation_passed':False,'errors':['native probe/case receipt missing']}
  result['passed_functional_only']=code==0 and not timed_out and not result['runtime_ERROR_lines'] and result['binary_sha256_after']==a.sha256 and result['validation']['functional_observation_passed']
  (folder/'execution.json').write_text(json.dumps(result,indent=2)+'\n');receipts.append(result)
(output/'matrix.json').write_text(json.dumps({'six_cases':receipts,'all_functional_passed':all(r['passed_functional_only'] for r in receipts),'human_readability_approved':False,'physical_refresh_claim':False,'P04_004_complete':False},indent=2)+'\n')
