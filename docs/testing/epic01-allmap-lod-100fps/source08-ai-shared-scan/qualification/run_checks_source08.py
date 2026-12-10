import datetime,hashlib,json,os,runpy,signal,subprocess,sys,time
from pathlib import Path
ROOT=Path('/home/imad/Documents/ChatGPT/RoadRash')
OUT=ROOT/'output/testing/epic01-allmap-lod-100fps/checks-source08-attempt01'
OUT.mkdir(exist_ok=False)
TMP=ROOT/'output/testing/epic01-allmap-lod-100fps/temp'
ENV=os.environ.copy();ENV.update(TMPDIR=str(TMP),CARGO_BUILD_JOBS='4',CARGO_INCREMENTAL='1',PYTHONPATH=str(ROOT/'tools'))
S=runpy.run_path(str(ROOT/'docs/testing/epic01-completion/scripts/run_recovery_acceptance.py'),run_name='main_check_snapshot')['source_snapshot']
AUX=['rust-toolchain.toml','docs/testing/polish-12/pass07/roughness-fixture.json','docs/testing/part02-authoring/fold-fixtures.json','docs/testing/living-city-ai/fixtures/old-farm-rim-context.json','docs/testing/living-city-ai/fixtures/old-farm-rim-surfaces.json','vendor/cpal-0.17.3/src/host/audioworklet/worklet.js']
EXTRA=AUX+[str(p.relative_to(ROOT)) for p in sorted((ROOT/'tools').glob('*.py'))]
def pins():
 files,h=S(); return {'source_file_count':len(files),'source_manifest_sha256':h,'source_files':files,'other_inputs':{p:hashlib.sha256((ROOT/p).read_bytes()).hexdigest() for p in EXTRA}}
BASE=pins(); (OUT/'source.json').write_text(json.dumps(BASE,indent=2)+'\n')
CMDS=[
 ('camera-focus',['cargo','test','--locked','--lib','game::camera_tests::interpolated_camera_is_finite_and_continuous_at_120_and_144_hz','--','--exact','--nocapture']),
 ('guard-focus',['cargo','test','--locked','--lib','ai_work::shared_scan_finite_tests::','--','--nocapture']),
 ('fmt',['cargo','fmt','--all','--check']),
 ('clippy',['cargo','clippy','--workspace','--locked','--all-targets','--','-D','warnings']),
 ('workspace',['cargo','test','--workspace','--locked']),
 ('debug-build',['cargo','build','--locked']),
 ('offline-check',['cargo','check','--locked','--no-default-features','--features','offline','--all-targets']),
 ('offline-tests',['cargo','test','--locked','--no-default-features','--features','offline','--lib']),
 ('audit',['python3','tools/audit.py']),
 ('python',['python3','-m','unittest','test_audit','test_roadmap','test_world_inputs','test_racer_ai_checks','test_compare_reference_drive','test_performance_profiles']),
 ('tree-source-bake',['python3','tools/bake_hills_tree_lods.py','--check']),
 ('aggressive-soak',['cargo','test','--locked','--lib','vehicle::tests::ten_minute_aggressive_turning_soak_and_numeric_benchmarks','--','--ignored','--exact','--nocapture']),
 ('release',['cargo','build','--locked','--release','--target-dir',str(ROOT/'output/testing/epic01-allmap-lod-100fps/release-target')]),
]
REPORT={'status':'RUNNING','started_utc':datetime.datetime.now(datetime.timezone.utc).isoformat(),'source_manifest_sha256':BASE['source_manifest_sha256'],'commands':[],'environment':{k:ENV.get(k) for k in ['TMPDIR','CARGO_BUILD_JOBS','CARGO_INCREMENTAL','RUSTFLAGS','RAYON_NUM_THREADS','PYTHONPATH']},'performance_claim':False,'coordinator_pid':os.getpid(),'script_sha256':hashlib.sha256(Path(__file__).read_bytes()).hexdigest()}
def save():
 p=OUT/'checks.json'; t=OUT/'checks.pending';t.write_text(json.dumps(REPORT,indent=2)+'\n');os.replace(t,p)
CURRENT=None
SIGNALS=[]
def interrupted(number,_frame):
 SIGNALS.append(number)
 if CURRENT is not None and CURRENT.poll() is None:
  try:os.killpg(CURRENT.pid,signal.SIGTERM)
  except ProcessLookupError:pass
 raise KeyboardInterrupt(number)
for sg in [signal.SIGINT,signal.SIGTERM]:signal.signal(sg,interrupted)
save()
try:
 for name,cmd in CMDS:
  assert pins()==BASE,'input drift before '+name
  log=OUT/(name+'.txt');start=time.monotonic();entry={'name':name,'command':cmd,'status':'RUNNING','log':str(log),'started_utc':datetime.datetime.now(datetime.timezone.utc).isoformat()};REPORT['commands'].append(entry);save();print('RUN',name,flush=True)
  step_env=ENV.copy()
  if name=='release':step_env['CARGO_INCREMENTAL']='0'
  entry['incremental']=step_env['CARGO_INCREMENTAL']
  with log.open('w') as stream:
   CURRENT=subprocess.Popen(cmd,cwd=ROOT,env=step_env,stdout=stream,stderr=subprocess.STDOUT,start_new_session=True);entry['pid']=CURRENT.pid;save()
   try:code=CURRENT.wait(timeout=3600)
   except subprocess.TimeoutExpired:
    entry['timeout']=True;os.killpg(CURRENT.pid,signal.SIGTERM)
    try:CURRENT.wait(timeout=10)
    except subprocess.TimeoutExpired:os.killpg(CURRENT.pid,signal.SIGKILL);CURRENT.wait()
    raise
  if name in ['aggressive-soak','camera-focus'] and code==0:
   assert '1 passed;' in log.read_text() and 'running 1 test' in log.read_text(),'soak must execute exactly one test'
  if name=='guard-focus' and code==0:
   assert '4 passed;' in log.read_text() and 'running 4 tests' in log.read_text(),'all4actualSDKcontrolsrequired'
  entry.update(status='PASS' if code==0 else 'FAIL',exit_code=code,wall_seconds=time.monotonic()-start,log_sha256=hashlib.sha256(log.read_bytes()).hexdigest());CURRENT=None
  assert pins()==BASE,'input drift after '+name
  save();print('END',name,code,flush=True)
  if code!=0:REPORT['status']='FAIL';break
 else:REPORT['status']='PASS'
except BaseException as error:
 REPORT['status']='FAIL';REPORT['error']=repr(error)
finally:
 REPORT['received_signals']=SIGNALS;REPORT['finished_utc']=datetime.datetime.now(datetime.timezone.utc).isoformat();save()
print('CHECKS_END',REPORT['status'],flush=True)
sys.exit(0 if REPORT['status']=='PASS' else 1)
