from pathlib import Path
import json,sys,subprocess,hashlib,time
p=Path('/tmp/epic01-animal-road-nlm');tag=sys.argv[1];src=p/f'guards-{tag}-compiler.jsonl';a=[]
for l in src.read_text().splitlines():
 try:j=json.loads(l)
 except ValueError:continue
 if j.get('reason')=='compiler-artifact'and j.get('executable'):a.append(j)
assert len(a)==1,a
artifact=a[0];out=Path.cwd()/'output/testing/animal-road-nlm-private'/('guards-'+tag);subprocess.run(['cp','--reflink=auto',artifact['executable'],str(out)],check=True);h=hashlib.sha256()
with out.open('rb')as f:
 for b in iter(lambda:f.read(1048576),b''):h.update(b)
rows={};rec={'artifact':artifact,'sha256':h.hexdigest(),'runs':[]}
for layout,extra in [('original',[]),('parented',['--parented-fixed'])]:
 for mode,args in [('modern',[]),('certificate',['--certificate'])]:
  key=layout+'-'+mode;cmd=[str(out),*extra,*args];log=p/f'guards-{tag}-{key}.txt';t=time.monotonic()
  with log.open('w')as f:r=subprocess.run(cmd,stdout=f,stderr=subprocess.STDOUT,timeout=180)
  data=[json.loads(l.split(' ',1)[1])for l in log.read_text().splitlines()if l.startswith(('GUARD ','FILTER_GUARD '))];rows[key]=data;rec['runs'].append({'key':key,'command':cmd,'exit_code':r.returncode,'rows':len(data),'seconds':time.monotonic()-t})
  assert r.returncode==0 and len(data)==21,(key,r.returncode,len(data))
(p/f'guards-{tag}-rows.json').write_text(json.dumps(rows,indent=2));rec['total_rows']=sum(map(len,rows.values()));(p/f'guards-{tag}-execution.json').write_text(json.dumps(rec,indent=2));print(json.dumps({'tag':tag,'sha256':rec['sha256'],'rows':rec['total_rows']}),flush=True)
if tag=='repaired':
 old=json.loads((p/'guards-control-rows.json').read_text());fails=[];changes=[]
 for key,values in rows.items():
  for i,(a,b)in enumerate(zip(old[key],values)):
   why=[]
   assert (a['case'],a.get('tier'))==(b['case'],b.get('tier'))
   for f in ['pass','pass_geometry','pass_energy','finite']:
    if a.get(f)is True and b.get(f)is False:why.append('StockClear regression '+f)
   if a.get('pass_geometry')is False:
    for f in ['peak_penetration_m','sampled_sweep_penetration_m','dynamic_pair_penetration_m']:
     if b.get(f,0)>a.get(f,0):why.append('StockFail worsened '+f)
   if a.get('sentinel_digest')!=b.get('sentinel_digest'):why.append('sentinel change')
   if not b['coverage']['accounted']:why.append('counter accounting')
   if why:fails.append({'key':key,'row':i,'reason':why,'old':a,'new':b})
   if a!=b:changes.append({'key':key,'row':i,'old':a,'new':b})
 comp={'rows':rec['total_rows'],'no_new_or_worse_hard_failure':not fails,'failures':fails,'rows_changed':len(changes),'changes':changes,'retained_stock_geometry_fail_rows':sum(v.get('pass_geometry')is False for vals in old.values()for v in vals),'scope':'Cuboid fixed targets; does not prove TriMesh world native equivalence'};(p/'guards-comparison.json').write_text(json.dumps(comp,indent=2));print(json.dumps({k:v for k,v in comp.items()if k not in ['changes','failures']}),flush=True)
 if fails:raise SystemExit(1)
