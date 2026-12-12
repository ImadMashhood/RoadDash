"""Private Source08 checks, explicit separate phases; never auto-launch release/native."""
import argparse,datetime,hashlib,json,os,runpy,signal,subprocess,time
from pathlib import Path
BASE=Path(__file__).resolve().parent
SOURCE=BASE/'source08-supported-candidate'
TARGET=BASE/'target'
PHASES={
 'focused':[
 ('fmt',['cargo','fmt','--all','--check']),
 ('clippy',['cargo','clippy','--workspace','--locked','--all-targets','--','-D','warnings']),
 ('core-policy',['cargo','test','-p','rr_core','--locked','velocity_muscles::tests','--','--test-threads=1']),
 ('query-diagnosis',['cargo','test','--locked','--lib','recovery::standup::captured_joint_only_tests::private_diagnosis','--','--test-threads=1','--nocapture']),
 ('captured-physical',['cargo','test','--locked','--lib','recovery::standup::captured_joint_only_tests','--','--test-threads=1','--nocapture'])],
 'regressions':[
 ('legacy-physical',['cargo','test','--locked','--lib','biomechanics::captured_joint_only::fixture::enabled_private_allowance_leaves_actual_legacy_rig_identical','--','--test-threads=1']),
 ('models-controls',['cargo','test','--locked','--lib','models::tests','--','--test-threads=1']),
 ('recovery-controls',['cargo','test','--locked','--lib','recovery::','--','--test-threads=1','--skip','captured_joint_only_tests'])],
 'release':[('release',['cargo','build','--locked','--release'])]}
def digest(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def census():return runpy.run_path(str(BASE/'run_source08_supported.py'),run_name='private_snapshot')['source_snapshot']()
def auxiliary():
 expected=json.loads((BASE/'SOURCE08_AUXILIARY_INPUTS.json').read_text())['required_inputs']
 actual={name:digest(SOURCE/name)for name in expected}
 assert actual==expected,'auxiliary input differs from declared Root08/explicit compile include pins'
 return actual

def main():
 p=argparse.ArgumentParser(description=__doc__);p.add_argument('--phase',choices=PHASES,required=True);p.add_argument('--attempt',type=int,default=1);p.add_argument('--execute',action='store_true');a=p.parse_args()
 if not a.execute:print(json.dumps({'status':'PREPARED_UNRUN','phase':a.phase,'commands':PHASES[a.phase],'source':str(SOURCE),'target':str(TARGET),'requires':'Root CPU scheduling after quiet AI lease; each phase returns before next','native':'separate original bounds only after parent approval'},indent=2));return 0
 out=BASE/f'cpu-source08-supported-{a.phase}-attempt{a.attempt:02}';out.mkdir(exist_ok=False)
 report={'status':'PREPARING','phase':a.phase,'commands':[],'started':datetime.datetime.now(datetime.timezone.utc).isoformat(),'source':str(SOURCE),'performance_claim':False,'automatic_next_phase':False};path=out/'checks.json'
 def save():path.write_text(json.dumps(report,indent=2)+'\n')
 save();env={k:v for k,v in os.environ.items()if not k.startswith('ROADDASH_')};env.update(CARGO_TARGET_DIR=str(TARGET),TMPDIR=str(BASE/'temp'),CARGO_BUILD_JOBS='1',CARGO_INCREMENTAL='1');report['environment']={k:env[k]for k in ['CARGO_TARGET_DIR','TMPDIR','CARGO_BUILD_JOBS','CARGO_INCREMENTAL']}
 if a.phase=='focused' and a.attempt==1:
  # New copy only, once. No byte changes, no SDK/cache copy, no Root writes.
  before=census();count=0
  for par in ['src','crates']:
   for file in(SOURCE/par).rglob('*'):
    if file.is_file():file.touch();count+=1
  assert before==census();report['once_new_copy_mtime_refresh_count']=count;save()
  with(out/'prepin-format.txt').open('w')as log:code=subprocess.run(['cargo','fmt','--all'],cwd=SOURCE,env=env,stdout=log,stderr=subprocess.STDOUT).returncode
  report['prepin_format_exit']=code
  if code:report['status']='FAIL';save();return code
 files,sha=census();aux=auxiliary();report['auxiliary_input_count']=len(aux);report['auxiliary_inputs']=aux;report.update(status='RUNNING',source_manifest_sha256=sha,source_file_count=len(files));(out/'source.json').write_text(json.dumps({'source_files':files,'source_manifest_sha256':sha,'source_file_count':len(files),'other_inputs':aux},indent=2)+'\n');save()
 if a.phase=='release':
  for required in ['focused','regressions']:
   checks=BASE/f'cpu-source08-supported-{required}-attempt{(2 if required=="focused" else 1):02}/checks.json';j=json.loads(checks.read_text());assert j['status']=='PASS' and j['source_manifest_sha256']==sha and j.get('auxiliary_inputs')==aux,required+' proofs missing/different'
 config=json.loads((BASE/'ABSOLUTE_VENDOR_CONFIG.json').read_text());report['vendor_config']=config;report['target_ownership']='Existing independently-inoded own target only; Root target never selected. No new seed/cache copies.';save()
 for name,original in PHASES[a.phase]:
  assert census()==(files,sha) and auxiliary()==aux,'source/auxiliary drift before '+name
  cmd=[original[0],*config['config_args'],*original[1:]];env['CARGO_INCREMENTAL']='0'if a.phase=='release'else'1';entry={'name':name,'command':cmd,'status':'RUNNING','cargo_incremental':env['CARGO_INCREMENTAL']};report['commands'].append(entry);save();print('PRIVATE08_START',name,flush=True);started=time.monotonic();log=out/(name+'.txt')
  with log.open('w')as stream:
   process=subprocess.Popen(cmd,cwd=SOURCE,env=env,stdout=stream,stderr=subprocess.STDOUT,start_new_session=True);entry['pid']=process.pid;save()
   try:code=process.wait(timeout=3600)
   except BaseException:
    try:os.killpg(process.pid,signal.SIGTERM)
    except ProcessLookupError:pass
    try:process.wait(timeout=10)
    except subprocess.TimeoutExpired:os.killpg(process.pid,signal.SIGKILL);process.wait()
    entry['status']='INTENTIONALLY_INTERRUPTED_NONPASS';report['status']='INTERRUPTED_NONPASS';save();raise
  entry.update(status='PASS'if code==0 else'FAIL',exit_code=code,wall_seconds=time.monotonic()-started,log_sha256=digest(log));assert census()==(files,sha) and auxiliary()==aux,'source/auxiliary drift after '+name;save();print('PRIVATE08_END',name,code,flush=True)
  if code:report['status']='FAIL';save();return code
 report['status']='PASS';report['finished']=datetime.datetime.now(datetime.timezone.utc).isoformat();save()
 if a.phase=='release':
  binary=TARGET/'release/road-dash';att={'binary':str(binary),'binary_sha256':digest(binary),'source_manifest_sha256':sha,'source_file_count':len(files),'source_receipt':str(out/'source.json'),'source_receipt_sha256':digest(out/'source.json'),'other_inputs_sha256':hashlib.sha256(json.dumps(aux,sort_keys=True).encode()).hexdigest(),'claim':'Private Source08 supported-only release; software/physical controls only, no native/default/cure claim'};(BASE/'source08-supported-release-attestation.json').write_text(json.dumps(att,indent=2)+'\n')
 return 0
if __name__=='__main__':raise SystemExit(main())
