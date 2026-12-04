"""Authorized isolated old-then-G v3 CPU qualification; no native/ROOT target."""
from pathlib import Path
import argparse,datetime,json,os,signal,subprocess,sys,time,uuid,shutil
import run_physical_qualification as h
O=Path(__file__).resolve().parent; P=O/'native-next/overlay-v3-api1'; Q=O/'native-next/v3-cpu'; Q.mkdir(exist_ok=True)
def now():return datetime.datetime.now(datetime.timezone.utc).isoformat()
def ident(pid):
 t=(Path('/proc')/str(pid)/'stat').read_text();a=t[t.rfind(')')+2:].split();return {'pid':pid,'pgrp':int(a[2]),'session':int(a[3]),'start_ticks':int(a[19]),'uid':(Path('/proc')/str(pid)).stat().st_uid}
def write(p,v):h.write(p,v)
if len(sys.argv)>1 and sys.argv[1]=='--child':
 cmd=json.loads(Path(sys.argv[2]).read_text());write(Path(sys.argv[3]),dict(ident(os.getpid()),command=cmd,recorded_utc=now()));os.execvpe(cmd[0],cmd,os.environ)
p=argparse.ArgumentParser();p.add_argument('--profile',choices=['old3732','new9a-stage-g-main-policy'],required=True);p.add_argument('--attempt',required=True);a=p.parse_args();v=a.profile;label=v+'-native-v3-api1';B=O/v;D=O/label;T=O/'targets'/label;F=Q/a.attempt;F.mkdir(exist_ok=False);shutil.copyfile(__file__,F/'runner.py')
print('Hashing approved base',v,flush=True);base=h.manifest(B);seal=json.loads((O/'frozen'/v/'attestation.json').read_text());assert base['source_manifest_sha256']==seal['exact_source_manifest_sha256'];assert h.digest(Path(seal['binary']))==seal['binary_sha256'];write(F/'base-source-before.json',base)
if not D.exists():
 for src,dst in [(B,D),((O/'targets'/(v+'-native-v3')) if (O/'targets'/(v+'-native-v3')).exists() else O/'targets'/v,T)]:subprocess.run(['cp','--archive','--reflink=always',str(src),str(dst)],check=True)
 assert h.manifest(D)==base
 with(F/'patch.txt').open('w')as log:subprocess.run(['patch','--batch','--forward','-p1','-i',str(P/(v+'.patch'))],cwd=D,stdout=log,stderr=subprocess.STDOUT,check=True)
before=h.manifest(D);diff=[f for f in base['files_sha256']if base['files_sha256'][f]!=before['files_sha256'].get(f)];assert set(diff)=={'src/lib.rs','src/material_detail.rs','src/engine_pair_probe.rs'};assert set(before['files_sha256'])==set(base['files_sha256'])
for f in diff:assert h.digest(D/f)==h.digest(P/v/f)
write(F/'source-before.json',before);write(F/'source-preservation.json',{'changed':diff,'all_other_source_media_vendor_lock_exact':True,'target_copy_on_write':str(T),'base_source':base['source_manifest_sha256'],'candidate_source':before['source_manifest_sha256']})
flags={'CARGO_BUILD_JOBS':'1','CARGO_INCREMENTAL':'0','RUSTFLAGS':'-C target-cpu=x86-64'};token=uuid.uuid4().hex;env={k:v for k,v in os.environ.items()if not k.startswith('ROADDASH_')};env.update(flags,CARGO_TARGET_DIR=str(T),EPIC01_CARGO_OWNER_TOKEN=token)
features=['--features','engine_pair_17']if v=='old3732'else[]
commands=[('pair-controls',['cargo','+1.97.1','test','--locked','--release','--lib',*features,'pair_diagnostic_tests'],7),('material-control',['cargo','+1.97.1','test','--locked','--release','--lib',*features,'material_detail::tests::pair_pending_identity_snapshot_is_bounded_and_read_only'],1),('release',['cargo','+1.97.1','build','--locked','--release','--bin','road-dash',*features],None)]
record={'started_utc':now(),'status':'running','profile':label,'source_sha256':before['source_manifest_sha256'],'compiler':subprocess.check_output(['rustup','run','1.97.1','rustc','-vV'],text=True),'cargo':subprocess.check_output(['rustup','run','1.97.1','cargo','--version'],text=True),'flags':flags,'target':str(T),'runner_sha256':h.digest(Path(__file__)),'received_signals':[],'commands':[],'native_run':False};write(F/'execution.json',record)
child=None;identity=None

def stop(sig,frame):
 e={'signal':sig,'time':now(),'sender_unknown':True,'forwarded':False}
 if child and child.poll()is None:
  try:
   if ident(child.pid)==identity and ident(child.pid)['pgrp']==child.pid and ('EPIC01_CARGO_OWNER_TOKEN='+token).encode()+b'\0'in(Path('/proc')/str(child.pid)/'environ').read_bytes():os.killpg(child.pid,sig);e['forwarded']=True
  except (FileNotFoundError,ProcessLookupError):pass
 record['received_signals'].append(e);write(F/'execution.json',record)
for sig in [signal.SIGTERM,signal.SIGINT,signal.SIGHUP]:signal.signal(sig,stop)
for name,cmd,expected in commands:
 print('Starting',name,flush=True);handoff=F/(name+'-command.json');write(handoff,cmd);start=time.monotonic();entry={'name':name,'command':cmd,'started_utc':now()};record['commands'].append(entry)
 with(F/(name+'.txt')).open('w')as log:
  child=subprocess.Popen([sys.executable,str(Path(__file__).resolve()),'--child',str(handoff),str(F/(name+'-owned-before-exec.json'))],cwd=D,env=env,stdout=log,stderr=subprocess.STDOUT,start_new_session=True);identity=ident(child.pid);entry.update(identity=identity);write(F/'execution.json',record)
  while child.poll()is None:
   time.sleep(5)
   if time.monotonic()-start>1800:stop(signal.SIGTERM,None)
  entry.update(exit_code=child.returncode,wall_seconds=time.monotonic()-start,finished_utc=now(),log_sha256=h.digest(F/(name+'.txt')));write(F/'execution.json',record)
 text=(F/(name+'.txt')).read_text();count_ok=expected is None or f'test result: ok. {expected} passed; 0 failed;'in text
 if child.returncode!=0 or not count_ok:record.update(status='failed',failed_step=name,expected_test_count_matched=count_ok);break
 if record['received_signals']:record.update(status='interrupted');break
else:record['status']='passed'
print('Hashing after source fences',flush=True);after=h.manifest(D);write(F/'source-after.json',after);record.update(source_unchanged=after==before,base_unchanged=h.manifest(B)==base,original_binary_unchanged=h.digest(Path(seal['binary']))==seal['binary_sha256'],finished_utc=now())
if record['status']=='passed':
 binary=T/'release/road-dash';frozen=O/'frozen'/label;frozen.mkdir(exist_ok=False);shutil.copy2(binary,frozen/'road-dash');record.update(binary=str(frozen/'road-dash'),binary_sha256=h.digest(binary));write(frozen/'attestation.json',record)
write(F/'execution.json',record);print(json.dumps({k:record.get(k)for k in ['profile','status','source_unchanged','base_unchanged','binary_sha256','received_signals']}),flush=True)
sys.exit(0 if record['status']=='passed'and record['source_unchanged']and record['base_unchanged']else 1)
