"""Prospective bounded Automatic/single Hills diagnostic; Root lease required."""
from pathlib import Path
import argparse,hashlib,json,math,os,signal,subprocess,sys,time,statistics
ROOT=Path('/home/imad/Documents/ChatGPT/RoadRash');HERE=Path(__file__).resolve().parent
ORDER=[('06-a','source06'),('07-a','source07'),('07-b','source07'),('06-b','source06')]
sha=lambda p:hashlib.sha256(Path(p).read_bytes()).hexdigest()
def save(p,d):Path(p).write_text(json.dumps(d,indent=2,allow_nan=False)+'\n')
def binaries():return {s:HERE/('compile-'+s+'-attempt01')/'road-dash-production'for s in ['source06','source07']}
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
 path=HERE/'pinned-source07/GRAPH.json'if source=='source07'else ROOT/'output/testing/epic01-map-lod-100fps/uncapped-launcher-private/pinned-source06/GRAPH.json'
 graph=json.loads(path.read_text());private={x['source']:x['pinned']for x in graph['files']if'pinned'in x};pins={str(path):sha(path)}
 for x in graph['files']:
  p=Path(private.get(x['source'],x['source']));assert sha(p)==x['sha256'],p;pins[str(p)]=x['sha256']
 return pins

def bounded_indexer_status():
 try:
  r=subprocess.run(['balooctl6','status'],capture_output=True,text=True,timeout=5)
  return {'exit':r.returncode,'stdout':r.stdout,'stderr':r.stderr}
 except subprocess.TimeoutExpired as e:return {'error':'TimeoutExpired','bound_seconds':5,'stdout':str(e.stdout),'stderr':str(e.stderr)}
 except OSError as e:return {'error':repr(e)}

def process_identity(pid):
 p=Path('/proc')/str(pid);stat=(p/'stat').read_text();fields=stat[stat.rfind(')')+2:].split()
 return {'pid':pid,'uid':p.stat().st_uid,'exe':os.readlink(p/'exe'),'start_ticks':int(fields[19]),'state':fields[0]}

class IndexerPause:
 def __init__(self,receipt,record):self.receipt=receipt;self.record=record;self.handles=[]
 def pause(self):
  self.receipt['status_before']=bounded_indexer_status();self.record()
  # No service mutation: a timed-out API cannot leave an unknown suspend state.
  for entry in sorted(Path('/proc').iterdir()):
   if not entry.name.isdecimal():continue
   try:
    if (entry/'comm').read_text().strip()!='baloo_file':continue
    identity=process_identity(int(entry.name))
   except (FileNotFoundError,ProcessLookupError):continue
   assert identity['uid']==os.getuid() and identity['exe']=='/usr/libexec/kf6/baloo_file',identity
   fd=os.pidfd_open(identity['pid']);item={'original':identity,'stop_sent':False,'restore':None};self.handles.append((fd,item));self.receipt['processes'].append(item);self.record()
   current=process_identity(identity['pid']);assert all(current[k]==identity[k]for k in['uid','exe','start_ticks'])
   if identity['state']not in['T','t']:
    signal.pidfd_send_signal(fd,signal.SIGSTOP);item['stop_sent']=True;self.record()
   deadline=time.monotonic()+3
   while True:
    current=process_identity(identity['pid']);assert all(current[k]==identity[k]for k in['uid','exe','start_ticks'])
    if current['state']in['T','t']:break
    assert time.monotonic()<deadline,'indexer did not stop';time.sleep(.05)
   item['verified_stopped']=current;self.record()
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
 p=argparse.ArgumentParser();p.add_argument('--tag',required=True);p.add_argument('--execute',action='store_true');p.add_argument('--gpu-only',action='store_true');p.add_argument('--trace-only',action='store_true');a=p.parse_args()
 assert a.tag and all(c.isalnum()or c in'-_'for c in a.tag);assert not(a.gpu_only and a.trace_only)
 bins=binaries();out=HERE/'production-pilots'/a.tag;assert not out.exists();out.mkdir(parents=True)
 order=[('07-gpu','source07')]if a.gpu_only else [('06-trace','source06'),('07-trace','source07')]if a.trace_only else ORDER
 pins={str(HERE/'launcher.rs'):sha(HERE/'launcher.rs'),str(Path(__file__)):sha(__file__)}
 for source,binary in bins.items():pins[str(binary)]=sha(binary);pins.update(graph_pins(source))
 plan={'scope':'BOUND_OPENING_DIAGNOSTICNOTFULLROUTE','order':order,'target_analysis_active_fixed_ticks':600,'boundary_render_policy':'includeentirefirst600tick-crossingframe; retainactualovershoot; no fractional frames/discardedslowrow','native_render_frame_cap':1800,'per_case_operational_deadline_s':290,'total_per_case_bound_including_owned_cleanup_s':300,'clock':'Automatic','fixed_executor':'single','unchanged60Hz':True,'resolution':[1440,900,1.0],'quality':'high','gpu_profile':1 if a.gpu_only else 0,'trace':1 if a.trace_only else 0,'primary_renderer_GPU_duration':'UNKNOWN, no summingphase spans/subtractingP95 toestimateceiling','pins':pins,'only_difference_source06_vs07':'parallelmounted-height pathperRootsourceattestations; recordactualtrajectory/clock/readinessdifferences','fullroute_when_capped':'INCOMPLETE, neveracceptfromnativeexit0','observer_overhead':'primarytraceoff; separatelydeclaredsamewrappertracecontrols; CPUreadinessnotGPUdrawproof','coldcache':'notcertified; OS/drivercache retained','indexer_policy':{'status_probe_seconds':5,'service_API_mutation':False,'pause':'self UID, exact /usr/libexec/kf6/baloo_file exe, /proc start_ticks and pidfd SIGSTOP, verified T; already stopped preserved','restore':'SIGCONT via same pidfd only if this run stopped it; verify same identity and non-T; never signal replacement'},'supersedes_unrun':'prepared-06-07-10s-window02; quiet01 FAILED preflight parser before native, retained','execute':a.execute}
 save(out/'PLAN.json',plan)
 if not a.execute:print('PREPARED_ONLY',out/'PLAN.json');return 0
 def interrupted(n,_):raise KeyboardInterrupt(n)
 for sig in[signal.SIGTERM,signal.SIGINT]:signal.signal(sig,interrupted)
 journal={'status':'RUNNING','plan_sha256':sha(out/'PLAN.json'),'cases':[],'indexer':{'processes':[]}};save(out/'JOURNAL.json',journal)
 pause=IndexerPause(journal['indexer'],lambda:save(out/'JOURNAL.json',journal))
 try:
  pause.pause();assert not contaminants({os.getpid()}),'compiler/native/indexer contamination beforetiming'
  for label,source in order:
   assert all(sha(path)==digest for path,digest in pins.items()),'input/binary/graph drift';assert not contaminants({os.getpid()})
   folder=out/label;folder.mkdir();(folder/'screenshots').mkdir();(folder/'logs').mkdir();env={k:v for k,v in os.environ.items()if not k.startswith('ROADDASH_')};env.update(ROADDASH_TRACK='hills',ROADDASH_RACE_SEED='25',ROADDASH_QUALITY='high',ROADDASH_FIXED_EXECUTOR='single',ROADDASH_LOAD_JOBS='2',ROADDASH_TERRAIN_CACHE='1',ROADDASH_AI_SURVEY_TIMING='1',ROADDASH_AI_SURVEY_ROUTE='0',ROADDASH_AI_SURVEY_FRAMES='1800',ROADDASH_GPU_PROFILE='1'if a.gpu_only else'0',ROADDASH_PRODUCTION_TRACE='1'if a.trace_only else'0',ROADDASH_RAW_FRAMES='1',ROADDASH_LOAD_PROFILE='1',ROADDASH_HILLS_PERF='1',ROADDASH_LOG_DIR=str(folder/'logs'),ROADDASH_SAVE_DIR=str(folder/'save'),ROADDASH_SETTINGS=str(folder/'settings.json'),ROADDASH_DHT='0',ROADDASH_UPNP='0',ROADDASH_UNCAPPED_RECEIPT=str(folder/'window.json'),ROADDASH_PRODUCTION_RECEIPT=str(folder/'production.json'))
   case={'label':label,'source':source,'environment':{k:v for k,v in env.items()if k.startswith('ROADDASH_')},'binary_sha256':sha(bins[source]),'status':'RUNNING'};journal['cases'].append(case);save(out/'JOURNAL.json',journal);child=None;start=time.monotonic()
   try:
    with(folder/'native.txt').open('w')as stream:
     child=subprocess.Popen([str(bins[source]),'--racer-ai-survey'],cwd=folder,env=env,stdout=stream,stderr=subprocess.STDOUT,start_new_session=True);case['owned_pgid']=child.pid
     while child.poll()is None:
      bad=contaminants({os.getpid(),child.pid})
      if bad:case['contaminants']=bad;raise RuntimeError('contaminatedtiming retained')
      if time.monotonic()-start>=290:raise TimeoutError('predeclaredcasebound')
      time.sleep(.25)
    case['native_exit']=child.returncode;case['analysis']=analyse(folder);case['status']='RECORDED_DIAGNOSTIC'if child.returncode==0 else'FUNCTIONAL_FAILURE_RECORDED'
   finally:
    if child is not None:case['cleanup']=cleanup(child)
    case['wall_seconds']=time.monotonic()-start;case['pins_after']={path:sha(path)==digest for path,digest in pins.items()};save(out/'JOURNAL.json',journal)
   assert case['status']=='RECORDED_DIAGNOSTIC'and all(case['pins_after'].values()),'functional failure ordrift'
  journal['status']='RECORDED_ALL_DIAGNOSTIC_CASES'
 except BaseException as error:journal['status']='FAILED_RETAINED';journal['error']=repr(error)
 finally:
  pause.restore()
  if any(x.get('restore')=='FAILED'for x in journal['indexer']['processes']):journal['status']='FAILED_INDEXER_RESTORATION'
  save(out/'JOURNAL.json',journal)
 print(json.dumps({'status':journal['status'],'journal':str(out/'JOURNAL.json')}));return 0 if journal['status']=='RECORDED_ALL_DIAGNOSTIC_CASES'else 1
if __name__=='__main__':raise SystemExit(main())
