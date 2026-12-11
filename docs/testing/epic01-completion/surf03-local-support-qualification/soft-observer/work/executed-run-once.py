from pathlib import Path
import json,subprocess,os,time,hashlib,math
R=Path.cwd();D=R/'output/testing/epic01-surf03-candidate08-soft-observer-private';sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
assert json.loads((D/'COMPILE.json').read_text())['exit_code']==0
a=[json.loads(s)for s in (D/'compile-attempt01.jsonl').read_text().splitlines()if s.startswith('{')]
a=next(x for x in a if x.get('reason')=='compiler-artifact'and x.get('executable')and x['target']['name']=='road_dash'and x['profile']['test'])
b=D/'soft-observer-binary';assert not b.exists();subprocess.run(['cp','--reflink=always',a['executable'],str(b)],check=True);bs=sha(b);(D/'BINARY.json').write_text(json.dumps({'artifact':a,'copied_binary':str(b),'sha256':bs},indent=2))
env={k:v for k,v in os.environ.items()if not k.startswith('ROADDASH_')};env['TMPDIR']=str(D/'compiler-temp');env['ROADDASH_SURF08_CONTACT_OBSERVER']='1'
cmd=[str(b),'--exact','vehicle::tests::mounted_bikes_jump_downed_bodies_without_horizontal_collision_loss','--nocapture','--test-threads=1']
log=D/'original-soft-once.txt';assert not log.exists();t=time.time()
with log.open('w')as f:rc=subprocess.run(cmd,cwd=D/'source',env=env,stdout=f,stderr=subprocess.STDOUT,timeout=180).returncode
cases=[];current=None
for line in log.read_text().splitlines():
 if not line.startswith('SURF08_'):continue
 kind,raw=line.split(' ',1);value=json.loads(raw)
 if kind=='SURF08_SOFT_CASE_BEGIN':
  current={'setup':value,'records':[]};cases.append(current)
 if current is not None:current['records'].append({'event':kind,'data':value})
results=[]
for c in cases:
 def events(k):return[x['data']for x in c['records']if x['event']==k]
 outcomes=events('SURF08_SOFT_CASE_PASS');actors=events('SURF08_SOFT_ACTOR')
 defer=events('SURF08_SOFT_DEFER');existing=events('SURF08_EXISTING');ray=events('SURF08_ORIGINAL_FINAL_RAY')
 p=outcomes[0]if len(outcomes)==1 else{}
 actor=actors[0]if len(actors)==1 else{}
 original=(len(outcomes)==1 and p.get('hopped')is True and p.get('peak_delta',0)>.15 and p.get('past_target',0)>1 and p.get('target_displacement',0)>.1 and p.get('recovery')=='Riding')
 dynamic=c['setup']['adapter']=='Dynamic'
 raykeys={(x['owner'],x['tick'])for x in ray}
 ack=(not defer and not existing)if dynamic else(bool(defer)and len(defer)==len(existing)and all(x.get('target')==actor.get('target')for x in defer)and all((x['owner'],x['tick'])in raykeys for x in existing))
 results.append({'adapter':c['setup']['adapter'],'wreck':c['setup']['wreck'],'original_outcome_fields_pass':original,'defer_count':len(defer),'Existing_count':len(existing),'original_finalray_count':len(ray),'assisted_Existing_ray_ack_or_dynamic_skip':ack,'actual_outcome':p})
x={'status':'PASS_ORIGINAL_POSITIVE_AND_REQUIRED_BRANCH_ACK'if rc==0 and len(results)==4 and all(x['original_outcome_fields_pass']and x['assisted_Existing_ray_ack_or_dynamic_skip']for x in results)else'FAIL_OR_INCOMPLETE_DO_NOT_CONTINUE','command':cmd,'exit_code':rc,'seconds':time.time()-t,'binary_stable':sha(b)==bs,'log_sha256':sha(log),'actual_test_count':'1 original test,4combinations','cases':results,'limits':'originalfullassertionsinside unchangedtest; outerrechecks exportedpeak/progress/targetdisplacement/Riding; nofull11/16rigclaim fromOriginalOwnedBodycube fixture'}
(D/'RESULT.json').write_text(json.dumps(x,indent=2));(D/'events.json').write_text(json.dumps(cases,indent=2));print(json.dumps(x),flush=True);print(log.read_text()[-600:],flush=True)
