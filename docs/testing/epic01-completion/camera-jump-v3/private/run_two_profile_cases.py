#!/usr/bin/env python3
"""PRIVATE grounded-postlanding-preview-v3: jump120 then144, failfast; original15s/480/no-crash unchanged."""
import argparse,hashlib,json,os,signal,subprocess,time,traceback
from pathlib import Path
from validate_run import validate
from compare_prelanding import compare as compare_prelanding
BASELINE_SHA256='baaf92bc99ed5242216c62baf530eec872318dc075c720e7e33c46a4158e3649'

class RunnerInterrupted(Exception):
 def __init__(self,signum):self.signum=signum;super().__init__(f'runner observed {signal.Signals(signum).name}')

def atomic_json(path,value):
 path.parent.mkdir(parents=True,exist_ok=True);temporary=path.with_name(path.name+'.tmp');temporary.write_text(json.dumps(value,indent=2)+'\n');os.replace(temporary,path)

def start_tick(pid):
 try:return int(Path(f'/proc/{pid}/stat').read_text().rpartition(')')[2].split()[19])
 except (OSError,ValueError,IndexError):return None

def live_group_members(pgid):
 members=[]
 for proc in Path('/proc').iterdir():
  if not proc.name.isdigit():continue
  try:
   fields=(proc/'stat').read_text().rpartition(')')[2].split()
   if int(fields[2])==pgid and fields[0]!='Z':members.append({'pid':int(proc.name),'session':int(fields[3]),'start_tick':int(fields[19])})
  except (OSError,ValueError,IndexError):continue
 return members

def group_owned(child,identity):
 if identity is None:return False
 members=live_group_members(child.pid)
 leader=next((m for m in members if m['pid']==child.pid),None)
 # A reused PID/session is not our child; an absent leader cannot prove surviving members.
 return leader is not None and leader['start_tick']==identity and all(m['session']==child.pid and m['start_tick']>=identity for m in members)

def signal_group(pgid,signum):os.killpg(pgid,signum)

def cleanup_owned(child,identity,reason):
 actions=[]
 # Never signal a mere matching process name/PID; require the recorded new-session identity.
 if not live_group_members(child.pid):
  child.poll();return {'reason':reason,'actions':actions,'native_exit_code':child.returncode,'live_owned_group_after':False}
 if not group_owned(child,identity):return {'reason':reason,'actions':actions,'ownership_refused':True,'native_exit_code':child.poll(),'live_owned_group_after':True}
 for signum,deadline in [(signal.SIGTERM,20.),(signal.SIGKILL,10.)]:
  if not live_group_members(child.pid):break
  if not group_owned(child,identity):actions.append({'action':'ownership_lost_no_signal'});break
  try:signal_group(child.pid,signum);actions.append({'action':'signal','signal':signal.Signals(signum).name,'owned_PGID':child.pid,'time_unix':time.time()})
  except ProcessLookupError:break
  until=time.monotonic()+deadline
  while time.monotonic()<until:
   child.poll()
   if not live_group_members(child.pid):break
   time.sleep(.05)
 child.poll()
 return {'reason':reason,'actions':actions,'native_exit_code':child.returncode,'live_owned_group_after':bool(live_group_members(child.pid))}

class RunnerState:
 def __init__(self):self.received=[];self.active_child=None;self.identity=None;self.phase='initializing';self.finalizing=False;self.cleaning=False;self.interrupted=False;self.spawning=False
 def handle_signal(self,signum,_frame):
  self.received.append({'signal':signal.Signals(signum).name,'number':signum,'time_unix':time.time(),'runner_PID':os.getpid(),'phase':self.phase,'owned_child_PID':None if self.active_child is None else self.active_child.pid,'sender':'unknown; no sender attribution claimed'})
  self.interrupted=True
  # Repeated signals cannot interrupt bounded owned cleanup or receipt finalization.
  if not self.finalizing and not self.cleaning and not self.spawning:raise RunnerInterrupted(signum)

def spawn_native(command,cwd,env,log,state):
 # Do not mask signals: masks would be inherited by the native child across exec.
 # Handler defers raising only until Popen ownership has been registered.
 state.spawning=True
 try:
  child=subprocess.Popen(command,cwd=cwd,env=env,stdout=log,stderr=subprocess.STDOUT,start_new_session=True)
  state.active_child=child;state.identity=start_tick(child.pid)
 finally:state.spawning=False
 if state.interrupted:raise RunnerInterrupted(state.received[0]['number'])
 return state.active_child

def verify_sources(cwd,receipt):
 sources=dict(receipt['source_files']);sources.update(receipt.get('supplemental_compile_inputs',{}))
 for relative,expected in sources.items():
  path=(cwd/relative).resolve()
  if not path.is_file() or hashlib.sha256(path.read_bytes()).hexdigest()!=expected:raise RuntimeError('source attestation mismatch: '+relative)
 for absolute,expected in receipt.get('root_fork_files',{}).items():
  path=Path(absolute)
  if not path.is_file()or hashlib.sha256(path.read_bytes()).hexdigest()!=expected:raise RuntimeError('actual ROOT fork attestation mismatch: '+absolute)

def run_matrix(args,state):
 if os.name!='posix':raise RuntimeError('this owned-PGID runner requires POSIX; no Windows native claim')
 binary=args.binary.resolve();cwd=args.cwd.resolve();output=args.output.resolve()
 if output.exists():raise RuntimeError('fresh unique output folder required; never overwrite historical evidence')
 output.mkdir(parents=True)
 records=[{'case':'jump','software_clock_hz':hz,'driver_profile':'grounded-postlanding-preview-v3','status':'unrun','native_invoked':False,'native_exit_code':None,'exit_code':None,'passed_functional_only':False}for hz in [120,144]]
 matrix={'runner_PID':os.getpid(),'two_profile_cases':records,'driver_profile':'grounded-postlanding-preview-v3','received_signals':state.received,'runner_error':None,'all_functional_passed':False,'human_readability_approved':False,'physical_refresh_claim':False,'P04_004_complete':False,'unrun_reason':None}
 intended_exit=1
 try:
  source_receipt=json.loads(args.source_receipt.read_text())
  if not source_receipt.get('source_files') or not source_receipt.get('source_manifest_sha256'):raise RuntimeError('actual private build source receipt required')
  if hashlib.sha256(binary.read_bytes()).hexdigest()!=args.sha256:raise RuntimeError('binary attestation mismatch')
  verify_sources(cwd,source_receipt)
  atomic_json(output/'matrix.json',matrix)
  for record in records:
   if state.interrupted:break
   hz=record['software_clock_hz'];case=record['case'];folder=output/f'{case}-{hz}';folder.mkdir();probe=folder/'camera.json'
   env={k:v for k,v in os.environ.items()if not k.startswith('ROADDASH_')}
   env.update(ROADDASH_TRACK='hills',ROADDASH_VEHICLE='dynamic',ROADDASH_RACE_SEED='25',ROADDASH_DHT='0',ROADDASH_UPNP='0',ROADDASH_CAMERA_PROBE=str(probe),ROADDASH_CAMERA_CASE=case,ROADDASH_CAMERA_PROBE_CLOCK_HZ=str(hz),ROADDASH_SAVE_DIR=str(folder/'save'),ROADDASH_SETTINGS=str(folder/'settings.json'),ROADDASH_LOG_DIR=str(folder/'logs'))
   env['ROADDASH_CAMERA_CRASH_DIAGNOSTIC']='1'
   env['ROADDASH_CAMERA_POST_LANDING_PREVIEW']='1'  # Explicit AFTER inherited ROADDASH sanitation.
   started=time.time();child=None;record.update(status='running',command=[str(binary)],source_manifest_sha256=source_receipt['source_manifest_sha256'],source_receipt_sha256=hashlib.sha256(args.source_receipt.read_bytes()).hexdigest(),environment_overrides={k:v for k,v in env.items()if k.startswith('ROADDASH_')},received_signals=[],timed_out=False,cleanup=None)
   atomic_json(folder/'execution.json',record);atomic_json(output/'matrix.json',matrix)
   try:
    verify_sources(cwd,source_receipt);state.phase=f'{case}-{hz}:spawn'
    with (folder/'native.txt').open('w')as log:
     child=spawn_native([str(binary)],cwd,env,log,state);record.update(native_invoked=True,pid=child.pid,owned_PGID=child.pid,owned_process_start_tick=state.identity);state.phase=f'{case}-{hz}:native-wait'
     try:record['native_exit_code']=child.wait(timeout=900)
     except subprocess.TimeoutExpired:record['timed_out']=True;record['status']='failed';record['error']='native900second watchdog expired'
    if not record['timed_out']:
     state.phase=f'{case}-{hz}:validation';verify_sources(cwd,source_receipt);record['binary_sha256_after']=hashlib.sha256(binary.read_bytes()).hexdigest();record['runtime_ERROR_lines']=[line for line in(folder/'native.txt').read_text(errors='replace').splitlines()if ' ERROR 'in line]
     case_path=Path(str(probe)+'.case.json')
     record['validation']=validate(json.loads(probe.read_text()),json.loads(case_path.read_text()))if probe.exists()and case_path.exists()else{'functional_observation_passed':False,'errors':['native probe/case receipt missing']}
     profile_report=json.loads(case_path.read_text())if case_path.exists()else{}
     record['prelanding_preservation']=compare_prelanding(profile_report,hz,BASELINE_SHA256)
     record['profile_verified']=(profile_report.get('synthetic_setup')or{}).get('fixture_driver_profile')=='grounded-postlanding-preview-v3'and profile_report.get('crash_diagnostic_phase_schema_version')==2 and profile_report.get('crash_diagnostic_enabled')is True
     record['passed_functional_only']=record['native_exit_code']==0 and not record['runtime_ERROR_lines']and record['binary_sha256_after']==args.sha256 and record['validation']['functional_observation_passed']and record['profile_verified']and record['prelanding_preservation']['passed'];record['status']='completed'if record['passed_functional_only']else'failed'
   except RunnerInterrupted as error:record.update(status='interrupted',error=str(error));matrix['unrun_reason']='runner interrupted before remaining cases spawned'
   except BaseException as error:
    record.update(status='failed',error=f'{type(error).__name__}: {error}');matrix['runner_error']=record['error'];matrix['unrun_reason']='runner exception before remaining cases spawned';(folder/'runner-error.txt').write_text(traceback.format_exc())
   finally:
    state.cleaning=True
    owned=child if child is not None else state.active_child
    if owned is not None:
     record['native_invoked']=True;record.setdefault('pid',owned.pid);record.setdefault('owned_PGID',owned.pid);record.setdefault('owned_process_start_tick',state.identity)
     try:record['cleanup']=cleanup_owned(owned,state.identity,'runner interruption'if state.interrupted else 'native timeout'if record['timed_out']else 'normal finalization')
     except BaseException as error:record['cleanup']={'error':f'{type(error).__name__}: {error}','ownership_or_cleanup_incomplete':True};record['passed_functional_only']=False
     if owned.returncode is not None:record['native_exit_code']=owned.returncode
     if record['cleanup'].get('live_owned_group_after')or record['cleanup'].get('ownership_or_cleanup_incomplete'):record['passed_functional_only']=False;record['status']='failed'
    record['exit_code']=record['native_exit_code'];record['functional_wall_seconds']=time.time()-started;record['received_signals']=list(state.received)
    state.active_child=None;state.identity=None;state.cleaning=False;state.finalizing=True
    atomic_json(folder/'execution.json',record);atomic_json(output/'matrix.json',matrix);state.finalizing=False
   if not record['passed_functional_only']:
    matrix['unrun_reason']='first new-profile case failed/interrupted; remaining case is UNRUN, no automatic retry'
    break
   if state.interrupted or matrix['runner_error']:break
  matrix['all_functional_passed']=all(r['passed_functional_only']for r in records);intended_exit=0 if matrix['all_functional_passed']else 1
 except RunnerInterrupted as error:matrix['runner_error']=str(error);matrix['unrun_reason']='runner interrupted before remaining cases spawned'
 except BaseException as error:matrix['runner_error']=f'{type(error).__name__}: {error}';matrix['unrun_reason']='runner exception before remaining cases spawned';(output/'runner-error.txt').write_text(traceback.format_exc())
 finally:
  state.finalizing=True;matrix['received_signals']=list(state.received);matrix['runner_interrupted']=state.interrupted
  if state.interrupted:intended_exit=128+state.received[0]['number']
  matrix['runner_intended_exit_code']=intended_exit
  for record in records:
   if record['status']=='running':record.update(status='interrupted'if state.interrupted else'failed',error=matrix['runner_error']or'runner interrupted during case preparation',received_signals=list(state.received))
   if record['status']=='unrun':record['unrun_reason']=matrix['unrun_reason']or'not spawned'
   atomic_json(output/f"{record['case']}-{record['software_clock_hz']}"/'execution.json',record)
  atomic_json(output/'matrix.json',matrix)
 return intended_exit

def main(argv=None):
 parser=argparse.ArgumentParser();parser.add_argument('--binary',type=Path,required=True);parser.add_argument('--sha256',required=True);parser.add_argument('--cwd',type=Path,required=True);parser.add_argument('--output',type=Path,required=True);parser.add_argument('--source-receipt',type=Path,required=True);parser.add_argument('--execute',action='store_true');args=parser.parse_args(argv)
 if not args.execute:parser.error('source-only plan; --execute requires coordinator native/GPU grant')
 state=RunnerState();prior={s:signal.signal(s,state.handle_signal)for s in[signal.SIGTERM,signal.SIGINT]}
 try:return run_matrix(args,state)
 finally:
  for s,handler in prior.items():signal.signal(s,handler)
if __name__=='__main__':raise SystemExit(main())
