"""Single-job, isolated-target historical typecheck; no game/native/lab launch."""
from pathlib import Path
import subprocess,hashlib,json,os,time,argparse,datetime,shutil
ROOT=Path.cwd();OUT=ROOT/'output/testing/epic01-engine03-cpu-qualification'
def digest(path):
 h=hashlib.sha256()
 with path.open('rb')as f:
  for chunk in iter(lambda:f.read(1024*1024),b''):h.update(chunk)
 return h.hexdigest()
def manifest(root):
 files={};links={}
 for folder in ['src','crates','content','art','assets','vendor']:
  for path in sorted((root/folder).rglob('*')):
   if path.is_symlink():
    if not path.resolve().is_relative_to(root):raise ValueError('external mutable source shortcut: '+str(path))
    links[str(path.relative_to(root))]=os.readlink(path)
   if path.is_file():files[str(path.relative_to(root))]=digest(path)
 for name in ['Cargo.toml','Cargo.lock','rust-toolchain.toml']:
  p=root/name
  if p.exists():files[name]=digest(p)
 return {'files_sha256':files,'internal_symlinks':links,'source_manifest_sha256':hashlib.sha256(json.dumps(files,sort_keys=True,separators=(',',':')).encode()).hexdigest()}
p=argparse.ArgumentParser(description=__doc__);p.add_argument('--label',choices=['old3732','new9a','new9a-stage-a-simplex','new9a-stage-b-chart','new9a-stage-c-body-order'],required=True);p.add_argument('--attempt',required=True);p.add_argument('--operation',choices=['typecheck','pure-tests','release'],default='typecheck');a=p.parse_args();root=OUT/a.label;attempt=OUT/'checks'/a.attempt;attempt.mkdir(parents=True,exist_ok=False)
shutil.copyfile(Path(__file__),attempt/'runner.py')
print('hashing actual historical source/assets',a.label,flush=True);before=manifest(root);(attempt/'source-before.json').write_text(json.dumps(before,indent=2)+'\n')
target=OUT/'targets'/a.label
if a.operation=='typecheck':command=['cargo','+1.97.1','check','--locked','--all-targets','--jobs','1']
elif a.operation=='pure-tests':command=['cargo','+1.97.1','test','--locked','-p','rr_core','-p','rr_content','--jobs','1']
else:command=['cargo','+1.97.1','build','--locked','--release','--bin','road-dash','--jobs','1']
if a.label=='old3732' and a.operation!='pure-tests':command+=['--features','engine_pair_17']
env=dict(os.environ,CARGO_TARGET_DIR=str(target),CARGO_BUILD_JOBS='1',CARGO_INCREMENTAL='0',RUSTFLAGS='-C target-cpu=x86-64')
record={'operation':a.operation,'label':a.label,'started_utc':datetime.datetime.now(datetime.timezone.utc).isoformat(),'compiler':subprocess.check_output(['rustup','run','1.97.1','rustc','--version'],text=True).strip(),'cargo':subprocess.check_output(['rustup','run','1.97.1','cargo','--version'],text=True).strip(),'command':command,'cwd':str(root),'isolated_target':str(target),'build_jobs':1,'recorded_flags':{'RUSTFLAGS':env['RUSTFLAGS'],'CARGO_INCREMENTAL':env['CARGO_INCREMENTAL']},'runner_sha256':digest(Path(__file__)),'archive_receipt_sha256':digest(OUT/'ARCHIVES.json'),'source_manifest_sha256_before':before['source_manifest_sha256'],'status':'running','native_or_lab_launched':False}
(attempt/'execution.json').write_text(json.dumps(record,indent=2)+'\n');start=time.monotonic();print('launch',command,'target',target,flush=True)
with(attempt/'cargo-check.txt').open('w')as log:
 child=subprocess.Popen(command,cwd=root,env=env,stdout=log,stderr=subprocess.STDOUT)
 record['cargo_pid']=child.pid;(attempt/'execution.json').write_text(json.dumps(record,indent=2)+'\n');record['exit_code']=child.wait()
record['wall_seconds']=time.monotonic()-start;print('cargo ended',record['exit_code'],'hashing post-source',flush=True);after=manifest(root);(attempt/'source-after.json').write_text(json.dumps(after,indent=2)+'\n');record.update(source_manifest_sha256_after=after['source_manifest_sha256'],source_unchanged=before==after,status='passed'if record['exit_code']==0 and before==after else'failed_evidence_retained',finished_utc=datetime.datetime.now(datetime.timezone.utc).isoformat());
if a.operation=='release' and record['status']=='passed':
 binary=target/'release/road-dash';freeze=OUT/'frozen'/a.label;freeze.mkdir(parents=True,exist_ok=False);frozen=freeze/'road-dash';shutil.copyfile(binary,frozen);frozen.chmod(0o555);record.update(binary=str(frozen),binary_sha256=digest(frozen),binary_bytes=frozen.stat().st_size);(freeze/'attestation.json').write_text(json.dumps({'exact_source_manifest_sha256':after['source_manifest_sha256'],'runtime_profile_root':str(root),'binary':str(frozen),'binary_sha256':record['binary_sha256'],'build_execution_receipt':str(attempt/'execution.json'),'physics_and_native_qualification':'UNRUN','performance_claim':False},indent=2)+'\n')
(attempt/'execution.json').write_text(json.dumps(record,indent=2)+'\n');print(json.dumps({k:record[k]for k in ['label','exit_code','wall_seconds','source_unchanged','status']}),flush=True)
