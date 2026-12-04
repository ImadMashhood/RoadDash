"""G: actual registration first, then separately labeled existing guarded-policy observations."""
from pathlib import Path
import json,os,subprocess,shutil,struct
import run_physical_qualification as h
import artifact_binding
O=Path(__file__).resolve().parent;LABEL='new9a-stage-g-main-policy';ROOT=O/LABEL;TARGET=O/'targets'/LABEL
libraries,binding,seal=artifact_binding.bind(O,LABEL)
lab=json.loads((O/'checks/030-new9a-stage-g-original-physical-release/ragdoll-lab.json').read_text())
for kind,source_name in [('backend-order','g_first_backend_probe.rs'),('guard-observations','g_guard_probe.rs')]:
 D=O/'stage-g-main-policy'/kind;D.mkdir(exist_ok=False);(D/'tmp').mkdir();before=h.manifest(ROOT);assert before['source_manifest_sha256']==seal['exact_source_manifest_sha256'];h.write(D/'source-before.json',before);h.write(D/'dependency-binding.json',binding)
 source=O/source_name;shutil.copyfile(source,D/'probe-source.rs');shutil.copyfile(__file__,D/'runner.py');shutil.copyfile(O/'artifact_binding.py',D/'artifact_binding.py')
 cmd=['rustup','run','1.97.1','rustc','--edition=2021',str(source),'--crate-name','g_'+kind.replace('-','_'),'-C','opt-level=3','-C','codegen-units=1','-C','target-cpu=x86-64','-L','dependency='+str(TARGET/'release/deps')]
 for name,p in libraries.items():cmd+=['--extern',name+'='+str(p)]
 cmd+=['-o',str(D/'probe')];env={k:v for k,v in os.environ.items()if not k.startswith('ROADDASH_')and k!='CARGO_TARGET_DIR'};env.update(ROADDASH_FIXED_EXECUTOR='single',BEVY_ASSET_ROOT=str(ROOT),TMPDIR=str(D/'tmp'))
 if kind=='guard-observations':env['ROADDASH_TRACE_BUFFER_CERTIFICATE']='1'
 record={'status':'compiling','scope':kind,'source_sha256':before['source_manifest_sha256'],'probe_source_sha256':h.digest(source),'effective_optional_trace':kind=='guard-observations','native_or_performance_claim':False};h.write(D/'execution.json',record)
 result=h.run(cmd,ROOT,env,D/'rustc.txt',300);record['compile']=result;h.write(D/'execution.json',record)
 if result['exit_code']==0:
  report=D/'first-backend.json';record['run']=h.run([str(D/'probe'),str(report)],ROOT,env,D/'probe.txt',180)
  if report.exists():
   rows=json.loads(report.read_text())['modes'];checks=[]
   for row in rows:
    expected=next(r for r in lab if r['scenario']=='ejection_high'and r['mode']==row['mode']);check={'mode':row['mode'],'900_update_peak_matches_original_G_f32bits':struct.pack('<f',expected['max_anchor_error_m'])==struct.pack('<f',row['max_anchor_error_m']),'actual_effective_backend_policies':sorted({b['backend_ccd']['effective_compatibility']for b in row['first_after_sync_before_simulation']['bodies']})}
    if kind=='guard-observations':check['actual_existing_coverage_delta']=row['coverage_delta']
    checks.append(check)
   record['checks']=checks;record['report_sha256']=h.digest(report)
 after=h.manifest(ROOT);h.write(D/'source-after.json',after);record.update(source_unchanged=before==after,binary_unchanged=h.digest(Path(seal['binary']))==seal['binary_sha256'],rlibs_unchanged=all(h.digest(p)==binding['rlibs'][name]['sha256']for name,p in libraries.items()))
 good=result['exit_code']==0 and record.get('run',{}).get('exit_code')==0 and all(x['900_update_peak_matches_original_G_f32bits']for x in record.get('checks',[]))and len(record.get('checks',[]))==2
 record['status']='observed_source_scoped_original_peaks_exact'if good and record['source_unchanged']and record['rlibs_unchanged']else'failure_or_different_observation_retained';h.write(D/'execution.json',record);print(json.dumps({'kind':kind,'status':record['status'],'checks':record.get('checks')}),flush=True)
 if record['status']!='observed_source_scoped_original_peaks_exact':break
