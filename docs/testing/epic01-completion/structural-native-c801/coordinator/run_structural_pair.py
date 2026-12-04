#!/usr/bin/env python3
"""Original c801 Metro then Valley structural surveys only. No launch by default."""
import argparse,datetime,hashlib,json,os,re,runpy,signal,subprocess,time
from pathlib import Path
from PIL import Image
F=Path('/home/imad/Documents/ChatGPT/RoadRash/output/testing/epic01-native-source-c8010d9b');ROOT=F.parents[2]
OUT=ROOT/'output/testing/epic01-c801-structural-pair-attempt01'
SOURCE='c8010d9b0e06517afce1d8d962d2f6f3990929e06089236ee02f284ffafbb557';BINARY='d49faff1e5c7c28030165cd0ee9d4c7f9cfb5a049f68a927732ecd67595daf65'
H=F/'docs/testing/epic01-completion/scripts/run_recovery_acceptance.py';HELPER='f1a17fe6bea70b138f5609b2595b66f302ec648089a3f627c37140c9fcf71489'
A=F/'docs/testing/epic01-completion/completion-corrections-standing-skin-local-binary.json';C=F/'docs/testing/epic01-completion/completion-corrections-attempt13-phase2/checks.json'
PINS={'src/world_gen/metropolis/survey.rs':'4dcea6a9814545fb9cfe52ad1f890eaec8914bed82a4eba22d49207ba2fc3118','src/world_gen/survey.rs':'b90452e8157f86efcd2141ae6213cc432a62e50940a74cff0bd8da2fce691685'}
def sha(p):
 with p.open('rb') as s:return hashlib.file_digest(s,'sha256').hexdigest()
def save(p,v):p.write_text(json.dumps(v,indent=2)+'\n')
def main():
 parser=argparse.ArgumentParser(description=__doc__);parser.add_argument('--execute',action='store_true');args=parser.parse_args();assert sha(H)==HELPER
 helper=runpy.run_path(str(H),run_name='original_fence_cleanup_only');a=json.loads(A.read_text());c=json.loads(C.read_text());selfsha=sha(Path(__file__).resolve())
 def fence():
  files,s=helper['source_snapshot']();assert s==SOURCE==a['source_manifest_sha256']==c['source_manifest_sha256'] and files==c['source_files'];assert sha(F/'road-dash')==BINARY==a['binary_sha256'] and sha(H)==HELPER and sha(Path(__file__).resolve())==selfsha and all(sha(F/n)==h for n,h in PINS.items());return {'source_manifest_sha256':s,'source_file_count':len(files),'binary_sha256':BINARY,'coordinator_sha256':selfsha,'original_helper_sha256':HELPER,'original_survey_source_sha256':PINS}
 cases=[]
 for track,flag in [('metro','--metro-survey'),('valley','--world-survey')]:
  raw=F/'output/testing'/f'epic01-current-c801-structural-{track}-attempt01';assert not raw.exists();cases.append({'track':track,'command':[str(F/'road-dash'),flag],'cwd':str(raw),'overrides':dict(ROADDASH_TRACK=track,ROADDASH_QUALITY='high',ROADDASH_RACE_SEED='25',ROADDASH_VEHICLE='dynamic',ROADDASH_DHT='0',ROADDASH_UPNP='0',ROADDASH_SURVEY_CAPTURE='1',ROADDASH_SAVE_DIR=str(raw/'save'),ROADDASH_SETTINGS=str(raw/'settings.json'),ROADDASH_LOG_DIR=str(raw/'performance')),'status':'UNRUN','watchdog_seconds':600})
 record={'preparation_only':not args.execute,'initial_fence':fence(),'attestation_sha256':sha(A),'build_receipt_sha256':sha(C),'cases':cases,'scope':'ONLY original Metro then Valley structural surveys. Source-native schedules/assertions/16.7ms threshold unchanged. Preserve original native exit and cost flags separately. No retries or quietperformance/hardware/human approval.','inherited_roaddash':'all removed before exact planned overrides','capture_counts_expected':{'metro':14,'valley':29}}
 print(json.dumps(record,indent=2),flush=True)
 if not args.execute:return 0
 assert not OUT.exists();OUT.mkdir(parents=True);save(OUT/'execution.json',record)
 for case in cases:
  raw=Path(case['cwd']);raw.mkdir(parents=True,exist_ok=False);(raw/'screenshots').mkdir();case.update(status='running',started_utc=datetime.datetime.now(datetime.timezone.utc).isoformat(),before=fence());save(OUT/'execution.json',record);env={k:v for k,v in os.environ.items() if not k.startswith('ROADDASH_')};env.update(case['overrides']);env['RUST_LOG']='warn,bevy_render::renderer=info';child=None;previous={};started=time.monotonic()
  def interrupt(sig,_):case['interruption_signal']=sig;raise KeyboardInterrupt
  try:
   for sig in (signal.SIGINT,signal.SIGTERM):previous[sig]=signal.signal(sig,interrupt)
   with (raw/'native.txt').open('w') as log:
    child=subprocess.Popen(case['command'],cwd=raw,env=env,stdout=log,stderr=subprocess.STDOUT,start_new_session=True);case['child_pid']=case['owned_process_group']=child.pid;save(OUT/'execution.json',record);print('STRUCTURAL_START',case['track'],child.pid,flush=True);progress=time.monotonic()+20
    while child.poll() is None:
     if time.monotonic()-started>=600:case['watchdog_reached']=True;break
     if time.monotonic()>=progress:print('STRUCTURAL_PROGRESS',case['track'],round(time.monotonic()-started),flush=True);progress=time.monotonic()+20
     time.sleep(.2)
  except KeyboardInterrupt:case['interrupted']=True
  except Exception as error:case['launcher_error']=repr(error)
  finally:
   for sig in previous:signal.signal(sig,signal.SIG_IGN)
   if child is not None:case['cleanup']=helper['cleanup_owned_group'](child);case['native_exit_code']=child.returncode
   for sig,handler in previous.items():signal.signal(sig,handler)
  failures=[]
  for name in ['watchdog_reached','interrupted','launcher_error']:
   if case.get(name):failures.append(name)
  if case.get('cleanup',{}).get('group_still_present'):failures.append('owned_group_not_quiescent')
  text=(raw/'native.txt').read_text(errors='replace');case['runtime_errors']=[l for l in text.splitlines() if re.search(r'\bERROR\b|panicked at|Shader compilation error',l)];case['actual_adapter_log_lines']=[l for l in text.splitlines() if 'AdapterInfo' in l]
  if case['runtime_errors']:failures.append('runtime_error_or_panic')
  expected=({f'metro-{i:02}.png' for i in range(14)} if case['track']=='metro' else {f'world-S{i:02}.png' for i in range(1,16)}|{'world-city-benchmark.png','world-city-road-height.png'}|{f'world-rider-pose-{i}.png' for i in range(9)}|{f'roadside-{s}.png' for s in ['farm_pickup','city_transit','hill_picnic']})
  try:
   reports={p.name:json.loads(p.read_text()) for p in (raw/'screenshots').glob('*.json')};case['original_json_reports']=reports
   if case['track']=='metro':
    assert 'metro-survey.json' in reports and 'metro-performance.json' in reports;cost=reports['metro-performance.json'];case['census_report']='metro-survey.json'
   else:
    assert 'world-survey.json' in reports;cost=reports['world-survey.json'];assert cost['sections_captured']==15;case['census_report']='world-survey.json'
   case['original_p95_target_ms']=cost['p95_target_ms'];case['original_p95_target_met']=cost['p95_target_met'];assert cost['p95_target_ms']==16.7 and isinstance(cost['p95_target_met'],bool);case['original_cost_report']=cost
   actual={p.name for p in (raw/'screenshots').glob('*.png')}
   if actual!=expected:failures.append('original_capture_set_missing_or_extra')
   case['decoded_pngs']=[]
   for p in sorted((raw/'screenshots').glob('*.png')):
    image=Image.open(p);image.load();assert image.format=='PNG';case['decoded_pngs'].append({'path':str(p),'bytes':p.stat().st_size,'sha256':sha(p),'dimensions':list(image.size),'visual_approval':False})
  except Exception as error:case['report_or_capture_error']=repr(error);failures.append('original_report_or_capture_invalid')
  try:case['after']=fence()
  except Exception as error:case['after_fence_error']=repr(error);failures.append('source_binary_runner_fence_mismatch')
  # An original Valley benchmark-only exit1 is retained as whole FAIL, not a fatal geometry failure.
  benchmark_only=(case['track']=='valley' and case.get('native_exit_code')==1 and case.get('original_p95_target_met') is False and not failures and 'World survey: 15 sections' in text)
  if case.get('native_exit_code')!=0 and not benchmark_only:failures.append('native_nonzero_structural_or_unknown_failure')
  case.update(functional_geometry_reports_complete=not failures,p95_cost_flag=case.get('original_p95_target_met'),benchmark_only_original_exit1=benchmark_only,fatal_failures=failures,status='FAIL_ORIGINAL_BENCHMARK' if benchmark_only else 'FAIL_FATAL' if failures else 'PASS_NATIVE_COST_TARGET_MISSED' if case.get('original_p95_target_met') is False else 'PASS_NATIVE_AND_REPORTED_TARGET',finished_utc=datetime.datetime.now(datetime.timezone.utc).isoformat());case['raw_manifest']=[{'path':str(p.relative_to(raw)),'sha256':sha(p),'bytes':p.stat().st_size} for p in sorted(raw.rglob('*')) if p.is_file()];save(OUT/'execution.json',record);print('STRUCTURAL_END',case['track'],case['status'],failures,flush=True)
  if failures:record['status']='fatal_failure_later_UNRUN';save(OUT/'execution.json',record);return 1
 record['status']='both_original_cases_complete';record['all_original_native_exits_zero']=all(c['native_exit_code']==0 for c in cases);record['all_reported_p95_targets_met']=all(c['original_p95_target_met'] for c in cases);record['finished_utc']=datetime.datetime.now(datetime.timezone.utc).isoformat();save(OUT/'execution.json',record);return int(not record['all_original_native_exits_zero'])
if __name__=='__main__':raise SystemExit(main())
