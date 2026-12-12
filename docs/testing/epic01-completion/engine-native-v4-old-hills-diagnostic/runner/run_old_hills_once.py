"""One OLD diagnostic functional preflight; preparation only unless --execute."""
import argparse,json,hashlib,signal,sys,datetime,os
from pathlib import Path
import run_pair
P=Path(__file__).resolve().parent
EXPECTED=('07727cd1397db1d18d3f7b8cf47fcab87ac79da3e3aa84d18cc0d3813f944e10','7b38c071e0c582eb9baba77fa260e261ae667c5a841e6f89c8fc4ad688c69444')
def base_fences():
 refs=json.loads((P/'BASE_REFERENCE_PINS.json').read_text());result={}
 for label,ref in refs.items():
  path=Path(ref['receipt']);assert run_pair.digest(path)==ref['receipt_sha256'],'original v3 seal changed'
  result[label]=run_pair.fence(json.loads(path.read_text()))
 return result
def main():
 a=argparse.ArgumentParser();a.add_argument('--execute',action='store_true');args=a.parse_args()
 seal=P/'old-native-seal.json';receipt=json.loads(seal.read_text());prefs=P/'preferences.no-vsync.json';settings=json.loads(prefs.read_text());assert settings['schema_version']==1 and settings['vsync']is False
 assert receipt['profile_qualified']is True and receipt['base_ref']==run_pair.REFS['old3732']
 assert(receipt['source_manifest_sha256'],receipt['binary_sha256'])==EXPECTED
 modules=json.loads((P/'RUNNER_PINS.json').read_text())
 for n,w in modules.items():assert run_pair.digest(P/n)==w,'runner changed:'+n
 bases_before=base_fences();before=run_pair.fence(receipt);run=P/'old-hills-v4-diagnostic-attempt01';assert not run.exists()
 env,overrides=run_pair.environment(receipt,run,'hills','preflight','DRY_ONLY')
 plan={'state':'EXECUTION_REQUESTED'if args.execute else'PREPARED_UNRUN','scope':'ONE old Hills functional diagnostic ONLY; no G/Metro/performance launch','command':[receipt['binary'],'--hills-revision-survey'],'runner_api':'unchanged run_pair.run_case(receipt,run,hills,preflight,600,preferences)','original_requested_setup_tick':1800,'timeout_seconds':600,'original_expected_captures':17,'preferences_sha256':run_pair.digest(prefs),'overrides':overrides,'before':before,'seal_sha256':run_pair.digest(seal),'single_coordinator_sha256':run_pair.digest(Path(__file__)),'normal_preferences_loading_required':True,'actual_no_vsync_must_be_observed_in_original_receipt':True,'quiet_performance_claim':False,'new_native_or_build_started':False,'v3_bases_before':bases_before,'temporary_directory_environment':os.environ.get('TMPDIR'),'field_witness_only':True,'original_admission_unchanged':True,'G_future_only':True}
 (P/('LAUNCH_PREPARATION.json'if args.execute else'DRY_PREFLIGHT.json')).write_text(json.dumps(plan,indent=2)+'\n');print(json.dumps({k:plan[k]for k in ['state','before','timeout_seconds','original_expected_captures']},indent=2),flush=True)
 if not args.execute:return 0
 def interrupted(number,_frame):
  for s in [signal.SIGTERM,signal.SIGINT]:signal.signal(s,signal.SIG_IGN)
  raise KeyboardInterrupt('owned diagnostic interrupted '+str(number))
 for s in [signal.SIGTERM,signal.SIGINT]:signal.signal(s,interrupted)
 result=run_pair.run_case(receipt,run,'hills','preflight',600,prefs)
 after_base=base_fences();(P/'BASES_AFTER.json').write_text(json.dumps(after_base,indent=2)+'\n');assert after_base==bases_before,'original v3 bases changed'
 print('OLD_HILLS_END',result['passed'],result.get('native_exit'),flush=True)
 return 0 if result['passed']else 1
if __name__=='__main__':sys.exit(main())
