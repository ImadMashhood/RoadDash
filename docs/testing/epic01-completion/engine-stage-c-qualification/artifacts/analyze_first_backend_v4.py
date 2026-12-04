"""Actual baseline/anatomy body+collider+joint orders and exact pose/equivalence checks."""
from pathlib import Path
import json,re,struct

OUT=Path(__file__).resolve().parent;ROOT=OUT/'first-backend-diagnosis-v4'
ATTEMPTS={'old3732':'009-old3732-original-physical-release','new9a':'010-new9a-original-physical-release',
          'new9a-stage-a-simplex':'012-new9a-stage-a-physical-release',
          'new9a-stage-b-chart':'015-new9a-stage-b-physical-release',
          'new9a-stage-c-body-order':'018-new9a-stage-c-physical-release'}
def bits(x):return struct.pack('<f',x).hex()
def eq(a,b):return len(a)==len(b)and all(bits(x)==bits(y)for x,y in zip(a,b))
def idx(s):return int(re.search(r'index: (\d+)',s).group(1))
summary={'scope':'actual first completed backend phases, all6original peak checks; no repair/certificate attribution',
         'baseline_identity':'actual unique creation-rest XYZ f32bits; not guessed semantic limb name',
         'profiles':{}}
for label,attempt in ATTEMPTS.items():
    d=json.loads((ROOT/label/'first-backend.json').read_text())
    lab=json.loads((OUT/'checks'/attempt/'ragdoll-lab.json').read_text());rows=[]
    for mode in d['modes']:
        original=next(v for v in lab if v['scenario']=='ejection_high'and v['mode']==mode['mode'])
        sync=mode['first_after_sync_before_simulation'];after=mode['first_after_simulation_before_writeback']
        initial={b['entity_bits']:b for b in mode['initial']['bodies']}
        by_id={b['entity_bits']:b for b in sync['bodies']};mismatches=[]
        def role(b):
            if b['anatomical_part']is not None:return {'anatomical_part':b['anatomical_part']}
            p=initial[b['entity_bits']]['translation']
            return {'baseline_creation_rest_xyz':p,'xyz_f32bits':list(map(bits,p))}
        for b in sync['bodies']:
            for field in ['translation','rotation_xyzw']:
                expected=b[field]
                if not eq(b['backend_body']['pose'][field],expected):mismatches.append({'entity':b['entity_bits'],'field':'backendbody_vs_ecs.'+field})
                if not eq(b['backend_collider']['pose'][field],expected):mismatches.append({'entity':b['entity_bits'],'field':'backendcollider_vs_ecs.'+field})
                if not eq(expected,initial[b['entity_bits']][field]):mismatches.append({'entity':b['entity_bits'],'field':'firstsync_ecs_vs_creationrest.'+field})
            if not eq(b['global_affine_columns'][9:12],b['translation']):mismatches.append({'entity':b['entity_bits'],'field':'global_affine_translation_vs_ecs'})
            if b['backend_collider']['parent_body_handle']!=b['ecs_body_handle']:mismatches.append({'entity':b['entity_bits'],'field':'collider_parent_handle'})
            if 'backend_joint'in b:
                j=b['backend_joint'];expected_parent=by_id[b['joint']['parent_bits']]['ecs_body_handle']
                if j['body1']!=expected_parent or j['body2']!=b['ecs_body_handle']:mismatches.append({'entity':b['entity_bits'],'field':'actual_joint_body_bindings'})
        orders={}
        for name,field in [('body','ecs_body_handle'),('collider','ecs_collider_handle'),('joint','ecs_joint_handle')]:
            selected=sorted((b for b in sync['bodies']if b.get(field)is not None),key=lambda b:idx(b[field]))
            orders[name]=[{'handle':idx(b[field]),'entity_index_debug':b['entity_index_debug'],**role(b)}for b in selected]
        charts={'Modern':0,'LegacySineHalf':0,'field_absent_unextended_type':0}
        for b in sync['bodies']:
            if 'backend_joint'not in b:continue
            text=b['backend_joint']['data_debug']
            name='LegacySineHalf'if'angular_coordinate_chart: LegacySineHalf'in text else'Modern'if'angular_coordinate_chart: Modern'in text else'field_absent_unextended_type'
            charts[name]+=1
        row={'mode':mode['mode'],'instrumented_peak_f32_exact_original':bits(mode['max_anchor_error_m'])==bits(original['max_anchor_error_m']),
             'first_sync_fixed_elapsed_s':sync['fixed_elapsed_s'],'first_sync_body_count':len(sync['bodies']),
             'actual_creation_pose_binding_bit_mismatches':mismatches,'has_any_childof':any(b['has_childof']for b in sync['bodies']),
             'kcc_entity_count':sync['kcc_entity_count'],'insertion_orders':orders,
             'all_backend_bodies_including_fixed':sync['all_backend_bodies'],
             'all_backend_colliders_including_fixed':sync['all_backend_colliders'],
             'integration_parameters_debug':sync['integration_parameters_debug'],
             'actual_explicit_backend_joint_chart_counts':charts,
             'unextended_type_convention_by_source':'legacy_sine_half031'if label=='old3732'else'modern036',
             'poststep_before_writeback_is_expected_phase_difference_not_creation_error':True,
             'poststep_max_backend_vs_ecs_distance_m':max(sum((x-y)**2 for x,y in zip(b['translation'],b['backend_body']['pose']['translation']))**.5 for b in after['bodies'])}
        rows.append(row)
        print(label,mode['mode'],'peakexact',row['instrumented_peak_f32_exact_original'],'mismatches',len(mismatches),'kcc',row['kcc_entity_count'],
              'body/collider/jointcounts',[len(v)for v in orders.values()])
    summary['profiles'][label]=rows
(ROOT/'SUMMARY.json').write_text(json.dumps(summary,indent=2)+'\n')
