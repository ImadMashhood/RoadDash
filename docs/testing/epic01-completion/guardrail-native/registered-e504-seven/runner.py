#!/usr/bin/env python3
"""Fresh all-seven original guardrail native cases; preparation unless --execute.

Execute only after the root explicitly grants exclusive native ownership. Never
retry, overwrite, change a case or soften original validator predicates.
"""
import argparse,datetime,hashlib,json,math,os,re,signal,struct,subprocess,sys,time
from pathlib import Path

CASES=['gaps','valley-gaps','valley-recovery','west-current','east-current','west-baseline','east-baseline']
EXPECTED_SOURCE='247f6f327838860290efd09d99aef1fa27055bd3297708587633944c37af7049'
EXPECTED_BINARY='e50410304784ca4e60079c6bb53e668ef54ef14430bc952f395931cdfe7daf40'
BOUND=650

def sha(path):
 h=hashlib.sha256()
 with path.open('rb')as f:
  for b in iter(lambda:f.read(1024*1024),b''):h.update(b)
 return h.hexdigest()
def snapshot(root):
 paths=[root/p for p in('Cargo.toml','Cargo.lock','assets/models/motion.json','docs/third_party/ASSETS.csv','tools/run_racer_ai_checks.py')]
 paths +=[p for parent in('src','crates','vendor')for p in(root/parent).rglob('*')if p.is_file()and(p.suffix in('.rs','.json','.wesl','.wgsl')or p.name=='Cargo.toml')]
 paths +=[p for p in(root/'content').rglob('*')if p.is_file()]
 files={str(p.relative_to(root)):sha(p)for p in sorted(set(paths))}
 return files,hashlib.sha256(json.dumps(files,sort_keys=True).encode()).hexdigest()
def ref(path):return{'path':str(path.resolve()),'bytes':path.stat().st_size,'sha256':sha(path)}
def finite(v):
 if type(v)is float:return math.isfinite(v)
 if isinstance(v,dict):return all(finite(x)for x in v.values())
 if isinstance(v,list):return all(finite(x)for x in v)
 return True
def cleanup(child):
 if child is None:return
 try:os.killpg(child.pid,signal.SIGTERM)
 except ProcessLookupError:child.wait();return
 until=time.monotonic()+5
 while time.monotonic()<until:
  child.poll()
  try:os.killpg(child.pid,0)
  except ProcessLookupError:break
  time.sleep(.1)
 try:os.killpg(child.pid,signal.SIGKILL)
 except ProcessLookupError:pass
 child.wait(timeout=5)
def png(path):
 with path.open('rb')as stream:header=stream.read(24)
 if len(header)<24 or header[:8]!=b'\x89PNG\r\n\x1a\n' or header[12:16]!=b'IHDR':raise ValueError('invalid PNG header '+str(path))
 w,h=struct.unpack('>II',header[16:24])
 if w<=0 or h<=0:raise ValueError('zero PNG dimension')
 return dict(ref(path),width=w,height=h)
def main():
 p=argparse.ArgumentParser(description=__doc__);p.add_argument('--root',type=Path,required=True);p.add_argument('--receipt',type=Path,required=True);p.add_argument('--tag',required=True);p.add_argument('--execute',action='store_true');a=p.parse_args()
 if re.fullmatch('[A-Za-z0-9_-]+',a.tag)is None:p.error('fresh simple tag required')
 root=a.root.resolve();frozen=json.loads(a.receipt.read_text());binary=Path(frozen['binary']).resolve();driver=root/'tools/run_guardrail_checks.py'
 files,source=snapshot(root);binary_sha=sha(binary)
 if source!=EXPECTED_SOURCE or source!=frozen['source_manifest_sha256']or binary_sha!=EXPECTED_BINARY or binary_sha!=frozen['binary_sha256']or len(files)!=1188:p.error('wrong frozen source/binary/count; not executing')
 script_sha=sha(Path(__file__));driver_sha=sha(driver)
 out=root/'docs/testing/epic01-completion/guardrail-native'/a.tag;original=out/'original'
 plan={'source_commit':'1f80ac00','source_manifest_sha256':source,'source_file_count':len(files),'binary':str(binary),'binary_sha256':binary_sha,'cases':CASES,'out':str(out),'original_driver_sha256':driver_sha,'outer_seconds_per_case':BOUND,'original_child_seconds_per_case':600,'preparation_only':not a.execute,'native_started':False}
 if not a.execute:print(json.dumps(plan,indent=2));return 0
 if out.exists():p.error('output exists; original evidence cannot be overwritten/retried')
 out.mkdir(parents=True,exist_ok=False)
 (out/'source-files.json').write_text(json.dumps(files,indent=2,sort_keys=True)+'\n')
 record=dict(plan,preparation_only=False,frozen_receipt=ref(a.receipt),runner=ref(Path(__file__)),original_driver=ref(driver),started_utc=datetime.datetime.now(datetime.timezone.utc).isoformat(),runs=[],failures=[],passed=False,limits='Technical guardrail placement/foot traversal and original route/rig functional controls; not human full-course approval, every-gap native bike riding, isolated CPU/GPU/FPS, broad hardware or RFU-RAIL05 completion. Original predicates/outcomes preserved.')
 def persist():(out/'matrix.json').write_text(json.dumps(record,indent=2,allow_nan=False)+'\n')
 def fence():return{'source_manifest_sha256':snapshot(root)[1],'binary_sha256':sha(binary),'original_driver_sha256':sha(driver),'wrapper_sha256':sha(Path(__file__))}
 def valid(f):return f=={'source_manifest_sha256':EXPECTED_SOURCE,'binary_sha256':EXPECTED_BINARY,'original_driver_sha256':driver_sha,'wrapper_sha256':script_sha}
 def stop(number,_):record['wrapper_signal']=number;raise KeyboardInterrupt
 signal.signal(signal.SIGINT,stop);signal.signal(signal.SIGTERM,stop)
 persist()
 try:
  for case in CASES:
   run={'case':case,'failures':[]};record['runs'].append(run);run['before']=fence()
   if not valid(run['before']):run['failures'].append('before_fence_mismatch');break
   env={k:v for k,v in os.environ.items()if not k.startswith('ROADDASH_')};env['RUST_LOG']='warn,bevy_render::renderer=info'
   command=[sys.executable,str(driver),case,'--binary',str(binary),'--out',str(original)]
   run.update(command=command,cwd=str(root),inherited_roaddash='all removed; original driver supplies original case controls',original_overrides={'ROADDASH_TRACK':'valley'if case.startswith('valley')else'hills','ROADDASH_VEHICLE':'dynamic','ROADDASH_SMOKE_ROUTE':'1'if case.startswith('east')else'0','ROADDASH_VERIFY_HILLS_RESCUE':'1','ROADDASH_DHT':'0','ROADDASH_UPNP':'0'},raw_directory=str(original/case))
   child=None;start=time.monotonic();record['native_started']=True;persist();print('GUARDRAIL_START',case,flush=True)
   try:
    with(out/(case+'-validator.txt')).open('w')as log:
     child=subprocess.Popen(command,cwd=root,env=env,stdout=log,stderr=subprocess.STDOUT,start_new_session=True);run['owned_session_pgid']=child.pid
     while child.poll()is None:
      if time.monotonic()-start>=BOUND-10:raise subprocess.TimeoutExpired(command,BOUND)
      time.sleep(.25)
     run['original_validator_exit']=child.returncode
   except(KeyboardInterrupt,subprocess.TimeoutExpired,OSError)as error:run['failures'].append(type(error).__name__+':'+str(error))
   finally:
    cleanup(child);run['wall_seconds_functional_only']=time.monotonic()-start;run['after']=fence()
    if not valid(run['after']):run['failures'].append('after_fence_mismatch')
   folder=original/case
   try:
    receipt=json.loads((folder/'receipt.json').read_text());text=(folder/'native.txt').read_text(errors='replace');run['original_receipt']=receipt
    if run.get('original_validator_exit')!=0 or receipt.get('completed')is not True or receipt.get('exit_code')!=0 or receipt.get('errors')is not False or receipt.get('binary_sha256')!=EXPECTED_BINARY:run['failures'].append('original_validator_rejected')
    run['runtime_errors']=[line for line in text.splitlines()if re.search(r'\bERROR\b|panicked at|Shader compilation error',line)]
    if run['runtime_errors']:run['failures'].append('runtime_error')
    run['raw_references']=[ref(folder/'receipt.json'),ref(folder/'native.txt')]
    if case.endswith('gaps'):
     report_path=folder/'screenshots/guardrails-report.json';data=json.loads(report_path.read_text());images=sorted((folder/'screenshots').glob('guardrails-*.png'))
     if not finite(data)or data.get('completed')is not True or data.get('physical_foot_crossings')!=2 or data.get('rescues')!=0 or data.get('grounded_ticks',0)<=30 or data.get('screenshots')!=4 or len(images)!=4:run['failures'].append('strict_native_gap_report_or_capture_failure')
     run['captures']=[png(path)for path in images];run['gap_report']=data;run['raw_references'].append(ref(report_path))
    else:
     report_path=folder/'screenshots/smoke-metrics.json';data=json.loads(report_path.read_text());stages=data.get('fixed_recovery_stages')or[];recovery=data.get('exceptional_recovery')or{}
     if not finite(data)or not stages or not all(v is True for v in stages)or recovery.get('unassisted_both')is not True or recovery.get('counts_first_and_hill')!=[0,0]:run['failures'].append('strict_recovery_report_failure')
     run['recovery_summary']={'fixed_recovery_stages':stages,'exceptional_recovery':recovery,'route':data.get('route'),'adapter':data.get('adapter'),'track':data.get('track')};run['raw_references'].append(ref(report_path))
   except(OSError,ValueError,TypeError,KeyError)as error:run['failures'].append('invalid_original_evidence:'+str(error))
   run['passed']=not run['failures'];persist();print('GUARDRAIL_END',case,run['passed'],flush=True)
   if not run['passed']:break
 except(KeyboardInterrupt,OSError,ValueError,KeyError)as error:record['failures'].append(type(error).__name__+':'+str(error))
 finally:
  record['final_fence']=fence()
  if not valid(record['final_fence']):record['failures'].append('final_fence_mismatch')
  record['finished_utc']=datetime.datetime.now(datetime.timezone.utc).isoformat();record['passed']=not record['failures']and len(record['runs'])==7 and all(r.get('passed')is True for r in record['runs']);persist()
 print('GUARDRAIL_MATRIX',out/'matrix.json',record['passed'],flush=True);return 0 if record['passed']else 1
if __name__=='__main__':raise SystemExit(main())
