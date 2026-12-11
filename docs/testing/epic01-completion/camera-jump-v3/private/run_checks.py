import hashlib,json,os,subprocess,time,sys
from pathlib import Path
OUT=Path(__file__).resolve().parent;ROOT=Path('/home/imad/Documents/ChatGPT/RoadRash');CHECKOUT=OUT/'checkout'
source=json.loads((OUT/'source-receipt.json').read_text());root_files=source['root_fork_files']
auxiliary={str(p):hashlib.sha256(p.read_bytes()).hexdigest() for p in OUT.iterdir() if p.is_file() and p.name in ['run_two_profile_cases.py','validate_run.py','focus_audit.py','review_frames.py','compare_prelanding.py','prelanding-baselines.json','runner-provenance.json']}

def sha(p):return hashlib.sha256(Path(p).read_bytes()).hexdigest()
def fence():
 mismatches=[name for name,want in source['source_files'].items()if sha(CHECKOUT/name)!=want]
 mismatches += [name for name,want in root_files.items()if sha(name)!=want]
 mismatches += [name for name,want in auxiliary.items()if sha(name)!=want]
 return {'source_manifest_sha256':source['source_manifest_sha256'],'checked_compile_files':1214,'checked_actual_ROOT_fork_files':len(root_files),'checked_auxiliary_runner_files':len(auxiliary),'mismatches':mismatches}
env=dict(os.environ,CARGO_TARGET_DIR=str(ROOT/'target'),CARGO_BUILD_JOBS='2',TMPDIR='/home/imad/.cache/roaddash-camera-tmp')
Path(env['TMPDIR']).mkdir(parents=True,exist_ok=True)
commands=[('fmt',['cargo','fmt','--all','--check']),('check',['cargo','check','--locked','--bin','road-dash','-j','2']),('clippy',['cargo','clippy','--workspace','--locked','--all-targets','-j','2','--','-D','warnings']),('camera-controls',['cargo','test','--locked','--lib','private_camera','-j','2','--','--nocapture']),('models13',['cargo','test','--locked','--lib','models::tests::','-j','2','--','--nocapture']),('release',['cargo','build','--locked','--release','--bin','road-dash','-j','2'])]
record={'scope':'PRIVATE V3fixture postlanding preview +phase metadata on e877 build-path relocation; parentmounted6native concurrentlyfunctional-only; NOT main/world/native/performance/hardware acceptance','status':'running','source_manifest_sha256':source['source_manifest_sha256'],'commands':[],'passed':False,
 'compiler':subprocess.check_output(['rustc','--version','--verbose'],cwd=CHECKOUT,env=env,text=True),'cargo':subprocess.check_output(['cargo','--version'],cwd=CHECKOUT,env=env,text=True),
 'environment':{k:env.get(k)for k in ['CARGO_TARGET_DIR','CARGO_BUILD_JOBS','TMPDIR','RUSTFLAGS','CARGO_ENCODED_RUSTFLAGS','CARGO_BUILD_RUSTFLAGS','RUSTC_WRAPPER','RUSTC_WORKSPACE_WRAPPER']}}
def persist():(OUT/'checks-attempt01.json').write_text(json.dumps(record,indent=2)+'\n')
persist()
for label,cmd in commands:
 row={'label':label,'command':cmd,'cwd':str(CHECKOUT),'before':fence(),'started_unix':time.time()};record['commands'].append(row);persist()
 if row['before']['mismatches']:row['error']='source/fork mismatch before command';break
 started=time.monotonic()
 with (OUT/f'{label}-attempt01.log').open('w')as log:
  completed=subprocess.run(cmd,cwd=CHECKOUT,env=env,stdout=log,stderr=subprocess.STDOUT)
 row.update(exit_code=completed.returncode,functional_wall_seconds=time.monotonic()-started,after=fence());persist();print('PRIVATE_CHECK',label,'exit',completed.returncode,'seconds',round(row['functional_wall_seconds'],2),flush=True)
 if completed.returncode or row['after']['mismatches']:break
record['passed']=len(record['commands'])==len(commands) and all(r.get('exit_code')==0 and not r['after']['mismatches']for r in record['commands']);record['status']='passed'if record['passed']else'failed';persist()
raise SystemExit(0 if record['passed']else 1)
