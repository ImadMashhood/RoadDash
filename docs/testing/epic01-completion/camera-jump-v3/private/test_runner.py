"""Pure mocked runner controls: no actual process or signal."""
import hashlib,json,signal,tempfile,types,unittest,os
from pathlib import Path
from unittest.mock import patch
import run_two_profile_cases as run
class ProfileRunnerTests(unittest.TestCase):
    def test_first_case_failure_leaves_second_unrun_and_flags_follow_sanitation(self):
        with tempfile.TemporaryDirectory(dir=Path(__file__).parent) as temp:
            root=Path(temp);binary=root/'NOT-EXECUTABLE';binary.write_bytes(b'fixture')
            (root/'source').write_text('source');receipt=root/'source.json'
            receipt.write_text(json.dumps({'source_files':{'source':hashlib.sha256((root/'source').read_bytes()).hexdigest()},'source_manifest_sha256':'MOCK'}))
            state=run.RunnerState()
            class Child:
                pid=987654321;returncode=1
                def wait(self,timeout):self.assert_timeout=timeout;return 1
            child=Child();observed=[]
            def spawn(command,cwd,env,log,state):
                observed.append(dict(env));state.active_child=child;state.identity=123;return child
            args=types.SimpleNamespace(binary=binary,cwd=root,output=root/'result',source_receipt=receipt,sha256=hashlib.sha256(binary.read_bytes()).hexdigest())
            with patch.dict(os.environ,{'ROADDASH_UNDECLARED':'must-disappear','ROADDASH_CAMERA_POST_LANDING_PREVIEW':'0'}),patch.object(run,'spawn_native',side_effect=spawn),patch.object(run,'cleanup_owned',return_value={'actions':[],'live_owned_group_after':False}),patch.object(run,'signal_group') as signals:
                self.assertEqual(run.run_matrix(args,state),1);signals.assert_not_called()
            self.assertEqual(len(observed),1);self.assertNotIn('ROADDASH_UNDECLARED',observed[0]);self.assertEqual(observed[0]['ROADDASH_CAMERA_POST_LANDING_PREVIEW'],'1');self.assertEqual(observed[0]['ROADDASH_CAMERA_CRASH_DIAGNOSTIC'],'1')
            self.assertEqual(child.assert_timeout,900)
            data=json.loads((args.output/'matrix.json').read_text());self.assertEqual([r['software_clock_hz'] for r in data['two_profile_cases']],[120,144]);self.assertEqual(data['two_profile_cases'][1]['status'],'unrun');self.assertFalse(data['two_profile_cases'][1]['native_invoked']);self.assertIn('first new-profile case failed',data['two_profile_cases'][1]['unrun_reason'])
    def test_prelanding_comparison_excludes_only_absolute_tick_and_rejects_field_or_phase_change(self):
        import copy
        from compare_prelanding import compare,BASELINE
        original=json.loads(BASELINE.read_text())['cases']['120']
        rows=copy.deepcopy(original['original_fixed_rows_1through75'])
        for row in rows:row['tick']+=20
        case={'fixed_samples':rows,'event_active_tick':75}
        self.assertTrue(compare(case,120,run.BASELINE_SHA256)['passed'])
        case['fixed_samples'][50]['speed']+=0.1
        self.assertFalse(compare(case,120,run.BASELINE_SHA256)['passed'])
        case['fixed_samples'][50]['active_tick']+=1
        self.assertFalse(compare(case,120,run.BASELINE_SHA256)['passed'])
    def test_spawn_interrupt_registration_remains_deferred_without_sigmask(self):
        state=run.RunnerState();child=types.SimpleNamespace(pid=987654321)
        def popen(*args,**kwargs):state.handle_signal(signal.SIGTERM,None);return child
        with patch.object(run.subprocess,'Popen',side_effect=popen),patch.object(run,'start_tick',return_value=123),patch.object(run.signal,'pthread_sigmask') as mask:
            with self.assertRaises(run.RunnerInterrupted):run.spawn_native(['MOCK'],Path('.'),{},None,state)
            mask.assert_not_called()
        self.assertIs(state.active_child,child);self.assertEqual(state.identity,123)
if __name__=='__main__':unittest.main()
