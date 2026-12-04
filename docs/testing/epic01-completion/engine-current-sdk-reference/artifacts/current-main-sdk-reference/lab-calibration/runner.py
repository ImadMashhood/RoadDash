"""Read-only actual ROOT rlib linkage; no ROOT Cargo or output path."""
from pathlib import Path
import hashlib,json,os,shutil,struct,subprocess,time
import run_physical_qualification as h

OUT=Path(__file__).resolve().parent;ROOT=OUT.parents[2]
REF=OUT/'current-main-sdk-reference'
status=json.loads((REF/'STATUS.json').read_text())
assert status['status']=='SELECTED_SOURCE_EQUIVALENT_PENDING_ACTUAL18LAB_CALIBRATION'
binding=json.loads((REF/'ARTIFACT_BINDING.json').read_text())
lib=Path(binding['root_rlib']);assert h.digest(lib)==binding['root_rlib_sha256']
folder=REF/'lab-calibration';folder.mkdir(exist_ok=False);(folder/'tmp').mkdir()
source=OUT/'current_main_lab_probe.rs';shutil.copyfile(source,folder/'probe-source.rs');shutil.copyfile(__file__,folder/'runner.py')
binary=folder/'probe'
command=['rustup','run','1.97.1','rustc','--edition=2021',str(source),'--crate-name','actual_main_sdk_lab',
         '-C','opt-level=3','-C','codegen-units=1','-L','dependency='+str(ROOT/'target/release/deps'),
         '--extern','road_dash='+str(lib),'-o',str(binary)]
env={k:v for k,v in os.environ.items()if not k.startswith('ROADDASH_')and k!='CARGO_TARGET_DIR'}
env.update(ROADDASH_FIXED_EXECUTOR='single',BEVY_ASSET_ROOT=str(ROOT/'output/testing/epic01-camera-jump-profile-v3-candidate-attempt01/checkout'),TMPDIR=str(folder/'tmp'))
record={'status':'compiling','compile_command':command,'root_rlib_sha256':h.digest(lib),
        'probe_source_sha256':h.digest(source),'root_target_writes':False,'root_Cargo':False,
        'transitive_dependencies':'resolved by rustc from the actual root rlib metadata, not guessed external crate versions'}
h.write(folder/'execution.json',record);start=time.monotonic()
with(folder/'rustc.txt').open('w')as log:
    result=subprocess.run(command,env=env,stdout=log,stderr=subprocess.STDOUT,timeout=300)
record.update(compile_exit_code=result.returncode,compile_wall_seconds=time.monotonic()-start)
h.write(folder/'execution.json',record)
if result.returncode:raise SystemExit('Reference compile failed; retained, not qualified')
report=folder/'actual-current-sdk-lab.json';record['probe_binary_sha256']=h.digest(binary)
print('actual current SDK eighteen-row calibration',flush=True)
record['run']=h.run([str(binary),str(report)],folder,env,folder/'lab.txt',180)
record['root_rlib_unchanged']=h.digest(lib)==record['root_rlib_sha256']
record['actual_report_sha256']=h.digest(report)if report.exists()else None
comparisons={};f64={'headless_wall_ms','initial_mechanical_energy_j','peak_mechanical_energy_j'}
def typed(v,k):return struct.pack('<d'if k in f64 else'<f',v).hex()if isinstance(v,float)else v
if report.exists():
    actual=json.loads(report.read_text());actual={(r['scenario'],r['mode']):r for r in actual}
    for name in ['ungated','gated']:
        path=ROOT/f'docs/testing/epic01-completion/physics/mounted-presentation-default-passivity/{name}.json'
        original=json.loads(path.read_text());original={(r['scenario'],r['mode']):r for r in original}
        rows=[]
        for key,value in actual.items():
            before=original.get(key);diff={}
            if before is None:diff['row_missing_in_D0']=True
            else:
                for field in sorted(set(before)|set(value)):
                    if field=='headless_wall_ms':continue
                    if field not in before or field not in value or typed(before[field],field)!=typed(value[field],field):
                        diff[field]={'D0':before.get(field),'actual_linked_reference':value.get(field)}
            rows.append({'scenario':key[0],'mode':key[1],'all_non_timing_fields_exact':not diff,'differences':diff})
        comparisons[name]={'D0_report_sha256':h.digest(path),'same18row_keys':len(actual)==len(original)==18 and actual.keys()==original.keys(),'rows':rows}
record['comparisons']=comparisons
passed=record['run']['exit_code']==0 and record['root_rlib_unchanged']and len(comparisons)==2 and all(c['same18row_keys']and all(r['all_non_timing_fields_exact']for r in c['rows'])for c in comparisons.values())
record['status']='QUALIFIED_SELECTED_LAB_SDK_REFERENCE_ONLY'if passed else'UNKNOWN_DO_NOT_USE_AS_MAIN_REFERENCE'
record['whole_game_native_gpu_or_performance_equivalence_claim']=False
h.write(folder/'execution.json',record)
h.write(REF/'CALIBRATION_STATUS.json',{'status':record['status'],'root_rlib_unchanged':record['root_rlib_unchanged'],
    'rows_exact_to_each_D0_report':{k:sum(r['all_non_timing_fields_exact']for r in v['rows'])for k,v in comparisons.items()},
    'excluded_only':['headless_wall_ms'],'root_target_writes':False,'root_Cargo_run':False})
print(json.dumps(json.loads((REF/'CALIBRATION_STATUS.json').read_text())),flush=True)
