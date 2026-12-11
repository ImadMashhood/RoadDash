import os,subprocess,json,hashlib,datetime,signal,time,runpy,shutil
from pathlib import Path
root=Path('/home/imad/Documents/ChatGPT/RoadRash');out=root/'docs/testing/epic01-completion/world/encounters-observer-v2';out.mkdir(parents=True,exist_ok=False);raw=root/'output/testing/epic01-encounters-observer-v2';raw.mkdir(exist_ok=False);captures=raw/'captures';binary=root/'output/testing/epic01-completion/observer-road-dash';helpers=runpy.run_path(str(root/'docs/testing/epic01-completion/scripts/run_native14.py'),run_name='world_source_import');files,source=helpers['source_snapshot'](root);sha=hashlib.sha256(binary.read_bytes()).hexdigest();assert source=='2219489a993f83c30d5040cf3cf4edbe742257539f37fc0ac705eb3b25156618';assert sha=='21e312bc7180e2b7909bb3c69ec1da1b5a503700aaaf7279b8b0ff6e71b70dcf'
env={k:v for k,v in os.environ.items() if not k.startswith('ROADDASH_')};overrides={'ROADDASH_ENCOUNTER_SURVEY':'1','ROADDASH_ENCOUNTER_SURVEY_OUT':str(captures),'ROADDASH_TRACK':'hills','ROADDASH_VEHICLE':'dynamic','ROADDASH_RACE_SEED':'25','ROADDASH_QUALITY':'high','ROADDASH_DHT':'0','ROADDASH_UPNP':'0','ROADDASH_SAVE_DIR':str(raw/'save'),'ROADDASH_SETTINGS':str(raw/'settings.json'),'ROADDASH_LOG_DIR':str(raw/'performance')};env.update(overrides)
r={'started_utc':datetime.datetime.now(datetime.timezone.utc).isoformat(),'runtime_source_receipt':'docs/testing/epic01-completion/observer-binary.json','verification_head':subprocess.check_output(['git','rev-parse','HEAD'],cwd=root,text=True).strip(),'source_manifest_sha256_before':source,'source_files':files,'binary':str(binary),'binary_sha256_before':sha,'overrides':overrides,'command':[str(binary),'--hills','--smoke-test'],'performance_claim':False,'camera_assisted_not_ordinary_traversal':True};signal_seen=None

def interrupted(number,_frame):
 global signal_seen
 signal_seen=number
 raise KeyboardInterrupt
signal.signal(signal.SIGTERM,interrupted);signal.signal(signal.SIGINT,interrupted)
p=None;start=time.monotonic();last=0
try:
 with (raw/'native.log').open('w') as log:
  p=subprocess.Popen(r['command'],cwd=raw,env=env,stdout=log,stderr=subprocess.STDOUT,start_new_session=True);r.update(child_pid=p.pid,owned_process_group=p.pid);print('WORLD_SURVEY_START',p.pid,flush=True)
  while p.poll() is None:
   elapsed=time.monotonic()-start
   if elapsed>960:raise subprocess.TimeoutExpired(r['command'],960)
   if elapsed-last>=15:
    last=elapsed;print('WORLD_SURVEY_PROGRESS captures',len(list(captures.glob('*.png'))),'elapsed_functional_seconds',round(elapsed),flush=True)
   time.sleep(.25)
  r['native_exit_code']=p.returncode
except (KeyboardInterrupt,subprocess.TimeoutExpired) as exc:
 r['interruption']=type(exc).__name__;r['wrapper_signal']=signal_seen
 if p is not None and p.poll() is None:
  os.killpg(p.pid,signal.SIGKILL);p.wait();r['native_exit_code']=p.returncode;r['owned_group_killed']=True
finally:
 r['source_manifest_sha256_after']=helpers['source_snapshot'](root)[1];r['binary_sha256_after']=hashlib.sha256(binary.read_bytes()).hexdigest();r['wall_seconds_functional_only']=time.monotonic()-start;r['captures_written']=len(list(captures.glob('*.png')));r['runtime_error_lines']=[l for l in (raw/'native.log').read_text(errors='replace').splitlines() if ' ERROR ' in l];r['raw_folder']=str(raw);r['finished_utc']=datetime.datetime.now(datetime.timezone.utc).isoformat()
 raw_manifest=[]
 for path in sorted(captures.glob('*')):
  if path.is_file():
   digest=hashlib.sha256()
   with path.open('rb') as stream:
    for block in iter(lambda:stream.read(1048576),b''):digest.update(block)
   raw_manifest.append({'path':str(path),'bytes':path.stat().st_size,'sha256':digest.hexdigest()})
 (out/'raw-manifest.json').write_text(json.dumps(raw_manifest,indent=2)+'\n')
 report=captures/'observer-report.json'
 if report.exists() and report.stat().st_size<10000000:shutil.copyfile(report,out/report.name)
 shutil.copyfile(raw/'native.log',out/'native.log');(out/'execution.json').write_text(json.dumps(r,indent=2)+'\n');print('WORLD_SURVEY_END',r['native_exit_code'],'captures',r['captures_written'],flush=True)
raise SystemExit(0 if r['native_exit_code']==0 else 1)
