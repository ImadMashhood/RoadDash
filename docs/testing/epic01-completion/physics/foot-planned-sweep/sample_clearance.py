#!/usr/bin/env python3
"""Independent sampled OBB clearance of captured planned Sweep, not a physics run."""
import json, math, re, hashlib
from pathlib import Path
log=Path('/home/imad/Documents/ChatGPT/RoadRash/docs/testing/epic01-completion/readiness-focused-checks/cast-trace.txt')
line=next(s for s in log.read_text().splitlines() if 'phase=cast_query ' in s and 'cast=2 ' in s)
def captured(key):
 m=re.search(key+r'=Pose3 \{ rotation: Quat\(([^)]+)\), translation: Vec3\(([^)]+)\)',line)
 return [float(x) for x in m[1].split(', ')],[float(x) for x in m[2].split(', ')]
q1,p1=captured('fast_collider_start');q2,p2=captured('fast_collider_end');half=[.1,.06,.16]
if sum(a*b for a,b in zip(q1,q2))<0:q1=[-v for v in q1]
def sample(t):
 q=[a*(1-t)+b*t for a,b in zip(q1,q2)];n=math.sqrt(sum(v*v for v in q));x,y,z,w=[v/n for v in q]
 # Second row of the quaternion rotation matrix; support function of the box.
 ry=[2*(x*y+z*w),1-2*(x*x+z*z),2*(y*z-x*w)]
 cy=p1[1]*(1-t)+p2[1]*t
 minimum=cy-sum(abs(v)*h for v,h in zip(ry,half))
 return {'fraction':t,'minimum_y_m':minimum,'clearance_above_ground_y0_m':minimum}
rows=[sample(i/10000) for i in range(10001)]
result={'status':'OFFLINE sampled arithmetic only; not a backend simulation or continuous proof',
 'source_log':str(log),'source_sha256':hashlib.sha256(log.read_bytes()).hexdigest(),
 'shape':'captured/source-authored cuboid half_extents(.1,.06,.16), collider local COM at origin',
 'motion':'installed Sweep::from_poses/transform_at: COM-linear translation + shortest-hemisphere normalized linear quaternion interpolation',
 'arithmetic':'Python binary64 using round-trip debug f32 inputs; no hidden quaternion normalizing of endpoint data, only the actual Sweep nlerp normalization',
 'ground':'fixed cuboid topY0, captured target poseY-.5 and authored halfY.5; horizontal extent500 covers this complete foot path',
 'half_extents':half,'start_quaternion_norm_squared':sum(v*v for v in q1),'end_quaternion_norm_squared':sum(v*v for v in q2),
 'linear_slop_m':.005,'sample_count':len(rows),'start':rows[0],'recorded_hit':sample(.39739984),'end':rows[-1],
 'sampled_minimum':min(rows,key=lambda r:r['minimum_y_m']),
 'samples_below_floor':sum(r['minimum_y_m']<0 for r in rows),
 'first_sample_below_floor':next((r for r in rows if r['minimum_y_m']<0),None),
 'samples_below_linear_slop':sum(r['minimum_y_m']<.005 for r in rows),
 'limitations':'Finite sampling cannot prove a clear sweep. Negative sampled clearance can establish an arithmetic OBB-plane intersection of this modeled planned path, subject to f32/debug/COM assumptions; Hit status itself is not used to fabricate clearance.'}
Path('/tmp/epic01-foot-sweep-clearance.json').write_text(json.dumps(result,indent=2)+'\n')
print(json.dumps(result,indent=2))
