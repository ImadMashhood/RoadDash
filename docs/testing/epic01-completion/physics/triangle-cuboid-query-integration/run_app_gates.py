from pathlib import Path
import json,subprocess,time,os,hashlib
p=Path('/tmp/epic01-animal-road-nlm');arts=[]
for line in(p/'app-compiler-retry.jsonl').read_text().splitlines():
 try:j=json.loads(line)
 except ValueError:continue
 if j.get('reason')=='compiler-artifact' and j.get('target',{}).get('name')=='road_dash' and j.get('profile',{}).get('test') and j.get('executable'):arts.append(j)
assert len(arts)==1,arts
b=Path(arts[0]['executable']);frozen=Path.cwd()/'output/testing/animal-road-nlm-private/app-tests'
subprocess.run(['cp','--reflink=auto',str(b),str(frozen)],check=True)
h=hashlib.sha256()
with frozen.open('rb')as f:
 for chunk in iter(lambda:f.read(8*1024*1024),b''):h.update(chunk)
rec={'artifact':arts[0],'frozen':str(frozen),'sha256':h.hexdigest(),'tests':[]};(p/'app-execution.json').write_text(json.dumps(rec,indent=2));start=time.monotonic()
# The actual application backend must exhibit the saved-query repair before rig gates.
for label,name,count,exact in [('captured-query','biomechanics::tests::private_triangle_dispatch_kernel_controls::captured_full_road_compound_clear',1,True),('kernel-controls','biomechanics::tests::private_triangle_dispatch_kernel_controls::',7,False)]:
 cmd=[str(frozen),name,*(['--exact'] if exact else []),'--nocapture','--test-threads=1'];log=p/(label+'.txt');t=time.monotonic()
 with log.open('w')as f:r=subprocess.run(cmd,stdout=f,stderr=subprocess.STDOUT,timeout=180)
 text=log.read_text();passed=r.returncode==0 and ('running '+str(count)+' test')in text and (str(count)+' passed; 0 failed')in text;row={'test':label,'command':cmd,'exit_code':r.returncode,'expected_count':count,'passed':passed,'seconds':time.monotonic()-t};rec['tests'].append(row);(p/'app-execution.json').write_text(json.dumps(rec,indent=2));print(json.dumps(row),flush=True)
 if not passed:raise SystemExit(3)
for i,name in enumerate(json.loads((p/'original21-names.json').read_text())):
 cmd=[str(frozen),name,'--exact','--nocapture','--test-threads=1'];log=p/f'original21-{i:02d}.txt';t=time.monotonic()
 with log.open('w')as f:r=subprocess.run(cmd,stdout=f,stderr=subprocess.STDOUT,timeout=max(1,180-(t-start)))
 text=log.read_text();passed=r.returncode==0 and 'running 1 test' in text and '1 passed; 0 failed' in text;row={'test':name,'command':cmd,'exit_code':r.returncode,'matching1':'running 1 test'in text,'passed':passed,'seconds':time.monotonic()-t};rec['tests'].append(row);(p/'app-execution.json').write_text(json.dumps(rec,indent=2));print(json.dumps(row),flush=True)
 if not passed:raise SystemExit(1)
print('ALL_ORIGINAL_21_PASS',flush=True)
cmd=[str(frozen),'biomechanics::tests::private_triangle_dispatch_paired18_receipt','--exact','--nocapture','--test-threads=1'];out=p/'paired18.json';log=p/'paired18.txt';t=time.monotonic()
with log.open('w')as f:r=subprocess.run(cmd,stdout=f,stderr=subprocess.STDOUT,timeout=180,env={**os.environ,'RR_PRIVATE_LAB_OUTPUT':str(out)})
rows=json.loads(out.read_text())if out.exists()else[];ref=json.loads(Path('docs/testing/epic01-completion/physics/pavement-observer-passivity/ungated.json').read_text());diff=[]
for a in rows:
 if a['mode']!='baseline':continue
 old=next(x for x in ref if x['mode']==a['mode']and x['scenario']==a['scenario'])
 for k in sorted(set(a)|set(old)):
  if k!='headless_wall_ms' and json.dumps(a.get(k),sort_keys=True)!=json.dumps(old.get(k),sort_keys=True):diff.append({'scenario':a['scenario'],'field':k,'old':old.get(k),'new':a.get(k)})
rr={'command':cmd,'exit_code':r.returncode,'actual_matching1':'running 1 test'in log.read_text(),'rows':len(rows),'baseline_rows':sum(a['mode']=='baseline'for a in rows),'all_finite':all(a['finite'] for a in rows),'differences':diff,'seconds':time.monotonic()-t};rr['pass']=r.returncode==0 and rr['actual_matching1']and len(rows)==18 and rr['baseline_rows']==9 and rr['all_finite'] and not diff;(p/'paired18-execution.json').write_text(json.dumps(rr,indent=2));print(json.dumps(rr),flush=True)
if not rr['pass']:raise SystemExit(2)
