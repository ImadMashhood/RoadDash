from pathlib import Path
import json,hashlib,subprocess,os,time
R=Path('/home/imad/Documents/ChatGPT/RoadRash');D=R/'output/testing/epic01-surf03-candidate07-private';sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
assert json.loads((D/'COMPILE.json').read_text())['exit_code']==0
arts=[]
for line in (D/'compile-attempt01.jsonl').read_text().splitlines():
 try:v=json.loads(line)
 except ValueError:continue
 if v.get('reason')=='compiler-artifact'and v.get('executable')and v['target']['name']=='road_dash'and v['profile']['test']:arts.append(v)
assert len(arts)==1
binary=D/'candidate07-test-binary';assert not binary.exists();subprocess.run(['cp','--reflink=always',arts[0]['executable'],str(binary)],check=True);bs=sha(binary)
(D/'BINARY.json').write_text(json.dumps({'artifact':arts[0],'copied_binary':str(binary),'sha256':bs},indent=2))
out=D/'staged-once';assert not out.exists();out.mkdir();env={k:v for k,v in os.environ.items()if not k.startswith('ROADDASH_')};env['ROADDASH_SURF03_STAGE_A_OUT']=str(out);env['ROADDASH_SURF03_ANCHOR_RECEIPT']='1';env['TMPDIR']=str(D/'compiler-temp')
cases=[('one-tick','surf03_assisted_full_body_footing_then_one_production_tick','assisted-full-shape-one-tick.json'),('assisted360','surf03_stage_a_assisted_same_10740','assisted.json'),('dynamic360','surf03_stage_a_dynamic_same_10740','dynamic.json')];results=[]
for label,fn,receipt in cases:
 cmd=[str(binary),'--exact','vehicle::tests::'+fn,'--nocapture','--test-threads=1'];log=D/(label+'-once.txt');t=time.time()
 with log.open('w')as f:rc=subprocess.run(cmd,cwd=D/'source',env=env,stdout=f,stderr=subprocess.STDOUT,timeout=180).returncode
 p=out/receipt;x={'label':label,'command':cmd,'exit_code':rc,'seconds':time.time()-t,'log':str(log),'log_sha256':sha(log),'receipt':str(p),'receipt_sha256':sha(p)if p.exists()else None,'binary_sha256_before_after':sha(binary)==bs};results.append(x);(D/'STAGED_RESULTS.json').write_text(json.dumps({'results':results,'unrun':[c[0]for c in cases if c[0]not in[y['label']for y in results]],'fail_fast':True},indent=2));print(json.dumps(x),flush=True);print(log.read_text()[-2000:],flush=True)
 if rc:break
