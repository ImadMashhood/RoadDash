from pathlib import Path
import subprocess,json,time,hashlib,sys,os,statistics
r=Path('/home/imad/Documents/ChatGPT/RoadRash');d=r/'output/testing/epic01-prepared-clipping-private';s=d/'reviewed-source';a=d/'standalone-once';a.mkdir();sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest();pins=json.loads((d/'REVIEWED_PINS.json').read_text());assert all(sha(s/n)==v for n,v in pins.items());tmp=d/'temp';tmp.mkdir(exist_ok=True);env=dict(os.environ,TMPDIR=str(tmp));b=a/'kernel-tests';commands=[('compile',['rustc','--edition=2024','--test','-C','opt-level=3',str(s/'foot_support.rs'),'-o',str(b)]),('correctness',[str(b),'--nocapture','--test-threads=1']),('microbenchmark',[str(b),'prepared_differential::private_prepared_kernel_microbench','--exact','--ignored','--nocapture','--test-threads=1'])];rec={'status':'RUNNING','source_pins':pins,'new_source_productionpath':'none; privateonly','start':time.time(),'commands':[]};(a/'RESULT.json').write_text(json.dumps(rec,indent=2))
for label,cmd in commands:
 st=time.time()
 with (a/(label+'.txt')).open('w') as f:p=subprocess.run(cmd,cwd=r,env=env,stdout=f,stderr=subprocess.STDOUT)
 rec['commands'].append({'label':label,'command':cmd,'exit_code':p.returncode,'seconds':time.time()-st});(a/'RESULT.json').write_text(json.dumps(rec,indent=2));print(label,p.returncode,flush=True)
 if p.returncode:rec['status']='FAIL_RETAINED';(a/'RESULT.json').write_text(json.dumps(rec,indent=2));raise SystemExit(p.returncode)
text=(a/'correctness.txt').read_text();assert '11 passed; 0 failed; 1 ignored;' in text,text
rows=[]
for l in (a/'microbenchmark.txt').read_text().splitlines():
 if l.startswith('{'):
  x=json.loads(l)
  if 'contained_percent' in x:rows.append(x)
assert len(rows)==12 and all(x['calls']==200000 for x in rows),rows
summary=[]
for mix in [100,75,25,0]:
 rs=[x for x in rows if x['contained_percent']==mix];old=statistics.median(x['old_ns'] for x in rs);new=statistics.median(x['candidate_ns'] for x in rs);summary.append({'contained_percent':mix,'old_median_ns':old,'candidate_median_ns':new,'change_percent':100*(new/old-1),'three_pairs':rs})
(a/'MICROBENCH.json').write_text(json.dumps({'rows':rows,'summary':summary,'scope':'privatekernel boundedmicrobenchmark, not a frame/fullscene/hardwareacceptance result','exclusive_short_CPU_window_requested_by_Root':True,'duration_only_no_gpu':True},indent=2));assert all(sha(s/n)==v for n,v in pins.items());rec.update(status='PASS_11_correctness_and1_diagnostic_only',finish=time.time(),binary_sha256=sha(b));(a/'RESULT.json').write_text(json.dumps(rec,indent=2));print(json.dumps([{k:v for k,v in x.items() if k!='three_pairs'} for x in summary]),flush=True)
