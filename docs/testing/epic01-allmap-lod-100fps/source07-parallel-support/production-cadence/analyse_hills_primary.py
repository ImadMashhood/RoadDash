"""Additive analysis only; never changes the frozen runner or drops raw rows."""
from pathlib import Path
import json,hashlib,statistics,math
HERE=Path(__file__).resolve().parent
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
index={};cases=[]
for tag in ['hills-06-07-quiet02','hills-07-gpu-attribution01']:
 p=HERE/'production-pilots'/tag;j=json.loads((p/'JOURNAL.json').read_text());assert j['status']=='RECORDED_ALL_DIAGNOSTIC_CASES'
 for c in j['cases']:
  f=p/c['label'];a=json.loads((f/'ANALYSIS.json').read_text());r=json.loads((f/'production.json').read_text());rows=r['render_frames_after_admission'];chosen=rows[:a['selected_render_frames']];admit=r['warm_admission'];previous_tick=admit['tick'];previous_active=admit['active_tick'];previous_frame=admit['frame'];previous_wall=0.;checks=[]
  for row in chosen:
   checks.append(row['tick']-previous_tick==row['ticks_this_render'] and row['active_tick']-previous_active==row['active_ticks_this_render'] and row['frame']==previous_frame+1 and row['wall_since_admission_s']>=previous_wall and all(math.isfinite(v)for v in row.values()if isinstance(v,float)))
   previous_tick=row['tick'];previous_active=row['active_tick'];previous_frame=row['frame'];previous_wall=row['wall_since_admission_s']
  logs=list((f/'logs').glob('*.jsonl'));assert len(logs)==1;all_logs=[json.loads(line)for line in logs[0].read_text().splitlines()];selected=[d for d in all_logs if d.get('racing')and admit['tick']/60.<d.get('elapsed_s',-1)<=chosen[-1]['tick']/60.]
  gpu={}
  for d in selected:
   for k,v in d.get('render_diagnostics_latest',{}).items():
    if k.endswith('/elapsed_gpu'):gpu.setdefault(k,[]).append(v)
  item={'label':c['label'],'source':c['source'],'mode':'SEPARATE_GPU_ATTRIBUTION'if 'gpu'in c['label']else'PRIMARY','raw_frame_ms':a['raw_frame_ms'],'render_frames':len(chosen),'active_ticks':a['actual_active_ticks'],'admission':admit,'last_clocks':chosen[-1],'material_tangent_not_ready_selected':sum(not x['material_tangent_queues_ready']for x in chosen),'material_tangent_not_ready_all':sum(not x['material_tangent_queues_ready']for x in rows),'all_render_frames':len(rows),'independent_clock_checks':{'all_rows_finite_monotonic_and_tick_deltas_match':all(checks),'fixed_step_is_60Hz':abs(admit['fixed_step_seconds']-1/60)<1e-8,'selected_wall_sum_error_seconds':sum(x['wall_frame_ms']for x in chosen)/1000-chosen[-1]['wall_since_admission_s']},'approximate_CPU_attribution':a['CPU_window_attribution'],'GPU_latest_endpoint_samples_ms':{k:{'n':len(v),'median':statistics.median(v),'min':min(v),'max':max(v)}for k,v in gpu.items()},'GPU_scope':'latest asynchronous pass measurements at 1second logger endpoints; timestamps not aligned with individual selected render rows; no whole-frame GPU duration, percentile or summed ceiling','full_route_status':a['full_route_status'],'survey_timing_complete':a['survey_timing_complete'],'native_exit':c['native_exit'],'pins_match':all(c['pins_after'].values())}
  cases.append(item)
  for name in ['PLAN.json','JOURNAL.json']:index[str(p/name)]=sha(p/name)
  for file in [f/'ANALYSIS.json',f/'production.json',f/'window.json',f/'native.txt',logs[0]]:index[str(file)]=sha(file)
primary=[c for c in cases if c['mode']=='PRIMARY'];groups={s:[c for c in primary if c['source']==s]for s in['source06','source07']};aggregate={}
for s,values in groups.items():aggregate[s]={'aggregation':'median of two case-level values, never pooled per-frame percentiles','frame_ms':{k:statistics.median(c['raw_frame_ms'][k]for c in values)for k in['p50','p95','p99','max']},'adapter_ms_per_fixed_tick':statistics.median(c['approximate_CPU_attribution']['drive_adapter_ms_per_step']for c in values),'static_ms_per_fixed_tick':statistics.median(c['approximate_CPU_attribution']['static_forecast_ms_per_step']for c in values),'nested_scan_ms_per_fixed_tick':statistics.median(c['approximate_CPU_attribution']['nested_shared_scan_ms_per_step']for c in values),'casts_per_fixed_tick':statistics.median(c['approximate_CPU_attribution']['exact_casts_per_step']for c in values),'adapter_main_share_percent':statistics.median(c['approximate_CPU_attribution']['drive_adapter_share_main_percent']for c in values)}
result={'status':'RECORDED_OPENING_DIAGNOSTIC_NOT_ACCEPTANCE','primary_order':['06-a','07-a','07-b','06-b'],'primary_aggregation':aggregate,'cases':cases,'limits':['10active-second Hills opening only, not full route/all-map100FPS','CPU scene readiness at admission; later streaming/material/tangent changes retained','normal Automatic wall clock with multiple fixed ticks per render','drive adapter includes nonAI work; static contains scan','CPU logger endpoints approximate, first may straddle admission','CPU/GPU spans may overlap; never sum or subtract percentiles to infer ceiling','no partial-authority trace enabled; trajectories need separate functional comparison','cold driver/OS caches not certified; two repeats only'],'raw_index':index}
(HERE/'HILLS_PRIMARY_AND_SEPARATE_GPU.json').write_text(json.dumps(result,indent=2,allow_nan=False)+'\n')
print(json.dumps(aggregate,indent=2));print('CLOCK_CHECKS',[(c['label'],c['independent_clock_checks'],c['material_tangent_not_ready_selected'],c['render_frames'],c['full_route_status'])for c in cases]);print('GPU',cases[-1]['GPU_latest_endpoint_samples_ms'])
