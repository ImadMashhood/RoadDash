#!/usr/bin/env python3
"""Only original c801 City then Valley LOD survey. Preparation is default."""
import argparse,datetime,hashlib,json,os,re,runpy,signal,subprocess,time
from pathlib import Path
from PIL import Image
F=Path('/home/imad/Documents/ChatGPT/RoadRash/output/testing/epic01-native-source-c8010d9b')
ROOT=F.parents[2]
OUT=ROOT/'output/testing/epic01-c801-lod-pair-attempt01'
SOURCE='c8010d9b0e06517afce1d8d962d2f6f3990929e06089236ee02f284ffafbb557'
BINARY='d49faff1e5c7c28030165cd0ee9d4c7f9cfb5a049f68a927732ecd67595daf65'
HELPER='f1a17fe6bea70b138f5609b2595b66f302ec648089a3f627c37140c9fcf71489'
LOD='053c7fac15b826128fc06ec684a07386f6ade3213effa4b6607c53eb77f2b74d'
H=F/'docs/testing/epic01-completion/scripts/run_recovery_acceptance.py'
A=F/'docs/testing/epic01-completion/completion-corrections-standing-skin-local-binary.json'
C=F/'docs/testing/epic01-completion/completion-corrections-attempt13-phase2/checks.json'
def sha(p):
 with p.open('rb') as s:return hashlib.file_digest(s,'sha256').hexdigest()
def save(p,x):p.write_text(json.dumps(x,indent=2)+'\n')
def main():
 parser=argparse.ArgumentParser(description=__doc__);parser.add_argument('--execute',action='store_true');args=parser.parse_args()
 assert sha(H)==HELPER and sha(F/'src/world_gen/lod_survey.rs')==LOD
 helper=runpy.run_path(str(H),run_name='source_and_cleanup_only');a=json.loads(A.read_text());c=json.loads(C.read_text());selfsha=sha(Path(__file__).resolve())
 def fence():
  files,s=helper['source_snapshot']()
  assert s==SOURCE==a['source_manifest_sha256']==c['source_manifest_sha256'] and files==c['source_files']
  assert sha(F/'road-dash')==BINARY==a['binary_sha256'] and sha(H)==HELPER and sha(F/'src/world_gen/lod_survey.rs')==LOD and sha(Path(__file__).resolve())==selfsha
  return {'source_manifest_sha256':s,'source_file_count':len(files),'binary_sha256':BINARY,'coordinator_sha256':selfsha,'helper_sha256':HELPER,'original_lod_source_sha256':LOD}
 initial=fence();cases=[]
 for track in ['city','valley']:
  raw=F/'output/testing'/f'epic01-current-c801-lod-{track}-attempt01';assert not raw.exists()
  overrides=dict(ROADDASH_TRACK=track,ROADDASH_QUALITY='high',ROADDASH_RACE_SEED='25',ROADDASH_VEHICLE='dynamic',ROADDASH_DHT='0',ROADDASH_UPNP='0',ROADDASH_SURVEY_CAPTURE='1',ROADDASH_SAVE_DIR=str(raw/'save'),ROADDASH_SETTINGS=str(raw/'settings.json'),ROADDASH_LOG_DIR=str(raw/'performance'))
  cases.append({'track':track,'command':[str(F/'road-dash'),'--lod-survey'],'cwd':str(raw),'overrides':overrides,'status':'UNRUN','watchdog_seconds':600})
 record={'preparation_only':not args.execute,'initial_fence':initial,'attestation_sha256':sha(A),'build_receipt_sha256':sha(C),'cases':cases,'order':['city','valley'],'no_source_Cargo_or_assertion_changes':True,'no_quiet_performance_or_visual_hardware_approval':True,'original_frame_target':1080,'expected_png_frames':list(range(90,991,90)),'scope':'Only original City/Valley LOD source/geometry functional controls. Failfast no retry. No structural survey authorization.'}
 print(json.dumps(record,indent=2),flush=True)
 if not args.execute:return 0
 assert not OUT.exists();OUT.mkdir(parents=True);save(OUT/'execution.json',record)
 for case in cases:
  raw=Path(case['cwd']);raw.mkdir(parents=True,exist_ok=False);(raw/'screenshots').mkdir();case.update(status='running',started_utc=datetime.datetime.now(datetime.timezone.utc).isoformat(),before=fence());save(OUT/'execution.json',record)
  env={k:v for k,v in os.environ.items() if not k.startswith('ROADDASH_')};env.update(case['overrides']);env['RUST_LOG']='warn,bevy_render::renderer=info';child=None;previous={};started=time.monotonic()
  def interrupt(sig,_):case['interruption_signal']=sig;raise KeyboardInterrupt
  try:
   for sig in (signal.SIGINT,signal.SIGTERM):previous[sig]=signal.signal(sig,interrupt)
   with (raw/'native.txt').open('w') as log:
    child=subprocess.Popen(case['command'],cwd=raw,env=env,stdout=log,stderr=subprocess.STDOUT,start_new_session=True);case['child_pid']=case['owned_process_group']=child.pid;save(OUT/'execution.json',record);print('LOD_START',case['track'],child.pid,flush=True);progress=time.monotonic()+20
    while child.poll() is None:
     if time.monotonic()-started>=600:case['watchdog_reached']=True;break
     if time.monotonic()>=progress:print('LOD_PROGRESS',case['track'],round(time.monotonic()-started),flush=True);progress=time.monotonic()+20
     time.sleep(.2)
  except KeyboardInterrupt:case['interrupted']=True
  except Exception as error:case['launcher_error']=repr(error)
  finally:
   for sig in previous:signal.signal(sig,signal.SIG_IGN)
   if child is not None:case['cleanup']=helper['cleanup_owned_group'](child);case['native_exit_code']=child.returncode
   for sig,handler in previous.items():signal.signal(sig,handler)
  failures=[]
  if case.get('native_exit_code')!=0:failures.append('native_nonzero_or_absent')
  if case.get('cleanup',{}).get('group_still_present'):failures.append('owned_group_not_quiescent')
  for field in ['watchdog_reached','interrupted','launcher_error']:
   if case.get(field):failures.append(field)
  log=(raw/'native.txt').read_text(errors='replace');case['runtime_errors']=[l for l in log.splitlines() if re.search(r'\bERROR\b|panicked at|Shader compilation error',l)];case['actual_adapter_log_lines']=[l for l in log.splitlines() if 'AdapterInfo' in l or 'adapter' in l.lower() and ('NVIDIA' in l or 'Vulkan' in l)]
  if case['runtime_errors']:failures.append('runtime_error_or_panic')
  if 'LOD survey passed:' not in log:failures.append('original_pass_marker_missing')
  directory=raw/'screenshots'/('lod-'+case['track'])
  try:
   report=json.loads((directory/'report.json').read_text());case['original_report']=report
   if report.get('map')!=case['track'] or report.get('render_frames')!=1080:failures.append('original_report_identity_or_frame_count')
   if not report.get('direct_crossfades',0)>0 or not report.get('max_cached_lods',49)<=48 or not report.get('max_city_transition_groups',9)<=8:failures.append('original_cache_transition_change_metrics')
   expected={f'{n:04}.png' for n in range(90,991,90)};actual={p.name for p in directory.glob('*.png')}
   if actual!=expected:failures.append('eleven_original_png_set_incomplete_or_extra')
   case['decoded_pngs']=[]
   for p in sorted(directory.glob('*.png')):
    image=Image.open(p);image.load();assert image.format=='PNG';case['decoded_pngs'].append({'path':str(p),'bytes':p.stat().st_size,'sha256':sha(p),'dimensions':list(image.size),'visual_approval':False})
  except Exception as error:case['result_parse_or_decode_error']=repr(error);failures.append('original_report_or_png_decode_invalid')
  try:case['after']=fence()
  except Exception as error:case['after_fence_error']=repr(error);failures.append('source_binary_runner_fence_mismatch')
  case.update(status='PASS' if not failures else 'FAIL',failures=failures,finished_utc=datetime.datetime.now(datetime.timezone.utc).isoformat());case['raw_manifest']=[{'path':str(p.relative_to(raw)),'sha256':sha(p),'bytes':p.stat().st_size} for p in sorted(raw.rglob('*')) if p.is_file()];save(OUT/'execution.json',record);print('LOD_END',case['track'],case['status'],failures,flush=True)
  if failures:record['status']='failed_later_case_UNRUN';save(OUT/'execution.json',record);return 1
 record['status']='both_original_cases_PASS';record['finished_utc']=datetime.datetime.now(datetime.timezone.utc).isoformat();save(OUT/'execution.json',record);return 0
if __name__=='__main__':raise SystemExit(main())
