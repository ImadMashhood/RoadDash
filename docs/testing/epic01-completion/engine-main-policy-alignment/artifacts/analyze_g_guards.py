from pathlib import Path
import json,re,struct,hashlib,collections
O=Path(__file__).resolve().parent;D=O/'stage-g-main-policy';folder=D/'guard-observations';report=json.loads((folder/'first-backend.json').read_text());raw_lines=(folder/'probe.txt').read_text().splitlines();F=json.loads((O/'checks/027-new9a-stage-f-four-accepted-replay-shape-distance/four-accepted-replay.json').read_text())['accepted_results']
def bits(x):return struct.unpack('<I',struct.pack('<f',float(x)))[0]
def vec(text,label,kind='Vec3'):
 m=re.search(re.escape(label)+r': '+kind+r'\(([^)]+)\)',text);assert m,(label,text);return [bits(x.strip())for x in m[1].split(',')]
def arr(text,label):
 m=re.search(re.escape(label)+r'=\[([^]]+)\]',text);assert m;return [bits(x.strip())for x in m[1].split(',')]
observations=[]
for lineno,line in enumerate(raw_lines,1):
 if not line.startswith('RAGDOLL_BUFFER_CERTIFICATE'):continue
 def integer(k):return int(re.search(k+r'=(\d+)',line)[1])
 def scalar(k):return bits(re.search(k+r'=([-+0-9.eE]+)',line)[1])
 target=line.split('target_pose=',1)[1].split(' moving_half=',1)[0]
 inp={'c1':vec(line,'c1'),'c2':vec(line,'c2'),'q1':vec(line,'q1','Quat'),'q2':vec(line,'q2','Quat'),'moving_half':arr(line,'moving_half'),'fixed_center':vec(target,'translation'),'fixed_half':arr(line,'fixed_half'),'incoming_fraction':scalar('incoming_fraction')}
 matches=[]
 for r in F:
  p=r['captured_input'];q=r['captured_proxy_query'];t=r['captured_selected_target_pose']
  if p['fast_shape']['kind']!='Cuboid':continue
  expect={'c1':q['fast_sweep']['c1']['bits'],'c2':q['fast_sweep']['c2']['bits'],'q1':q['fast_sweep']['q1_bits'],'q2':q['fast_sweep']['q2_bits'],'moving_half':p['fast_shape']['half_extents']['bits'],'fixed_center':t['translation']['bits'],'fixed_half':p['target_shape']['half_extents']['bits'],'incoming_fraction':q['max_fraction']['bits']}
  if inp==expect and integer('moving_collider_user_data')==int(p['fast_user_data_hex'],16)and integer('target_collider_user_data')==int(p['target_user_data_hex'],16)and scalar('hit_fraction')==q['output']['fraction']['bits']:
   matches.append({'F_pair_id':r['pair_id'],'F_measurement_update':r['measurement_update'],'certificate_input_and_identity_bits_exact':True,'G_tick_not_exported_not_inferred':True})
 observations.append({'log_line':lineno,'raw_line_sha256':hashlib.sha256(line.encode()).hexdigest(),'body_user_data':integer('body_user_data'),'moving_collider_user_data':integer('moving_collider_user_data'),'target_collider_user_data':integer('target_collider_user_data'),'hit_fraction_f32bits':scalar('hit_fraction'),'actual_cert_input_bits':inp,'matched_prior_F_geometric_inputs':matches,'guard_evidence':'Existing positive-discard branch logs only after all binding/capability guards and unchanged certificate return success. F did not execute these guards.'})
mode_facts=[]
for mode in report['modes']:
 bodies=mode['first_after_sync_before_simulation']['bodies'];identity=lambda p:p is not None and list(map(bits,p['translation']))==[0,0,0]and list(map(bits,p['rotation_xyzw']))==[0,0,0,1065353216]
 mode_facts.append({'mode':mode['mode'],'actual_coverage_delta':mode['coverage_delta'],'first_sync_only':{'owned_bodies':len(bodies),'effective_policies':dict(collections.Counter(b['backend_ccd']['effective_compatibility']for b in bodies)),'hard_ccd_enabled':dict(collections.Counter(str(b['backend_ccd']['enabled_flag'])for b in bodies)),'all_single_collider':all(b['backend_ccd']['collider_count']==1 for b in bodies),'all_local_COM_zero':all(b['backend_ccd']['local_com']==[0.0,0.0,0.0]for b in bodies),'exact_identity_collider_parent_pose_count':sum(identity(b['backend_collider']['parent_pose'])for b in bodies)},'scope':'Snapshot facts are first Sync only. Successful positive branch is direct runtime guard evidence; transient guard values are not individually dumped.'})
expected=sum(m['coverage_delta'][5]for m in report['modes']);assert len(observations)==expected==5
out={'scope':'Separate actual G guard run, not retroactive F guard execution','positive_log_limit':16,'actual_positive_trace_lines':len(observations),'matches_existing_positive_counter':True,'observed_modes':mode_facts,'positive_identity_inputs':observations,'original_peaks_exact':True,'causal_bad_cast_or_performance_claim':False};(D/'GUARD_SUMMARY.json').write_text(json.dumps(out,indent=2)+'\n');print(json.dumps({'positive_lines':len(observations),'matched_F_inputs':sum(bool(r['matched_prior_F_geometric_inputs'])for r in observations),'mode_facts':mode_facts},indent=2))
