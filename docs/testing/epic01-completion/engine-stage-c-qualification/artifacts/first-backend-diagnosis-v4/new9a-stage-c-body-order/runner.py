"""Tiny phase-only actual-rlib diagnostic; no Cargo/native/compatibility repair."""
from pathlib import Path
import json, os, shutil, subprocess, time
import run_physical_qualification as h

OUT=Path(__file__).resolve().parent;DEST=OUT/'first-backend-diagnosis-v4'
DEST.mkdir(exist_ok=False);source=OUT/'first_backend_probe.rs'
for label in ['old3732','new9a','new9a-stage-a-simplex','new9a-stage-b-chart','new9a-stage-c-body-order']:
    folder=DEST/label;folder.mkdir();profile=OUT/label;target=OUT/'targets'/label
    shutil.copyfile(source,folder/'probe-source.rs');shutil.copyfile(__file__,folder/'runner.py')
    before=h.manifest(profile);h.write(folder/'source-before.json',before)
    libraries={};selection={}
    for name,package in [('road_dash','road-dash'),('bevy','bevy'),('bevy_rapier3d','bevy_rapier3d'),('serde_json','serde_json')]:
        markers=list((target/'release/.fingerprint').glob(package+'-*/lib-'+name))
        choices=[]
        for marker in markers:
            suffix=marker.parent.name[len(package)+1:]
            library=target/'release/deps'/('lib'+name+'-'+suffix+'.rlib')
            if library.exists():choices.append((marker.stat().st_mtime_ns,marker,library))
        assert choices,(label,name)
        choices.sort(key=lambda v:v[0]);latest=choices[-1]
        assert len(choices)==1 or choices[-1][0]!=choices[-2][0],(label,name,'ambiguous equal timestamp')
        libraries[name]=latest[2]
        selection[name]={'rule':'newest Cargo ordinary-library fingerprint marker, excluding test-lib markers; never selected by runtime result',
                         'marker':str(latest[1]),'marker_mtime_ns':latest[0],'library':str(latest[2]),
                         'all_candidate_libraries':[str(v[2])for v in choices]}
    command=['rustup','run','1.97.1','rustc','--edition=2021',str(source),'--crate-name','engine_first_backend',
             '-C','opt-level=3','-C','codegen-units=1','-C','target-cpu=x86-64',
             '-L','dependency='+str(target/'release/deps')]
    for name,path in libraries.items():command+=['--extern',name+'='+str(path)]
    binary=folder/'probe';command+=['-o',str(binary)]
    if label=='old3732':command+=['--cfg','engine_pair_17']
    record={'label':label,'scope':'external-only first completed backend phase snapshots; no physics writes; peak equivalence mustbechecked',
            'source_sha256':h.digest(source),'original_source_manifest_sha256':before['source_manifest_sha256'],
            'rlib_selection':selection,'rlibs':{k:{'path':str(v),'sha256':h.digest(v)}for k,v in libraries.items()},
            'compiler':subprocess.check_output(['rustup','run','1.97.1','rustc','--version'],text=True).strip(),
            'compile_command':command,'status':'compiling'}
    h.write(folder/'execution.json',record);print('first backend compile',label,flush=True);start=time.monotonic()
    with(folder/'rustc.txt').open('w')as log:result=subprocess.run(command,stdout=log,stderr=subprocess.STDOUT,timeout=300)
    record.update(compile_exit_code=result.returncode,compile_wall_seconds=time.monotonic()-start)
    if result.returncode:
        record['status']='compile_failure_retained';h.write(folder/'execution.json',record);print(label,'compile failure retained',flush=True);break
    record['probe_binary_sha256']=h.digest(binary)
    env={k:v for k,v in os.environ.items()if not k.startswith('ROADDASH_')}
    env.update(ROADDASH_FIXED_EXECUTOR='single',BEVY_ASSET_ROOT=str(profile));report=folder/'first-backend.json'
    record['run']=h.run([str(binary),str(report)],profile,env,folder/'probe.txt',180)
    after=h.manifest(profile);h.write(folder/'source-after.json',after)
    record.update(source_unchanged=before==after,rlibs_unchanged=all(h.digest(v)==record['rlibs'][k]['sha256']for k,v in libraries.items()),
                  report_sha256=h.digest(report)if report.exists()else None,
                  status='observed_requires_equivalence_check'if record['run']['exit_code']==0 and before==after else'observation_failure_retained')
    h.write(folder/'execution.json',record);print(json.dumps({k:record[k]for k in ['label','status','source_unchanged','rlibs_unchanged']}),flush=True)
