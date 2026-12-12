import json,pathlib,hashlib,subprocess,os
r=pathlib.Path.cwd(); out=r/'output/testing/epic01-surf03-sdk-binding-private'
records=[json.loads(x) for x in (r/'output/testing/epic01-surf03-candidate03-reason-private/compile-attempt01.jsonl').read_text().splitlines() if x.startswith('{')]
deps={}
pins=[]
for name in ['bevy','bevy_rapier3d','serde_json']:
 a=next(x for x in records if x.get('reason')=='compiler-artifact' and x['target']['name']==name and any(y.endswith('.rlib') for y in x['filenames']))
 p=pathlib.Path(next(y for y in a['filenames'] if y.endswith('.rlib')))
 deps[name]=str(p); pins.append({'name':name,'artifact':a,'sha256':hashlib.sha256(p.read_bytes()).hexdigest(),'bytes':p.stat().st_size})
(out/'DEPENDENCIES.json').write_text(json.dumps(pins,indent=2))
cmd=['rustc','--edition=2024','--test',str(out/'binding.rs'),'-L',f'dependency={r}/target/debug/deps','-o',str(out/'binding-test')]
for k,v in deps.items():cmd+=['--extern',f'{k}={v}']
(out/'COMMAND.json').write_text(json.dumps({'argv':cmd,'rustc':subprocess.check_output(['rustc','-vV'],text=True),'RUSTFLAGS':os.environ.get('RUSTFLAGS'),'CARGO_ENCODED_RUSTFLAGS':os.environ.get('CARGO_ENCODED_RUSTFLAGS')},indent=2))
p=subprocess.run(cmd,capture_output=True,text=True,env={**os.environ,"CARGO_MANIFEST_DIR":str(r),"CARGO_PKG_NAME":"road-dash"})
(out/'compile.txt').write_text(p.stdout+p.stderr)
print(p.returncode,p.stderr[-6000:])
raise SystemExit(p.returncode)
