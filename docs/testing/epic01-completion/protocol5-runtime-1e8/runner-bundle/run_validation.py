#!/usr/bin/env python3
"""Prepare by default; execute original protocol5 admission then native peer/map-reset checks."""
import argparse,datetime,hashlib,json,os,shutil,signal,socket,subprocess,sys,time,uuid
from pathlib import Path

BUNDLE=Path(__file__).resolve().parent
OWNER_KEY=b'CODEX_NETWORK_VALIDATION_OWNER='
KNOWN_GROUPS=set()
JOURNAL_DIR=None

def digest(path):
    with Path(path).open('rb') as stream:return hashlib.file_digest(stream,'sha256').hexdigest()
def save(path,data):Path(path).write_text(json.dumps(data,indent=2,allow_nan=False)+'\n')
def source_snapshot(root):
    paths=[root/'Cargo.toml',root/'Cargo.lock',root/'assets/models/motion.json',root/'docs/third_party/ASSETS.csv',root/'tools/run_racer_ai_checks.py']
    paths += [p for parent in ('src','crates','vendor') for p in (root/parent).rglob('*') if p.is_file() and (p.suffix in ('.rs','.json','.wesl','.wgsl') or p.name=='Cargo.toml')]
    paths += [p for p in (root/'content').rglob('*') if p.is_file()]
    files={str(p.relative_to(root)):digest(p) for p in sorted(set(paths))}
    return files,hashlib.sha256(json.dumps(files,sort_keys=True).encode()).hexdigest()
def identity(pid,owner):
    try:
        directory=Path(f'/proc/{pid}');tail=(directory/'stat').read_text().rsplit(')',1)[1].split()
        if tail[0]=='Z':return None
        row=dict(pid=pid,ppid=int(tail[1]),pgid=int(tail[2]),sid=int(tail[3]),start_ticks=int(tail[19]),uid=directory.stat().st_uid,owned_marker=False)
        if row['uid']!=os.getuid():return row
        try:row['owned_marker']=OWNER_KEY+owner.encode() in (directory/'environ').read_bytes().split(b'\0')
        except PermissionError:row['ownership_unreadable']=True
        return row
    except (FileNotFoundError,ProcessLookupError):return None

def processes(owner):
    return [row for p in Path('/proc').iterdir() if p.name.isdigit() and (row:=identity(int(p.name),owner))]

def cleanup(owner):
    if JOURNAL_DIR is not None:
        for file in JOURNAL_DIR.glob('*-owned-pids.jsonl'):
            for line in file.read_text().splitlines():
                row=json.loads(line)
                if 'pgid' in row:KNOWN_GROUPS.add(row['pgid'])
    before=processes(owner);KNOWN_GROUPS.update(row['pgid'] for row in before if row['owned_marker'])
    groups=sorted(KNOWN_GROUPS);unverified=[];term=[]
    for group in groups:
        members=[row for row in before if row['pgid']==group]
        if any(not row['owned_marker'] or row['uid']!=os.getuid() for row in members):
            unverified.extend(members);continue
        if not members:continue
        try:os.killpg(group,signal.SIGTERM);term.append(group)
        except ProcessLookupError:pass
    def remaining():return [r for r in processes(owner) if r['pgid'] in KNOWN_GROUPS or r['owned_marker']]
    until=time.monotonic()+3
    while remaining() and time.monotonic()<until:time.sleep(.1)
    pending=remaining();killed=[]
    for group in sorted({row['pgid'] for row in pending}):
        members=[row for row in pending if row['pgid']==group]
        if any(not row['owned_marker'] or row['uid']!=os.getuid() for row in members):continue
        try:os.killpg(group,signal.SIGKILL);killed.append(group)
        except ProcessLookupError:pass
    until=time.monotonic()+3
    while remaining() and time.monotonic()<until:time.sleep(.1)
    after=remaining()
    return dict(owned_before=[r for r in before if r['owned_marker']],term_groups=term,killed_groups=killed,unverified_not_signalled=unverified,owned_or_unverified_live_after=after,clean=not after)

def free_port():
    with socket.socket() as sock:sock.bind(('127.0.0.1',0));return sock.getsockname()[1]
def interrupted(number,_frame):raise InterruptedError(f'signal {number}')

def main():
    ap=argparse.ArgumentParser(description=__doc__);ap.add_argument('--root',type=Path,required=True);ap.add_argument('--receipt',type=Path,required=True);ap.add_argument('--output',type=Path,required=True);ap.add_argument('--binary',type=Path);ap.add_argument('--execute',action='store_true');ap.add_argument('--pair-reload',choices=['valley','city','metro'],default='valley');args=ap.parse_args()
    root=args.root.resolve();receipt=json.loads(args.receipt.read_text());binary=(args.binary or root/'road-dash').resolve();pins=json.loads((BUNDLE/'BUNDLE_PINS.json').read_text())
    for name,expected in pins['files'].items():
        if digest(BUNDLE/name)!=expected:ap.error('prepared runner/helper hash changed')
    if not args.execute:
        print(json.dumps(dict(status='PREPARED_NOT_EXECUTED',root=str(root),binary=str(binary),output=str(args.output.resolve()),steps=['original raw protocol5 admission','original native pair reload '+args.pair_reload],hills_reload_supported=False,outer_bounds_seconds=[180,380],no_retired_actor_native_claim=True),indent=2));return 0
    if not binary.is_relative_to(root):ap.error('binary must be inside the frozen checkout')
    files,source=source_snapshot(root)
    if source!=receipt['source_manifest_sha256'] or digest(binary)!=receipt['binary_sha256']:ap.error('new release source/binary fence mismatch')
    if receipt['binary_sha256']=='cffa011198cb56c0aa7b52f0f633b79ecc8893178f31da433460b666634ce34f':ap.error('old protocol4 release is not this workload')
    if 'pub const PROTOCOL: u32 = 5;' not in (root/'crates/rr_core/src/online.rs').read_text():ap.error('expected compiled source protocol5')
    global JOURNAL_DIR
    os.umask(0o077);out=args.output.resolve();out.mkdir(parents=True,exist_ok=False);JOURNAL_DIR=out
    owner=uuid.uuid4().hex;copy_dir=root/'tools'/('protocol5-network-validation-'+owner[:12]);copy_dir.mkdir(parents=True,exist_ok=False)
    scripts={}
    for name in ['test_online_admission.py','test_online_pair.py']:
        src=BUNDLE/'runners'/name;dst=copy_dir/name;shutil.copyfile(src,dst);scripts[name]=dict(path=str(dst),sha256=digest(dst))
    record=dict(scope='two original independent network workloads; no native retired-NPC/performance/Internet claim',started_utc=datetime.datetime.now(datetime.timezone.utc).isoformat(),source_manifest_sha256_before=source,binary_sha256_before=digest(binary),frozen_source_files=files,runner_bundle_pins=pins,scripts=scripts,hills_reload_supported=False,cases=[])
    save(out/'execution.json',record)
    for sig in [signal.SIGINT,signal.SIGTERM,signal.SIGHUP]:signal.signal(sig,interrupted)
    failure=None
    try:
        for name,seconds in [('admission',180),('pair',380)]:
            case=out/name;journal=out/(name+'-owned-pids.jsonl');script=scripts['test_online_admission.py' if name=='admission' else 'test_online_pair.py']['path']
            options=['--binary',str(binary),'--output',str(case),'--port',str(free_port())]
            if name=='pair':options+=['--reload',args.pair_reload,'--race-seconds','45','--timeout','360']
            env={k:v for k,v in os.environ.items() if not k.startswith('ROADDASH_')};env.update(CODEX_NETWORK_VALIDATION_OWNER=owner,ROADDASH_DHT='0',ROADDASH_UPNP='0',ROADDASH_SAVE_DIR=str(out/(name+'-save')),ROADDASH_SETTINGS=str(out/(name+'-settings.json')))
            row=dict(case=name,script=script,options=options,outer_bound_seconds=seconds,loopback_only=True);started=time.monotonic();process=None
            try:
                with (out/(name+'-runner-private.log')).open('x') as log:
                    process=subprocess.Popen([sys.executable,str(BUNDLE/'owned_runner.py'),str(journal),script,*options],cwd=root,env=env,stdout=log,stderr=subprocess.STDOUT,start_new_session=True)
                    row['runner_pid']=process.pid;row['runner_pgid']=os.getpgid(process.pid);KNOWN_GROUPS.add(row['runner_pgid'])
                    next_update=0
                    while process.poll() is None:
                        elapsed=time.monotonic()-started
                        if elapsed>seconds:raise TimeoutError(name+' outer watchdog')
                        if elapsed>=next_update:print('NETWORK_CASE',name,'elapsed',round(elapsed),flush=True);next_update+=15
                        time.sleep(.2)
                    row['runner_exit_code']=process.returncode
            finally:
                row['cleanup']=cleanup(owner)
                if process is not None:process.wait(timeout=5)
                row['wall_seconds_functional_only']=time.monotonic()-started;record['cases'].append(row);save(out/'execution.json',record)
            if row['runner_exit_code']!=0 or not row['cleanup']['clean']:raise RuntimeError(name+' failed; private logs retained')
            result=json.loads((case/('receipt.json' if name=='admission' else 'summary.json')).read_text())
            if result.get('passed') is not True or result.get('binary_sha256')!=receipt['binary_sha256']:raise RuntimeError(name+' original receipt failed')
            if name=='admission' and (result.get('protocol')!=5 or result.get('legacy_protocol_rejected')!=4 or result.get('future_protocol_rejected')!=6):raise RuntimeError('legacy/future raw admission proof missing')
            if name=='pair' and result.get('reload')!=args.pair_reload:raise RuntimeError('original reload proof missing')
            row['original_assertions_passed']=True
    except (Exception,KeyboardInterrupt) as error:
        failure=type(error).__name__+': '+str(error)
    finally:
        record['final_cleanup']=cleanup(owner);record['source_manifest_sha256_after']=source_snapshot(root)[1];record['binary_sha256_after']=digest(binary);record['scripts_after']={name:digest(info['path']) for name,info in scripts.items()};record['bundle_unchanged']=all(digest(BUNDLE/name)==expected for name,expected in pins['files'].items());record['source_unchanged']=record['source_manifest_sha256_after']==source;record['binary_unchanged']=record['binary_sha256_after']==receipt['binary_sha256'];record['scripts_unchanged']=all(record['scripts_after'][name]==info['sha256'] for name,info in scripts.items());record['failure']=failure
        record['passed']=failure is None and len(record['cases'])==2 and all(c.get('original_assertions_passed') for c in record['cases']) and all(record[k] for k in ['source_unchanged','binary_unchanged','scripts_unchanged','bundle_unchanged']) and record['final_cleanup']['clean']
        record['finished_utc']=datetime.datetime.now(datetime.timezone.utc).isoformat();record['raw_hash_manifest']=[dict(path=str(p.relative_to(out)),bytes=p.stat().st_size,sha256=digest(p)) for p in sorted(out.rglob('*')) if p.is_file() and p.name!='execution.json'];save(out/'execution.json',record)
    print(json.dumps(dict(passed=record['passed'],failure=failure,output=str(out),coverage='admission + nativepair/mapreset; NOT native retired-NPC replication')))
    return 0 if record['passed'] else 1
if __name__=='__main__':raise SystemExit(main())
