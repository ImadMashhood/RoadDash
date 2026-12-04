"""Pure mocked/format controls. NO native launch or real signal is sent."""
import importlib.util,json,hashlib,tempfile,types,unittest,signal
from pathlib import Path
from unittest.mock import patch
import run_six
from validate_run import validate
spec=importlib.util.spec_from_file_location('old_format_controls','/tmp/epic01-camera-probe/test_controls.py');old=importlib.util.module_from_spec(spec);spec.loader.exec_module(old)
class V2(unittest.TestCase):
 def test_zero_valid_and_missing_is_not_duplicate_or_readiness_loss(self):
  probe,case=old.Controls().fixtures();self.assertTrue(validate(probe,case,False)['functional_observation_passed'])
  case['acknowledgements']=[a for a in case['acknowledgements']if a['requested_frame']!=9];case['capture_drops']=[9];case['capture_complete']=False
  checks=case['asset_readiness_through_requests_and_ACKs'];checks.pop(next(i for i,c in enumerate(checks)if c['stage']=='ACK'))
  result=validate(probe,case,False);self.assertFalse(result['functional_observation_passed']);self.assertIn('missing rendered-frame request IDs: 9',result['errors']);self.assertFalse(any('duplicate'in e for e in result['errors']));self.assertNotIn('actual required asset/scene readiness false',result['errors'])
 def test_interrupt_finally_records_partial_and_five_unrun_without_process_or_signal(self):
  with tempfile.TemporaryDirectory(prefix='camera-v2-mock-')as folder:
   root=Path(folder);binary=root/'DUMMY-NOT-EXECUTED';binary.write_bytes(b'not executable');source=root/'source';source.write_text('fixture');receipt=root/'source.json';receipt.write_text(json.dumps({'source_files':{'source':hashlib.sha256(source.read_bytes()).hexdigest()},'source_manifest_sha256':'MOCK'}));state=run_six.RunnerState()
   class Child:
    pid=987654321;returncode=None
    def wait(self,timeout):assert timeout==900;state.handle_signal(signal.SIGTERM,None)
   child=Child()
   def spawn(*args):state.active_child=child;state.identity=123;return child
   def cleanup(*args):child.returncode=-15;return {'actions':[{'SIMULATED_signal':'SIGTERM'}],'live_owned_group_after':False}
   args=types.SimpleNamespace(binary=binary,cwd=root,output=root/'result',source_receipt=receipt,sha256=hashlib.sha256(binary.read_bytes()).hexdigest())
   with patch.object(run_six,'spawn_native',side_effect=spawn),patch.object(run_six,'cleanup_owned',side_effect=cleanup),patch.object(run_six,'signal_group')as real_signal:
    self.assertEqual(run_six.run_matrix(args,state),143);real_signal.assert_not_called()
   matrix=json.loads((args.output/'matrix.json').read_text());self.assertEqual(matrix['six_cases'][0]['status'],'interrupted');self.assertEqual(matrix['six_cases'][0]['native_exit_code'],-15);self.assertEqual(sum(r['status']=='unrun'for r in matrix['six_cases']),5);self.assertEqual(matrix['received_signals'][0]['signal'],'SIGTERM');self.assertTrue(all((args.output/f"{r['case']}-{r['software_clock_hz']}"/'execution.json').exists()for r in matrix['six_cases']))
 def test_spawn_window_defers_until_child_registered_without_signal_mask(self):
  state=run_six.RunnerState();child=types.SimpleNamespace(pid=987654321)
  def construct(*args,**kwargs):
   self.assertTrue(state.spawning);state.handle_signal(signal.SIGTERM,None);return child
  with patch.object(run_six.subprocess,'Popen',side_effect=construct),patch.object(run_six,'start_tick',return_value=123),patch.object(run_six.signal,'pthread_sigmask')as mask:
   with self.assertRaises(run_six.RunnerInterrupted):run_six.spawn_native(['MOCK'],Path('/tmp'),{},None,state)
   mask.assert_not_called()
  self.assertIs(state.active_child,child);self.assertEqual(state.identity,123);self.assertFalse(state.spawning)
 def test_reused_same_pid_new_start_is_never_signaled(self):
  child=types.SimpleNamespace(pid=999999,returncode=None,poll=lambda:None)
  with patch.object(run_six,'live_group_members',return_value=[{'pid':999999,'session':999999,'start_tick':456}]),patch.object(run_six,'signal_group')as signals:
   result=run_six.cleanup_owned(child,123,'SIMULATED');self.assertTrue(result['ownership_refused']);signals.assert_not_called()
 def test_unowned_group_never_signaled(self):
  child=types.SimpleNamespace(pid=999999,returncode=None,poll=lambda:None)
  with patch.object(run_six,'live_group_members',return_value=[{'pid':999999,'session':111,'start_tick':456}]),patch.object(run_six,'signal_group')as signals:
   result=run_six.cleanup_owned(child,123,'SIMULATED');self.assertTrue(result['ownership_refused']);signals.assert_not_called()
if __name__=='__main__':unittest.main()
