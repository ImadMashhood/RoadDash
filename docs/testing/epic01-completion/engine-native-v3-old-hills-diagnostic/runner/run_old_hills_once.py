"""One OLD diagnostic functional preflight; preparation only unless --execute."""
import argparse,json,hashlib,signal,sys,datetime
from pathlib import Path
import run_pair
P=Path(__file__).resolve().parent
EXPECTED=('ec003d1509938185624c7eb3b0d4d54de467569a36e098892076dfa70d9030d7','7681be861fc0e6597676adbb896b5366a48b315cf4c15a5610f8fa2bf6c69d0b')
def main():
 a=argparse.ArgumentParser();a.add_argument('--execute',action='store_true');args=a.parse_args()
 seal=P/'old-native-seal.json';receipt=json.loads(seal.read_text());prefs=P/'preferences.no-vsync.json';settings=json.loads(prefs.read_text());assert settings['schema_version']==1 and settings['vsync']is False
 assert receipt['profile_qualified']is True and receipt['base_ref']==run_pair.REFS['old3732']
 assert(receipt['source_manifest_sha256'],receipt['binary_sha256'])==EXPECTED
 modules=json.loads((P/'RUNNER_PINS.json').read_text())
 for n,w in modules.items():assert run_pair.digest(P/n)==w,'runner changed:'+n
 before=run_pair.fence(receipt);run=P/'old-hills-diagnostic-attempt01';assert not run.exists()
 env,overrides=run_pair.environment(receipt,run,'hills','preflight','DRY_ONLY')
 plan={'state':'EXECUTION_REQUESTED'if args.execute else'PREPARED_UNRUN','scope':'ONE old Hills functional diagnostic ONLY; no G/Metro/performance launch','command':[receipt['binary'],'--hills-revision-survey'],'runner_api':'unchanged run_pair.run_case(receipt,run,hills,preflight,600,preferences)','original_requested_setup_tick':1800,'timeout_seconds':600,'original_expected_captures':17,'preferences_sha256':run_pair.digest(prefs),'overrides':overrides,'before':before,'seal_sha256':run_pair.digest(seal),'single_coordinator_sha256':run_pair.digest(Path(__file__)),'normal_preferences_loading_required':True,'actual_no_vsync_must_be_observed_in_original_receipt':True,'quiet_performance_claim':False,'new_native_or_build_started':False}
 (P/('LAUNCH_PREPARATION.json'if args.execute else'DRY_PREFLIGHT.json')).write_text(json.dumps(plan,indent=2)+'\n');print(json.dumps({k:plan[k]for k in ['state','before','timeout_seconds','original_expected_captures']},indent=2),flush=True)
 if not args.execute:return 0
 def interrupted(number,_frame):
  for s in [signal.SIGTERM,signal.SIGINT]:signal.signal(s,signal.SIG_IGN)
  raise KeyboardInterrupt('owned diagnostic interrupted '+str(number))
 for s in [signal.SIGTERM,signal.SIGINT]:signal.signal(s,interrupted)
 result=run_pair.run_case(receipt,run,'hills','preflight',600,prefs)
 print('OLD_HILLS_END',result['passed'],result.get('native_exit'),flush=True)
 return 0 if result['passed']else 1
if __name__=='__main__':sys.exit(main())
