"""Original assertions plus all typed metrics and adverse endpoints; no new tolerance."""
from pathlib import Path
import hashlib,json,struct

OUT=Path(__file__).resolve().parent
CASES={'old3732':'009-old3732-original-physical-release','new9a':'010-new9a-original-physical-release',
       'stage_a':'012-new9a-stage-a-physical-release','stage_b':'015-new9a-stage-b-physical-release',
       'stage_c':'018-new9a-stage-c-physical-release'}
F64={'initial_mechanical_energy_j','peak_mechanical_energy_j','headless_wall_ms'}
ENDPOINTS=['max_anchor_error_m','max_limit_excess_rad','max_speed_mps','peak_angular_radps',
           'final_max_speed_mps','final_max_angular_radps','sleeping_bodies','resting_ragdolls']
def typed(v,k):return struct.pack('<d'if k in F64 else'<f',v).hex()if isinstance(v,float)else v
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
tables={};receipts={};pins={}
for label,attempt in CASES.items():
    folder=OUT/'checks'/attempt;receipts[label]=json.loads((folder/'execution.json').read_text())
    raw=folder/'ragdoll-lab.json';data=json.loads(raw.read_text());tables[label]={(r['scenario'],r['mode']):r for r in data}
    pins[label]={'execution_sha256':sha(folder/'execution.json'),'raw_lab_sha256':sha(raw),
                 'source_before':receipts[label]['source_manifest_sha256_before'],'source_after':receipts[label]['source_manifest_sha256_after']}
assert all(v.keys()==tables['old3732'].keys()for v in tables.values())
comparisons={}
for reference in ['old3732','new9a','stage_a','stage_b']:
    rows=[]
    for key,candidate in tables['stage_c'].items():
        original=tables[reference][key];assert original.keys()==candidate.keys()
        differences={k:{'reference':original[k],'stage_c':candidate[k],'typed_reference':typed(original[k],k),'typed_stage_c':typed(candidate[k],k)}
                     for k in candidate if k!='headless_wall_ms'and typed(original[k],k)!=typed(candidate[k],k)}
        rows.append({'scenario':key[0],'mode':key[1],'all_non_timing_fields_equal':not differences,'differences':differences})
    comparisons[reference+'_vs_stage_c']=rows
summary={};endpoint_rows=[]
for label,table in tables.items():
    receipt=receipts[label]
    summary[label]={'source_unchanged':receipt['source_unchanged'],'binary_unchanged':receipt['binary_unchanged'],
        'original_tests':[{k:r[k]for k in ['filter','exit_code','exactly_one_test_ran','timed_out']}for r in receipt['cases']],
        'lab_rows':len(table),'finite_lab_rows':sum(r['finite']for r in table.values()),
        'max_anchor_error_m':max(r['max_anchor_error_m']for r in table.values()),
        'max_limit_excess_rad':max(r['max_limit_excess_rad']for r in table.values()),
        'baseline_high_speed_anchor_m':table['ejection_high','baseline']['max_anchor_error_m'],
        'anatomical_high_speed_anchor_m':table['ejection_high','biomechanical']['max_anchor_error_m']}
for key,candidate in tables['stage_c'].items():
    rows={label:{field:table[key][field]for field in ENDPOINTS}for label,table in tables.items()}
    directions={}
    for reference in ['old3732','new9a','stage_a','stage_b']:
        original=tables[reference][key]
        directions[reference]={'sleeping_bodies_decreased':candidate['sleeping_bodies']<original['sleeping_bodies'],
            'resting_ragdolls_decreased':candidate['resting_ragdolls']<original['resting_ragdolls'],
            'peak_angular_increased':candidate['peak_angular_radps']>original['peak_angular_radps'],
            'final_linear_increased':candidate['final_max_speed_mps']>original['final_max_speed_mps'],
            'final_angular_increased':candidate['final_max_angular_radps']>original['final_max_angular_radps']}
    endpoint_rows.append({'scenario':key[0],'mode':key[1],'actual_endpoints':rows,
                          'direction_flags_for_review_not_new_acceptance_thresholds':directions})
baseline=[r for r in comparisons['stage_b_vs_stage_c']if r['mode']=='baseline'];assert len(baseline)==9
tests_pass=all(r['exit_code']==0 and r['exactly_one_test_ran']and not r['timed_out']for r in receipts['stage_c']['cases'])
result={'scope':'Body registration only; all original assertions and typed non-timing fields including every baseline and adverse endpoint',
    'excluded_only_from_lab_comparison':['headless_wall_ms'],'pins':pins,'summary':summary,'comparisons':comparisons,
    'baseline_b_to_c':{'rows':9,'exact_rows':sum(r['all_non_timing_fields_equal']for r in baseline),
                       'changed_rows':[r for r in baseline if not r['all_non_timing_fields_equal']],
                       'baseline_bitidentity_was_not_promised':True},
    'endpoint_and_awake_angular_review':endpoint_rows,'all4_unmodified_assertions_passed':tests_pass,
    'complete_physics_qualification_pending_review':True,'native_gpu_or_performance_claim':False,'engine03_complete':False}
(OUT/'stage-c/ASSESSMENT.json').write_text(json.dumps(result,indent=2)+'\n')
print(json.dumps({'summary':summary,'baseline_exact_rows':result['baseline_b_to_c']['exact_rows'],
                  'all4_unmodified_assertions_passed':tests_pass,'complete_qualification_pending_review':True},indent=2))
