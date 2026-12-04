"""Synthetic validator/installer controls ONLY; none is native camera evidence."""
import copy,importlib.util,json,subprocess,tempfile,unittest
from pathlib import Path
from validate_run import validate
ROOT=Path(__file__).resolve().parent
class Controls(unittest.TestCase):
 def fixtures(self):
  identity=[1,0,0,0,0,1,0,0,0,0,1,0,0,0,0,1]
  rows=[];acks=[]
  for i in range(480):
   tick=(i+1)//2
   rows.append({'frame':i,'tick':tick,'active_tick':tick,'fixed_elapsed_s':i/120,'input_anchors_before_camera':{'fixed_overstep_fraction':.5,'fixed_elapsed_s':i/120,'sources':[{'rider_entity':123,'recovering':False,'source_translation':[2,0,0],'previous_translation':[0,0,0],'current_translation':[2,0,0],'actual_road_fallback':[0,0,0]}]},'fixed_tick_delta':i%2,'fixed_overstep_fraction':.5,'authoritative_body_transform_velocity_unchanged_during_presentation':True,'pre_body_count':1,'post_body_count':1,'body_state_before':0,'body_state_after':0,'camera_count':1,'camera':{'local_matrix':identity[:],'final_propagated_matrix':identity[:]},'production_decision':{'followed_entity':123,'focus':[1,1.2,0],'fixed_overstep_fraction':.5,'fixed_elapsed_s':i/120,'camera_local_matrix':identity[:],'recovering':False},'riders':[{'speed':2.}]})
   acks.append({'requested_frame':i+1,'requested_tick':tick,'requested_active_tick':tick,'ack_tick':tick+1,'probe_frame':i,'path':'SYNTHETIC-VALIDATOR-NOT-NATIVE.png'})
  return {'rows':rows,'body_states_exact_u32_bits':[{'123':[0]*16}]},{'asset_readiness_through_requests_and_ACKs':[{'stage':stage,'ready':True} for stage in ['request','ACK'] for _ in range(480)],'event_verified':True,'event_active_tick':90,'event_inside_captured_lead_tail':True,'capture_complete':True,'pending':0,'capture_drops':[],'capture_errors':[],'acknowledgements':acks,'requested_consecutive_frames':480}
 def test_format_positive_cannot_close_human_gate(self):
  result=validate(*self.fixtures(),check_files=False);self.assertTrue(result['functional_observation_passed']);self.assertFalse(result['P04_004_complete']);self.assertFalse(result['human_readability_approved']);self.assertFalse(result['physical_refresh_claim'])
 def test_negative_controls(self):
  changes=[lambda p,c:c.update(event_active_tick=5),lambda p,c:c['asset_readiness_through_requests_and_ACKs'][0].update(ready=False),lambda p,c:p['rows'][0]['production_decision'].update(focus=[2,1.2,0]),lambda p,c:(p['body_states_exact_u32_bits'].append({'123':[1]*16}),p['rows'][0].update(body_state_after=1)),lambda p,c:p['rows'][0].update(body_state_after=999),lambda p,c:c.update(event_verified=False),lambda p,c:c.update(event_inside_captured_lead_tail=False),lambda p,c:p['rows'][0].update(authoritative_body_transform_velocity_unchanged_during_presentation=False),lambda p,c:p['rows'][0]['camera']['local_matrix'].__setitem__(12,1),lambda p,c:[r.update(fixed_tick_delta=1) for r in p['rows']],lambda p,c:c['acknowledgements'].pop(),lambda p,c:c['acknowledgements'][0].update(probe_frame=9999),lambda p,c:c['acknowledgements'][0].update(ack_tick=999),lambda p,c:c['acknowledgements'][0].update(probe_frame=1)]
  for change in changes:
   probe,case=self.fixtures();change(probe,case)
   with self.subTest(change=change):self.assertFalse(validate(probe,case,check_files=False)['functional_observation_passed'])
 def test_missing_frame_files_fail(self):self.assertFalse(validate(*self.fixtures())['functional_observation_passed'])
 def test_stage_guards_and_real_source_patch_syntax(self):
  main=Path('/home/imad/Documents/ChatGPT/RoadRash')
  result=subprocess.run(['python3',str(ROOT/'stage.py'),str(main)],capture_output=True,text=True);self.assertNotEqual(result.returncode,0);self.assertIn('refusing main',result.stderr)
  result=subprocess.run(['python3',str(ROOT/'stage.py'),str(main),'--allow-shared-target'],capture_output=True,text=True);self.assertNotEqual(result.returncode,0);self.assertIn('refusing main',result.stderr)
  with tempfile.TemporaryDirectory(prefix='private-camera-alias-') as folder:
   alias=Path(folder);(alias/'src').symlink_to(main/'src',target_is_directory=True)
   result=subprocess.run(['python3',str(ROOT/'stage.py'),str(alias),'--allow-shared-target'],capture_output=True,text=True);self.assertNotEqual(result.returncode,0);self.assertIn('refusing source alias',result.stderr)
  with tempfile.TemporaryDirectory(prefix='private-camera-stage-') as folder:
   p=Path(folder);(p/'src').mkdir()
   for name in ['lib.rs','game.rs']:(p/'src'/name).write_bytes((main/'src'/name).read_bytes())
   (p/'target').symlink_to(main/'target',target_is_directory=True)
   result=subprocess.run(['python3',str(ROOT/'stage.py'),str(p)],capture_output=True,text=True);self.assertNotEqual(result.returncode,0);self.assertIn('without explicit --allow-shared-target',result.stderr)
   result=subprocess.run(['python3',str(ROOT/'stage.py'),str(p),'--allow-shared-target'],capture_output=True,text=True);self.assertEqual(result.returncode,0,result.stderr)
   for name in ['lib.rs','game.rs','private_camera_probe.rs','private_camera_cases.rs']:
    result=subprocess.run(['rustfmt','--edition','2024','--emit','stdout','--config','skip_children=true',str(p/'src'/name)],stdout=subprocess.DEVNULL,stderr=subprocess.PIPE,text=True);self.assertEqual(result.returncode,0,result.stderr)
   result=subprocess.run(['python3',str(ROOT/'stage.py'),str(p)],capture_output=True,text=True);self.assertNotEqual(result.returncode,0)
if __name__=='__main__':unittest.main()
