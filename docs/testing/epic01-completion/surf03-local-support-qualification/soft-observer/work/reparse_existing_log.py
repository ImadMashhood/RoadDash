from pathlib import Path
import json
D=Path(__file__).resolve().parents[1]
log=D/'original-soft-once.txt'
cases=[];current=None
for line in log.read_text().splitlines():
 if 'SURF08_' not in line:continue
 line=line[line.index('SURF08_'):]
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

old=json.loads((D/'RESULT-original-parser.json').read_text())
old["cases"]=results
old["status"]="ORIGINAL_SOFT_TEST_PASS_REQUIRED_EXISTING_BRANCH_ACK_UNMET"
old["parser_repair"]="read-onlyreparse retainedrawlog: firstCASE_BEGIN sharesRustharnessprefix; correctedsubstringmarker extraction. No testcase rerun."
old["all4_original_outcomes_pass"]=len(results)==4 and all(x["original_outcome_fields_pass"]for x in results)
(D/'RESULT.json').write_text(json.dumps(old,indent=2))
(D/'events.json').write_text(json.dumps(cases,indent=2))
print(json.dumps(old))
