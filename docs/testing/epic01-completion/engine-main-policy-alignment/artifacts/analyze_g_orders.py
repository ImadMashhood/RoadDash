from pathlib import Path
import json,re,struct
O=Path(__file__).resolve().parent
paths={'old':'first-backend-diagnosis-v4/old3732/first-backend.json','original_new':'first-backend-diagnosis-v4/new9a/first-backend.json','A':'first-backend-diagnosis-v4/new9a-stage-a-simplex/first-backend.json','B':'first-backend-diagnosis-v4/new9a-stage-b-chart/first-backend.json','C':'first-backend-diagnosis-v4/new9a-stage-c-body-order/first-backend.json','D':'stage-d/backend-order/new9a-stage-d-collider-order/first-backend.json','E':'stage-e/backend-order/new9a-stage-e-joint-order/first-backend.json','G':'stage-g-main-policy/backend-order/first-backend.json','current_main':'current-main-sdk-reference/backend-order/actual-main-first-backend.json'}
def num(s):return int(re.search(r'(\d+)',s).group(1))
def bits(x):return struct.pack('<f',x).hex()
def typed(x):
 if isinstance(x,float):return bits(x)
 if isinstance(x,list):return list(map(typed,x))
 if isinstance(x,dict):return {k:typed(v)for k,v in x.items()}
 return x
all={k:{m['mode']:m for m in json.loads((O/v).read_text())['modes']}for k,v in paths.items()};out={}
lab=json.loads((O/'checks/030-new9a-stage-g-original-physical-release/ragdoll-lab.json').read_text())
for mode,m in all['G'].items():
 s=m['first_after_sync_before_simulation'];body=s['bodies'];initial={b['entity_bits']:b for b in m['initial']['bodies']};mismatch=[]
 for b in body:
  for f in ['translation','rotation_xyzw']:
   if typed(b[f])!=typed(initial[b['entity_bits']][f]):mismatch.append([b['entity_bits'],'ECS_vs_initial',f])
   for k in ['backend_body','backend_collider']:
    if typed(b[k]['pose'][f])!=typed(b[f]):mismatch.append([b['entity_bits'],k,f])
 reference=next(x for x in lab if x['mode']==mode and x['scenario']=='ejection_high');assert bits(reference['max_anchor_error_m'])==bits(m['max_anchor_error_m'])
 profiles={}
 for label,mm in all.items():
  snap=mm[mode]['first_after_sync_before_simulation'];bs=snap['bodies'];ranks={b['entity_bits']:i for i,b in enumerate(sorted(bs,key=lambda b:num(b['entity_index_debug'])))}
  role=lambda b:b['anatomical_part']if b['anatomical_part']is not None else ranks[b['entity_bits']]
  order={name:[role(b)for b in sorted((b for b in bs if b.get(f)is not None),key=lambda b:num(b[f]))]for name,f in [('body','ecs_body_handle'),('collider','ecs_collider_handle'),('joint','ecs_joint_handle')]}
  fixed=next(b for b in snap['all_backend_bodies']if b['body_type']=='Fixed');floor=next(c for c in snap['all_backend_colliders']if c['entity_bits']==fixed['entity_bits'])
  profiles[label]={'actual_orders':order,'floor_body_handle':num(fixed['handle']),'floor_collider_handle':num(floor['handle'])}
 # Main-vs-D role-matched initial scalar/pose data (entity handles deliberately excluded).
 def ranked(b):return sorted(b,key=lambda x:num(x['entity_index_debug']))
 diffs=[]
 for a,b in zip(ranked(body),ranked(all['current_main'][mode]['first_after_sync_before_simulation']['bodies'])):
  for f in ['translation','rotation_xyzw','scale','mass_properties','damping','hard_ccd_enabled_component','soft_ccd_prediction_component','shape_type']:
   if typed(a[f])!=typed(b[f]):diffs.append([a['entity_index_debug'],f])
  if 'joint'in a:
   for f in ['local_anchor1','local_anchor2','limits']:
    if typed(a['joint'][f])!=typed(b['joint'][f]):diffs.append([a['entity_index_debug'],'joint.'+f])
 out[mode]={'observed900step_peak_f32_matches_G_lab':True,'G_initial_pose_mismatches':mismatch,'all_profiles_actual_orders':profiles,'G_vs_main_initial_numeric_differences':diffs,'G_vs_main_integration_parameters_equal':s['integration_parameters_debug']==all['current_main'][mode]['first_after_sync_before_simulation']['integration_parameters_debug'],'G_has_physical_parents':any(b['has_childof']for b in body),'actual_KCC_count':s['kcc_entity_count']}
(O/'stage-g-main-policy/ORDER_COMPARISON.json').write_text(json.dumps(out,indent=2)+'\n');print(json.dumps({mode:{'G':x['all_profiles_actual_orders']['G'],'main':x['all_profiles_actual_orders']['current_main'],'pose_mismatches':len(x['G_initial_pose_mismatches']),'numeric_main_differences':len(x['G_vs_main_initial_numeric_differences'])}for mode,x in out.items()},indent=2))
