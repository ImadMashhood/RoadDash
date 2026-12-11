from pathlib import Path
import hashlib,json,subprocess,os,time
r=Path('/home/imad/Documents/ChatGPT/RoadRash');d=r/'output/testing/epic01-surf03-candidate08-targeted-soft-private'
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
assert json.loads((d/'COMPILE.json').read_text())['exit_code']==0
records=[]
for line in (d/'compile-attempt01.jsonl').read_text().splitlines():
 try:x=json.loads(line)
 except ValueError:continue
 if x.get('reason')=='compiler-artifact' and x['target']['name']=='road_dash' and x['profile']['test'] and x.get('executable'):records.append(x)
assert len(records)==1
x=records[0];p=Path(x['executable']);b=d/'targeted-soft-binary';assert not b.exists();subprocess.run(['cp','--reflink=always',str(p),str(b)],check=True)
fp=r/'target/debug/.fingerprint'/p.name.replace('road_dash-','road-dash-');f=d/'fingerprint';f.mkdir()
for p2 in fp.iterdir():
 if p2.is_file(): (f/p2.name).write_bytes(p2.read_bytes())
(d/'BINARY.json').write_text(json.dumps({'sha256':sha(b),'compiler_artifact':x,'fingerprints':{p.name:sha(p) for p in f.iterdir()}},indent=2))
result=d/'actual-once';assert not result.exists();result.mkdir()
env={k:v for k,v in os.environ.items() if not k.startswith('ROADDASH_')};env.update(ROADDASH_SURF03_STAGE_A_OUT=str(result),ROADDASH_SURF08_CONTACT_OBSERVER='1',TMPDIR=str(d/'compiler-temp'))
cmd=[str(b),'vehicle::tests::surf08_targeted_forearm_reaches_existing_without_forcing_reaction','--exact','--nocapture','--test-threads=1']
(d/'RUN_STARTED.json').write_text(json.dumps({'command':cmd,'start':time.time(),'env_overrides':{k:env[k] for k in ['ROADDASH_SURF03_STAGE_A_OUT','ROADDASH_SURF08_CONTACT_OBSERVER','TMPDIR']}}))
start=time.time()
with (d/'targeted-once.txt').open('w') as f:p2=subprocess.run(cmd,cwd=d/'source',env=env,stdout=f,stderr=subprocess.STDOUT,timeout=180)
log=(d/'targeted-once.txt').read_text();events=[]
for line in log.splitlines():
 for marker in ['SURF08_EXISTING_MOTION_HIT','SURF08_SOFT_DEFER','SURF08_EXISTING','SURF08_ORIGINAL_FINAL_RAY_HIT','SURF08_ORIGINAL_FINAL_RAY']:
  at=line.find(marker+' ')
  if at>=0:
   try:events.append({'marker':marker,'data':json.loads(line[at+len(marker)+1:])})
   except ValueError:pass
   break
(d/'events.json').write_text(json.dumps(events,indent=2))
report=json.loads((result/'targeted-forearm.json').read_text())
target=report.get('target');soft=[e for e in events if e['marker']=='SURF08_SOFT_DEFER' and e['data'].get('target')==target]
acks=[]
for e in events:
 if e['marker']=='SURF08_EXISTING':
  owner=e['data']['owner'];tick=e['data']['tick']
  rays=[v for v in events if v['marker']=='SURF08_ORIGINAL_FINAL_RAY' and v['data'].get('owner')==owner and v['data'].get('tick')==tick]
  acks.append({'existing':e,'original_rays':rays})
x={'exit_code':p2.returncode,'seconds':time.time()-start,'test_summary':[l for l in log.splitlines() if 'test result:' in l], 'report_status':report['status'],'preflight':report.get('preflight',{}).get('pass'),'outcome':report.get('outcome'),'target_soft_defer_count':len(soft),'existing_original_ray_ack_pairs':acks,'event_counts':{m:sum(e['marker']==m for e in events) for m in set(e['marker'] for e in events)},'binary_after_sha256':sha(b),'no_retry':True}
x['accepted']=p2.returncode==0 and '1 passed' in log and bool(soft) and bool(acks) and all(a['original_rays'] for a in acks)
(d/'RESULT.json').write_text(json.dumps(x,indent=2));print(json.dumps(x))
