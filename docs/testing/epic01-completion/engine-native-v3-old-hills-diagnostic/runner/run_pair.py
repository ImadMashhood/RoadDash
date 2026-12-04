"""Prepare by default; execute sealed historical game profiles only after coordinator handoff."""
import argparse,datetime,hashlib,json,os,re,signal,subprocess,time,uuid,math,shutil,sys
from PIL import Image
import validate_receipts
from pathlib import Path
HERE=Path(__file__).resolve().parent
REFS={'old3732':'3732f179c6885e848960d3a5424e08a34ad27650','new9a':'9a6618ebdd414f4471daf14fd938f9c892ab8e11'}

def digest(path):
    h=hashlib.sha256()
    with path.open('rb')as f:
        for block in iter(lambda:f.read(1024*1024),b''):h.update(block)
    return h.hexdigest()

def tracked_paths(repo,ref):
    repo=Path(repo).resolve()
    actual=subprocess.check_output(['git','-C',str(repo),'rev-parse','--show-toplevel'],text=True).strip()
    if Path(actual).resolve()!=repo:raise ValueError('metadata repository must be its actual root')
    expected=subprocess.check_output(['git','-C',str(repo),'ls-tree','--full-tree','-r','--name-only','-z',ref,'--','src','crates','content','art','assets'],text=True).split('\0')
    expected=[p for p in expected if p]
    if not expected or not all(any(p.startswith(prefix)for p in expected)for prefix in ['src/','crates/','content/','art/','assets/']):
        raise ValueError('empty/incomplete full-tree historical inventory')
    return expected

def fence(receipt):
    root=Path(receipt['root']).resolve();files=receipt['source_files_sha256']
    if not files or not all(any(k.startswith(prefix)for k in files)for prefix in ['src/','crates/','content/','art/','assets/']):
        raise ValueError('seal must include full source AND actual project art/assets')
    expected=tracked_paths(receipt['metadata_repository'],receipt['base_ref'])
    if not set(expected).issubset(files):raise ValueError('seal omits historical full-tree source/assets')
    for prefix in ['src','crates','content','art','assets','vendor']:
        for folder,_,names in os.walk(root/prefix,followlinks=True):
            for name in names:
                relative=str((Path(folder)/name).relative_to(root))
                if relative not in files:raise ValueError('unsealed actual runtime tree file: '+relative)
    actual={}
    for name,expected_sha in sorted(files.items()):
        if Path(name).is_absolute()or'..'in Path(name).parts:raise ValueError('nonrelative sealed source path')
        actual[name]=digest(root/name)
        if actual[name]!=expected_sha:raise ValueError('sealed file changed: '+name)
    binary=digest(Path(receipt['binary']))
    if binary!=receipt['binary_sha256']:raise ValueError('sealed binary changed')
    result={'source_manifest_sha256':hashlib.sha256(json.dumps(actual,sort_keys=True,separators=(',',':')).encode()).hexdigest(),'binary_sha256':binary,'tracked_full_tree_files':len(expected)}
    if result['source_manifest_sha256']!=receipt['source_manifest_sha256']:raise ValueError('sealed source manifest hash changed')
    return result

def members(group,token):
    result=[];unknown=[]
    for p in Path('/proc').iterdir():
        if not p.name.isdecimal():continue
        try:
            fields=(p/'stat').read_text().rsplit(')',1)[1].split()
            if int(fields[2])!=group:continue
            identity={'pid':int(p.name),'pgid':int(fields[2]),'sid':int(fields[3]),'start_ticks':int(fields[19]),'uid':p.stat().st_uid}
            try: environment=(p/'environ').read_bytes().split(b'\0')
            except OSError:
                unknown.append(identity);continue
            own=identity['uid']==os.geteuid() and ('ROADDASH_ENGINE_PAIR_RUN_TOKEN='+token).encode()in environment
            (result if own else unknown).append(identity)
        except (OSError,ProcessLookupError):continue
    return result,unknown

def cleanup(group,token):
    journal=[]
    for sig,seconds in [(signal.SIGTERM,3),(signal.SIGKILL,3)]:
        owned,unknown=members(group,token)
        for identity in owned:
            # Recheck generation, same group and marker immediately before signal.
            current,_=members(group,token)
            if identity not in current:continue
            try:os.kill(identity['pid'],sig);journal.append(dict(identity,signal=int(sig)))
            except ProcessLookupError:pass
        deadline=time.monotonic()+seconds
        while time.monotonic()<deadline:
            owned,unknown=members(group,token)
            if not owned:break
            time.sleep(.05)
    owned,unknown=members(group,token)
    return {'signals':journal,'owned_remaining':owned,'unknown_group_members':unknown,'complete':not owned and not unknown}

HILLS_NAMES=['city-driving','city-overview','city-to-hills','hill-farm','tight-curves','suspension-canyon','bridge-open-sides','western-west','western-east','western-rejoin','moving-eighteen-wheeler','moving-tractor','sand-dunes','western-backlots','farmyard-detail','actual-bike-falling','canyon-landing']
SCHEDULE=[('old3732','hills'),('new9a','hills'),('new9a','metro'),('old3732','metro')]

def environment(receipt,run,track,mode,token):
    overrides={'RUST_LOG':'warn','NO_COLOR':'1','BEVY_ASSET_ROOT':receipt['root'],'ROADDASH_ENGINE_PAIR':'1','ROADDASH_ENGINE_PAIR_START_TICK':'1800','ROADDASH_ENGINE_PAIR_OUT':str((run/'probe').resolve()),'ROADDASH_GPU_PROFILE':'1','ROADDASH_LOAD_PROFILE':'1','ROADDASH_RAW_FRAMES':'1','ROADDASH_TRACK':track,'ROADDASH_RACE_SEED':'25','ROADDASH_FIXED_EXECUTOR':'single','ROADDASH_VEHICLE':'dynamic','ROADDASH_DHT':'0','ROADDASH_UPNP':'0','ROADDASH_HILLS_FIXED_BODIES':'0','ROADDASH_HILLS_CLOUDS':'1','ROADDASH_HILLS_DELIVERY':'0','ROADDASH_HILLS_PERF':'1'if mode=='measurement'else'0','ROADDASH_SURVEY_CAPTURE':'0'if mode=='measurement'else'1','ROADDASH_SAVE_DIR':str((run/'save').resolve()),'ROADDASH_SETTINGS':str((run/'settings.json').resolve()),'ROADDASH_LOG_DIR':str((run/'performance').resolve())}
    if mode == "preflight": overrides["ROADDASH_ENGINE_PAIR_DIAGNOSTICS"]="1"
    env={k:v for k,v in os.environ.items()if not k.startswith('ROADDASH_')and k!='RAYON_NUM_THREADS'};env.update(overrides);env['ROADDASH_ENGINE_PAIR_RUN_TOKEN']=token
    return env,overrides

def validate_case(run,track,mode,launched_wall):
    errors=[];facts={'scope':'functional evidence only; no timing/gain claim','actual_images_reviewed':0}
    def load(path):
        try:return json.loads(path.read_text())
        except (OSError,ValueError)as error:errors.append(str(path.relative_to(run))+': '+type(error).__name__);return None
    summary=load(run/'probe/summary.json');samples=[]
    try:samples=[json.loads(line)for line in(run/'probe/samples.jsonl').read_text().splitlines()]
    except(OSError,ValueError)as error:errors.append('probe samples: '+type(error).__name__)
    admitted=[r for r in samples if r.get('setup_tick')is not None]
    if not summary or summary.get('requested_start_tick')!=1800 or summary.get('actual_setup_tick')!=1800 or summary.get('phase_gate_passed')is not True:errors.append('original exact start gate not passed')
    if summary and(summary.get('dropped_rows')!=0 or summary.get('errors')!=[]):errors.append('collector dropped/error rows')
    if summary and(summary.get('rows')!=len(samples)or summary.get('first_fixed_racing_tick')is None):errors.append('collector row/first-Racing provenance incomplete')
    if not admitted:errors.append('no admitted actual observations')
    first_loss=next((r for r in admitted if r.get('readiness',{}).get('ready')is not True),None)
    if first_loss:errors.append('admitted geometry/pipeline readiness lost')
    facts['first_readiness_loss']=None if first_loss is None else{k:first_loss.get(k)for k in ['row','observed_fixed_tick','phase','race_elapsed','readiness']}
    if any(not any(c.get('active')and c.get('projection',{}).get('kind')=='perspective'for c in r.get('settings',{}).get('cameras',[]))for r in admitted):errors.append('no actual active perspective scene camera')
    windows=[r.get('settings',{}).get('window')or{}for r in admitted];resolutions={tuple(w.get('actual_resolution',[]))for w in windows}
    if any(not w.get('focused')for w in windows):errors.append('actual game window not focused')
    if any(w.get('present_mode')!='AutoNoVsync'for w in windows):errors.append('explicit no-vsync preference not reflected in Window request')
    if len(resolutions)!=1 or any(len(r)!=2 or min(r)<=0 for r in resolutions):errors.append('missing/changed actual resolution')
    resolution=next(iter(resolutions))if len(resolutions)==1 else None;facts['actual_resolutions']=[list(r)for r in sorted(resolutions)]
    hardware=next((r.get('hardware')for r in admitted if r.get('hardware')),None);facts['actual_hardware']=hardware
    if not hardware or hardware.get('timestamp_query_supported')is not True or not isinstance(hardware.get('timestamp_period_ns'),(int,float))or not math.isfinite(hardware['timestamp_period_ns'])or hardware['timestamp_period_ns']<=0:facts.setdefault('gpu_unavailable',[]).append('actual timestamp capability/period unavailable')
    gpu=[s for r in admitted for s in r.get('new_gpu_measurements',[])];facts['actual_fresh_gpu_samples']=len(gpu)
    if not gpu or any(not isinstance(g.get('device_timestamp_elapsed_ms'),(int,float))or not math.isfinite(g['device_timestamp_elapsed_ms'])or g['device_timestamp_elapsed_ms']<0 for g in gpu):facts.setdefault('gpu_unavailable',[]).append('no valid actual device timestamp observations')
    expected_pngs=[]
    if track=='hills':
        report=load(run/'screenshots/hills-revision.json');facts['original_report']=report
        if report:
            if report.get('performance_mode')!=(mode=='measurement'):errors.append('wrong original Hills mode')
            if not isinstance(report.get('maximum_support_error_m'),(int,float))or not math.isfinite(report['maximum_support_error_m'])or report['maximum_support_error_m']>=0.05:errors.append('original Hills road support failed')
            if mode=='preflight':
                if report.get('captures')!=17 or report.get('recovery_stage')!='Riding':errors.append('original Hills capture/recovery outcome failed')
                expected_pngs=['revision-'+n+'.png'for n in HILLS_NAMES]
    else:
        reports={name:load(run/'screenshots'/name)for name in ['metro-survey.json','metro-performance.json','metro-street-life.json','metro-pedestrians.json','farm-placements.json']};facts['original_reports']=reports
        facade=run/'screenshots/metro-authored-facades.json'
        facts['facades_report']=load(facade)if facade.exists()else None
        if not facade.exists():errors.append('model facade report absent; workload unknown')
        if mode=='preflight':expected_pngs=[f'metro-{i:02}.png'for i in range(14)]
    pixels=[]
    for name in expected_pngs:
        path=run/'screenshots'/name
        try:
            if path.stat().st_mtime<launched_wall:raise ValueError('stale screenshot')
            with Image.open(path)as im:im.verify()
            with Image.open(path)as im:size=im.size
            if resolution is None or tuple(size)!=resolution:raise ValueError('PNG/actual-window dimensions differ')
            pixels.append({'path':str(path.relative_to(run)),'sha256':digest(path),'dimensions':list(size),'decoded':True,'visually_reviewed':False})
        except(OSError,ValueError)as error:errors.append(name+': '+str(error))
    facts.update(pixels=pixels,expected_png_count=len(expected_pngs),decoded_png_count=len(pixels),errors=errors,passed=not errors)
    return facts

def runtime_errors(lines):
    clean=lambda line:re.sub(r'\x1b\[[0-?]*[ -/]*[@-~]','',line)
    return [line for line in lines if re.search(r'\bERROR\b|panicked at|fatal runtime error',clean(line))][:16]

def run_case(receipt,run,track,mode,timeout,preferences):
    run.mkdir();(run/'screenshots').mkdir();shutil.copyfile(preferences,run/'settings.json');settings_before=digest(run/'settings.json');before=fence(receipt);token=uuid.uuid4().hex;env,overrides=environment(receipt,run,track,mode,token)
    cmd=[receipt['binary'],'--hills-revision-survey'if track=='hills'else'--metro-survey'];launched_wall=time.time();entry={'started_utc':datetime.datetime.now(datetime.timezone.utc).isoformat(),'map':track,'mode':mode,'before':before,'command':cmd,'overrides':overrides,'settings_sha256_before':settings_before,'status':'starting'}
    (run/'execution.json').write_text(json.dumps(entry,indent=2)+'\n');child=None;started=time.monotonic()
    try:
        with(run/'native.txt').open('w')as log:
            child=subprocess.Popen(cmd,cwd=run,env=env,stdout=log,stderr=subprocess.STDOUT,start_new_session=True);entry['owned_group']=child.pid
            (run/'execution.json').write_text(json.dumps(entry,indent=2)+'\n')
            try:entry['native_exit']=child.wait(timeout=timeout)
            except subprocess.TimeoutExpired:entry['timeout']=True
            entry['native_process_wall_s']=time.monotonic()-started
    finally:
        if child is not None:
            entry['cleanup']=cleanup(child.pid,token)
            if child.poll()is None:
                try:child.wait(timeout=1)
                except subprocess.TimeoutExpired:pass
        try:entry['after']=fence(receipt)
        except(OSError,ValueError)as error:entry['after']=None;entry['after_fence_error']=str(error)
        lines=(run/'native.txt').read_text(errors='replace').splitlines()if(run/'native.txt').exists()else[]
        entry['runtime_error_lines']=runtime_errors(lines)
        entry['settings_sha256_after']=digest(run/'settings.json');entry['original_process_and_fences_pass']=entry.get('native_exit')==0 and not entry['runtime_error_lines']and entry.get('cleanup',{}).get('complete')and entry.get('after')==before and entry['settings_sha256_after']==settings_before
        entry['validation']=validate_case(run,track,mode,launched_wall);entry['passed']=entry['original_process_and_fences_pass']and entry['validation']['passed'];entry['status']='functional_preflight_passed'if entry['passed']else'failure_or_unknown_retained';entry['finished_utc']=datetime.datetime.now(datetime.timezone.utc).isoformat();entry['raw_manifest']={str(p.relative_to(run)):{'sha256':digest(p),'bytes':p.stat().st_size}for p in run.rglob('*')if p.is_file()and p.name!='execution.json'};(run/'execution.json').write_text(json.dumps(entry,indent=2)+'\n')
    return entry

def functional_scenic_compare(old,new,old_rows,new_rows,track):
    errors=[]
    for label,summary in [('old',old),('G',new)]:
        if summary.get('actual_setup_tick')!=1800 or summary.get('phase_gate_passed')is not True:errors.append(label+': setup gate')
    if old.get('first_fixed_racing_tick')is None or old.get('first_fixed_racing_tick')!=new.get('first_fixed_racing_tick'):errors.append('different/missing first Fixed Racing tick')
    a=[r for r in old_rows if r.get('setup_tick')is not None];b=[r for r in new_rows if r.get('setup_tick')is not None]
    if track=='hills':
        # Original15 scenic stages x150frames; physical fall/follow camera is later.
        if len(a)<2250 or len(b)<2250:errors.append('missing original scenic observations')
        a=a[:2250];b=b[:2250]
    if not a or len(a)!=len(b):errors.append('different/missing scenic render observations')
    first=None
    for i,(x,y)in enumerate(zip(a,b)):
        for key in ['observed_fixed_tick','virtual_elapsed_s','phase','race_elapsed','settings']:
            if x.get(key)!=y.get(key)and first is None:first={'scenic_observation_index':i,'field':key,'old':x.get(key),'G':y.get(key)}
    if first:errors.append('scenic camera/settings/phase mismatch')
    return {'scope':'functional scenic preflight ONLY; FULL case readiness remains independently required; no timing admission','original_hills_scenic_frames':2250 if track=='hills'else None,'compared_rows':[len(a),len(b)],'first_mismatch':first,'errors':errors,'passed':not errors,'late_hills_physical_follow_trajectory_included':track!='hills'}

def main(argv=None):
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('--old-receipt',type=Path,required=True);p.add_argument('--new-receipt',type=Path,required=True);p.add_argument('--preferences',type=Path,required=True);p.add_argument('--out',type=Path,required=True);p.add_argument('--execute',action='store_true');p.add_argument('--mode',choices=['preflight','measurement'],default='preflight');p.add_argument('--timeout',type=int,default=600);a=p.parse_args(argv)
    if not 1<=a.timeout<=600:p.error('declared per-case bound must be1..600seconds')
    def interrupted(_number,_frame):raise KeyboardInterrupt('owned historical pair interrupted')
    signal.signal(signal.SIGTERM,interrupted);a.out.mkdir(parents=True,exist_ok=False)
    prefs=json.loads(a.preferences.read_text())
    if prefs.get('schema_version')!=1 or prefs.get('vsync')is not False:raise ValueError('explicit supported schema1/no-vsync preferences required')
    plan={'scope':'FOUR functional cases only; measurement requires separate Root handoff','mode':a.mode,'schedule':SCHEDULE,'requested_start_tick':1800,'per_case_timeout':a.timeout,'execution_requested':a.execute,'preferences_sha256':digest(a.preferences),'GPU_source_frame_attribution':'unavailable','cache_condition':'fresh process; seals read/warm OS files; driver cache uncontrolled','runner_sha256':digest(Path(__file__)),'build_or_native_started_by_preparation':False,'concurrent_private_CPU_test_compile':'allowed by Root for functional preflight only; not quiet timing'};(a.out/'prepared.json').write_text(json.dumps(plan,indent=2)+'\n')
    if not a.execute:return 0
    receipts={'old3732':json.loads(a.old_receipt.read_text()),'new9a':json.loads(a.new_receipt.read_text())}
    pins={'old3732':('ec003d1509938185624c7eb3b0d4d54de467569a36e098892076dfa70d9030d7','7681be861fc0e6597676adbb896b5366a48b315cf4c15a5610f8fa2bf6c69d0b'),'new9a':('8189f60be21f89e02026c35744826c0e871ea879bcc1b1cd18f9fcc92e13d52c','fa63207f6a45f46fc2cbf40fe37c98cff988448700e8cd79aeb2051efae1915d')}
    for label,receipt in receipts.items():
        if receipt.get('base_ref')!=REFS[label]or receipt.get('profile_qualified')is not True:raise ValueError('not CPU-qualified exact historical profile: '+label)
        if(receipt['source_manifest_sha256'],receipt['binary_sha256'])!=pins[label]:raise ValueError('wrong frozen old/G artifact: '+label)
        fence(receipt)
    for key in ['rustc_version','build_profile','target_cpu','shared_qualification_sha256']:
        if not receipts['old3732'].get(key)or receipts['old3732'][key]!=receipts['new9a'].get(key):raise ValueError('different/missing paired build qualification: '+key)
    rows=[];comparisons={};scenic_comparisons={}
    for label,track in SCHEDULE:
        run=a.out/(label+'-'+track);entry=run_case(receipts[label],run,track,a.mode,a.timeout,a.preferences);entry['label']=label;rows.append(entry)
        other=a.out/(('new9a'if label=='old3732'else'old3732')+'-'+track)/'probe'
        if other.exists()and(other/'summary.json').exists()and(run/'probe/summary.json').exists():
            old=a.out/('old3732-'+track)/'probe';new=a.out/('new9a-'+track)/'probe'
            load=lambda d:json.loads((d/'summary.json').read_text());samples=lambda d:[json.loads(x)for x in(d/'samples.jsonl').read_text().splitlines()]
            comparisons[track]=validate_receipts.check(load(old),load(new),samples(old),samples(new))
            scenic_comparisons[track]=functional_scenic_compare(load(old),load(new),samples(old),samples(new),track)
        paired=all(x['passed']for x in scenic_comparisons.values())if a.mode=='preflight'else all(x['actual_phase_settings_readiness_fences_pass']for x in comparisons.values())
        passed=entry['passed']and paired
        result={'plan':plan,'runs':rows,'unchanged_fullstream_measurement_comparisons':comparisons,'functional_scenic_comparisons':scenic_comparisons,'all_four_functional_cases_passed':len(rows)==4 and all(x['passed']for x in rows),'measurement_admission_passed':False,'engine03_complete':False,'passed':len(rows)==4 and passed};(a.out/'execution.json').write_text(json.dumps(result,indent=2)+'\n');print(json.dumps({'case':label+'-'+track,'passed':entry['passed'],'native_exit':entry.get('native_exit'),'validation_errors':entry['validation']['errors'],'pair_pass':passed}),flush=True)
        if not passed:return 1
    return 0
if __name__=='__main__':raise SystemExit(main())
