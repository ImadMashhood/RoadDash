"""Approved external activation only. Own isolated artifacts; no application hook."""
from pathlib import Path
import argparse,json,os,subprocess,shutil,struct,time,hashlib,atexit,math
import run_physical_qualification as h
O=Path(__file__).resolve().parent;LABEL='new9a-stage-f-ccd-witness'
p=argparse.ArgumentParser();p.add_argument('--attempt',required=True);a=p.parse_args();D=O/'checks'/a.attempt;D.mkdir(parents=True,exist_ok=False);(D/'tmp').mkdir()
ROOT=O/LABEL;T=O/'targets'/LABEL;seal=json.loads((O/'frozen'/LABEL/'attestation.json').read_text());before=h.manifest(ROOT);assert before['source_manifest_sha256']==seal['exact_source_manifest_sha256'];assert h.digest(Path(seal['binary']))==seal['binary_sha256'];assert h.digest(T/'release/road-dash')==seal['binary_sha256'];h.write(D/'source-before.json',before);shutil.copyfile(__file__,D/'runner.py')
markers=sorted((T/'release/.fingerprint').glob('road-dash-*/bin-road-dash.json'),key=lambda p:p.stat().st_mtime_ns);assert markers;binmeta=json.loads(markers[-1].read_text());expected=next(dep[3]for dep in binmeta['deps']if dep[1]=='road_dash')
def library(name,package,expected):
 matches=[]
 for marker in (T/'release/.fingerprint').glob(package+'-*/lib-'+name):
  try:value=int.from_bytes(bytes.fromhex(marker.read_text().strip()),'little')
  except ValueError:continue
  suffix=marker.parent.name[len(package)+1:];lib=T/'release/deps'/('lib'+name+'-'+suffix+'.rlib')
  if value==expected and lib.exists():matches.append((marker,lib))
 assert matches,(name,expected);assert len({h.digest(lib)for _,lib in matches})==1
 return matches[0]
marker,lib=library('road_dash','road-dash',expected);libraries={'road_dash':lib};libmeta=json.loads(marker.with_suffix('.json').read_text());binding={'binary_marker':str(markers[-1]),'binary_sha256':seal['binary_sha256'],'self_library_expected_fingerprint':expected,'self_library_marker':str(marker),'dependencies':{}}
for name in ['bevy','bevy_rapier3d','serde_json']:
 expected=next(dep[3]for dep in libmeta['deps']if dep[1]==name);m,l=library(name,name,expected);libraries[name]=l;binding['dependencies'][name]={'expected_fingerprint':expected,'marker':str(m),'library':str(l),'sha256':h.digest(l)}
adapter_marker=Path(binding['dependencies']['bevy_rapier3d']['marker'])
adapter_metadata=json.loads(adapter_marker.with_suffix('.json').read_text())
rapier_expected=next(dep[3]for dep in adapter_metadata['deps']if dep[1]=='rapier3d')
rapier_marker,rapier_library=library('rapier3d','rapier3d',rapier_expected)
rapier_metadata=json.loads(rapier_marker.with_suffix('.json').read_text())
binding['actual_rapier']={'library':str(rapier_library),'sha256':h.digest(rapier_library),'expected_fingerprint':rapier_expected,'marker':str(rapier_marker),'features':rapier_metadata['features'],'unsync_callbacks_enabled':'unsync-callbacks'in rapier_metadata['features']}
binding['rlibs']={k:{'path':str(v),'sha256':h.digest(v)}for k,v in libraries.items()};h.write(D/'dependency-binding.json',binding)
env={k:v for k,v in os.environ.items()if not k.startswith('ROADDASH_')and k!='CARGO_TARGET_DIR'};env.update(ROADDASH_FIXED_EXECUTOR='single',BEVY_ASSET_ROOT=str(ROOT),TMPDIR=str(D/'tmp'))
record={'status':'compiling_external_probes','source_sha256':before['source_manifest_sha256'],'binary_sha256':seal['binary_sha256'],'root_target_or_Cargo':False,'four_original_tests_tracing':'disabled only','cases':[],'native_or_performance_claim':False};h.write(D/'execution.json',record)
def failed_attempt_fence():
 if 'source_unchanged'in record:return
 try:
  after=h.manifest(ROOT);h.write(D/'source-after.json',after)
  record.update(source_unchanged=before==after,binary_unchanged=h.digest(Path(seal['binary']))==seal['binary_sha256'],rlibs_unchanged=all(h.digest(path)==binding['rlibs'][k]['sha256']for k,path in libraries.items()))
 except Exception as error:record['fence_error']=type(error).__name__+': '+str(error)
 h.write(D/'execution.json',record)
atexit.register(failed_attempt_fence)
shutil.copyfile(O/'ccd_event_json.rs',D/'ccd_event_json.rs')
record['external_source_sha256']={name:h.digest(O/name)for name in ['ccd_suite_probe.rs','ccd_high_probe.rs','ccd_event_json.rs','ccd_controls_probe.rs']}
h.write(D/'execution.json',record)
for name in ['ccd_controls_probe','ccd_suite_probe','ccd_high_probe']:
 source=O/(name+'.rs');shutil.copyfile(source,D/source.name)
 command=['rustup','run','1.97.1','rustc','--edition=2021',str(source),'--crate-name',name,'-C','opt-level=3','-C','codegen-units=1','-C','target-cpu=x86-64','-L','dependency='+str(T/'release/deps')]
 for crate,path in libraries.items():command+=['--extern',crate+'='+str(path)]
 command+=['-o',str(D/name)];result=h.run(command,ROOT,env,D/(name+'-rustc.txt'),300);record['cases'].append(dict(operation='compile',probe=name,**result));h.write(D/'execution.json',record)
 if result['exit_code']!=0:record['status']='external_compile_failure_retained';h.write(D/'execution.json',record);raise SystemExit(2)
result=h.run([str(D/'ccd_controls_probe'),str(D/'recorder-controls.json')],ROOT,env,D/'recorder-controls.txt',30)
record['cases'].append(dict(operation='bounded_recorder_controls',**result));h.write(D/'execution.json',record)
if result['exit_code']!=0:record['status']='recorder_control_failure_retained';h.write(D/'execution.json',record);raise SystemExit(2)
for enabled in ['disabled','enabled']:
 output=D/('suite-'+enabled+'.json');metadata=D/('suite-'+enabled+'-metadata.json');result=h.run([str(D/'ccd_suite_probe'),enabled,str(output),str(metadata)],ROOT,env,D/('suite-'+enabled+'.txt'),180);record['cases'].append(dict(operation='public18_suite',tracing=enabled,**result));h.write(D/'execution.json',record)
 if result['exit_code']!=0:record['status']='public_suite_failure_retained';h.write(D/'execution.json',record);raise SystemExit(2)
f64={'initial_mechanical_energy_j','peak_mechanical_energy_j','headless_wall_ms'}
def typed(v,k):return struct.pack('<d'if k in f64 else'<f',v).hex()if isinstance(v,float)else v
reference=json.loads((O/'checks/022-new9a-stage-e-physical-release/ragdoll-lab.json').read_text());comparisons={}
for name in ['disabled','enabled']:
 rows=json.loads((D/('suite-'+name+'.json')).read_text());assert len(rows)==len(reference)==18;differences=[]
 for original,row in zip(reference,rows):
  assert original.keys()==row.keys()
  for k in row:
   if k!='headless_wall_ms'and typed(original[k],k)!=typed(row[k],k):differences.append({'scenario':row['scenario'],'mode':row['mode'],'field':k,'E':original[k],name:row[k],'E_typed':typed(original[k],k),'candidate_typed':typed(row[k],k)})
 comparisons[name]={'all18_exact_to_E':not differences,'differences':differences}
h.write(D/'suite-passivity.json',comparisons);record['public18_passivity']=comparisons
if not all(x['all18_exact_to_E']for x in comparisons.values()):record['status']='passivity_failed_NO_witness_trust';h.write(D/'execution.json',record);raise SystemExit(3)
print('all18 disabled/enabled bit-exact to E; proceeding per-rig High captures',flush=True)
high_checks={}
for rig,mode in [('baseline','baseline'),('anatomy','biomechanical')]:
 paths={}
 for enabled in ['disabled','enabled']:
  output=D/('high-'+rig+'-'+enabled+'.json');paths[enabled]=output
  result=h.run([str(D/'ccd_high_probe'),str(output),rig,enabled],ROOT,env,D/('high-'+rig+'-'+enabled+'.txt'),180);record['cases'].append(dict(operation='High900',rig=rig,tracing=enabled,**result));h.write(D/'execution.json',record)
  if result['exit_code']!=0:record['status']='High_failure_retained';h.write(D/'execution.json',record);raise SystemExit(2)
 left=json.loads(Path(str(paths['disabled'])+'.trajectory.json').read_text());right=json.loads(Path(str(paths['enabled'])+'.trajectory.json').read_text());assert len(left)==len(right)==900
 raw=json.loads(Path(str(paths['enabled'])+'.ccd.json').read_text());expected=next(r['max_anchor_error_m']for r in reference if r['mode']==mode and r['scenario']=='ejection_high');peaks={flag:json.loads(path.read_text())['modes'][0]['max_anchor_error_bits']for flag,path in paths.items()}
 hashes={flag:[hashlib.sha256(json.dumps(row,sort_keys=True,separators=(',',':')).encode()).hexdigest()for row in rows]for flag,rows in [('disabled',left),('enabled',right)]};h.write(D/('high-'+rig+'-trajectory-sha256.json'),hashes)
 mismatch=next(({'measurement_update':i+1,'disabled':x,'enabled':y}for i,(x,y)in enumerate(zip(left,right))if x!=y),None)
 if mismatch:h.write(D/('high-'+rig+'-first-mismatch.json'),mismatch)
 def invalid_numeric_or_descriptor(value):
  if isinstance(value,float):return not math.isfinite(value)
  if isinstance(value,list):return any(invalid_numeric_or_descriptor(x)for x in value)
  if isinstance(value,dict):return any(value.get(k)is False for k in ['finite','complete','descriptor_complete'])or any(invalid_numeric_or_descriptor(x)for x in value.values())
  return False
 raw_invalid=invalid_numeric_or_descriptor(raw)
 high_checks[rig]={'updates':900,'invalid_numeric_or_incomplete_shape_descriptor':raw_invalid,'raw_pose_scale_velocity_bits_exact':left==right,'first_mismatch_update':None if mismatch is None else mismatch['measurement_update'],'peak_bits':peaks,'expected_E_peak_bits':struct.unpack('<I',struct.pack('<f',expected))[0],'peaks_match_E':all(v==struct.unpack('<I',struct.pack('<f',expected))[0]for v in peaks.values()),'recorded_events':len(raw['rows']),'dropped_events':raw['dropped'],'incomplete_capture':raw['poisoned_or_incomplete'],'event_kinds':{k:sum(row['event']['kind']==k for row in raw['rows'])for k in sorted({r['event']['kind']for r in raw['rows']})}}
 record['High_checks']=high_checks;h.write(D/'execution.json',record)
after=h.manifest(ROOT);h.write(D/'source-after.json',after);record.update(source_unchanged=before==after,binary_unchanged=h.digest(Path(seal['binary']))==seal['binary_sha256'],rlibs_unchanged=all(h.digest(path)==binding['rlibs'][k]['sha256']for k,path in libraries.items()))
good=all(c['raw_pose_scale_velocity_bits_exact']and c['peaks_match_E']and not c['incomplete_capture']and not c['invalid_numeric_or_incomplete_shape_descriptor']and c['dropped_events']==0 for c in high_checks.values())
record['status']='passive_window_witness_requires_replay'if good and record['source_unchanged']and record['rlibs_unchanged']else'incomplete_or_different_witness_retained';h.write(D/'execution.json',record);print(json.dumps({'status':record['status'],'High_checks':high_checks}),flush=True)
