import copy, hashlib, importlib.util, json, py_compile
from pathlib import Path
root=Path('/home/imad/Documents/ChatGPT/RoadRash'); script=root/'docs/testing/epic01-completion/scripts/run_native14.py'
spec=importlib.util.spec_from_file_location('native14',script);m=importlib.util.module_from_spec(spec);spec.loader.exec_module(m)
rows=[]
for i in [0,34]:
 for x,z in [(-.36,-1.05),(-.36,1.05),(.36,-1.05),(.36,1.05)]: rows.append(dict(sample=i,corner=[x,z],support=100,point=[0.,1.,0.],normal=[0.,1.,0.]))
for i in [0,60]:
 for j in range(4): rows.append(dict(walking_sample=i,support=100,point=[j*.1,1.,0.],normal=[0.,1.,0.]))
for i in [0,60]: rows.append(dict(walking_volume_sample=i,full_factory_body_static_clear=True,supported=True,position=[i*.1,1.,0.],actual_factory_local_bounds=[[-.4,-.07,-.4],[.4,2.37,.4]]))
controls=[]
def check(name, edit, expected=None):
 r=dict(preflight=copy.deepcopy(rows));edit(r);f=[];m.check_body_preflight(r,f)
 assert (not f if expected is None else expected in f),(name,f)
 controls.append(dict(name=name,expected=expected or 'accept',actual_failures=f,passed=True))
check('valid_exported_full_body_and_support',lambda r:None)
check('nonempty_legacy_support_alone_insufficient',lambda r:r['preflight'].__delitem__(slice(-2,None)),'missing_full_factory_body_endpoint_witnesses')
check('missing_preflight',lambda r:r.pop('preflight'),'missing_or_malformed_body_preflight')
check('malformed_row',lambda r:r['preflight'].append(None),'missing_or_malformed_body_preflight')
check('false_fullbody_clear',lambda r:r['preflight'][-1].update(full_factory_body_static_clear=False),'full_factory_body_endpoint_not_clear_and_supported')
check('false_fullbody_support',lambda r:r['preflight'][-1].update(supported=False),'full_factory_body_endpoint_not_clear_and_supported')
check('wrong_endpoint',lambda r:r['preflight'][-1].update(walking_volume_sample=59),'missing_full_factory_body_endpoint_witnesses')
check('nonfinite_position',lambda r:r['preflight'][-1].update(position=[float('nan'),0,0]),'invalid_full_factory_body_endpoint_position')
check('degenerate_bounds',lambda r:r['preflight'][-1].update(actual_factory_local_bounds=[[0,0,0],[0,1,1]]),'invalid_actual_factory_bounds')
check('inconsistent_bounds',lambda r:r['preflight'][-1]['actual_factory_local_bounds'][1].__setitem__(1,2.4),'inconsistent_actual_factory_bounds')
check('missing_bike_support',lambda r:r['preflight'].pop(0),'missing_bike_endpoint_support_witnesses')
check('duplicate_bike_corner',lambda r:r['preflight'][1].update(corner=r['preflight'][0]['corner']),'invalid_or_duplicate_bike_support_corners')
check('wall_normal_not_support',lambda r:r['preflight'][0].update(normal=[1.,0.,0.]),'invalid_bike_support_witnesses')
check('missing_walker_support',lambda r:r['preflight'].pop(8),'missing_walking_endpoint_support_witnesses')
for key in ['failed_preflight','walking_volume_segment','static_intersections_max8','support_ray_origin']:
 check('reject_'+key,lambda r,key=key:r['preflight'].append({key:0}),'preflight_contains_failure_diagnostics')
# Existing revision2 preparation controls, execute in isolated namespace with final write redirected.
prefix="import copy,hashlib,importlib.util,json\nfrom pathlib import Path\nroot=Path('/home/imad/Documents/ChatGPT/RoadRash');script=(root/'docs/testing/epic01-completion/scripts/run_native14.py');spec=importlib.util.spec_from_file_location('native14_preparation_only',script);module=importlib.util.module_from_spec(spec);spec.loader.exec_module(module)\nw=dict(ready=True,error=None,countdown_start_requests=1,render_polls=3,requested_fixed_elapsed=.5,completed_fixed_elapsed=.516666667,requested_sim_tick=18,completed_sim_tick=19,initial_race_elapsed=0.,completed_race_elapsed=0.,initial_countdown=3.,completed_countdown=2.9833333,active_physics_contexts=1)\nhuman=dict(preparation_query_warmup=w,preparation_actor_isolation=dict(tick=18,retired_roots=20,retired_entities_including_descendants=100,first32_retired_entity_ids=list(range(1000,1032)),ordinary_backend_removals_synced=True),samples=[dict(tick=20)])\nhealth=dict(preparation_query_warmup=copy.deepcopy(w),captures=[dict(label='initial',tick=19)],terminal_tick=20)\ncontrols=[]\ndef check(name,payload,is_human,expected=None):\n failures=[];module.check_preparation(payload,is_human,failures);ok=(not failures)if expected is None else expected in failures;assert ok,(name,failures);controls.append(dict(name=name,expected='accept exported preparation'if expected is None else expected,actual_failures=failures,passed=True))\ncheck('valid_human_exported_preparation',copy.deepcopy(human),True)\ncheck('valid_health_exported_preparation',copy.deepcopy(health),False)\nfor name,key,value,expected in [('not_ready','ready',False,'query_warmup_not_ready_or_error'),('double_countdown_start','countdown_start_requests',2,'countdown_not_started_exactly_once'),('zero_fixed_time','completed_fixed_elapsed',.5,'completed_fixed_time_did_not_advance'),('zero_sim_tick','completed_sim_tick',18,'completed_native_sim_tick_did_not_advance'),('nonzero_race_elapsed','completed_race_elapsed',.016,'preparation_did_not_preserve_race_elapsed_zero'),('no_active_context','active_physics_contexts',0,'no_active_physics_context_after_preparation')]:\n p=copy.deepcopy(human);p['preparation_query_warmup'][key]=value;check(name,p,True,expected)\nfor name,key,value,expected in [('isolation_after_request','tick',19,'isolation_not_before_same_countdown_request'),('incoherent_retired_counts','retired_entities_including_descendants',19,'invalid_or_missing_retired_actor_counts'),('unsynced_backend','ordinary_backend_removals_synced',False,'retired_backend_handles_not_reported_removed')]:\n p=copy.deepcopy(human);p['preparation_actor_isolation'][key]=value;check(name,p,True,expected)\np=copy.deepcopy(human);p['samples'][0]['tick']=18;check('human_armed_before_preparation',p,True,'human_measurement_precedes_completed_preparation')\np=copy.deepcopy(health);p['captures'][0]['tick']=18;check('health_setup_before_preparation',p,False,'health_initial_setup_precedes_completed_preparation')\np=copy.deepcopy(health);p['terminal_tick']=19;check('health_terminal_before_arming',p,False,'health_terminal_precedes_armed_experiment')\nold=root/'docs/testing/epic01-completion/ai/outcome-e088-native14';check('historical_e088_schema_remains_insufficient',json.loads((old/'human-hit60-default-human-contact-native.json').read_text()),True,'missing_preparation_query_warmup')\n"
ns={};exec(compile(prefix,'revision2-preparation-controls','exec'),ns);prep=ns['controls'];assert len(prep)==15
py_compile.compile(str(script),doraise=True)
archive=script.with_name('run_native14_revision2.py'); oldsha=hashlib.sha256(archive.read_bytes()).hexdigest();assert oldsha=='e54aec3cb872619e992dbe47612c715c8ba24fb951b9b124e9bee43b0d9e4fbb'
sha=hashlib.sha256(script.read_bytes()).hexdigest();assert script.read_bytes()==(root/'docs/testing/epic01-completion/scripts/run_native14.py').read_bytes()
value=dict(preparation_revision=3,runner_sha256=sha,archived_revision2_sha256=oldsha,native_execution_performed=False,cargo_or_runtime_edits=False,syntax_compilation_passed=True,body_schema_control_count=len(controls),controls=controls,unchanged_preparation_control_count=len(prep),preparation_controls=prep,limits='Full61 poses and every segment remain frozen-source enforcement. Outer runner validates exported endpoint witnesses, not backend geometry replay.',all_native_cases_pending_for_revision=True)
(root/'docs/testing/epic01-completion/native14-runner-revision3-validation.json').write_text(json.dumps(value,indent=2)+'\n');print(json.dumps({k:value[k] for k in ['runner_sha256','body_schema_control_count','unchanged_preparation_control_count','native_execution_performed']},indent=2))
