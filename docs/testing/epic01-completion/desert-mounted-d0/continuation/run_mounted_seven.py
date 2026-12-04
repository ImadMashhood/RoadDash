#!/usr/bin/env python3
"""Independent original crossing7 continuation only; no retry6 or six-case pass claim."""
import argparse,json,os,re,signal,subprocess,time,traceback
from pathlib import Path
from fences import sha,source_snapshot,asset_snapshot
from owned_process import RunnerState,RunnerInterrupted,spawn_native,cleanup_owned,atomic_json
from validate_mounted_six import CASES as ORIGINAL_CASES,validate,reference
CASES=[dict(c) for c in ORIGINAL_CASES if c["index"]==7]
def verify_prior(prior,receipt):
    cases=[c for c in prior.get("cases",[])if c.get("index")==7]
    if len(cases)!=1 or cases[0].get("status")!="UNRUN":raise RuntimeError("original crossing7 must remain UNRUN; this is not a retry")
    for key in ("source_manifest_sha256","binary_sha256"):
        if prior.get("initial_fence",{}).get(key)!=receipt.get(key):raise RuntimeError("prior original matrix source/binary mismatch")
    if not any(c.get("index")==6 and c.get("status")=="FAILED"for c in prior.get("cases",[])):raise RuntimeError("expected original crossing6 failure absent")

OWNED_SHA='8078c8c1e2d3b66391f85448b2003b4f6ab4065431349b214e7e941a689dd62e'
FENCES_SHA='a7cb165b14e61ef2204f7d244f646dffb619c2717198486901964555d41cf131'
AUXILIARY_REQUIRED=('rust-toolchain.toml','docs/testing/polish-12/pass07/roughness-fixture.json','docs/testing/part02-authoring/fold-fixtures.json','docs/testing/living-city-ai/fixtures/old-farm-rim-context.json','docs/testing/living-city-ai/fixtures/old-farm-rim-surfaces.json','vendor/cpal-0.17.3/src/host/audioworklet/worklet.js')
OLD_5D_SOURCE='5d18dc5978c47bb47138f1a450ef47e49c95c098ba5580198e45ba87e6f7e4f5'
OLD_5D_BINARY='61389c94b7d98e2c04eefa27edff87900d086065d1df05b332ad155d61f68e50'
def require_corrected_source(receipt):
    if receipt.get('source_manifest_sha256')==OLD_5D_SOURCE or receipt.get('binary_sha256')==OLD_5D_BINARY:
        raise RuntimeError('old failed5d source/binary cannot execute corrected-source protocol')
COMMON={'ROADDASH_ENCOUNTER_SURVEY':'1','ROADDASH_TRACK':'hills','ROADDASH_VEHICLE':'dynamic','ROADDASH_QUALITY':'high','ROADDASH_RACE_SEED':'25','ROADDASH_DHT':'0','ROADDASH_UPNP':'0'}
def run(args,state):
    root=args.root.resolve();rp=args.receipt.resolve();binary=root/'road-dash';package=Path(__file__).resolve().parent
    scripts=[package/name for name in ['run_mounted_seven.py','validate_mounted_six.py','owned_process.py','fences.py']]
    plan={'cases':[dict(c,status='UNRUN')for c in CASES],'command':[str(binary),'--hills','--smoke-test'],'original_native_timeout_seconds':240,'cleanup_maximum_additional_seconds':30,'retry_policy':'none','full_plan':False,'whole_oval_recurrence':False,'pixels_review':'PENDING','row_closed':False,'human_or_performance_claim':False}
    if not args.execute:
        print(json.dumps(dict(plan,preparation_only=True,root=str(root),receipt=str(rp),common=COMMON),indent=2));return 0
    folder=root/'output/testing'/('epic01-mounted-seven-continuation-'+args.tag)
    state.finalizing=True;state.phase='matrix:initial-receipt'
    folder.mkdir(parents=True,exist_ok=False)
    prior_path=args.prior_matrix.resolve();prior_sha=sha(prior_path)
    matrix=dict(plan,prior_original_matrix=reference(prior_path),not_retry_of_crossing6=True,status='preparing',native_invoked=False,received_signals=state.received,errors=[],root=str(root),receipt=str(rp),binary=str(binary));receipt=None;expected_assets=None;helpers=None;receipt_sha=None;expected_aux=None;expected_aux_paths=None;aux_receipt_path=None;aux_receipt_sha=None;started=time.monotonic();current=None
    def persist():atomic_json(folder/'matrix.json',matrix)
    persist();atomic_json(folder/'predeclared-cases.json',CASES)
    def fence():
        source,source_hash=source_snapshot(root);assets,asset_hash=asset_snapshot(root)
        return dict(source_manifest_sha256=source_hash,source_file_count=len(source),binary_sha256=sha(binary),assets_sha256=asset_hash,receipt_sha256=sha(rp),helpers={p.name:sha(p)for p in scripts},build_auxiliary_files={name:sha(root/name)for name in(expected_aux or{})},build_auxiliary_paths={name:str((root/name).resolve())for name in(expected_aux or{})},auxiliary_receipt_sha256=sha(aux_receipt_path)if aux_receipt_path else None),source,assets
    def check(f):
        if sha(prior_path)!=prior_sha:raise RuntimeError('original prior matrix changed')
        if receipt is None or any(f[k]!=receipt[k]for k in ['source_manifest_sha256','source_file_count','binary_sha256']):raise RuntimeError('source/binary/count fence mismatch')
        if f['receipt_sha256']!=receipt_sha or f['helpers']!=helpers:raise RuntimeError('receipt/helper fence mismatch')
        if expected_assets is not None and f['assets_sha256']!=expected_assets:raise RuntimeError('full assets fence mismatch')
        if expected_aux is None or f['build_auxiliary_files']!=expected_aux:raise RuntimeError('full build auxiliary fence mismatch')
        if expected_aux_paths is not None and f['build_auxiliary_paths']!=expected_aux_paths:raise RuntimeError('auxiliary resolved paths changed')
        if f['auxiliary_receipt_sha256']!=aux_receipt_sha:raise RuntimeError('auxiliary build receipt changed')
    try:
        state.finalizing=False;state.phase='matrix:preflight'
        if state.interrupted:raise RunnerInterrupted(state.received[0]['number'])
        helpers={p.name:sha(p)for p in scripts}
        if os.name!='posix':raise RuntimeError('POSIX owned-process helper; no Windows claim')
        if sha(package/'owned_process.py')!=OWNED_SHA or sha(package/'fences.py')!=FENCES_SHA:raise RuntimeError('reviewed helper bytes differ')
        receipt=json.loads(rp.read_text());require_corrected_source(receipt);verify_prior(json.loads(prior_path.read_text()),receipt);receipt_sha=sha(rp)
        expected_aux=receipt.get('build_auxiliary_files')
        if not isinstance(expected_aux,dict):
            auxiliary_location=getattr(args,'auxiliary_receipt',None)or receipt.get('build_receipt')
            if not auxiliary_location:raise RuntimeError('final build auxiliary receipt required')
            aux_receipt_path=Path(auxiliary_location)
            if not aux_receipt_path.is_absolute():aux_receipt_path=root/aux_receipt_path
            aux_receipt_sha=sha(aux_receipt_path);build=json.loads(aux_receipt_path.read_text())
            if build.get('source_manifest_sha256')!=receipt.get('source_manifest_sha256')or build.get('status')!='required_checks_passed':raise RuntimeError('auxiliary receipt is not the final same-source passed build')
            expected_aux=build.get('build_auxiliary_files');matrix['auxiliary_receipt']=reference(aux_receipt_path)
        if not isinstance(expected_aux,dict)or not set(AUXILIARY_REQUIRED).issubset(expected_aux):raise RuntimeError('six required build auxiliary inputs missing')
        if any(Path(name).is_absolute()or'..'in Path(name).parts or not isinstance(value,str)or not re.fullmatch('[0-9a-f]{64}',value)for name,value in expected_aux.items()):raise RuntimeError('invalid build auxiliary manifest')
        matrix['expected_build_auxiliary_files']=expected_aux
        if receipt.get('frozen_checkout')and Path(receipt['frozen_checkout']).resolve()!=root:raise RuntimeError('root disagrees with frozen receipt')
        matrix['receipt_ref']=reference(rp);matrix['protocol_helpers']={p.name:reference(p)for p in scripts};matrix['initial_fence'],sources,assets=fence();check(matrix['initial_fence']);expected_assets=matrix['initial_fence']['assets_sha256'];expected_aux_paths=matrix['initial_fence']['build_auxiliary_paths']
        atomic_json(folder/'source-files.json',sources);atomic_json(folder/'asset-files.json',assets);persist()
        for slot,case in enumerate(CASES):
            current=matrix['cases'][slot];case_dir=folder/case['label'];case_dir.mkdir();captures=case_dir/'captures';state.finalizing=False;state.cleaning=False;state.phase=case['label']+':preflight';child=None
            current.update(status='preparing',errors=[],received_signals=state.received,native_invoked=False,original_native_timeout_seconds=240,pixels_review='PENDING',closure=False)
            began=time.monotonic()
            try:
                current['before'],_,_=fence();check(current['before']);persist()
                env={k:v for k,v in os.environ.items()if not k.startswith('ROADDASH_')};overrides=dict(COMMON,ROADDASH_ENCOUNTER_STAGE=case['label'],ROADDASH_ENCOUNTER_SURVEY_OUT=str(captures),ROADDASH_SAVE_DIR=str(case_dir/'save'),ROADDASH_SETTINGS=str(case_dir/'settings.json'),ROADDASH_LOG_DIR=str(case_dir/'performance'));env.update(overrides)
                current.update(command=plan['command'],cwd=str(case_dir),environment_overrides=overrides,inherited_roaddash='cleared',status='running');state.phase=case['label']+':native';persist()
                with (case_dir/'native.txt').open('w')as log:
                    child=spawn_native(plan['command'],case_dir,env,log,state);current.update(native_invoked=True,pid=child.pid,owned_PGID=child.pid,owned_process_start_tick=state.identity);matrix['native_invoked']=True;persist();
                    if type(state.identity)is not int:raise RuntimeError('owned child exact start tick unavailable')
                    print('MOUNTED_START',case['label'],child.pid,flush=True)
                    try:child.wait(timeout=240)
                    except subprocess.TimeoutExpired:current['timed_out']=True;current['errors'].append('original240second watchdog expired')
            except RunnerInterrupted as e:current['errors'].append(str(e));current['status']='interrupted'
            except BaseException as e:current['errors'].append(type(e).__name__+': '+str(e));(case_dir/'runner-error.txt').write_text(traceback.format_exc())
            finally:
                state.cleaning=True;owned=child if child is not None else state.active_child
                if owned is not None:
                    current.update(native_invoked=True,pid=owned.pid,owned_PGID=owned.pid,owned_process_start_tick=state.identity);matrix['native_invoked']=True
                    try:
                        current['cleanup']=cleanup_owned(owned,state.identity,'interruption'if state.interrupted else'timeout'if current.get('timed_out')else'normal finalization')
                        if current['cleanup'].get('live_owned_group_after')or current['cleanup'].get('ownership_refused'):current['errors'].append('owned cleanup incomplete or identity refused')
                    except BaseException as e:current['errors'].append('owned cleanup: '+str(e))
                    current['native_exit_code']=owned.returncode
                state.active_child=None;state.identity=None;state.cleaning=False;state.finalizing=True;state.phase=case['label']+':finalization'
                try:current['after'],_,_=fence();check(current['after'])
                except BaseException as e:current['errors'].append('final fence: '+str(e))
                log=case_dir/'native.txt'
                if log.exists():
                    text=log.read_text(errors='replace');current['runtime_error_lines']=[s for s in text.splitlines()if re.search(r'\bERROR\b|panicked at|Shader compilation error',s)];current['native_log']=reference(log)
                    if current['runtime_error_lines']:current['errors'].append('native ERROR/panic lines')
                if current.get('native_exit_code')!=0:current['errors'].append('native did not exit0')
                # Validate partial data even after nonzero native exit. Never use that to erase process failure.
                try:
                    report=json.loads((captures/'observer-report.json').read_text());validation=validate(report,captures,case);atomic_json(case_dir/'validation.json',validation);current['validation']=reference(case_dir/'validation.json');current['semantic_passed']=True
                except BaseException as e:current['semantic_passed']=False;current['errors'].append('independent native validation: '+str(e))
                current['raw_manifest']=[reference(p)for p in sorted(case_dir.rglob('*'))if p.is_file()and p.name not in ['execution.json','execution.json.tmp']]
                current['passed']=not current['errors']and current.get('semantic_passed')is True and not state.interrupted
                current['received_signals']=list(state.received);current['status']='data_passed_pending_image_review'if current['passed']else'interrupted'if state.interrupted else'FAILED';current['functional_wall_seconds']=time.monotonic()-began;atomic_json(case_dir/'execution.json',current);persist()
            print('MOUNTED_RESULT',case['label'],current['status'],flush=True)
            if not current['passed']:break
            current=None
        matrix['selected_original_case_passed']=all(c.get('passed')is True for c in matrix['cases']);matrix['status']='data_passed_pending_5image_review'if matrix['selected_original_case_passed']else'interrupted'if state.interrupted else'FAILED_STOPPED_NO_RETRY'
    except RunnerInterrupted as e:matrix['errors'].append(str(e));matrix['status']='interrupted'
    except BaseException as e:matrix['errors'].append(type(e).__name__+': '+str(e));matrix['status']='preparation_failed'
    finally:
        state.finalizing=True;state.phase='matrix:finalization'
        try:matrix['final_fence'],_,_=fence();check(matrix['final_fence'])
        except BaseException as e:matrix['errors'].append('matrix final fence: '+str(e))
        for c in matrix['cases']:
            if c['status']=='UNRUN':c['unrun_reason']='sequence fail-fast/interrupted/preparation failure; never auto-retried'
        matrix['received_signals']=list(state.received);matrix['selected_original_case_passed']=not matrix['errors']and not state.interrupted and all(c.get('passed')is True for c in matrix['cases']);matrix['functional_wall_seconds']=time.monotonic()-started
        if state.interrupted:matrix['status']='interrupted'
        elif not matrix['selected_original_case_passed']and matrix['status']=='data_passed_pending_5image_review':matrix['status']='FAILED_FINAL_FENCE'
        matrix['runner_intended_exit_code']=0 if matrix['selected_original_case_passed']else 128+state.received[0]['number'] if state.interrupted else 1;persist()
    return matrix['runner_intended_exit_code']
def main(argv=None):
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('--root',type=Path,required=True);p.add_argument('--receipt',type=Path,required=True);p.add_argument('--tag',required=True);p.add_argument('--auxiliary-receipt',type=Path,help='final same-source passed checks receipt if frozen receipt has no auxiliary manifest');p.add_argument('--prior-matrix',type=Path,required=True);p.add_argument('--execute',action='store_true');args=p.parse_args(argv)
    if not args.tag or any(c not in 'abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789-_'for c in args.tag):p.error('fresh simple unique tag required')
    state=RunnerState();old={s:signal.signal(s,state.handle_signal)for s in [signal.SIGINT,signal.SIGTERM,signal.SIGHUP]}
    try:return run(args,state)
    finally:
        for s,h in old.items():signal.signal(s,h)
if __name__=='__main__':raise SystemExit(main())
