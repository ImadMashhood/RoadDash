"""Independent additive aggregation from raw rows, not saved per-case analysis."""
from pathlib import Path
import json,math,statistics
H=Path(__file__).resolve().parent;D=H/'bundle-timing-source08/source08-bundle-quiet01';rows=[]
for label in ['0-a','1-a','1-b','0-b']:
 p=D/label;r=json.loads((p/'production.json').read_text());a=r['warm_admission'];allframes=r['render_frames_after_admission'];selected=[]
 for frame in allframes:
  selected.append(frame)
  if frame['active_tick']>=a['active_tick']+600:break
 assert selected[-1]['active_tick']>=a['active_tick']+600
 previous={'tick':a['tick'],'active_tick':a['active_tick'],'frame':a['frame'],'real_elapsed_s':a['real_elapsed'],'virtual_elapsed_s':a['virtual_elapsed'],'fixed_elapsed_s':a['fixed_elapsed']};checks=[]
 for f in allframes:
  checks.append({'finite':all(math.isfinite(v)for v in f.values()if isinstance(v,float)),'clock_monotonic':all(f[k]>=previous[k]for k in['tick','active_tick','real_elapsed_s','virtual_elapsed_s','fixed_elapsed_s']),'tick_deltas':f['tick']-previous['tick']==f['ticks_this_render']and f['active_tick']-previous['active_tick']==f['active_ticks_this_render'],'frame_contiguous':f['frame']==previous['frame']+1,'racing':f['phase']=='Racing'});previous=f
 values=[f['wall_frame_ms']for f in selected];v=sorted(values);frame_stats={'p50':statistics.median(v),'p95':v[math.ceil((len(v)-1)*.95)],'p99':v[math.ceil((len(v)-1)*.99)],'max':max(v)};hist={}
 for f in selected:hist[str(f['ticks_this_render'])]=hist.get(str(f['ticks_this_render']),0)+1
 logs=list((p/'logs').glob('*.jsonl'));assert len(logs)==1;work={};steps=0;windows=0;main=0.
 for line in logs[0].read_text().splitlines():
  d=json.loads(line)
  if d.get('racing')and a['tick']/60.<d.get('elapsed_s',-1)<=selected[-1]['tick']/60.:
   windows+=1;steps+=d['fixed_steps'];main+=d['main_world_ms_per_frame']*d['frames']
   for k,z in d.get('ai_work_window',{}).items():work[k]=work.get(k,0)+z
 assert steps>0;assert all(all(c.values())for c in checks);assert abs(a['fixed_step_seconds']-1/60)<1e-8
 assert r['policy']['strategy_after']=='Automatic'and r['policy']['trace_enabled']is False
 ledger={'static_cache_hits':work['static_cache_hits'],'full_position_hits':work['forecast_cache_hits'],'exact_casts':work['static_casts'],'plan_searches':work['plan_searches'],'plan_reuses':work['plan_reuses']}
 assert ledger['full_position_hits']==0
 assert not any(k.startswith('street_offset_')for k in work)
 assert ledger['static_cache_hits']==0 if label[0]=='0'else ledger['static_cache_hits']>0
 survey=json.loads((p/'screenshots/racer-ai.json').read_text())
 rows.append({'label':label,'mode':int(label[0]),'selected_frames':len(selected),'all_frames_retained':len(allframes),'actual_active_ticks':selected[-1]['active_tick']-a['active_tick'],'overshoot':selected[-1]['active_tick']-a['active_tick']-600,'frame_ms':frame_stats,'all_clock_checks_pass':True,'clock_check_rows':len(checks),'fixed_step_seconds':a['fixed_step_seconds'],'wall_sum_error_s':sum(values)/1000-selected[-1]['wall_since_admission_s'],'material_tangent_not_ready_selected':sum(not f['material_tangent_queues_ready']for f in selected),'fixed_tick_histogram':hist,'last_clocks':selected[-1],'admission':a,'full_route_status':'COMPLETE'if survey.get('timing_complete')else'INCOMPLETE','ledger':ledger,'CPU_endpoint_windows':windows,'CPU_window_fixed_steps':steps,'drive_adapter_ms_per_step':work['drive_ms']/steps,'static_forecast_ms_per_step':work['static_ms']/steps,'nested_scan_ms_per_step':work['shared_scan_ms']/steps,'drive_adapter_main_share_percent':100*work['drive_ms']/main,'casts_per_step':work['static_casts']/steps,'work':work})
summary={}
for mode in[0,1]:
 group=[r for r in rows if r['mode']==mode];summary[str(mode)]={'aggregation':'median of two case-level values, not pooled percentiles','frame_ms':{k:statistics.median(r['frame_ms'][k]for r in group)for k in['p50','p95','p99','max']},**{k:statistics.median(r[k]for r in group)for k in['drive_adapter_ms_per_step','static_forecast_ms_per_step','nested_scan_ms_per_step','casts_per_step','drive_adapter_main_share_percent']}}
result={'status':'INDEPENDENT_RAW_CLOCK_LEDGER_CHECKS_PASS_DIAGNOSTIC_ONLY','cases':rows,'summary':summary,'limits':['GPU duration unknown; bounded Hills opening only, not100FPS/full-route/hardware closure','trace0 body gap/nonfinite counters inactive; not finite-body checks','separate3600Manual genuinebundle authority proof remains separate','CPU attribution1second-window ENDPOINTS inside interval, first may straddle admission','adapter includes nonAI glue; scan is nested in static; do not add spans','Automatic workloads may differ: no causal per-operation CPU speedup claim','PERF-START-01 remains open: native recovery gate7/8, City-default original timeout retained','all slow/streaming rows retained; no pooling or P95 subtraction']};(H/'INDEPENDENT_BUNDLE_QUIET01.json').write_text(json.dumps(result,indent=2,allow_nan=False)+'\n');print(json.dumps(summary,indent=2));print('CASES',[(r['label'],r['frame_ms'],r['actual_active_ticks'],r['material_tangent_not_ready_selected'],r['selected_frames'])for r in rows])
