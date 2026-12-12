from pathlib import Path
import json,os,subprocess,time,hashlib
r=Path('/home/imad/Documents/ChatGPT/RoadRash');d=r/'output/testing/epic01-surf03-candidate08-soft-hard-private';sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
assert json.loads((d/'COMPILE.json').read_text())['exit_code']==0
xs=[]
for l in (d/'compile-attempt04.jsonl').read_text().splitlines():
 try:x=json.loads(l)
 except ValueError:continue
 if x.get('reason')=='compiler-artifact' and x['target']['name']=='road_dash' and x['profile']['test'] and x.get('executable'):xs.append(x)
assert len(xs)==1;x=xs[0];b=d/'soft-hard-binary';assert not b.exists();subprocess.run(['cp','--reflink=always',x['executable'],str(b)],check=True)
(d/'BINARY.json').write_text(json.dumps({'compiler_artifact':x,'sha256':sha(b)},indent=2))
f=d/'fingerprint';f.mkdir();fp=r/'target/debug/.fingerprint'/Path(x['executable']).name.replace('road_dash-','road-dash-')
for p in fp.iterdir():
 if p.is_file():(f/p.name).write_bytes(p.read_bytes())
plan=['wall','ceiling'];summary={'planned':plan,'cases':[],'failfast':True,'native':False}
for name in plan:
 out=d/f'actual-{name}';assert not out.exists();out.mkdir();env={k:v for k,v in os.environ.items() if not k.startswith('ROADDASH_')};env.update(ROADDASH_SURF03_STAGE_A_OUT=str(out),ROADDASH_SURF08_CONTACT_OBSERVER='1',TMPDIR=str(d/'compiler-temp'))
 cmd=[str(b),f'vehicle::tests::surf08_soft_deferral_preserves_hard_{name}_safety','--exact','--nocapture','--test-threads=1'];start=time.time();log=d/f'{name}-once.txt'
 with log.open('w') as f:p=subprocess.run(cmd,cwd=d/'source',env=env,stdout=f,stderr=subprocess.STDOUT,timeout=180)
 text=log.read_text();report=json.loads((out/'targeted-forearm.json').read_text());events=[]
 for l in text.splitlines():
  for marker in ['SURF08_EXISTING_MOTION_HIT','SURF08_SOFT_DEFER','SURF08_EXISTING','SURF08_ORIGINAL_FINAL_RAY_HIT','SURF08_ORIGINAL_FINAL_RAY']:
   at=l.find(marker+' ')
   if at>=0:
    try:events.append({'marker':marker,'data':json.loads(l[at+len(marker)+1:])})
    except ValueError:pass
    break
 (out/'events.json').write_text(json.dumps(events,indent=2))
 target=report.get('target');soft=[v for v in events if v['marker']=='SURF08_SOFT_DEFER' and v['data'].get('target')==target]
 ack=[]
 for v in events:
  if v['marker']=='SURF08_EXISTING':
   rays=[z for z in events if z['marker']=='SURF08_ORIGINAL_FINAL_RAY' and z['data']['owner']==v['data']['owner'] and z['data']['tick']==v['data']['tick']]
   if rays:ack.append({'existing':v,'rays':rays})
 row={'case':name,'command':cmd,'exit_code':p.returncode,'seconds':time.time()-start,'test_summary':[l for l in text.splitlines() if 'test result:' in l],'status':report['status'],'outcome':report.get('outcome'),'preflight':report.get('preflight',{}).get('pass'),'actual_target_soft_defer_count':len(soft),'existing_originalray_ack':ack,'actual_rotating_soft_segments':sum(v['data']['from_q']!=v['data']['to_q'] for v in events if v['marker']=='SURF08_EXISTING_MOTION_HIT')}
 row['passed']=p.returncode==0 and '1 passed' in text and bool(soft) and bool(ack) and report.get('outcome',{}).get('passed',False)
 summary['cases'].append(row);(d/'RESULT.json').write_text(json.dumps(summary,indent=2));print(json.dumps(row),flush=True)
 if not row['passed']:break
summary['complete']=len(summary['cases'])==len(plan) and all(v['passed'] for v in summary['cases']);summary['binary_after_sha256']=sha(b);(d/'RESULT.json').write_text(json.dumps(summary,indent=2))
