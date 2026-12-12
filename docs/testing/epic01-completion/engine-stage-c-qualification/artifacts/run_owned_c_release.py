"""One approved continuation, unchanged build; owned pre-exec/session/signal receipts."""
from pathlib import Path
import argparse,datetime,hashlib,json,os,shutil,signal,subprocess,sys,time,uuid
import run_physical_qualification as h

OUT=Path(__file__).resolve().parent
def now():return datetime.datetime.now(datetime.timezone.utc).isoformat()
def identity(pid):
    path=Path('/proc')/str(pid);text=(path/'stat').read_text();a=text[text.rfind(')')+2:].split()
    uid=next(line.split()[1]for line in(path/'status').read_text().splitlines()if line.startswith('Uid:'))
    return {'pid':pid,'uid':int(uid),'pgrp':int(a[2]),'session':int(a[3]),'start_ticks':int(a[19])}

if len(sys.argv)>1 and sys.argv[1]=='--exec-child':
    handoff=json.loads(Path(sys.argv[2]).read_text());receipt=Path(sys.argv[3])
    ident=identity(os.getpid());ident.update(recorded_utc=now(),phase='BEFOREos.execvpe Cargo',
        command=handoff['command'],cwd=os.getcwd(),owner_token_sha256=hashlib.sha256(os.environ['EPIC01_CARGO_OWNER_TOKEN'].encode()).hexdigest())
    h.write(receipt,ident)
    with receipt.open('a')as f:os.fsync(f.fileno())
    os.execvpe(handoff['command'][0],handoff['command'],os.environ)
    raise AssertionError('exec returned')

p=argparse.ArgumentParser(description=__doc__);p.add_argument('--attempt',required=True);args=p.parse_args()
LABEL='new9a-stage-c-body-order';root=OUT/LABEL;folder=OUT/'checks'/args.attempt
folder.mkdir(parents=True,exist_ok=False);shutil.copyfile(__file__,folder/'runner.py')
print('hashing unchanged StageC continuation source',flush=True);before=h.manifest(root)
assert before['source_manifest_sha256']=='94c92c21215fc1325306bd4370a6ebddf513743c740b711dbfa675797e87247d'
h.write(folder/'source-before.json',before)
command=['cargo','+1.97.1','build','--locked','--release','--bin','road-dash','--jobs','1']
token=uuid.uuid4().hex;env=dict(os.environ,CARGO_TARGET_DIR=str(OUT/'targets'/LABEL),CARGO_BUILD_JOBS='1',
    CARGO_INCREMENTAL='0',RUSTFLAGS='-C target-cpu=x86-64',EPIC01_CARGO_OWNER_TOKEN=token)
record={'label':LABEL,'operation':'release','status':'running','started_utc':now(),
        'scope':'Single parent-coordinated continuation after unknown016termination; no retryloop or protocolchange',
        'command':command,'cwd':str(root),'isolated_target':env['CARGO_TARGET_DIR'],
        'compiler':subprocess.check_output(['rustup','run','1.97.1','rustc','--version'],text=True).strip(),
        'cargo':subprocess.check_output(['rustup','run','1.97.1','cargo','--version'],text=True).strip(),
        'runner_sha256':h.digest(Path(__file__)),'source_manifest_sha256_before':before['source_manifest_sha256'],
        'flags':{k:env[k]for k in ['CARGO_BUILD_JOBS','CARGO_INCREMENTAL','RUSTFLAGS']},
        'received_signals':[],'native_or_performance_launched':False}
h.write(folder/'execution.json',record)
h.write(folder/'signal-receipt.json',[])
handoff=folder/'command-handoff.json';h.write(handoff,{'command':command})
child=None;child_identity=None
def on_signal(number,_frame):
    event={'number':number,'name':signal.Signals(number).name,'observed_utc':now(),'sender_unknown':True,'forwarded_to_owned_group':False}
    if child is not None and child.poll() is None and child_identity is not None:
        try:
            actual=identity(child.pid)
            owner=(Path('/proc')/str(child.pid)/'environ').read_bytes()
            same=actual==child_identity and actual['uid']==os.getuid()and actual['pgrp']==child.pid and actual['session']==child.pid
            same &= ('EPIC01_CARGO_OWNER_TOKEN='+token).encode()+b'\0'in owner
            if same:
                os.killpg(child.pid,number);event['forwarded_to_owned_group']=True
            else:event['ownership_mismatch_no_signal_sent']=True
        except (FileNotFoundError,ProcessLookupError,PermissionError)as error:event['forward_error']=type(error).__name__
    record['received_signals'].append(event);h.write(folder/'signal-receipt.json',record['received_signals'])
for name in [signal.SIGTERM,signal.SIGINT,signal.SIGHUP]:signal.signal(name,on_signal)
start=time.monotonic()
with(folder/'cargo-check.txt').open('w')as log:
    child=subprocess.Popen([sys.executable,str(Path(__file__).resolve()),'--exec-child',str(handoff),str(folder/'owned-before-exec.json')],
        cwd=root,env=env,stdout=log,stderr=subprocess.STDOUT,start_new_session=True)
    try:child_identity=identity(child.pid)
    except FileNotFoundError:child_identity=None
    record.update(cargo_pid=child.pid,owned_leader_identity=child_identity)
    h.write(folder/'execution.json',record);print('owned Cargo group',child.pid,'command',command,flush=True)
    record['exit_code']=child.wait()
record['wall_seconds']=time.monotonic()-start
print('Cargo ended',record['exit_code'],'hashing post-source',flush=True)
after=h.manifest(root);h.write(folder/'source-after.json',after)
record.update(source_manifest_sha256_after=after['source_manifest_sha256'],source_unchanged=before==after,finished_utc=now())
record['status']='passed'if record['exit_code']==0 and before==after and not record['received_signals']else'failure_or_interruption_retained'
if record['status']=='passed':
    frozen=OUT/'frozen'/LABEL;frozen.mkdir(parents=True,exist_ok=False);binary=frozen/'road-dash'
    shutil.copyfile(OUT/'targets'/LABEL/'release/road-dash',binary);binary.chmod(0o555)
    record.update(binary=str(binary),binary_sha256=h.digest(binary),binary_bytes=binary.stat().st_size)
    h.write(frozen/'attestation.json',{'exact_source_manifest_sha256':after['source_manifest_sha256'],
        'runtime_profile_root':str(root),'binary':str(binary),'binary_sha256':record['binary_sha256'],
        'build_execution_receipt':str(folder/'execution.json'),'physics_and_native_qualification':'UNRUN','performance_claim':False})
h.write(folder/'execution.json',record)
print(json.dumps({k:record[k]for k in ['label','exit_code','status','source_unchanged','received_signals']}),flush=True)
