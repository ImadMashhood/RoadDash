"""Synthetic runner controls only: no native launches or benchmark observations."""
import unittest,tempfile,json,hashlib,subprocess,os
from pathlib import Path
from unittest.mock import patch,Mock
from PIL import Image
import run_pair as r

class PreflightControls(unittest.TestCase):
 def setUp(self):self.temp=tempfile.TemporaryDirectory();self.addCleanup(self.temp.cleanup);self.root=Path(self.temp.name)
 def receipt(self):
  files={}
  for prefix in ['src','crates','content','art','assets','vendor']:
   p=self.root/prefix/'fixture';p.parent.mkdir();p.write_text(prefix);files[str(p.relative_to(self.root))]=r.digest(p)
  binary=self.root/'binary';binary.write_text('synthetic');return {'root':str(self.root),'metadata_repository':str(self.root/'metadata'),'base_ref':'synthetic','source_files_sha256':files,'source_manifest_sha256':hashlib.sha256(json.dumps(files,sort_keys=True,separators=(',',':')).encode()).hexdigest(),'binary':str(binary),'binary_sha256':r.digest(binary)}
 def test_git_inventory_anchored_at_repo_root_and_full_tree(self):
  repo=self.root/'metadata';repo.mkdir();expected=['src/a','crates/a','content/a','art/a','assets/a']
  with patch.object(r.subprocess,'check_output',side_effect=[str(repo)+'\n','\0'.join(expected)+'\0'])as m:
   self.assertEqual(r.tracked_paths(repo,'pin'),expected);self.assertIn('--full-tree',m.call_args_list[1].args[0]);self.assertEqual(m.call_args_list[1].args[0][2],str(repo))
 def test_empty_git_inventory_fails(self):
  with patch.object(r.subprocess,'check_output',side_effect=[str(self.root)+'\n','']):
   with self.assertRaisesRegex(ValueError,'empty'):r.tracked_paths(self.root,'pin')
 def test_wrong_repository_root_fails(self):
  with patch.object(r.subprocess,'check_output',return_value=str(self.root/'other')):
   with self.assertRaisesRegex(ValueError,'actual root'):r.tracked_paths(self.root,'pin')
 def test_fence_positive_then_source_tamper(self):
  receipt=self.receipt()
  with patch.object(r,'tracked_paths',return_value=list(receipt['source_files_sha256'])):
   self.assertEqual(r.fence(receipt)['binary_sha256'],receipt['binary_sha256']);(self.root/'src/fixture').write_text('changed')
   with self.assertRaisesRegex(ValueError,'changed'):r.fence(receipt)
 def test_fence_unsealed_runtime_file_fails(self):
  receipt=self.receipt();(self.root/'art/unsealed').write_text('extra')
  with patch.object(r,'tracked_paths',return_value=list(receipt['source_files_sha256'])):
   with self.assertRaisesRegex(ValueError,'unsealed'):r.fence(receipt)
 def test_fence_binary_tamper_fails(self):
  receipt=self.receipt();Path(receipt['binary']).write_text('changed')
  with patch.object(r,'tracked_paths',return_value=list(receipt['source_files_sha256'])):
   with self.assertRaisesRegex(ValueError,'binary'):r.fence(receipt)
 def test_env_preflight_measurement_and_inherited_flags(self):
  with patch.dict(os.environ,{'ROADDASH_ENGINE_PAIR_DIAGNOSTICS':'1','ROADDASH_CROSSING_SURVEY':'1','ROADDASH_HILLS_FIXED_BODIES':'1','RAYON_NUM_THREADS':'7'},clear=True):
   a,_=r.environment({'root':'/synthetic'},self.root,'hills','preflight','synthetic-owner');b,_=r.environment({'root':'/synthetic'},self.root,'metro','measurement','synthetic-owner')
  self.assertEqual(a['ROADDASH_ENGINE_PAIR_DIAGNOSTICS'],'1');self.assertNotIn('ROADDASH_ENGINE_PAIR_DIAGNOSTICS',b);self.assertNotIn('ROADDASH_CROSSING_SURVEY',a);self.assertNotIn('RAYON_NUM_THREADS',a);self.assertEqual(a['ROADDASH_HILLS_FIXED_BODIES'],'0');self.assertEqual(a['ROADDASH_HILLS_PERF'],'0');self.assertEqual(a['ROADDASH_SURVEY_CAPTURE'],'1');self.assertEqual(b['ROADDASH_SURVEY_CAPTURE'],'0');self.assertEqual(b['ROADDASH_HILLS_PERF'],'1')
 def fixture(self,ready=True,gpu=True):
  (self.root/'probe').mkdir();(self.root/'screenshots').mkdir();settings={'window':{'actual_resolution':[4,3],'focused':True,'present_mode':'AutoNoVsync'},'cameras':[{'active':True,'projection':{'kind':'perspective'}}]};row={'row':0,'setup_tick':1800,'observed_fixed_tick':1801,'virtual_elapsed_s':30.,'phase':'Racing','race_elapsed':0.,'readiness':{'ready':ready,'unready_roots':0 if ready else 1},'settings':settings,'hardware':{'timestamp_query_supported':gpu,'timestamp_period_ns':1},'new_gpu_measurements':[{'path':'render/test/elapsed_gpu','device_timestamp_elapsed_ms':1.0}]if gpu else[]}
  summary={'requested_start_tick':1800,'actual_setup_tick':1800,'phase_gate_passed':True,'dropped_rows':0,'errors':[],'rows':1,'first_fixed_racing_tick':1801}
  (self.root/'probe/summary.json').write_text(json.dumps(summary));(self.root/'probe/samples.jsonl').write_text(json.dumps(row)+'\n');(self.root/'screenshots/hills-revision.json').write_text(json.dumps({'performance_mode':False,'maximum_support_error_m':0.02,'captures':17,'recovery_stage':'Riding'}))
  for name in r.HILLS_NAMES:Image.new('RGB',(4,3),(25,50,75)).save(self.root/'screenshots'/('revision-'+name+'.png'))
  return row,summary
 def test_original_reports_and_all_png_decode_positive(self):
  self.fixture();v=r.validate_case(self.root,'hills','preflight',0);self.assertTrue(v['passed'],v['errors']);self.assertEqual(v['decoded_png_count'],17);self.assertEqual(v['actual_images_reviewed'],0)
 def test_readiness_loss_fails_and_is_retained(self):
  self.fixture(ready=False);v=r.validate_case(self.root,'hills','preflight',0);self.assertFalse(v['passed']);self.assertIsNotNone(v['first_readiness_loss'])
 def test_gpu_unavailable_is_not_functional_CPU_as_GPU(self):
  self.fixture(gpu=False);v=r.validate_case(self.root,'hills','preflight',0);self.assertTrue(v['passed'],v['errors']);self.assertTrue(v['gpu_unavailable']);self.assertEqual(v['actual_fresh_gpu_samples'],0)
 def test_wrong_dimensions_fail(self):
  self.fixture();Image.new('RGB',(5,3)).save(self.root/'screenshots/revision-city-driving.png');self.assertFalse(r.validate_case(self.root,'hills','preflight',0)['passed'])
 def test_missing_summary_fails(self):
  self.fixture();(self.root/'probe/summary.json').unlink();self.assertFalse(r.validate_case(self.root,'hills','preflight',0)['passed'])
 def test_scenic_vs_late_fall_comparator_scope(self):
  summary={'actual_setup_tick':1800,'phase_gate_passed':True,'first_fixed_racing_tick':1801};rows=[{'setup_tick':1800,'observed_fixed_tick':1801+i,'virtual_elapsed_s':i/60.,'phase':'Racing','race_elapsed':i/60.,'settings':{'camera':i}}for i in range(2265)];other=json.loads(json.dumps(rows));other[2260]['settings']={'physical_follow_camera':'different'}
  self.assertTrue(r.functional_scenic_compare(summary,summary,rows,other,'hills')['passed']);other[200]['settings']={'camera':'mismatch'};self.assertFalse(r.functional_scenic_compare(summary,summary,rows,other,'hills')['passed'])
 def test_ansi_error_is_not_hidden(self):
  self.assertEqual(len(r.runtime_errors(["\x1b[31mERROR\x1b[0m shader unavailable"])),1)
  self.assertEqual(r.runtime_errors(["WARN synthetic diagnostic"]),[])
 def test_unknown_group_never_signaled(self):
  with patch.object(r,'members',return_value=([],[{'pid':999,'unknown':True}])),patch.object(r.os,'kill')as kill:
   result=r.cleanup(999,'synthetic-owner');self.assertFalse(result['complete']);kill.assert_not_called()
 def test_failed_first_case_is_fail_fast(self):
  receipts={};common={'rustc_version':'synthetic','build_profile':'release','target_cpu':'x86-64','shared_qualification_sha256':'same','profile_qualified':True}
  pins={'old3732':('07727cd1397db1d18d3f7b8cf47fcab87ac79da3e3aa84d18cc0d3813f944e10','7b38c071e0c582eb9baba77fa260e261ae667c5a841e6f89c8fc4ad688c69444'),'new9a':('2b29aa05661bc3a1897b89576c16e7d28b273e031ec8e3f20462553823e1a805','ef306fbd61bc24a83f9f6c6fea331624e668d452134dd03ccd9d257fc6b3f037')}
  for label in pins:
   path=self.root/(label+'.json');path.write_text(json.dumps(dict(common,base_ref=r.REFS[label],source_manifest_sha256=pins[label][0],binary_sha256=pins[label][1])));receipts[label]=path
  prefs=self.root/'prefs.json';prefs.write_text('{"schema_version":1,"vsync":false}');out=self.root/'run'
  failed={'passed':False,'native_exit':101,'validation':{'errors':['synthetic original failure']}}
  with patch.object(r,'fence',return_value={}),patch.object(r,'run_case',return_value=failed)as case:
   code=r.main(['--old-receipt',str(receipts['old3732']),'--new-receipt',str(receipts['new9a']),'--preferences',str(prefs),'--out',str(out),'--execute']);self.assertEqual(code,1);self.assertEqual(case.call_count,1)

if __name__=='__main__':unittest.main()
