from pathlib import Path
import datetime,hashlib,json,os,runpy,signal,subprocess,time
R=Path('/home/imad/Documents/ChatGPT/RoadRash');H=R/'output/testing/epic01-allmap-lod-100fps';D=H/'checks-source07-release-attempt01';D.mkdir(exist_ok=False)
base=json.loads((H/'checks-source07-attempt01/source.json').read_text());S=runpy.run_path(str(R/'docs/testing/epic01-completion/scripts/run_recovery_acceptance.py'),run_name='release_snapshot')['source_snapshot'];expected=(base['source_files'],base['source_manifest_sha256']);assert S()==expected
for name,digest in base['other_inputs'].items():assert hashlib.sha256((R/name).read_bytes()).hexdigest()==digest,name
cmd=['cargo','build','--locked','--release','--target-dir',str(H/'release-target')];env=os.environ.copy();env.update(CARGO_BUILD_JOBS='4',CARGO_INCREMENTAL='0',TMPDIR=str(H/'temp'))
report={'status':'RUNNING','source_file_count':len(expected[0]),'source_manifest_sha256':expected[1],'command':cmd,'environment':{k:env[k]for k in ['CARGO_BUILD_JOBS','CARGO_INCREMENTAL','TMPDIR']},'reason':'Independent same-source optimized build overlapping software tests; separate target and no timing claim.','start':time.time(),'script_sha256':hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),'performance_claim':False}
def save():(D/'RESULT.json').write_text(json.dumps(report,indent=2)+'\n')
save()
with(D/'release.txt').open('w')as stream:
 process=subprocess.Popen(cmd,cwd=R,env=env,stdout=stream,stderr=subprocess.STDOUT,start_new_session=True);report['pid']=process.pid;save()
 try:code=process.wait(timeout=3600)
 except BaseException:
  os.killpg(process.pid,signal.SIGTERM);process.wait();raise
report.update(exit_code=code,status='PASS'if code==0 else'FAIL',wall_seconds=time.time()-report['start']);assert S()==expected
for name,digest in base['other_inputs'].items():assert hashlib.sha256((R/name).read_bytes()).hexdigest()==digest,name
binary=H/'release-target/release/road-dash'
if code==0:
 report['binary_sha256']=hashlib.sha256(binary.read_bytes()).hexdigest();report['binary']=str(binary)
 (H/'source07-release-attestation.json').write_text(json.dumps({'binary':str(binary),'binary_sha256':report['binary_sha256'],'source_manifest_sha256':expected[1],'source_file_count':len(expected[0]),'source_receipt':str(H/'checks-source07-attempt01/source.json'),'release_receipt':str(D/'RESULT.json'),'claim':'Exact-source independent release build; no native or performance claim.'},indent=2)+'\n')
save();print('SOURCE06_RELEASE',report['status'],flush=True)
raise SystemExit(code)
