from pathlib import Path
import json,os,shutil,subprocess
import run_physical_qualification as h
O=Path(__file__).resolve().parent;D=O/'checks/027-new9a-stage-f-four-accepted-replay-shape-distance';D.mkdir(exist_ok=False);(D/'tmp').mkdir();ROOT=O/'new9a-stage-f-ccd-witness';prior=O/'checks/025-new9a-stage-f-external-activation';proof=json.loads((prior/'execution.json').read_text());assert proof['status']=='passive_window_witness_requires_replay'
binding=json.loads((prior/'dependency-binding.json').read_text());libraries={k:Path(v['path'])for k,v in binding['rlibs'].items()};assert all(h.digest(p)==binding['rlibs'][k]['sha256']for k,p in libraries.items());before=h.manifest(ROOT);h.write(D/'source-before.json',before);assert before['source_manifest_sha256']==proof['source_sha256']
source=O/'ccd_replay_probe.rs';shutil.copyfile(source,D/source.name);shutil.copyfile(__file__,D/'runner.py');cmd=['rustup','run','1.97.1','rustc','--edition=2021',str(source),'--crate-name','actual_ccd_replay','-C','opt-level=3','-C','codegen-units=1','-C','target-cpu=x86-64','-L','dependency='+str(O/'targets/new9a-stage-f-ccd-witness/release/deps')]
for name,p in libraries.items():cmd+=['--extern',name+'='+str(p)]
cmd+=['-o',str(D/'probe')];env={k:v for k,v in os.environ.items()if not k.startswith('ROADDASH_')and k!='CARGO_TARGET_DIR'};env['TMPDIR']=str(D/'tmp')
record={'status':'compiling','scope':'read-only four accepted anatomy results; exact original query first, independent full-shape queries outside physics','source_sha256':before['source_manifest_sha256'],'probe_source_sha256':h.digest(source),'libraries':binding['rlibs'],'cases':[],'native_performance_or_repair_claim':False};h.write(D/'execution.json',record)
r=h.run(cmd,ROOT,env,D/'rustc.txt',300);record['compile']=r;h.write(D/'execution.json',record)
if r['exit_code']==0:
 raw=prior/'high-anatomy-enabled.json.ccd.json';report=D/'four-accepted-replay.json';record['raw_capture_sha256']=h.digest(raw);record['cases'].append(h.run([str(D/'probe'),str(raw),str(report)],ROOT,env,D/'replay.txt',60))
 if report.exists():
  rows=json.loads(report.read_text())['accepted_results'];record['report_sha256']=h.digest(report);record['accepted_results']=len(rows);record['all_original_output_bits_reproduced']=all(x['exact_replay_output_bits_match']for x in rows)
after=h.manifest(ROOT);h.write(D/'source-after.json',after);record.update(source_unchanged=before==after,rlibs_unchanged=all(h.digest(p)==binding['rlibs'][k]['sha256']for k,p in libraries.items()));record['status']='replay_observed_requires_contract_review'if r['exit_code']==0 and record.get('accepted_results')==4 and record.get('all_original_output_bits_reproduced')and record['source_unchanged']and record['rlibs_unchanged']else'failure_or_incomplete_retained';h.write(D/'execution.json',record);print(json.dumps({k:record.get(k)for k in ['status','accepted_results','all_original_output_bits_reproduced','source_unchanged','rlibs_unchanged']}),flush=True)
