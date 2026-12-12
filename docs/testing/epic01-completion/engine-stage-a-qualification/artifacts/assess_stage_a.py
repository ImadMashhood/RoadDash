"""Compare every original/candidate non-timing lab field; no tolerance or pass override."""
from pathlib import Path
import hashlib, json, struct

OUT=Path(__file__).resolve().parent
CASES={'old3732':'009-old3732-original-physical-release','new9a':'010-new9a-original-physical-release',
       'stage_a':'012-new9a-stage-a-physical-release'}
F64={'initial_mechanical_energy_j','peak_mechanical_energy_j','headless_wall_ms'}
def typed(value,field):
    if isinstance(value,float):
        return struct.pack('<d'if field in F64 else'<f',value).hex()
    return value
def sha(path):return hashlib.sha256(path.read_bytes()).hexdigest()
rows={};receipts={};pins={}
for label,attempt in CASES.items():
    folder=OUT/'checks'/attempt
    receipts[label]=json.loads((folder/'execution.json').read_text())
    raw=folder/'ragdoll-lab.json'
    data=json.loads(raw.read_text());rows[label]={(r['scenario'],r['mode']):r for r in data}
    pins[label]={'execution_sha256':sha(folder/'execution.json'),'raw_lab_sha256':sha(raw),
                 'source_before':receipts[label]['source_manifest_sha256_before'],
                 'source_after':receipts[label]['source_manifest_sha256_after']}
assert rows['old3732'].keys()==rows['new9a'].keys()==rows['stage_a'].keys()
comparisons={}
for reference in ['old3732','new9a']:
    output=[]
    for key,candidate in rows['stage_a'].items():
        original=rows[reference][key]
        assert original.keys()==candidate.keys()
        differences={field:{'reference':original[field],'stage_a':candidate[field],
                            'typed_reference':typed(original[field],field),'typed_stage_a':typed(candidate[field],field)}
                     for field in candidate if field!='headless_wall_ms'and typed(original[field],field)!=typed(candidate[field],field)}
        output.append({'scenario':key[0],'mode':key[1],'all_non_timing_fields_equal':not differences,'differences':differences})
    comparisons[reference+'_vs_stage_a']=output
summary={}
for label,table in rows.items():
    receipt=receipts[label]
    summary[label]={'source_unchanged':receipt['source_unchanged'],'binary_unchanged':receipt['binary_unchanged'],
        'original_tests':[{k:r[k]for k in ['filter','exit_code','exactly_one_test_ran','timed_out']}for r in receipt['cases']],
        'finite_lab_rows':sum(r['finite']for r in table.values()),'lab_rows':len(table),
        'max_anchor_error_m':max(r['max_anchor_error_m']for r in table.values()),
        'max_limit_excess_rad':max(r['max_limit_excess_rad']for r in table.values()),
        'baseline_high_speed_anchor_m':table['ejection_high','baseline']['max_anchor_error_m'],
        'anatomical_high_speed_anchor_m':table['ejection_high','biomechanical']['max_anchor_error_m']}
result={'scope':'StageA original assertions + every non-timing typed lab field, including all baseline rows',
        'excluded_only_from_lab_comparison':['headless_wall_ms'],'pins':pins,'summary':summary,
        'comparisons':comparisons,'native_gpu_or_performance_claim':False,'engine03_complete':False}
(OUT/'stage-a/ASSESSMENT.json').write_text(json.dumps(result,indent=2)+'\n')
print(json.dumps(summary,indent=2))
