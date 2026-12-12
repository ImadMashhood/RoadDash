"""Prospective current Source08 actual cache-bundle timing; Root quiet lease required."""
from pathlib import Path
import argparse,hashlib,json,math,os,signal,subprocess,sys,time,statistics
ROOT=Path('/home/imad/Documents/ChatGPT/RoadRash');HERE=Path(__file__).resolve().parent
ORDER=[('0-a','source08-bundle'),('1-a','source08-bundle'),('1-b','source08-bundle'),('0-b','source08-bundle')]
sha=lambda p:hashlib.sha256(Path(p).read_bytes()).hexdigest()
def save(p,d):Path(p).write_text(json.dumps(d,indent=2,allow_nan=False)+'\n')
BASELINE=ROOT/'output/testing/epic01-ai-street-offset-private/root-baseline-production01'
def binaries():return {'source08-bundle':BASELINE/'road-dash-production'}
def alive(group):
 try:os.killpg(group,0);return True
 except ProcessLookupError:return False
def cleanup(child):
 receipt={'owned_pgid':child.pid,'term_sent':False,'kill_sent':False}
 child.poll()
 if alive(child.pid):
  receipt['term_sent']=True;os.killpg(child.pid,signal.SIGTERM);deadline=time.monotonic()+5
  while time.monotonic()<deadline and alive(child.pid):child.poll();time.sleep(.1)
 if alive(child.pid):receipt['kill_sent']=True;os.killpg(child.pid,signal.SIGKILL)
 child.wait(timeout=5);receipt['group_remaining']=alive(child.pid);return receipt

def graph_pins(source):
 assert source=='source08-bundle'
 before=BASELINE/'BEFORE.json';after=BASELINE/'AFTER.json';b=json.loads(before.read_text());a=json.loads(after.read_text())
 assert a['exit']==0 and not a['pin_mismatches'] and sha(a['binary'])==a['binary_sha256']=='954fe0827908b6d53d59660f19991d54bd3c77bab342aad7748cee5203333bec'
 assert sha(b['library'])==b['library_sha256']=='413c6f0a8887f2fbfca3493be4c39329d2bd9b89cf546a87164a8e0c4474ec82'
 assert sha(b['launcher'])==b['launcher_sha256']=='bc0f11dbbda2c910823503e1216109bf3083fe6a102308b9c007222f6a361705'
 graphfile=ROOT/'output/testing/epic01-map-lod-100fps/uncapped-launcher-private/pinned-source08/GRAPH.json';g=json.loads(graphfile.read_text());mapping={x['source']:x['pinned']for x in g['files']if'pinned'in x}
 pins={str(before):sha(before),str(after):sha(after),str(graphfile):sha(graphfile),a['binary']:a['binary_sha256'],b['library']:b['library_sha256'],b['launcher']:b['launcher_sha256']}
 for x in g['files']:
  path=mapping.get(x['source'],x['source']);assert sha(path)==x['sha256'];pins[path]=x['sha256']
 canonical=json.loads((ROOT/'output/testing/epic01-allmap-lod-100fps/checks-source08-attempt01/source.json').read_text());f=dict(canonical['source_files']);f.update(canonical['other_inputs']);assert len(f)==1424
 for n,v in f.items():assert sha(ROOT/n)==v;pins[str(ROOT/n)]=v
 assetfile=HERE/'SOURCE08_RUNTIME_ASSET_BYTES.json';pins[str(assetfile)]=sha(assetfile)
 for n,v in json.loads(assetfile.read_text()).items():assert sha(ROOT/'assets'/n)==v;pins[str(ROOT/'assets'/n)]=v
 return pins

def art_stats():
 return {str(p.relative_to(ROOT)):[p.stat().st_size,p.stat().st_mtime_ns,p.stat().st_ino] for folder in ['art/props/mesh_assets','art/buildings/mesh_assets','art/animation'] for p in (ROOT/folder).rglob('*') if p.is_file()}

def bounded_indexer_status():
 try:
  r=subprocess.run(['balooctl6','status'],capture_output=True,text=True,timeout=5)
  return {'exit':r.returncode,'stdout':r.stdout,'stderr':r.stderr}
 except subprocess.TimeoutExpired as e:return {'error':'TimeoutExpired','bound_seconds':5,'stdout':str(e.stdout),'stderr':str(e.stderr)}
 except OSError as e:return {'error':repr(e)}

def process_identity(pid):
 p=Path('/proc')/str(pid);stat=(p/'stat').read_text();fields=stat[stat.rfind(')')+2:].split()
 return {'pid':pid,'uid':p.stat().st_uid,'exe':os.readlink(p/'exe'),'start_ticks':int(fields[19]),'state':fields[0],'ppid':int(fields[1])}

class IndexerPause:
 def __init__(self,receipt,record):self.receipt=receipt;self.record=record;self.handles=[]
 def _pause_identity(self,identity,role):
  fd=os.pidfd_open(identity['pid']);item={'original':identity,'role':role,'stop_sent':False,'restore':None};self.handles.append((fd,item));self.receipt['processes'].append(item);self.record()
  current=process_identity(identity['pid']);assert all(current[k]==identity[k] for k in ['uid','exe','start_ticks','ppid'])
  if identity['state']not in ['T','t']:
   signal.pidfd_send_signal(fd,signal.SIGSTOP);item['stop_sent']=True;self.record()
  deadline=time.monotonic()+3
  while True:
   current=process_identity(identity['pid']);assert all(current[k]==identity[k]for k in ['uid','exe','start_ticks','ppid'])
   if current['state']in ['T','t']:break
   assert time.monotonic()<deadline,'indexer did not stop';time.sleep(.05)
  item['verified_stopped']=current;self.record()
 def pause(self):
  self.receipt['status_before']=bounded_indexer_status();self.record()
  # Parent producers stop first. Then admit only same-UID exact extractor
  # executables whose actual PPid is one of those verified stopped parents.
  parents=set()
  for entry in sorted(Path('/proc').iterdir()):
   if not entry.name.isdecimal():continue
   try:
    if (entry/'comm').read_text().strip()!='baloo_file':continue
    identity=process_identity(int(entry.name))
   except (FileNotFoundError,ProcessLookupError):continue
   assert identity['uid']==os.getuid() and identity['exe']=='/usr/libexec/kf6/baloo_file',identity
   self._pause_identity(identity,'parent');parents.add(identity['pid'])
  for entry in sorted(Path('/proc').iterdir()):
   if not entry.name.isdecimal():continue
   try:
    if (entry/'comm').read_text().strip()!='baloo_file_extr':continue
    identity=process_identity(int(entry.name))
   except (FileNotFoundError,ProcessLookupError):continue
   if identity['ppid']not in parents:continue
   assert identity['uid']==os.getuid() and identity['exe']=='/usr/libexec/kf6/baloo_file_extractor',identity
   self._pause_identity(identity,'extractor')
  self.receipt['status_while_paused']=bounded_indexer_status();self.record()
 def restore(self):
  for fd,item in reversed(self.handles):
   try:
    identity=item['original']
    if not item['stop_sent']:item['restore']='PRESERVED_ALREADY_STOPPED';continue
    current=process_identity(identity['pid']);assert all(current[k]==identity[k]for k in['uid','exe','start_ticks'])
    signal.pidfd_send_signal(fd,signal.SIGCONT);item['continue_sent']=True;deadline=time.monotonic()+3
    while True:
     current=process_identity(identity['pid']);assert all(current[k]==identity[k]for k in['uid','exe','start_ticks'])
     if current['state']not in['T','t']:break
     assert time.monotonic()<deadline,'indexer did not resume';time.sleep(.05)
    item['restore']='VERIFIED_RESUMED';item['restored_identity']=current
   except (FileNotFoundError,ProcessLookupError):item['restore']='ORIGINAL_PROCESS_EXITED_NO_SIGNAL_TO_REPLACEMENT'
   except BaseException as e:item['restore']='FAILED';item['restore_error']=repr(e)
   finally:os.close(fd);self.record()
  self.receipt['status_after']=bounded_indexer_status();self.record()

def contaminants(excluded):
 rows=subprocess.check_output(['ps','-eo','pid=,stat=,comm='],text=True,timeout=5);result=[]
 for row in rows.splitlines():
  if not row.strip():continue
  pid,state,name=row.split(maxsplit=2);pid=int(pid)
  if pid in excluded or state.startswith('Z'):continue
  if name in['cargo','rustc','clippy-driver']or name.startswith(('road-dash','road_dash-','rr_core-','rr_content-','uncapped-road'))or name=='baloo_file_extr'and not state.startswith('T')or name=='baloo_file'and not state.startswith('T'):result.append([pid,name,state])
 return result

def analyse(folder):
 report=json.loads((folder/'production.json').read_text());window=json.loads((folder/'window.json').read_text());admit=report['warm_admission'];allrows=report['render_frames_after_admission'];assert admit and not report['truncated'];assert report['policy']['strategy_after']=='Automatic'
 assert window['window']['physical_width']==1440 and window['window']['physical_height']==900 and window['window']['scale_factor']==1 and window['window']['present_mode']=='AutoNoVsync'
 assert report['fixed_tick_gaps']==0 and report['nonfinite_authoritative_fields']==0
 target=admit['active_tick']+600;chosen=[]
 for row in allrows:
  chosen.append(row)
  if row['active_tick']>=target:break
 assert chosen and chosen[-1]['active_tick']>=target,'INCOMPLETE600active-tickwindow'
 assert all(row['phase']=='Racing'for row in chosen),'phasechangedinsidewindow'
 # Include the entire boundary-crossing render; never split its walltime or
 # discard a slow frame. Exact active-tick overshoot is explicitly reported.
 values=[x['wall_frame_ms']for x in chosen];assert all(math.isfinite(x)and x>=0 for x in values)
 ordered=sorted(values);pct=lambda q:ordered[math.ceil((len(ordered)-1)*q)]
 histogram={}
 for row in chosen:histogram[row['ticks_this_render']]=histogram.get(row['ticks_this_render'],0)+1
 tail=chosen[-1];survey=json.loads((folder/'screenshots/racer-ai.json').read_text())if(folder/'screenshots/racer-ai.json').exists()else{}
 logs=list((folder/'logs').glob('*.jsonl'));work={};steps=0;main=game=physics=0.;samples=[]
 if logs:
  for line in logs[0].read_text().splitlines():
   d=json.loads(line)
   # Logger windows straddling the analysis interval remain raw. Only wholly
   # in-range per-window endpoints are labelled approximate attribution here.
   if d.get('racing')and admit['tick']/60.<d.get('elapsed_s',-1)<=tail['tick']/60.:
    samples.append(d);steps+=d['fixed_steps'];main+=d['main_world_ms_per_frame']*d['frames'];game+=d['fixed_gameplay_ms_per_frame']*d['frames'];physics+=d['physics_ms_per_frame']*d['frames']
    for k,v in d.get('ai_work_window',{}).items():work[k]=work.get(k,0)+v
 result={'status':'RECORDED_DIAGNOSTIC_NOT_ACCEPTANCE','selection':'AfteractualCPUadmission, targetfirst600activefixedticks; entirecrossingrenderincluded','all_raw_frames_retained':len(allrows),'selected_render_frames':len(chosen),'target_active_ticks':600,'actual_active_ticks':tail['active_tick']-admit['active_tick'],'active_tick_overshoot':tail['active_tick']-target,'raw_frame_ms':{'p50':statistics.median(values),'p95':pct(.95),'p99':pct(.99),'max':max(values)},'fixed_ticks_per_render_histogram':histogram,'last_clocks':tail,'admission':admit,'CPU_window_attribution':{'scope':'1secondloggingwindowENDPOINTSwithinselectedtickinterval; firstmaystraddleadmission, notexactperframeattribution; neverclaimpureAIorGPU','windows':len(samples),'steps':steps,'drive_adapter_ms_per_step':work.get('drive_ms',0)/steps if steps else None,'static_forecast_ms_per_step':work.get('static_ms',0)/steps if steps else None,'nested_shared_scan_ms_per_step':work.get('shared_scan_ms',0)/steps if steps else None,'exact_casts_per_step':work.get('static_casts',0)/steps if steps else None,'drive_adapter_share_main_percent':100*work.get('drive_ms',0)/main if main else None,'fixed_gameplay_ms_per_step':game/steps if steps else None,'physics_ms_per_step':physics/steps if steps else None,'work':work},'renderer_GPU_duration':'UNKNOWNprimary_GPUprofile0; separatelylabelledGPUcasewillnotbepooled','full_route_status':'COMPLETE_ONLY_IF_ORIGINAL_PROOF_VERIFIES'if survey.get('timing_complete')else'INCOMPLETE','survey_timing_required':survey.get('timing_required'),'survey_timing_complete':survey.get('timing_complete'),'native_functional_exit_separate':True,'no_fullrace_or100FPS_acceptance_claim':True}
 save(folder/'ANALYSIS.json',result);return result

def main():
 p=argparse.ArgumentParser();p.add_argument('--tag',required=True);p.add_argument('--execute',action='store_true');a=p.parse_args()
 assert a.tag and all(c.isalnum()or c in'-_'for c in a.tag)
 bins=binaries();out=HERE/'bundle-timing-source08'/a.tag;assert not out.exists();out.mkdir(parents=True)
 order=ORDER
 pins={str(Path(__file__)):sha(__file__)}
 for source,binary in bins.items():pins[str(binary)]=sha(binary);pins.update(graph_pins(source))
 functional=HERE/'perf-start-source08-3600/perf-start-source08-bundle3600-01/pair.json';functional_status=json.loads(functional.read_text()).get('passed')if functional.exists()else False;media_stats=art_stats()
 if a.execute:
  assert functional_status is True,'current genuine3600tick bundle qualification must pass';pins[str(functional)]=sha(functional)
 plan={'scope':'BOUND_OPENING_DIAGNOSTICNOTFULLROUTE','order':order,'target_analysis_active_fixed_ticks':600,'boundary_render_policy':'includeentirefirst600tick-crossingframe; retainactualovershoot; no fractional frames/discardedslowrow','native_render_frame_cap':1800,'per_case_operational_deadline_s':290,'total_per_case_bound_including_owned_cleanup_s':300,'clock':'Automatic','fixed_executor':'single','unchanged60Hz':True,'resolution':[1440,900,1.0],'quality':'high','gpu_profile':0,'trace':0,'primary_renderer_GPU_duration':'UNKNOWN, no summingphase spans/subtractingP95 toestimateceiling','pins':pins,'only_difference':'same unmodified Source08 production ELF954/library413/commonbc0; only static_cache0/1; ordered override absent; shared/blocked1/position0/period6','fullroute_when_capped':'INCOMPLETE, neveracceptfromnativeexit0','observer_overhead':'primarytraceoff; separatelydeclaredsamewrappertracecontrols; CPUreadinessnotGPUdrawproof','coldcache':'notcertified; OS/drivercache retained','indexer_policy':{'status_probe_seconds':5,'service_API_mutation':False,'pause':'self UID exact baloo_file parents first; then only their direct same-UID exact baloo_file_extractor children; /proc exe/start_ticks/PPid checked and pidfd SIGSTOP verified T; already stopped preserved','restore':'SIGCONT via same pidfd only if this run stopped it; verify same identity and non-T; never signal replacement'},'basis':'reviewed c977 primary runner; analysis/cleanup/restore unchanged; prospective parent+direct-extractor pidfd pause follows zero-case quiet01 preflight failure','functional_gate':{'path':str(functional),'status_at_preparation':functional_status},'art_stat_fence':media_stats,'cpu_model_at_preparation':next((line.split(':',1)[1].strip() for line in Path('/proc/cpuinfo').read_text().splitlines() if line.startswith('model name')),None),'logical_cpus':os.cpu_count(),'execute':a.execute}
 save(out/'PLAN.json',plan)
 if not a.execute:print('PREPARED_ONLY',out/'PLAN.json');return 0
 def interrupted(n,_):raise KeyboardInterrupt(n)
 for sig in[signal.SIGTERM,signal.SIGINT]:signal.signal(sig,interrupted)
 journal={'status':'RUNNING','plan_sha256':sha(out/'PLAN.json'),'cases':[],'indexer':{'processes':[]}};save(out/'JOURNAL.json',journal)
 pause=IndexerPause(journal['indexer'],lambda:save(out/'JOURNAL.json',journal))
 try:
  pause.pause();initial_bad=contaminants({os.getpid()});journal['preflight_contaminants']=initial_bad;save(out/'JOURNAL.json',journal);assert not initial_bad,'compiler/native/indexer contamination beforetiming';assert art_stats()==media_stats,'art stat drift'
  for label,source in order:
   assert all(sha(path)==digest for path,digest in pins.items()),'input/binary/graph drift';assert art_stats()==media_stats,'art stat drift';assert not contaminants({os.getpid()})
   folder=out/label;folder.mkdir();(folder/'screenshots').mkdir();(folder/'logs').mkdir();env={k:v for k,v in os.environ.items()if not k.startswith('ROADDASH_')};env.update(ROADDASH_TRACK='hills',ROADDASH_RACE_SEED='25',ROADDASH_QUALITY='high',ROADDASH_FIXED_EXECUTOR='single',ROADDASH_LOAD_JOBS='2',ROADDASH_TERRAIN_CACHE='1',ROADDASH_AI_SURVEY_TIMING='1',ROADDASH_AI_SURVEY_ROUTE='0',ROADDASH_AI_SURVEY_FRAMES='1800',ROADDASH_GPU_PROFILE='0',ROADDASH_PRODUCTION_TRACE='0',ROADDASH_AI_POSITION_CACHE='0',ROADDASH_AI_STATIC_CACHE=label[0],ROADDASH_AI_BLOCKED_CACHE='1',ROADDASH_AI_SHARED_SCAN='1',ROADDASH_AI_REPLAN_HZ='10',ROADDASH_LEGACY_PROPS='0',ROADDASH_HILLS_FIXED_BODIES='0',ROADDASH_RAW_FRAMES='1',ROADDASH_LOAD_PROFILE='1',ROADDASH_HILLS_PERF='1',ROADDASH_LOG_DIR=str(folder/'logs'),ROADDASH_SAVE_DIR=str(folder/'save'),ROADDASH_SETTINGS=str(folder/'settings.json'),ROADDASH_DHT='0',ROADDASH_UPNP='0',ROADDASH_UNCAPPED_RECEIPT=str(folder/'window.json'),ROADDASH_PRODUCTION_RECEIPT=str(folder/'production.json'))
   assert 'ROADDASH_AI_ORDERED_SEARCH'not in env,'actual coupled bundle requires absent ordered override'
   case={'label':label,'source':source,'environment':{k:v for k,v in env.items()if k.startswith('ROADDASH_')},'binary_sha256':sha(bins[source]),'status':'RUNNING'};journal['cases'].append(case);save(out/'JOURNAL.json',journal);child=None;start=time.monotonic()
   try:
    with(folder/'native.txt').open('w')as stream:
     child=subprocess.Popen([str(bins[source]),'--racer-ai-survey'],cwd=folder,env=env,stdout=stream,stderr=subprocess.STDOUT,start_new_session=True);case['owned_pgid']=child.pid
     while child.poll()is None:
      bad=contaminants({os.getpid(),child.pid})
      if bad:case['contaminants']=bad;raise RuntimeError('contaminatedtiming retained')
      if time.monotonic()-start>=290:raise TimeoutError('predeclaredcasebound')
      time.sleep(.25)
    case['native_exit']=child.returncode;case['analysis']=analyse(folder)
    import re
    case['render_errors']=bool(re.search(r'\bERROR\b|panicked at|Shader compilation error',(folder/'native.txt').read_text()))
    work=case['analysis']['CPU_window_attribution']['work']
    assert work.get('forecast_cache_hits',0)==0,'full-position OFF required'
    assert not any(k.startswith('street_offset_')for k in work),'scalar source must not be loaded'
    assert (work.get('static_cache_hits',0)==0 if label[0]=='0' else work.get('static_cache_hits',0)>0),'actual bundle control not exercised'
    case['status']='RECORDED_DIAGNOSTIC'if child.returncode==0 and not case['render_errors'] else'FUNCTIONAL_FAILURE_RECORDED'
   finally:
    if child is not None:case['cleanup']=cleanup(child)
    case['wall_seconds']=time.monotonic()-start;case['pins_after']={path:sha(path)==digest for path,digest in pins.items()};case['art_stats_after_match']=art_stats()==media_stats;save(out/'JOURNAL.json',journal)
   assert case['status']=='RECORDED_DIAGNOSTIC'and all(case['pins_after'].values())and case['art_stats_after_match'],'functional failure ordrift'
  journal['status']='RECORDED_ALL_DIAGNOSTIC_CASES'
 except BaseException as error:journal['status']='FAILED_RETAINED';journal['error']=repr(error)
 finally:
  pause.restore()
  if any(x.get('restore')=='FAILED'for x in journal['indexer']['processes']):journal['status']='FAILED_INDEXER_RESTORATION'
  save(out/'JOURNAL.json',journal)
 print(json.dumps({'status':journal['status'],'journal':str(out/'JOURNAL.json')}));return 0 if journal['status']=='RECORDED_ALL_DIAGNOSTIC_CASES'else 1
if __name__=='__main__':raise SystemExit(main())
