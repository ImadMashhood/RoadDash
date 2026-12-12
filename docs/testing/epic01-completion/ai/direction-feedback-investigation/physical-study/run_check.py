from pathlib import Path
import os,json,datetime,hashlib,subprocess,sys,runpy,time,tarfile
run=Path(__file__).resolve().parent;root=Path('/home/imad/Documents/ChatGPT/RoadRash');checkout=run/'checkout';name=sys.argv[1];command=sys.argv[2:];out=run/name;out.mkdir(exist_ok=False)
helpers=runpy.run_path(str(root/'docs/testing/epic01-completion/scripts/run_native14.py'),run_name='private_physical_snapshot')
mainfiles,mainsha=helpers['source_snapshot'](root);files,sha=helpers['source_snapshot'](checkout)
record={'started_utc':datetime.datetime.now(datetime.timezone.utc).isoformat(),'command':command,'cwd':str(checkout),'main_source_before':mainsha,'candidate_source_before':sha,'candidate_source_files':files,'main_source_files':mainfiles,'scope':'PRIVATE headless production-planner/vehicle qualification; no main/native/GPU/performanceclaim'}
env={k:v for k,v in os.environ.items()if not k.startswith('ROADDASH_')};env.update({'CARGO_TARGET_DIR':str(root/'target'),'CARGO_BUILD_JOBS':'2','TMPDIR':str(run/'tmp'),'ROADDASH_DIRECTION_CAPTURE_INPUT':'/tmp/epic01-direction-feedback-private/captured-brake.json','ROADDASH_DIRECTION_PHYSICAL_OUT':str(out/'physical-results.json')});record['overrides']={k:env[k]for k in ['CARGO_TARGET_DIR','CARGO_BUILD_JOBS','TMPDIR','ROADDASH_DIRECTION_CAPTURE_INPUT','ROADDASH_DIRECTION_PHYSICAL_OUT']}
with tarfile.open(out/'candidate-changed-source.tar.gz','w:gz')as archive:
 for p in files:
  if files[p]!=mainfiles.get(p):archive.add(checkout/p,arcname=p)
(out/'execution.json').write_text(json.dumps(record,indent=2)+'\n');start=time.monotonic()
with(out/'cargo.txt').open('w')as log:p=subprocess.run(command,cwd=checkout,env=env,stdout=log,stderr=subprocess.STDOUT)
record.update({'exit_code':p.returncode,'wall_seconds_not_performance_evidence':time.monotonic()-start,'finished_utc':datetime.datetime.now(datetime.timezone.utc).isoformat(),'main_source_after':helpers['source_snapshot'](root)[1],'candidate_source_after':helpers['source_snapshot'](checkout)[1]});record['main_unchanged']=record['main_source_before']==record['main_source_after'];record['candidate_unchanged']=record['candidate_source_before']==record['candidate_source_after'];record['cargo_sha256']=hashlib.sha256((out/'cargo.txt').read_bytes()).hexdigest();(out/'execution.json').write_text(json.dumps(record,indent=2)+'\n');print(json.dumps({k:record[k]for k in ['exit_code','main_unchanged','candidate_unchanged','wall_seconds_not_performance_evidence']}));raise SystemExit(p.returncode)
