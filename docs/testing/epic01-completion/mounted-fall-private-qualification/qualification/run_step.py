from pathlib import Path
import subprocess,os,json,time,hashlib,sys
r=Path(__file__).resolve().parent;w=r/'source';env=os.environ.copy();env['CARGO_TARGET_DIR']=str(r.parents[3]/'target');env['TMPDIR']=str(r/'tmp')
name=sys.argv[1];cmd=sys.argv[2:];rec={'command':cmd,'cwd':str(w),'target':env['CARGO_TARGET_DIR'],'start':time.time(),'command_sha256':hashlib.sha256(json.dumps(cmd).encode()).hexdigest()};(r/(name+'-command.json')).write_text(json.dumps(rec,indent=2)+'\n')
with (r/(name+'.txt')).open('w') as f:p=subprocess.run(cmd,cwd=w,env=env,stdout=f,stderr=subprocess.STDOUT)
rec.update(exit_code=p.returncode,end=time.time());(r/(name+'-command.json')).write_text(json.dumps(rec,indent=2)+'\n');print(json.dumps(rec));sys.exit(p.returncode)
