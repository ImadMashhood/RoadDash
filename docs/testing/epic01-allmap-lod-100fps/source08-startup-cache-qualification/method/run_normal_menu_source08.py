"""Prepare/run exactly one normal Source08 menu boundary witness; explicit Root lease required."""
from pathlib import Path
import argparse,json,hashlib,os,subprocess,time,signal,re
ROOT=Path('/home/imad/Documents/ChatGPT/RoadRash');H=Path(__file__).resolve().parent;sha=lambda p:hashlib.sha256(Path(p).read_bytes()).hexdigest()
def save(p,x):Path(p).write_text(json.dumps(x,indent=2,allow_nan=False)+'\n')
def main():
 p=argparse.ArgumentParser();p.add_argument('--tag',required=True);p.add_argument('--execute',action='store_true');a=p.parse_args();assert re.fullmatch('[A-Za-z0-9_-]+',a.tag)
 out=H/'normal-menu-source08'/a.tag;assert not out.exists();out.mkdir(parents=True);build=H/'normal-menu-source08-build01/COMPILE.json';b=json.loads(build.read_text());binary=Path(b['binary']);assert not(binary.parent/'assets').exists(),'unreviewed packaged asset override';assert b['exit']==0 and sha(binary)==b['binary_sha256']and sha(b['library'])==b['library_sha256']=='413c6f0a8887f2fbfca3493be4c39329d2bd9b89cf546a87164a8e0c4474ec82'
 canonical=json.loads((ROOT/'output/testing/epic01-allmap-lod-100fps/checks-source08-attempt01/source.json').read_text());expected=dict(canonical['source_files']);expected.update(canonical['other_inputs']);assert len(expected)==1424
 pins={str(ROOT/n):v for n,v in expected.items()};pins.update({str(build):sha(build),str(binary):b['binary_sha256'],str(b['library']):b['library_sha256'],str(H/'normal_menu_source08.rs'):b['source_sha256'],str(Path(__file__)):sha(__file__)})
 assetfile=H/'SOURCE08_RUNTIME_ASSET_BYTES.json';pins[str(assetfile)]=sha(assetfile)
 for n,v in json.loads(assetfile.read_text()).items():pins[str(ROOT/'assets'/n)]=v
 assert all(sha(x)==v for x,v in pins.items());art=lambda:{str(x.relative_to(ROOT)):[x.stat().st_size,x.stat().st_mtime_ns,x.stat().st_ino]for d in['assets','art/props/mesh_assets','art/buildings/mesh_assets','art/animation']for x in(ROOT/d).rglob('*')if x.is_file()};media=art()
 env={k:v for k,v in os.environ.items()if not k.startswith('ROADDASH_')};env.update(ROADDASH_TRACK='hills',ROADDASH_QUALITY='high',ROADDASH_RACE_SEED='25',ROADDASH_DHT='0',ROADDASH_UPNP='0',ROADDASH_LEGACY_PROPS='0',ROADDASH_SAVE_DIR=str(out/'save'),ROADDASH_SETTINGS=str(out/'settings.json'),ROADDASH_LOG_DIR=str(out/'logs'),ROADDASH_MENU_RECEIPT=str(out/'menu.json'))
 plan={'scope':'NORMAL build_app(false), no smoke/driver/phase/input/camera/time writes','binary':str(binary),'binary_sha256':sha(binary),'library_sha256':sha(b['library']),'source08':'14a92f2a','command':[str(binary)],'environment':{k:v for k,v in env.items()if k.startswith('ROADDASH_')},'operational_seconds':90,'owned_cleanup_max_seconds':10,'first_menu_policy':'OnEnter MainMenu records immediately; never wait for a later ready menu or fabricate8frames','prior_mesh_frames':'up to8actual completed Last frames; exact available count retained','natural_exit_after_record':True,'save_guards':'isolated settings/save + read_only pathNone + Persistencefalse; file fields unchanged','pins':pins,'art_stat_fence':media,'execute':a.execute};save(out/'PLAN.json',plan)
 if not a.execute:print('PREPARED_ONLY',out/'PLAN.json');return
 result={'status':'RUNNING'};save(out/'RESULT.json',result);child=None;start=time.monotonic()
 def interrupted(n,_):raise KeyboardInterrupt(n)
 for sig in[signal.SIGTERM,signal.SIGINT]:signal.signal(sig,interrupted)
 try:
  with(out/'native.txt').open('w')as f:
   child=subprocess.Popen([str(binary)],cwd=out,env=env,stdout=f,stderr=subprocess.STDOUT,start_new_session=True);result['owned_pgid']=child.pid
   while child.poll()is None:
    if time.monotonic()-start>=90:raise TimeoutError('90s wall bound')
    time.sleep(.1)
  result['exit']=child.returncode;report=json.loads((out/'menu.json').read_text());result['menu_status']=report['status'];assert child.returncode==0 and report['status']=='PASS_FIRST_ACTUAL_MAIN_MENU_READY'and report['wall_seconds']<=90
  assert report['normal_build_app_smoke']is False and report['time_strategy']=='Automatic unchanged'and report['first_actual_screen']=='MainMenu'and report['preferences_read_only']is True and report['preferences_path_none']is True and report['persistence']is False
  result['status']='PASS_NORMAL_FIRST_MENU_READINESS'
 except BaseException as e:result['status']='FAIL_RETAINED';result['error']=repr(e)
 finally:
  if child is not None:
   child.poll()
   try:
    os.killpg(child.pid,signal.SIGTERM);deadline=time.monotonic()+5
    while time.monotonic()<deadline:
     child.poll()
     try:os.killpg(child.pid,0)
     except ProcessLookupError:break
     time.sleep(.1)
    try:os.killpg(child.pid,signal.SIGKILL)
    except ProcessLookupError:pass
   except ProcessLookupError:pass
   child.wait(timeout=5)
  result['seconds']=time.monotonic()-start;result['pin_mismatches']=[x for x,v in pins.items()if sha(x)!=v];result['art_stats_match']=art()==media
  if result['pin_mismatches']or not result['art_stats_match']:result['status']='FAIL_FENCE_RETAINED'
  save(out/'RESULT.json',result)
 print(result['status'],out/'RESULT.json');raise SystemExit(0 if result['status']=='PASS_NORMAL_FIRST_MENU_READINESS' else 1)
if __name__=='__main__':main()
