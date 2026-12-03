#!/usr/bin/env python3
"""Source-only translated calculation, never a Rust factory/native receipt."""
import bisect, copy, hashlib, json, math, pathlib, struct, subprocess
ROOT=pathlib.Path('/home/imad/Documents/ChatGPT/RoadRash')
OUT=pathlib.Path('/tmp/epic01-city-identity-audit')
REFS={'prior':'c8d9d688f857689cca7fc4477cd79c47a4087d44','change':'4c2aa44135cb0d4b1b46488e1727327aee83872b','current':None}
PATHS=['content/world/metropolis.json','src/world_gen/hills/city_slice.rs','src/track.rs','src/track/metropolis.rs','src/track/hills.rs','crates/rr_content/src/metropolis.rs','Cargo.lock']
def git(*args):return subprocess.check_output(['git',*args],cwd=ROOT)
def digest(b):return hashlib.sha256(b).hexdigest()
def f32(x):return struct.unpack('<f',struct.pack('<f',x))[0]
raw={}; pins={}
for version,ref in REFS.items():
 raw[version]={}; pins[version]={'ref':ref,'head':git('rev-parse','HEAD').decode().strip() if ref is None else ref,'files':{}}
 for path in PATHS:
  data=(ROOT/path).read_bytes() if ref is None else git('show',f'{ref}:{path}')
  target=OUT/version/path;target.parent.mkdir(parents=True,exist_ok=True);target.write_bytes(data)
  raw[version][path]=data
  pins[version]['files'][path]={'sha256':digest(data),'git_blob':subprocess.check_output(['git','hash-object','--stdin'],input=data,cwd=ROOT).decode().strip()}
(OUT/'pins.json').write_text(json.dumps(pins,indent=2)+'\n')
models={}
def calculate(manifest, mode, policy):
 r=f32 if mode=='rounded_f32_scalar' else float
 def add(a,b):return r(a+b)
 def sub(a,b):return r(a-b)
 def mul(a,b):return r(a*b)
 def div(a,b):return r(a/b)
 def dot(a,b):return add(mul(a[0],b[0]),mul(a[1],b[1]))
 def minus(a,b):return (sub(a[0],b[0]),sub(a[1],b[1]))
 path=manifest['traffic_paths'][0]; progress=list(map(r,path['progress'])); points=[(r(p[0]),r(p[2])) for p in path['points']]
 def sample(station):
  s=r(max(0,min(12000,station)));i=min(max(0,bisect.bisect_right(progress,s)-1),len(points)-2)
  t=div(sub(s,progress[i]),sub(progress[i+1],progress[i]));a,b=points[i:i+2]
  return tuple(add(a[k],mul(sub(b[k],a[k]),t)) for k in range(2))
 origin=sample(10500)
 def shift(p):return minus(tuple(map(r,p)),origin)
 spine=[minus(sample(s),origin) for s in range(10200,11601,20)]
 lo=(sub(min(p[0] for p in spine),190), min(p[1] for p in spine))
 hi=(add(max(p[0] for p in spine),190), max(p[1] for p in spine))
 def near(p):
  p=shift(p);best=math.inf
  for a,b in zip(spine,spine[1:]):
   d=minus(b,a); t=r(max(0,min(1,div(dot(minus(p,a),d),dot(d,d)))))
   closest=(add(a[0],mul(d[0],t)),add(a[1],mul(d[1],t)));delta=minus(p,closest)
   best=min(best,r(math.sqrt(dot(delta,delta))))
  inside=lo[0]<=p[0]<=hi[0] and lo[1]<=p[1]<=hi[1]
  return inside and best<125,{'distance_to_spine_m':best,'distance_margin_below_125m':125-best,'bounds_margins_m':[p[0]-lo[0],hi[0]-p[0],p[1]-lo[1],hi[1]-p[1]],'inside_bounds':inside}
 candidates=[];corridor_tests=[]
 for i,p in enumerate(manifest['pedestrians']):
  if not 10500<=r(p['station'])<=11750:continue
  keep,margins=near(p['position']);corridor_tests.append({'id':p['id'],'near':keep,**margins})
  if not keep:continue
  supported=bool(p.get('crossing_end') is not None and near(p['crossing_end'])[0])
  row={'id':p['id'],'manifest_index':i,'source':p,'local_position':list(shift(p['position'])),'local_station':sub(r(p['station']),10500),'supported_crossing_end':list(shift(p['crossing_end'])) if supported else None,'near_margins':margins}
  candidates.append(row)
 def select(rows,which):
  if which=='alternating_half':return rows[::2]
  target=(len(rows)+3)//4;crossings=sum(x['supported_crossing_end'] is not None for x in rows);ordinary=len(rows)-crossings;keep=max(0,target-crossings);ci=oi=0;result=[]
  for row in rows:
   if row['supported_crossing_end'] is not None:
    ci+=1;accepted=ci<=target
   else:
    oi+=1;accepted=ordinary>0 and oi*keep//ordinary>(oi-1)*keep//ordinary
   if accepted:result.append(row)
  return result
 retained=select(candidates,policy)
 return {'method':mode,'policy':policy,'origin_xz':origin,'spine':spine,'bounds':[lo,hi],'authored_corridor_candidates':candidates,'retained':retained,'corridor_tests':corridor_tests,'counterfactual_policies':{p:[r['id'] for r in select(candidates,p)] for p in ['alternating_half','crossing_priority_quarter']}}
manifest={k:json.loads(v['content/world/metropolis.json']) for k,v in raw.items()}
for version,m in manifest.items():
 policy='alternating_half' if version=='prior' else 'crossing_priority_quarter'
 models[version]={mode:calculate(m,mode,policy) for mode in ['float64_scalar','rounded_f32_scalar']}
 (OUT/f'{version}-calculated.json').write_text(json.dumps(models[version],indent=2)+'\n')
def ids(rows):return [x['id'] for x in rows]
def info(version):
 a,b=models[version].values()
 return {'manifest_population':len(manifest[version]['pedestrians']),'calculated_corridor_ids':ids(b['authored_corridor_candidates']),'calculated_retained_ids':ids(b['retained']),'calculated_crossing_ids':[r['id'] for r in b['retained'] if r['supported_crossing_end'] is not None],'both_arithmetic_models_agree_on_candidates':ids(a['authored_corridor_candidates'])==ids(b['authored_corridor_candidates']),'both_arithmetic_models_agree_on_retained':ids(a['retained'])==ids(b['retained']),'counterfactual_policies':b['counterfactual_policies']}
old=info('prior');new=info('current');oldset=set(old['calculated_retained_ids']);newset=set(new['calculated_retained_ids']);literal=old['calculated_retained_ids'][::2]
oldm={p['id']:p for p in manifest['prior']['pedestrians']};newm={p['id']:p for p in manifest['current']['pedestrians']}
manifest_changes={'old_population':len(oldm),'new_population':len(newm),'added_ids':sorted(newm.keys()-oldm.keys()),'removed_ids':sorted(oldm.keys()-newm.keys()),'changed_rows':[{ 'id':i,'prior':oldm[i],'current':newm[i],'changed_fields':[k for k in sorted(oldm[i].keys()|newm[i].keys()) if oldm[i].get(k)!=newm[i].get(k)]} for i in sorted(oldm.keys()&newm.keys()) if oldm[i]!=newm[i]],'traffic_paths_exact_json_equal':manifest['prior']['traffic_paths']==manifest['current']['traffic_paths']}
result={'status':'PARTIAL: translated Python source calculation, NOT Rust factory or native proof','prior':old,'current':new,'density_change':info('change'),'manifest_changes':manifest_changes,'calculated_identity_comparison':{'current_is_subset_of_actual_calculated_prior':newset<=oldset,'intersection':sorted(oldset&newset),'new_not_in_prior':sorted(newset-oldset),'prior_removed':sorted(oldset-newset),'literal_prior_even_half':literal,'literal_prior_odd_half':old['calculated_retained_ids'][1::2],'current_equals_literal_even_ordered':new['calculated_retained_ids']==literal,'current_equals_literal_even_set':newset==set(literal),'missing_from_literal_even':sorted(set(literal)-newset),'added_against_literal_even':sorted(newset-set(literal))},'limits':['Python float64 and explicitly rounded scalar f32 calculations are not glam/SIMD/Rust factory execution.','Current and historical manifests and selector code are pinned separately; counts are not identity proof.','Factory/native confirmation requires exact source-local Rust diagnostic output, not a geometry reimplementation.']}
(OUT/'comparison.json').write_text(json.dumps(result,indent=2)+'\n')
print(json.dumps({k:v for k,v in result.items() if k not in ['manifest_changes','limits']},indent=2))
print('EXACT manifest facts:',json.dumps({'old_population':len(oldm),'new_population':len(newm),'added_ids':len(manifest_changes['added_ids']),'removed_ids':len(manifest_changes['removed_ids']),'changed_rows':len(manifest_changes['changed_rows']),'traffic_paths_equal':manifest_changes['traffic_paths_exact_json_equal']}))
