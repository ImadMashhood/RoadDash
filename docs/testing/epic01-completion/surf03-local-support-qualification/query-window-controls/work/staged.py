from pathlib import Path
import os,json,time,hashlib,subprocess
r=Path('/home/imad/Documents/ChatGPT/RoadRash');d=r/'output/testing/epic01-surf03-candidate08-safety-private';sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
assert json.loads((d/'COMPILE.json').read_text())['exit_code']==0
xs=[]
for l in (d/'compile-attempt01.jsonl').read_text().splitlines():
 try:x=json.loads(l)
 except ValueError:continue
 if x.get('reason')=='compiler-artifact' and x['target']['name']=='road_dash' and x['profile']['test'] and x.get('executable'):xs.append(x)
assert len(xs)==1;x=xs[0];b=d/'safety-binary';assert not b.exists();subprocess.run(['cp','--reflink=always',x['executable'],str(b)],check=True)
(d/'BINARY.json').write_text(json.dumps({'compiler_artifact':x,'sha256':sha(b)},indent=2))
fp=r/'target/debug/.fingerprint'/Path(x['executable']).name.replace('road_dash-','road-dash-');f=d/'fingerprint';f.mkdir()
for p in fp.iterdir():
 if p.is_file():(f/p.name).write_bytes(p.read_bytes())
plan=['game::driving::support_controls::surf08_static_clipped_max_and_moving_ground_are_fresh','game::driving::support_controls::surf08_anchor_lifecycle_keys_cannot_reuse_old_query_origin']
summary={'planned':plan,'cases':[],'failfast':True,'native':False}
for i,n in enumerate(plan):
 out=d/f'actual-{i+1:02}';assert not out.exists();out.mkdir();env={k:v for k,v in os.environ.items() if not k.startswith('ROADDASH_')};env.update(ROADDASH_SURF03_STAGE_A_OUT=str(out),TMPDIR=str(d/'compiler-temp'))
 cmd=[str(b),n,'--exact','--nocapture','--test-threads=1'];start=time.time();log=d/f'case-{i+1:02}.txt'
 with log.open('w') as f:p=subprocess.run(cmd,cwd=d/'source',env=env,stdout=f,stderr=subprocess.STDOUT,timeout=180)
 text=log.read_text();row={'case':n,'command':cmd,'exit_code':p.returncode,'seconds':time.time()-start,'test_summary':[l for l in text.splitlines() if 'test result:' in l],'files':[str(p.relative_to(d)) for p in out.glob('*.json')]};row['passed']=p.returncode==0 and '1 passed' in text and bool(row['files']);summary['cases'].append(row);(d/'RESULT.json').write_text(json.dumps(summary,indent=2));print(json.dumps(row),flush=True)
 if not row['passed']:break
summary['complete']=len(summary['cases'])==len(plan) and all(x['passed'] for x in summary['cases']);summary['binary_after_sha256']=sha(b);(d/'RESULT.json').write_text(json.dumps(summary,indent=2))
