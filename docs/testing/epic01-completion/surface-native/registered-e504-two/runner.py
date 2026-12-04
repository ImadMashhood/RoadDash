#!/usr/bin/env python3
"""Exactly two original authored surface cases; explicit root native ownership."""
import datetime,hashlib,json,math,os,re,signal,struct,subprocess,time
from pathlib import Path
ROOT=Path('/home/imad/Documents/ChatGPT/RoadRash/output/testing/epic01-native-1f80ac00')
BINARY=ROOT/'road-dash';SOURCE='247f6f327838860290efd09d99aef1fa27055bd3297708587633944c37af7049';BINARY_SHA='e50410304784ca4e60079c6bb53e668ef54ef14430bc952f395931cdfe7daf40';TAG='registered-e504-two';BOUND=170

def sha(p):
 h=hashlib.sha256()
 with p.open('rb')as f:
  for b in iter(lambda:f.read(1024*1024),b''):h.update(b)
 return h.hexdigest()
def snapshot():
 paths=[ROOT/p for p in('Cargo.toml','Cargo.lock','assets/models/motion.json','docs/third_party/ASSETS.csv','tools/run_racer_ai_checks.py')]
 paths +=[p for parent in('src','crates','vendor')for p in(ROOT/parent).rglob('*')if p.is_file()and(p.suffix in('.rs','.json','.wesl','.wgsl')or p.name=='Cargo.toml')]
 paths +=[p for p in(ROOT/'content').rglob('*')if p.is_file()]
 files={str(p.relative_to(ROOT)):sha(p)for p in sorted(set(paths))}
 return files,hashlib.sha256(json.dumps(files,sort_keys=True).encode()).hexdigest()
def ref(p):return{'path':str(p.resolve()),'bytes':p.stat().st_size,'sha256':sha(p)}
def cleanup(child):
 if child is None:return
 try:os.killpg(child.pid,signal.SIGTERM)
 except ProcessLookupError:child.wait();return
 until=time.monotonic()+3
 while time.monotonic()<until:
  child.poll()
  try:os.killpg(child.pid,0)
  except ProcessLookupError:break
  time.sleep(.1)
 try:os.killpg(child.pid,signal.SIGKILL)
 except ProcessLookupError:pass
 child.wait(timeout=3)
def finite(x):
 if type(x)is float:return math.isfinite(x)
 if isinstance(x,list):return all(finite(v)for v in x)
 if isinstance(x,dict):return all(finite(v)for v in x.values())
 return True
def main():
 files,source=snapshot();binary=sha(BINARY);wrapper=sha(Path(__file__));driver=ROOT/'tools/run_sand_checks.py';driver_sha=sha(driver)
 if source!=SOURCE or binary!=BINARY_SHA or len(files)!=1188:raise ValueError('frozen source/binary/count mismatch before launch')
 out=ROOT/'docs/testing/epic01-completion/surface-native'/TAG
 out.mkdir(parents=True,exist_ok=False)
 (out/'source-files.json').write_text(json.dumps(files,sort_keys=True,indent=2)+'\n')
 record={'source_commit':'1f80ac00','source_manifest_sha256':source,'source_file_count':len(files),'binary':str(BINARY),'binary_sha256':binary,'runner':ref(Path(__file__)),'original_validator':ref(driver),'predeclared_order':['hills','metro'],'whole_sequence_wall_bound':BOUND,'runs':[],'passed':False,'failures':[],'started_utc':datetime.datetime.now(datetime.timezone.utc).isoformat(),'limits':'Original authored route0 road/offroad two-case survey per map. Complete original surface validator preserved; no every-branch rendered edge claim, human feel, steep-sand reverse, hardware/performance or SURF01/03 closure.'}
 def persist():(out/'matrix.json').write_text(json.dumps(record,indent=2,allow_nan=False)+'\n')
 def stop(n,_):record['wrapper_signal']=n;raise KeyboardInterrupt
 def fence():return{'source':snapshot()[1],'binary':sha(BINARY),'wrapper':sha(Path(__file__)),'original_validator':sha(driver)}
 def valid(f):return f=={'source':SOURCE,'binary':BINARY_SHA,'wrapper':wrapper,'original_validator':driver_sha}
 signal.signal(signal.SIGTERM,stop);signal.signal(signal.SIGINT,stop)
 started=time.monotonic();persist()
 try:
  for track in('hills','metro'):
   run={'track':track,'failures':[]};record['runs'].append(run);run['before']=fence()
   if not valid(run['before']):run['failures'].append('before fence mismatch');break
   folder=out/track;(folder/'screenshots').mkdir(parents=True,exist_ok=False)
   env={k:v for k,v in os.environ.items()if not k.startswith('ROADDASH_')}
   env.update(ROADDASH_TRACK=track,ROADDASH_SMOKE_ROUTE='0',ROADDASH_VEHICLE='dynamic',ROADDASH_VERIFY_HILLS_RESCUE='0',ROADDASH_SETTINGS=str(folder/'settings.json'),ROADDASH_SAVE_DIR=str(folder/'save'),ROADDASH_LOG_DIR=str(folder/'performance'),ROADDASH_DHT='0',ROADDASH_UPNP='0',RUST_LOG='warn,bevy_render::renderer=info')
   command=[str(BINARY),'--surface-survey'];run.update(command=command,cwd=str(folder),raw_directory=str(folder),overrides={k:v for k,v in env.items()if k.startswith('ROADDASH_')});child=None;start=time.monotonic();persist();print('SURFACE_START',track,flush=True)
   try:
    with(folder/'native.txt').open('w')as f:
     child=subprocess.Popen(command,cwd=folder,env=env,stdout=f,stderr=subprocess.STDOUT,start_new_session=True);run['owned_session_pgid']=child.pid
     while child.poll()is None:
      if time.monotonic()-started>BOUND-6:raise subprocess.TimeoutExpired(command,BOUND)
      time.sleep(.25)
     run['native_exit']=child.returncode
   except(KeyboardInterrupt,subprocess.TimeoutExpired,OSError)as e:run['failures'].append(type(e).__name__+':'+str(e))
   finally:cleanup(child);run['wall_seconds_functional_only']=time.monotonic()-start;run['after']=fence()
   if not valid(run['after']):run['failures'].append('after fence mismatch')
   try:
    path=folder/'screenshots/surface-survey.json';data=json.loads(path.read_text());text=(folder/'native.txt').read_text(errors='replace')
    run['original_measurements']=data;run['original_validator_passed']=(run.get('native_exit')==0 and isinstance(data,list)and len(data)==2 and all(row['grounded']==[True,True]and row['speed_mps']>2 for row in data))
    if track=='hills':run['original_validator_passed']&=data[0]['surface']=='asphalt'and data[1]['surface']=='sand'
    else:run['original_validator_passed']&=data[0]['surface']=='asphalt'and data[1]['surface']!='sand'
    if not run['original_validator_passed']:run['failures'].append('original surface validator rejected')
    run['runtime_errors']=[line for line in text.splitlines()if re.search(r'\bERROR\b|panicked at|Shader compilation error',line)]
    if run['runtime_errors']:run['failures'].append('runtime error')
    if not finite(data):run['failures'].append('nonfinite report')
    run['captures']=[]
    for i in(0,1):
     image=folder/f'screenshots/surface-{i}.png'
     with image.open('rb')as f:h=f.read(24)
     if h[:8]!=b'\x89PNG\r\n\x1a\n'or h[12:16]!=b'IHDR':raise ValueError('invalid PNG'+str(image))
     width,height=struct.unpack('>II',h[16:24]);run['captures'].append(dict(ref(image),width=width,height=height))
     if not width or not height:run['failures'].append('zero PNG dimensions')
    run['raw_references']=[ref(path),ref(folder/'native.txt')]
   except(OSError,ValueError,TypeError,KeyError,IndexError)as e:run['failures'].append('invalid original evidence:'+str(e))
   run['passed']=not run['failures'];persist();print('SURFACE_END',track,run['passed'],flush=True)
   if not run['passed']:break
 except(KeyboardInterrupt,OSError,ValueError)as e:record['failures'].append(type(e).__name__+':'+str(e))
 finally:
  record['final_fence']=fence()
  if not valid(record['final_fence']):record['failures'].append('final fence mismatch')
  record['finished_utc']=datetime.datetime.now(datetime.timezone.utc).isoformat();record['passed']=not record['failures']and len(record['runs'])==2 and all(x.get('passed')is True for x in record['runs']);persist()
 print('SURFACE_MATRIX',out/'matrix.json',record['passed'],flush=True);return 0 if record['passed']else 1
if __name__=='__main__':raise SystemExit(main())
