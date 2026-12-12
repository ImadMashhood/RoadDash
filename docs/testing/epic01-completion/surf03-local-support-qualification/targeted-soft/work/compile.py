import pathlib,subprocess,os,json,time
r=pathlib.Path('/home/imad/Documents/ChatGPT/RoadRash');d=r/'output/testing/epic01-surf03-candidate08-targeted-soft-private'
cmd=['cargo','test','--locked','--lib','--no-run','--message-format=json-render-diagnostics']
env={k:v for k,v in os.environ.items() if not k.startswith('ROADDASH_')};env['CARGO_TARGET_DIR']=str(r/'target');env['TMPDIR']=str(d/'compiler-temp')
start=time.time();(d/'COMPILE_RUNNING.json').write_text(json.dumps({'command':cmd,'cwd':str(d/'source'),'start':start,'target':env['CARGO_TARGET_DIR']}))
with (d/'compile-attempt01.jsonl').open('w') as f:p=subprocess.run(cmd,cwd=d/'source',env=env,stdout=f,stderr=subprocess.STDOUT)
(d/'COMPILE.json').write_text(json.dumps({'command':cmd,'exit_code':p.returncode,'seconds':time.time()-start},indent=2));print(p.returncode)
