"""Already calibrated current SDK: exact Cargo-declared externs, read-only ROOT access."""
from pathlib import Path
import json,os,shutil,struct,subprocess,time
import run_physical_qualification as h

OUT=Path(__file__).resolve().parent;ROOT=OUT.parents[2];REF=OUT/'current-main-sdk-reference'
assert json.loads((REF/'CALIBRATION_STATUS.json').read_text())['status']=='QUALIFIED_SELECTED_LAB_SDK_REFERENCE_ONLY'
binding=json.loads((REF/'ARTIFACT_BINDING.json').read_text());lib=Path(binding['root_rlib'])
assert h.digest(lib)==binding['root_rlib_sha256']
folder=REF/'backend-order';folder.mkdir(exist_ok=False);(folder/'tmp').mkdir()
source=OUT/'current_main_backend_probe.rs';shutil.copyfile(source,folder/'probe-source.rs');shutil.copyfile(__file__,folder/'runner.py')
libraries={'road_dash':lib};metadata={}
for name in ['bevy','bevy_rapier3d','serde_json']:
    expected=next(v[3]for v in binding['library_metadata']['deps']if v[1]==name)
    matches=[]
    for marker in(ROOT/'target/release/.fingerprint').glob(name+'-*/lib-'+name):
        try:value=int.from_bytes(bytes.fromhex(marker.read_text().strip()),'little')
        except ValueError:continue
        suffix=marker.parent.name[len(name)+1:]
        candidate=ROOT/'target/release/deps'/('lib'+name+'-'+suffix+'.rlib')
        if value==expected and candidate.exists():matches.append((marker,candidate))
    assert matches,(name,'no actual declared dependency fingerprint available')
    hashes={h.digest(v[1])for v in matches}
    assert len(hashes)==1,(name,'ambiguous nonidentical actual dependency artifacts')
    marker,path=matches[0];libraries[name]=path
    metadata[name]={'declared_dependency_fingerprint_u64':expected,'matching_marker':str(marker),
                    'actual_library':str(path),'actual_sha256':h.digest(path),'all_matching_libraries':[str(v[1])for v in matches]}
command=['rustup','run','1.97.1','rustc','--edition=2021',str(source),'--crate-name','actual_main_backend',
         '-C','opt-level=3','-C','codegen-units=1','-L','dependency='+str(ROOT/'target/release/deps')]
for name,path in libraries.items():command+=['--extern',name+'='+str(path)]
binary=folder/'probe';command+=['-o',str(binary)]
env={k:v for k,v in os.environ.items()if not k.startswith('ROADDASH_')and k!='CARGO_TARGET_DIR'}
env.update(ROADDASH_FIXED_EXECUTOR='single',BEVY_ASSET_ROOT=str(ROOT/'output/testing/epic01-camera-jump-profile-v3-candidate-attempt01/checkout'),TMPDIR=str(folder/'tmp'))
record={'status':'compiling','scope':'Current selected lab SDK only; exact18 D0 calibration already passed, no whole-game equality',
        'compile_command':command,'source_sha256':h.digest(source),'root_rlib_sha256':h.digest(lib),
        'dependency_binding':metadata,'root_Cargo':False,'root_target_writes':False}
h.write(folder/'execution.json',record);start=time.monotonic()
with(folder/'rustc.txt').open('w')as log:result=subprocess.run(command,cwd=folder,env=env,stdout=log,stderr=subprocess.STDOUT,timeout=300)
record.update(compile_exit_code=result.returncode,compile_wall_seconds=time.monotonic()-start)
h.write(folder/'execution.json',record)
if result.returncode:raise SystemExit('Current SDK probe compile failed, retained; no inferred reference')
record['probe_binary_sha256']=h.digest(binary);report=folder/'actual-main-first-backend.json'
print('actual calibrated main SDK backend phase capture',flush=True)
record['run']=h.run([str(binary),str(report)],folder,env,folder/'probe.txt',180)
record['libraries_unchanged']=all(h.digest(v)==(binding['root_rlib_sha256']if k=='road_dash'else metadata[k]['actual_sha256'])for k,v in libraries.items())
record['report_sha256']=h.digest(report)if report.exists()else None
comparisons=[]
if report.exists():
    rows=json.loads(report.read_text())['modes'];lab=json.loads((REF/'lab-calibration/actual-current-sdk-lab.json').read_text())
    for row in rows:
        original=next(v for v in lab if v['scenario']=='ejection_high'and v['mode']==row['mode'])
        a=struct.pack('<f',row['max_anchor_error_m']).hex();b=struct.pack('<f',original['max_anchor_error_m']).hex()
        comparisons.append({'mode':row['mode'],'probe_peak_f32bits':a,'calibrated_lab_f32bits':b,'exact':a==b})
record['original_peak_checks']=comparisons
record['status']='OBSERVED_CALIBRATED_MAIN_LAB_REFERENCE'if record['run']['exit_code']==0 and record['libraries_unchanged']and len(comparisons)==2 and all(v['exact']for v in comparisons)else'UNKNOWN_DO_NOT_TRANSFER_REFERENCE'
record['native_gpu_or_performance_claim']=False;h.write(folder/'execution.json',record)
print(json.dumps({'status':record['status'],'libraries_unchanged':record['libraries_unchanged'],'peak_checks':comparisons}),flush=True)
