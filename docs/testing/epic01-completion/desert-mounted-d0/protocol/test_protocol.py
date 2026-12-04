"""MOCK ONLY. No native, real subprocess, display, signal, audio or input."""
import copy,json,math,signal,tempfile,unittest,os,subprocess
from pathlib import Path
from unittest.mock import patch
from PIL import Image
import owned_process as owned
import run_mounted_six as runner
from validate_mounted_six import CASES,validate

def fixture(captures,case):
    captures.mkdir(parents=True,exist_ok=True);n=case['ticks'];begin=100;entity=1234;feet=[200,201,202,203]
    actor=dict(entity=entity,mounted_index=case['index'],npc_active=True,has_collider=True,collider_disabled=False,body_disabled=False,pose=dict(position=[0.,1.,0.]))
    evidence=dict(samples=n,expected_samples=n,current_mesh_graph_samples_clear=n,consecutive_fixed_ticks=True,discrete_current_geometry_complete=True,first_error=None,max_signed_render_deficit_m=-.01)
    cycle=dict(observed_full_active_cycle=True,uninterrupted_active=True,moved_both_directions=True,animated_hoof_acceptance=True,route=case['route'],station=case['station'],nominal_period_s=25,consecutive_fixed_rows=1500,visible_gap_render_frames=0,min_across_m=-14.,max_across_m=14.)if case['crossing']else None
    report=dict(errors=[],stage_selection={'Ok':case['label']},independent_stage_completed=True,observer_scope_completed=True,full_plan_completed=False,observer_plan_completed=False,selected_scope='independent_single_stage',outcomes=[dict(label=case['label'],observed=True,begin_tick=begin,end_tick=begin+n+2,cycle=cycle,sampled_native_hoof_geometry=evidence)],sampled_native_hoof_evidence=dict(selected_mounted_stages=1,expected_samples=n,raw_row_count=n,sampled_current_geometry_complete=True),animated_hoof_acceptance=True,loss_mask_bits={'scene_not_ready':1,'target_not_ready':2,'window_changed_observation_only':4,'acknowledgement_dimensions_mismatch':8})
    def raw(key,name,value):
        p=captures/name;p.write_text(json.dumps(value));report[key]={'file':str(p),'bytes':p.stat().st_size}
    bindings=dict(bindings=[dict(root=entity,mounted_index=case['index'],canonical_geometry_fnv1a64='test',mesh_bindings=[dict(leg=i,lower=feet[i],upper=300+i,triangle_count=168,geometry_fnv1a64='test')for i in range(4)])])
    rows=[]
    for i in range(n):
        rows.append(dict(stage=case['label'],tick=begin+i+1,actual_native_hoof_geometry=dict(max_signed_render_deficit_m=-.01,all_current_triangles_clear=True,worst_foot=dict(entity=feet[0]),actual_leg_graphs=[dict(leg=j,upper=[[0.,1.,0.],[0.,0.,0.,1.]],lower=[[0.,-.5,0.],[0.,0.,0.,1.]])for j in range(4)],root=dict(position=[i*.001,1.,0.],rotation_xyzw=[0.,0.,0.,1.]))))
    raw('native_hoof_observations_raw','hooves.json',rows);raw('native_hoof_mesh_identities_raw','identities.json',bindings)
    raw('census_observations_raw','census.json',[dict(tick=begin+i,mounts=[copy.deepcopy(actor)])for i in range(0,n+1,60)])
    if case['crossing']:raw('fixed_crossing_observations_raw','fixed.json',[dict(tick=begin+i+1,mounted_index=case['index'],active=True,across_m=-14.+28.*(i/(n//2-1) if i<n//2 else (n-i-1)/(n//2-1)))for i in range(n)])
    acks=[]
    for i,shot in enumerate(case['shots']):
        p=captures/f'{i}.png';Image.new('RGB',(3,2),'red').save(p)
        acks.append(dict(file=str(p),ready_through_ack=True,acknowledgement=dict(tick=begin+shot+1,width=3,height=2),request=dict(label=case['label'],stage_age_ticks=shot,tick=begin+shot,source_actor=copy.deepcopy(actor),fast_detailed_equivalence=True),readiness_trace=dict(observed_loss_mask=0)))
    report['capture_acknowledgements']=acks;(captures/'observer-report.json').write_text(json.dumps(report));return report
class FakeChild:
    pid=4321
    returncode=0
    def wait(self,timeout=None):return self.returncode
    def poll(self):return self.returncode
class ProtocolTests(unittest.TestCase):
    def test_old_failed_source_and_binary_cannot_be_reexecuted(self):
        runner.require_corrected_source(dict(source_manifest_sha256='future',binary_sha256='future'))
        for r in [dict(source_manifest_sha256=runner.OLD_5D_SOURCE),dict(binary_sha256=runner.OLD_5D_BINARY)]:
            with self.assertRaisesRegex(RuntimeError,'old failed5d'):runner.require_corrected_source(r)
    def test_all_six_original_positive_contracts(self):
        with tempfile.TemporaryDirectory()as tmp:
            for c in CASES:
                p=Path(tmp)/c['label'];r=fixture(p,c);v=validate(r,p,c);self.assertEqual(len(v['images']),5 if c['crossing'] else 2)
    def test_negative_native_semantic_and_capture_controls(self):
        with tempfile.TemporaryDirectory()as tmp:
            base=Path(tmp)
            for name,change in [
                ('native_errors',lambda r:r.update(errors=['real failure'])),
                ('wrong_stage',lambda r:r.update(stage_selection={'Ok':'other'})),
                ('full_plan_claim',lambda r:r.update(full_plan_completed=True)),
                ('hoof_short',lambda r:r['outcomes'][0]['sampled_native_hoof_geometry'].update(samples=479)),
                ('ack_missing',lambda r:r['capture_acknowledgements'][0].update(acknowledgement=None)),
                ('scene_loss',lambda r:r['capture_acknowledgements'][0]['readiness_trace'].update(observed_loss_mask=1)),
                ('actor_disabled',lambda r:r['capture_acknowledgements'][0]['request']['source_actor'].update(collider_disabled=True)),
                ('wrong_dimensions',lambda r:r['capture_acknowledgements'][0]['acknowledgement'].update(width=99)),
            ]:
                with self.subTest(name=name):
                    p=base/name;r=fixture(p,CASES[0]);change(r)
                    with self.assertRaises((ValueError,KeyError,TypeError)):validate(r,p,CASES[0])
            p=base/'actual_penetration';r=fixture(p,CASES[0]);path=Path(r['native_hoof_observations_raw']['file']);rows=json.loads(path.read_text());rows[2]['actual_native_hoof_geometry']['max_signed_render_deficit_m']=.0002913291100412607;path.write_text(json.dumps(rows));r['native_hoof_observations_raw']['bytes']=path.stat().st_size
            with self.assertRaisesRegex(ValueError,'raw hoof intersects'):validate(r,p,CASES[0])
            p=base/'tickgap';r=fixture(p,CASES[0]);path=Path(r['native_hoof_observations_raw']['file']);rows=json.loads(path.read_text());rows[2]['tick']+=1;path.write_text(json.dumps(rows));r['native_hoof_observations_raw']['bytes']=path.stat().st_size
            with self.assertRaisesRegex(ValueError,'ticks gap'):validate(r,p,CASES[0])
            p=base/'bad_png';r=fixture(p,CASES[0]);Path(r['capture_acknowledgements'][0]['file']).write_bytes(b'not png')
            with self.assertRaises(Exception):validate(r,p,CASES[0])
    def test_scenic_no_invented_cycle_and_window_diagnostic_only(self):
        with tempfile.TemporaryDirectory()as tmp:
            p=Path(tmp);r=fixture(p,CASES[0]);r['capture_acknowledgements'][0]['readiness_trace']['observed_loss_mask']=4;self.assertTrue(validate(r,p,CASES[0])['passed']);r['outcomes'][0]['cycle']={'observed_full_active_cycle':True}
            with self.assertRaisesRegex(ValueError,'scenic'):validate(r,p,CASES[0])
    def test_crossing_cycle_cannot_be_weakened(self):
        with tempfile.TemporaryDirectory()as tmp:
            for field,value in [('observed_full_active_cycle',False),('uninterrupted_active',False),('moved_both_directions',False),('visible_gap_render_frames',1),('consecutive_fixed_rows',1499)]:
                p=Path(tmp)/field;r=fixture(p,CASES[3]);r['outcomes'][0]['cycle'][field]=value
                with self.subTest(field=field),self.assertRaises(ValueError):validate(r,p,CASES[3])
    def test_owned_spawn_signal_defers_until_exact_ownership_registered(self):
        state=owned.RunnerState();child=FakeChild()
        def fake_popen(*a,**k):state.handle_signal(signal.SIGTERM,None);return child
        with patch.object(owned.subprocess,'Popen',side_effect=fake_popen),patch.object(owned,'start_tick',return_value=12345):
            with self.assertRaises(owned.RunnerInterrupted):owned.spawn_native(['NOEXEC'],Path('/tmp'),{},None,state)
        self.assertIs(state.active_child,child);self.assertEqual(state.identity,12345)
    def test_owned_cleanup_term_then_kill_bounded_and_reuse_refused(self):
        child=FakeChild();signals=[];alive=[True]
        def members(_):return [dict(pid=child.pid,session=child.pid,start_tick=123)]if alive[0]else[]
        def send(_,s):signals.append(s);alive[0]=s!=signal.SIGKILL
        clock=iter(range(0,1000,10))
        with patch.object(owned,'live_group_members',side_effect=members),patch.object(owned,'signal_group',side_effect=send),patch.object(owned.time,'monotonic',side_effect=lambda:next(clock)),patch.object(owned.time,'sleep'):
            r=owned.cleanup_owned(child,123,'MOCK timeout')
        self.assertEqual(signals,[signal.SIGTERM,signal.SIGKILL]);self.assertFalse(r['live_owned_group_after'])
        with patch.object(owned,'live_group_members',return_value=[dict(pid=child.pid,session=child.pid,start_tick=999)]),patch.object(owned,'signal_group')as send:
            r=owned.cleanup_owned(child,123,'MOCK reuse');self.assertTrue(r['ownership_refused']);send.assert_not_called()
    def test_owned_already_exited_group_never_signaled(self):
        child=FakeChild()
        with patch.object(owned,'live_group_members',return_value=[]),patch.object(owned,'signal_group')as send:
            r=owned.cleanup_owned(child,123,'MOCK normal');self.assertFalse(r['live_owned_group_after']);send.assert_not_called()
    def test_matrix_all_data_pass_still_pending_actual_images(self):self.matrix(False,allpass=True)
    def test_auxiliary_mutation_fails_even_native_semantics_pass(self):self.matrix(False,auxiliary_change=True)
    def test_final_build_receipt_auxiliary_fallback_accepts_same_source(self):self.matrix(False,allpass=True,auxiliary_receipt=True)
    def test_wrong_source_build_receipt_is_rejected_before_native(self):self.matrix(False,wrong_build=True)
    def test_matrix_full_asset_mutation_fails_even_native_semantics_pass(self):self.matrix(False,asset_change=True)
    def test_missing_receipt_keeps_all_six_unrun_and_never_spawns(self):
        with tempfile.TemporaryDirectory()as tmp:
            root=Path(tmp);args=type('Args',(),dict(root=root,receipt=root/'MISSING',tag='missing',execute=True))()
            with patch.object(runner,'spawn_native')as spawn:
                code=runner.run(args,owned.RunnerState())
            d=json.loads((root/'output/testing/epic01-mounted-six-missing/matrix.json').read_text());self.assertNotEqual(code,0);self.assertTrue(all(c['status']=='UNRUN'for c in d['cases']));spawn.assert_not_called()
    def test_native_timeout_cannot_pass_even_if_exit0_and_semantics_good(self):self.matrix(False,timeout=True)
    def test_matrix_failfast_persists_all_six_and_sanitizes_env(self):self.matrix(False)
    def test_matrix_deferred_signal_still_owns_and_cleans_child(self):self.matrix(True)
    def matrix(self,interrupt,allpass=False,asset_change=False,timeout=False,auxiliary_change=False,auxiliary_receipt=False,wrong_build=False):
        with tempfile.TemporaryDirectory()as tmp:
            root=Path(tmp);(root/'road-dash').write_bytes(b'FAKE_BINARY_NEVER_EXECUTED');aux={}
            for name in runner.AUXILIARY_REQUIRED:
                p=root/name;p.parent.mkdir(parents=True,exist_ok=True);p.write_bytes(b'MOCK_AUX_NEVER_COMPILED');aux[name]=runner.sha(p)
            receipt=root/'receipt.json';receipt.write_text(json.dumps(dict(source_manifest_sha256='fake-source',source_file_count=1,binary_sha256=runner.sha(root/'road-dash'),frozen_checkout=str(root),build_auxiliary_files=aux)))
            if auxiliary_receipt or wrong_build:
                payload=json.loads(receipt.read_text());payload.pop('build_auxiliary_files');build=root/'checks.json';build.write_text(json.dumps(dict(source_manifest_sha256='WRONG'if wrong_build else'fake-source',status='required_checks_passed',build_auxiliary_files=aux)));payload['build_receipt']=str(build);receipt.write_text(json.dumps(payload))
            state=owned.RunnerState();calls=[]
            def spawn(command,cwd,env,log,state):
                self.assertNotIn('ROADDASH_POISON',env);c=CASES[len(calls)];calls.append(c);child=FakeChild();state.active_child=child;state.identity=123
                r=fixture(cwd/'captures',c)
                if auxiliary_change:(root/'rust-toolchain.toml').write_bytes(b'MUTATED_MOCK_TOOLCHAIN')
                if timeout:child.wait=lambda timeout=None:(_ for _ in ()).throw(subprocess.TimeoutExpired(command,timeout))
                if len(calls)==2 and not allpass and not asset_change and not timeout and not auxiliary_change:
                    if interrupt:state.handle_signal(signal.SIGTERM,None)
                    else:r['errors']=['MOCK real failure'];(cwd/'captures/observer-report.json').write_text(json.dumps(r))
                return child
            args=type('Args',(),dict(root=root,receipt=receipt,tag='mock',execute=True))()
            asset_calls=[0]
            def assets(_):
                asset_calls[0]+=1;return ({'asset':'fake'},'MUTATED'if asset_change and asset_calls[0]>=3 else'fake-assets')
            with patch.object(runner,'source_snapshot',return_value=({'x':'y'},'fake-source')),patch.object(runner,'asset_snapshot',side_effect=assets),patch.object(runner,'spawn_native',side_effect=spawn),patch.object(runner,'cleanup_owned',return_value=dict(live_owned_group_after=False))as cleanup,patch.dict(os.environ,{'ROADDASH_POISON':'mustclear'}):
                code=runner.run(args,state)
            d=json.loads((root/'output/testing/epic01-mounted-six-mock/matrix.json').read_text());self.assertEqual(len(d['cases']),6)
            if allpass:
                self.assertEqual(code,0);self.assertTrue(d['all_six_data_passed']);self.assertEqual(d['status'],'data_passed_pending_21image_review');self.assertFalse(d['row_closed']);self.assertEqual(len(calls),6)
            else:
                self.assertNotEqual(code,0);expected=0 if wrong_build else 1 if asset_change or timeout or auxiliary_change else 2;self.assertEqual(len(calls),expected);self.assertTrue(all(c['status']=='UNRUN'for c in d['cases'][expected:]));self.assertEqual(cleanup.call_count,expected);self.assertFalse(d['all_six_data_passed'])
                if expected:self.assertIn('after',d['cases'][expected-1])
if __name__=='__main__':unittest.main()
