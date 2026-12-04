#!/usr/bin/env python3
"""Analyze only observed camera/producer/final-render data; no expected camera formula."""
import argparse,json,math,statistics
from pathlib import Path
p=argparse.ArgumentParser();p.add_argument('report',type=Path);a=p.parse_args();rows=json.loads(a.report.read_text())['rows']
counts={'zero_tick':0,'one_tick':0,'multi_tick':0,'body_mutation':0,'missing_producer':0,'camera_count_invalid':0,'camera_overridden_after_producer':0,'nonfinite_camera':0,'focus_projection_missing':0}
steps={0:[],1:[]};angles={0:[],1:[]};previous=None
for r in rows:
 delta=r['fixed_tick_delta']
 if delta is not None:counts['zero_tick' if delta==0 else 'one_tick' if delta==1 else 'multi_tick']+=1
 counts['body_mutation']+=not r['authoritative_body_transform_velocity_unchanged_during_presentation']
 counts['camera_count_invalid']+=r['camera_count']!=1
 d=r['production_decision'];c=r['camera']
 if not d:counts['missing_producer']+=1
 if c:
  counts['nonfinite_camera']+=not all(math.isfinite(v) for v in c['final_propagated_matrix'])
  counts['focus_projection_missing']+=c['actual_focus_viewport_px'] is None
  if d:counts['camera_overridden_after_producer']+=c['local_matrix']!=d['camera_local_matrix']
 if previous and c and previous['camera'] and delta in [0,1]:
  x=previous['camera']['final_propagated_matrix'];y=c['final_propagated_matrix']
  steps[delta].append(math.dist(x[12:15],y[12:15]))
  dot=sum(x[j*4+i]*y[j*4+i] for i in range(3) for j in range(3))
  angles[delta].append(math.degrees(math.acos(max(-1.,min(1.,(dot-1)/2)))))
 previous=r
summary=lambda xs: {'n':len(xs),'max':max(xs,default=None),'median':statistics.median(xs) if xs else None}
print(json.dumps({'rows':len(rows),'observed_counts':counts,'camera_step_m_by_actual_fixed_ticks':{k:summary(v) for k,v in steps.items()},'camera_angle_deg_by_actual_fixed_ticks':{k:summary(v) for k,v in angles.items()},'acceptance':'NO automatic no-jitter/readability verdict. Inspect actual time series and synchronized curves/impact/jump captures; software-clock sampling is not physical display proof.'},indent=2))
