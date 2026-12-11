from pathlib import Path
import sys,json,subprocess,os,hashlib,datetime
out=Path(__file__).resolve().parent;root=out.parent;candidate=root/'clean-retry-c801'
label=sys.argv[1];command=sys.argv[2:];log=out/(label+'.log');receipt=out/(label+'.json')
assert not log.exists() and not receipt.exists()
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def source():
 paths=[candidate/'Cargo.toml',candidate/'Cargo.lock',candidate/'assets/models/motion.json',candidate/'docs/third_party/ASSETS.csv',candidate/'tools/run_racer_ai_checks.py']
 paths += [p for parent in ('src','crates','vendor') for p in (candidate/parent).rglob('*') if p.is_file() and (p.suffix in ('.rs','.json','.wesl','.wgsl') or p.name=='Cargo.toml')]
 paths += [p for p in (candidate/'content').rglob('*') if p.is_file()]
 files={str(p.relative_to(candidate)):sha(p) for p in sorted(set(paths))}
 return files,hashlib.sha256(json.dumps(files,sort_keys=True).encode()).hexdigest()
files,before=source();env=os.environ.copy();env.update(CARGO_TARGET_DIR=str(root/'clean-retry-target'),CARGO_BUILD_JOBS='1',CARGO_INCREMENTAL='0')
r={'command':command,'cwd':str(candidate),'target':env['CARGO_TARGET_DIR'],'jobs':1,'incremental':0,'rustflags':env.get('RUSTFLAGS'),'tmpdir':env.get('TMPDIR'),'started_utc':datetime.datetime.now(datetime.timezone.utc).isoformat(),'source_count':len(files),'source_before':before}
receipt.write_text(json.dumps(r,indent=2)+'\n');(out/(label+'-source.json')).write_text(json.dumps(files,sort_keys=True)+'\n')
with log.open('w') as stream:
 p=subprocess.Popen(command,cwd=candidate,env=env,stdout=stream,stderr=subprocess.STDOUT);r['pid']=p.pid;receipt.write_text(json.dumps(r,indent=2)+'\n');status=p.wait()
after,hash_after=source();r.update(exit=status,ended_utc=datetime.datetime.now(datetime.timezone.utc).isoformat(),source_after=hash_after,source_unchanged=files==after,log_sha256=sha(log));receipt.write_text(json.dumps(r,indent=2)+'\n');print(json.dumps(r));print('\n'.join(log.read_text().splitlines()[-12:]));sys.exit(status)
