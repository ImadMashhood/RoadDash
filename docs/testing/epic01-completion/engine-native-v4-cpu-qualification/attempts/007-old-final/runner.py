from pathlib import Path
import json,hashlib,subprocess,os,time,datetime,argparse,shutil
P=Path(__file__).resolve().parent;B=P.parent.parent

def digest(p):
 h=hashlib.sha256()
 with p.open('rb')as f:
  for c in iter(lambda:f.read(1024*1024),b''):h.update(c)
 return h.hexdigest()
def manifest(root):
 files={}
 for prefix in ['src','crates','content','art','assets','vendor']:
  for folder,_,names in os.walk(root/prefix,followlinks=True):
   for n in names:
    p=Path(folder)/n;files[str(p.relative_to(root))]=digest(p)
 for n in ['Cargo.toml','Cargo.lock','rust-toolchain.toml']:
  if(root/n).exists():files[n]=digest(root/n)
 return {'files':files,'sha256':hashlib.sha256(json.dumps(files,sort_keys=True,separators=(',',':')).encode()).hexdigest()}
a=argparse.ArgumentParser();a.add_argument('--stem',required=True);a.add_argument('--attempt',required=True);args=a.parse_args();stem=args.stem;root=B/(stem+'-native-v4-association');base=B/(stem+'-native-v3-api1');target=B/'targets'/(stem+'-native-v4-association');attempt=P/args.attempt;attempt.mkdir(exist_ok=False);shutil.copy2(Path(__file__),attempt/'runner.py');before=manifest(root);basebefore=manifest(base);(attempt/'source-before.json').write_text(json.dumps(before,indent=2)+'\n');(attempt/'base-before.json').write_text(json.dumps(basebefore,indent=2)+'\n');temporary=attempt/'temp';temporary.mkdir();flags={'TMPDIR':str(temporary),'CARGO_TARGET_DIR':str(target),'CARGO_BUILD_JOBS':'1','CARGO_INCREMENTAL':'0','RUSTFLAGS':'-C target-cpu=x86-64'};env=os.environ.copy();env.update(flags);feature=['--features','engine_pair_17']if stem=='old3732'else[];commands=[('fmt',['cargo','+1.97.1','fmt','--all','--check']),('association-controls',['cargo','+1.97.1','test','--locked','--release','--lib',*feature,'engine_pair_probe']),('material-control',['cargo','+1.97.1','test','--locked','--release','--lib',*feature,'pair_pending_identity_snapshot']),('release',['cargo','+1.97.1','build','--locked','--release','--bin','road-dash',*feature])];record={'stem':stem,'root':str(root),'target':str(target),'flags':flags,'source_sha256':before['sha256'],'commands':[],'scope':'PRIVATE v4 typed associations+existing8 controls+release; no native/physical/performance claim'}
for name,cmd in commands:
 r={'name':name,'command':cmd,'started_utc':datetime.datetime.now(datetime.timezone.utc).isoformat()};print('START',stem,name,flush=True);start=time.monotonic()
 with(attempt/(name+'.txt')).open('w')as f:
  child=subprocess.Popen(cmd,cwd=root,env=env,stdout=f,stderr=subprocess.STDOUT,start_new_session=True);r['pid']=child.pid;(attempt/'execution.json').write_text(json.dumps(record|{'active':r},indent=2)+'\n');r['exit']=child.wait()
 r['wall_seconds']=time.monotonic()-start;record['commands'].append(r);(attempt/'execution.json').write_text(json.dumps(record,indent=2)+'\n');print('END',stem,name,r['exit'],flush=True)
 if r['exit']!=0:break
record['all_commands_passed']=len(record['commands'])==len(commands)and all(x['exit']==0 for x in record['commands']);after=manifest(root);baseafter=manifest(base);(attempt/'source-after.json').write_text(json.dumps(after,indent=2)+'\n');record['source_unchanged']=before==after;record['base_unchanged']=basebefore==baseafter;record['changed_source_files']=sorted(n for n in set(before['files'])|set(basebefore['files'])if before['files'].get(n)!=basebefore['files'].get(n));record['finished_utc']=datetime.datetime.now(datetime.timezone.utc).isoformat()
if record['all_commands_passed']:
 freeze=B/'frozen'/(stem+'-native-v4-association-'+args.attempt);freeze.mkdir(exist_ok=False);shutil.copyfile(target/'release/road-dash',freeze/'road-dash');(freeze/'road-dash').chmod(0o555);record['binary']=str(freeze/'road-dash');record['binary_sha256']=digest(freeze/'road-dash');(freeze/'attestation.json').write_text(json.dumps(record,indent=2)+'\n')
(attempt/'execution.json').write_text(json.dumps(record,indent=2)+'\n');print('QUALIFICATION_END',record['all_commands_passed'],flush=True)
