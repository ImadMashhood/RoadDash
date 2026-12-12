"""Tiny rustc-only readonly original lab probe; never Cargo or compatibility patch."""
from pathlib import Path
import json, os, subprocess, time, shutil
import run_physical_qualification as helper

OUT=Path(__file__).resolve().parent
DEST=OUT/'original-peak-diagnosis-v2'
DEST.mkdir(exist_ok=False)
source=OUT/'original_peak_probe.rs'
for label in ['old3732','new9a']:
    folder=DEST/label
    folder.mkdir()
    shutil.copyfile(source,folder/'probe-source.rs')
    shutil.copyfile(__file__,folder/'runner.py')
    profile=OUT/label
    before=helper.manifest(profile)
    helper.write(folder/'source-before.json',before)
    deps=OUT/'targets'/label/'release/deps'
    libraries={}
    for name in ['road_dash','bevy','bevy_rapier3d','serde_json']:
        matches=list(deps.glob('lib'+name+'-*.rlib'))
        if len(matches)!=1:
            raise ValueError(f'ambiguous original rlib {label}/{name}: {matches}')
        libraries[name]=matches[0]
    command=['rustup','run','1.97.1','rustc','--edition=2021',str(source),
             '--crate-name','engine_original_peak','-C','opt-level=3',
             '-C','codegen-units=1','-C','target-cpu=x86-64','-L','dependency='+str(deps)]
    for name,path in libraries.items():
        command+=['--extern',name+'='+str(path)]
    binary=folder/'probe'
    command+=['-o',str(binary)]
    if label=='old3732':
        command+=['--cfg','engine_pair_17']
    record={'label':label,'scope':'read-only exact original fixture pose/joint probe; not native/render/performance',
            'source_sha256':helper.digest(source),'original_source_manifest_sha256':before['source_manifest_sha256'],
            'rlibs':{name:{'path':str(path),'sha256':helper.digest(path)}for name,path in libraries.items()},
            'compiler':subprocess.check_output(['rustup','run','1.97.1','rustc','--version'],text=True).strip(),
            'compile_command':command,'status':'compiling'}
    helper.write(folder/'execution.json',record)
    print('tiny original peak compile',label,flush=True)
    start=time.monotonic()
    with(folder/'rustc.txt').open('w')as log:
        result=subprocess.run(command,stdout=log,stderr=subprocess.STDOUT,timeout=300)
    record.update(compile_exit_code=result.returncode,compile_wall_seconds=time.monotonic()-start)
    helper.write(folder/'execution.json',record)
    if result.returncode:
        record['status']='compile_failure_retained'
        helper.write(folder/'execution.json',record)
        print(json.dumps(record),flush=True)
        break
    record['probe_binary_sha256']=helper.digest(binary)
    env={k:v for k,v in os.environ.items()if not k.startswith('ROADDASH_')}
    env.update(ROADDASH_FIXED_EXECUTOR='single',BEVY_ASSET_ROOT=str(profile))
    report=folder/'peak.json'
    record['run']=helper.run([str(binary),str(report)],profile,env,folder/'probe.txt',180)
    after=helper.manifest(profile)
    helper.write(folder/'source-after.json',after)
    record.update(source_unchanged=before==after,rlibs_unchanged=all(helper.digest(path)==record['rlibs'][name]['sha256']for name,path in libraries.items()),
                  report_sha256=helper.digest(report)if report.exists()else None,
                  status='observed'if record['run']['exit_code']==0 and before==after else'observation_failure_retained')
    helper.write(folder/'execution.json',record)
    print(json.dumps({k:record[k]for k in ['label','status','source_unchanged','rlibs_unchanged']}),flush=True)
