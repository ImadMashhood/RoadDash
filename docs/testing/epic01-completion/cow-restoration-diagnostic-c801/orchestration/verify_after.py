import json,os,signal,time,hashlib,datetime,runpy
from pathlib import Path
P=Path(__file__).resolve().parent;D=json.loads((P/'PREPARATION.json').read_text());F=Path(D['cwd']);rp=Path(D['receipt_output'])/'execution.json';r=json.loads(rp.read_text());pid=r['child_pid'];out={'native_receipt':str(rp),'native_exit':r.get('native_exit_code'),'owned_group':pid,'term_sent':False,'kill_sent':False,'scope':'post-run exact owned native PID/group verification after known outer coordinator bookkeeping API error; not a new native attempt'}
def alive():
 try:os.killpg(pid,0);return True
 except ProcessLookupError:return False
if alive():
 os.killpg(pid,signal.SIGTERM);out['term_sent']=True;end=time.monotonic()+10
 while alive()and time.monotonic()<end:time.sleep(.1)
 if alive():os.killpg(pid,signal.SIGKILL);out['kill_sent']=True
out['group_still_present']=alive()
def sha(p):
 h=hashlib.sha256()
 with p.open('rb')as f:
  for b in iter(lambda:f.read(1024*1024),b''):h.update(b)
 return h.hexdigest()
ref=Path('/home/imad/Documents/ChatGPT/RoadRash/output/testing/epic01-metro-stop-probe-c801/cpu/baseline-before.json');base=json.loads(ref.read_text());bad=[n for n,w in base['media4487'].items()if not(F/n).is_file()or sha(F/n)!=w];aliasbad=[n for n,w in base['reference_aliases'].items()if str((F/n).resolve())!=w['resolved']or(F/n).is_dir()!=w['directory']]
helper=runpy.run_path(str(F/'docs/testing/epic01-completion/scripts/run_native14.py'),run_name='after_import');files,source=helper['source_snapshot'](F)
out.update({'finished_utc':datetime.datetime.now(datetime.timezone.utc).isoformat(),'backing_media_count':len(base['media4487']),'media_mismatches':bad,'alias_count':len(base['reference_aliases']),'alias_mismatches':aliasbad,'source_count':len(files),'source_manifest_sha256':source,'binary_sha256':sha(F/'road-dash'),'wrapper_execution_receipt_sha256':sha(rp)})
(P/'AFTER_VERIFICATION.json').write_text(json.dumps(out,indent=2)+'\n');print(json.dumps(out));assert not out['group_still_present']and not bad and not aliasbad and source==D['source_manifest_sha256']and out['binary_sha256']==D['binary_sha256']
