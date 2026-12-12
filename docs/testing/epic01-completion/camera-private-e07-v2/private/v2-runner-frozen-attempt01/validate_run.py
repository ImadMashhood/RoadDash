#!/usr/bin/env python3
"""Strict actual-observation/capture validation; no synthetic expected camera formula."""
import hashlib,json,math,struct,zlib
from pathlib import Path
from focus_audit import audit_row

def validate(probe,case,check_files=True):
 errors=[];rows=probe.get('rows',[]);body_states=probe.get('body_states_exact_u32_bits',[])
 if not case.get('event_verified'):errors.append('required physical event absent')
 if not case.get('event_inside_captured_lead_tail'):errors.append('physical event not covered by captured lead/tail')
 if not case.get('capture_complete'):errors.append('capture receipt incomplete')
 if case.get('pending') or case.get('capture_drops') or case.get('capture_errors'):errors.append('pending/dropped/failed capture')
 if not rows:errors.append('no actual camera rows')
 asset_checks=case.get('asset_readiness_through_requests_and_ACKs',[])
 request_checks=[c for c in asset_checks if c['stage']=='request'];ack_checks=[c for c in asset_checks if c['stage']=='ACK']
 if len(request_checks)!=480 or len(ack_checks)!=480:errors.append(f'readiness evidence coverage incomplete: {len(request_checks)}/480 requests, {len(ack_checks)}/480 ACKs')
 if any(not c['ready'] for c in asset_checks):errors.append('actual required asset/scene readiness false')
 focus_errors=[];focus_observable_zero=0
 cohorts={0:0,1:0};indices={r['frame']:r for r in rows}
 for row in rows:
  if not row['authoritative_body_transform_velocity_unchanged_during_presentation']:errors.append('presentation-time body mutation')
  before=row.get('body_state_before');after=row.get('body_state_after')
  if not isinstance(before,int) or not isinstance(after,int) or not 0<=before<len(body_states) or not 0<=after<len(body_states):errors.append('raw body-bit state missing')
  elif body_states[before]!=body_states[after]:errors.append('raw pre/post body-bit inequality')
  if row['camera_count']!=1:errors.append('camera count')
  if row.get('pre_body_count',0)<1 or row.get('post_body_count',0)<1:errors.append('empty authoritative body census')
  focus=audit_row(row)
  if not focus['valid']:errors.append(focus['reason'])
  if 'error_m' in focus:focus_errors.append(focus['error_m'])
  if row['fixed_tick_delta']==0 and focus.get('moving_interpolation_observable'):focus_observable_zero+=1
  camera=row['camera'];decision=row['production_decision']
  if not camera or not decision:errors.append('missing actual camera producer/final pose');continue
  if camera['local_matrix']!=decision['camera_local_matrix']:errors.append('camera overridden after production producer')
  if not all(math.isfinite(v) for v in camera['final_propagated_matrix']):errors.append('nonfinite actual camera')
  if not 0<=row['fixed_overstep_fraction']<1.000001:errors.append('invalid interpolation phase')
  moving=any(abs(r['speed'])>1 for r in row['riders']) or decision['recovering']
  if moving and row['fixed_tick_delta'] in cohorts:cohorts[row['fixed_tick_delta']]+=1
 if not all(cohorts.values()):errors.append('missing moving genuine zero/one fixed-tick cohort')
 if not focus_observable_zero:errors.append('no actual zero-tick history span/interpolation observation')
 acknowledgements=case.get('acknowledgements',[]);wanted=case.get('requested_consecutive_frames',0)
 if len(acknowledgements)!=wanted or wanted!=480:errors.append(f'incomplete frame sequence: {len(acknowledgements)}/{wanted} ACKs; required480')
 request_ids=[a['requested_frame'] for a in acknowledgements];probe_ids=[a['probe_frame'] for a in acknowledgements]
 if len(set(request_ids))!=len(request_ids):errors.append('actual duplicate rendered-frame request IDs')
 if len(set(probe_ids))!=len(probe_ids):errors.append('actual duplicate probe frame capture')
 missing=sorted(set(range(1,wanted+1))-set(request_ids));unexpected=sorted(set(request_ids)-set(range(1,wanted+1)))
 if missing:errors.append('missing rendered-frame request IDs: '+','.join(map(str,missing)))
 if unexpected:errors.append('unexpected rendered-frame request IDs: '+','.join(map(str,unexpected)))
 event_active=case.get('event_active_tick')
 if not isinstance(event_active,int) or len({a.get('requested_active_tick') for a in acknowledgements if isinstance(a.get('requested_active_tick'),int) and a['requested_active_tick']<event_active})<15 or len({a.get('requested_active_tick') for a in acknowledgements if isinstance(a.get('requested_active_tick'),int) and a['requested_active_tick']>event_active})<30:errors.append('insufficient captured actual active-tick event lead/tail')
 files=[]
 for ack in acknowledgements:
  if ack['ack_tick']-ack['requested_tick']>240:errors.append('capture ACK exceeds deadline')
  row=indices.get(ack['probe_frame'])
  if row is None or row['tick']!=ack['requested_tick'] or row['active_tick']!=ack['requested_active_tick']:errors.append('capture request not bound to actual probe frame/tick')
  if check_files:
   p=Path(ack['path'])
   if not p.is_file():errors.append('acknowledged frame file missing');continue
   data=p.read_bytes()
   if data[:8]!=b'\x89PNG\r\n\x1a\n' or len(data)<24:errors.append('invalid PNG');continue
   width,height=struct.unpack('>II',data[16:24])
   if width!=ack['width'] or height!=ack['height'] or min(width,height)<=0:errors.append('PNG/ACK dimensions mismatch')
   offset=8;ended=False
   while offset+12<=len(data):
    size=struct.unpack('>I',data[offset:offset+4])[0];tag=data[offset+4:offset+8];chunk=data[offset+8:offset+8+size]
    if offset+12+size>len(data) or zlib.crc32(tag+chunk)!=struct.unpack('>I',data[offset+8+size:offset+12+size])[0]:errors.append('corrupt PNG chunk');break
    offset+=12+size
    if tag==b'IEND':ended=True;break
   if not ended or offset!=len(data):errors.append('incomplete PNG')
   files.append({'path':str(p),'bytes':len(data),'sha256':hashlib.sha256(data).hexdigest(),'requested_frame':ack['requested_frame'],'probe_frame':ack['probe_frame'],'tick':ack['requested_tick']})
 return {'functional_observation_passed':not errors,'errors':sorted(set(errors)),'moving_tick_cohorts':cohorts,'focus_anchor_max_error_m':max(focus_errors,default=None),'interpolation_observable_zero_tick_frames':focus_observable_zero,'rows':len(rows),'frame_manifest':files,'human_readability_approved':False,'physical_refresh_claim':False,'P04_004_complete':False}
if __name__=='__main__':
 import argparse
 p=argparse.ArgumentParser();p.add_argument('probe',type=Path);p.add_argument('case',type=Path);a=p.parse_args()
 result=validate(json.loads(a.probe.read_text()),json.loads(a.case.read_text()));print(json.dumps(result,indent=2));raise SystemExit(0 if result['functional_observation_passed'] else 1)
