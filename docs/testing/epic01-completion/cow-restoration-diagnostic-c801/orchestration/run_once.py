import json,hashlib,subprocess,datetime,os,signal,runpy
from pathlib import Path
P=Path(__file__).resolve().parent
D=json.loads((P/'PREPARATION.json').read_text());F=Path(D['cwd']);R=Path('/home/imad/Documents/ChatGPT/RoadRash')
REF=R/'output/testing/epic01-metro-stop-probe-c801/cpu/baseline-before.json'
reference=json.loads(REF.read_text())
def sha(p):
 h=hashlib.sha256()
 with p.open('rb')as f:
  for b in iter(lambda:f.read(1024*1024),b''):h.update(b)
 return h.hexdigest()
def fence():
 bad=[]
 for name,want in reference['media4487'].items():
  p=F/name
  if not p.is_file()or sha(p)!=want:bad.append(name)
 aliases={n:{'resolved':str((F/n).resolve()),'directory':(F/n).is_dir()}for n in reference['reference_aliases']}
 aliasbad=[n for n,w in reference['reference_aliases'].items()if aliases[n]['resolved']!=w['resolved']or aliases[n]['directory']!=w['directory']]
 return {'utc':datetime.datetime.now(datetime.timezone.utc).isoformat(),'backing_media_count':len(reference['media4487']),'backing_reference_sha256':sha(REF),'original_backing_media_sha256':reference['media_sha256'],'media_mismatches':bad,'alias_mismatches':aliasbad,'alias_count':len(aliases),'actual_alias_targets':aliases,'binary_sha256':sha(F/'road-dash')}
before=fence();(P/'MEDIA_BEFORE.json').write_text(json.dumps(before,indent=2)+'\n');assert not before['media_mismatches']and not before['alias_mismatches'];assert before['binary_sha256']==D['binary_sha256']
for n,k in [('docs/testing/epic01-completion/scripts/run_animal_pilot.py','runner_sha256'),('docs/testing/epic01-completion/scripts/run_native14.py','helper_sha256')]:assert sha(F/n)==D[k]
assert not Path(D['raw_output']).exists()and not Path(D['receipt_output']).exists()
record={'command':D['command'],'cwd':str(F),'coordinator_sha256':sha(Path(__file__)),'before':{k:v for k,v in before.items()if k!='actual_alias_targets'},'started_utc':datetime.datetime.now(datetime.timezone.utc).isoformat(),'scope':'ONE original40s E-only cowhit60 default with read-only standing-query diagnostics; original matrix FAIL unchanged'}
print('PREFLIGHT_OK media',before['backing_media_count'],'aliases',before['alias_count'],flush=True)
child=None
try:
 with (P/'RUNNER.log').open('w')as log:
  child=subprocess.Popen(D['command'],cwd=F,stdout=log,stderr=subprocess.STDOUT,start_new_session=True);record['wrapper_pid']=child.pid
  print('LAUNCHED_WRAPPER',child.pid,flush=True)
  try:record['wrapper_exit']=child.wait(timeout=230)
  except subprocess.TimeoutExpired:
   record['outer_timeout']=True;os.killpg(child.pid,signal.SIGTERM)
   try:record['wrapper_exit']=child.wait(timeout=15)
   except subprocess.TimeoutExpired:os.killpg(child.pid,signal.SIGKILL);record['wrapper_exit']=child.wait()
finally:
 old={s:signal.signal(s,signal.SIG_IGN)for s in [signal.SIGINT,signal.SIGTERM]}
 try:
  receipt=Path(D['receipt_output'])/'execution.json'
  if receipt.exists():
   data=json.loads(receipt.read_text());pid=data.get('child_pid');record['native_exit']=data.get('native_exit_code');record['owned_native_group']=pid
   if pid:
    helper=runpy.run_path(str(F/'docs/testing/epic01-completion/scripts/run_recovery_acceptance.py'),run_name='cleanup_import');record['cleanup']=helper['cleanup_owned_group'](pid)
  after=fence();(P/'MEDIA_AFTER.json').write_text(json.dumps(after,indent=2)+'\n');record['after']={k:v for k,v in after.items()if k!='actual_alias_targets'};record['finished_utc']=datetime.datetime.now(datetime.timezone.utc).isoformat();(P/'EXECUTION.json').write_text(json.dumps(record,indent=2)+'\n')
 finally:
  for s,h in old.items():signal.signal(s,h)
print('DONE',record.get('wrapper_exit'),record.get('native_exit'),flush=True)
