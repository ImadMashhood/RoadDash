from pathlib import Path
import json,struct,hashlib
O=Path(__file__).resolve().parent
cases={'old':'009-old3732-original-physical-release','original_new':'010-new9a-original-physical-release','A':'012-new9a-stage-a-physical-release','B':'015-new9a-stage-b-physical-release','C':'018-new9a-stage-c-physical-release','D':'020-new9a-stage-d-physical-release','E':'022-new9a-stage-e-physical-release','F':'024-new9a-stage-f-original-tests-disabled','G':'030-new9a-stage-g-original-physical-release'}
paths={k:O/'checks'/v/'ragdoll-lab.json'for k,v in cases.items()};paths['current_main']=O/'current-main-sdk-reference/lab-calibration/actual-current-sdk-lab.json'
tables={k:{(r['scenario'],r['mode']):r for r in json.loads(p.read_text())}for k,p in paths.items()}
f64={'initial_mechanical_energy_j','peak_mechanical_energy_j','headless_wall_ms'}
def typed(v,k):return struct.pack('<d'if k in f64 else'<f',v).hex()if isinstance(v,float)else v
comparisons={}
for label,t in tables.items():
 if label=='G':continue
 assert t.keys()==tables['G'].keys();rows=[]
 for key,row in tables['G'].items():
  ref=t[key];assert row.keys()==ref.keys()
  diff={k:{'reference':ref[k],'G':row[k],'reference_typed':typed(ref[k],k),'G_typed':typed(row[k],k)}for k in row if k!='headless_wall_ms'and typed(row[k],k)!=typed(ref[k],k)}
  rows.append({'scenario':key[0],'mode':key[1],'all_non_timing_exact':not diff,'differences':diff})
 comparisons[label]=rows
fields=['max_anchor_error_m','max_limit_excess_rad','max_speed_mps','peak_angular_radps','final_max_speed_mps','final_max_angular_radps','sleeping_bodies','resting_ragdolls']
endpoints=[{'scenario':key[0],'mode':key[1],'profiles':{k:{f:t[key][f]for f in fields}for k,t in tables.items()}}for key in tables['G']]
receipt=json.loads((O/'checks'/cases['G']/'execution.json').read_text());passed=all(c['exit_code']==0 and c['exactly_one_test_ran']and not c['timed_out']for c in receipt['cases'])
result={'status':'original_assertions_passed_pending_review'if passed else'original_failure_retained','unmodified_four_assertions_passed':passed,'comparison_excluded_only':['headless_wall_ms'],'source_unchanged':receipt['source_unchanged'],'binary_unchanged':receipt['binary_unchanged'],'raw_pins':{k:{'path':str(p),'sha256':hashlib.sha256(p.read_bytes()).hexdigest()}for k,p in paths.items()},'all_non_timing_comparisons':comparisons,'all_endpoint_awake_angular_review':endpoints,'native_performance_or_engine_closure_claim':False}
(O/'stage-g-main-policy/ASSESSMENT.json').write_text(json.dumps(result,indent=2)+'\n')
print(json.dumps({'four_passed':passed,'source_unchanged':receipt['source_unchanged'],'binary_unchanged':receipt['binary_unchanged'],'comparisons':{k:{'all18exact':sum(r['all_non_timing_exact']for r in v),'baseline9exact':sum(r['all_non_timing_exact']for r in v if r['mode']=='baseline')}for k,v in comparisons.items()},'highspeed':next(x for x in endpoints if x['scenario']=='ejection_high'and x['mode']=='biomechanical')},indent=2))
