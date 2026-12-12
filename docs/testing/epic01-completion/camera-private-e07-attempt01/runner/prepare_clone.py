#!/usr/bin/env python3
"""One-shot archive clone preparation. Does not invoke Cargo or a native binary."""
from pathlib import Path
import hashlib,json,re,shutil,subprocess,tarfile
main=Path('/home/imad/Documents/ChatGPT/RoadRash')
archive=main/'output/testing/epic01-completion/completion-corrections-attempt05-source.tar.gz'
receipt=main/'docs/testing/epic01-completion/completion-corrections-attempt05-phase1/checks.json'
frozen=main/'output/testing/epic01-native-source-0e41463a'
dest=main.parent/'RoadDash-camera-epic01-1c993ffe'
if dest.exists():raise SystemExit('unique sibling must not exist; refusing reuse')
x=json.loads(receipt.read_text());expected=x['source_files'];assert len(expected)==1204 and x['source_manifest_sha256']=='1c993ffe612287c42f2d944157ff51f09cd7eebf766e923a3af40c64bc1750c4'
def digest(p):return hashlib.sha256(p.read_bytes()).hexdigest()
dest.mkdir()
with tarfile.open(archive,'r:gz') as tar:
 for item in tar.getmembers():
  path=Path(item.name)
  if path.is_absolute() or '..' in path.parts or item.issym() or item.islnk():raise SystemExit('unsafe/non-independent archive member '+item.name)
 tar.extractall(dest,filter='data')
for relative,wanted in expected.items():
 p=dest/relative
 if not p.is_file() or p.is_symlink() or digest(p)!=wanted:raise SystemExit('archive/manifest mismatch '+relative)
shared=[]
def share_missing(source,target):
 for origin in sorted(source.iterdir()):
  target_path=target/origin.name
  if target_path.exists():
   if target_path.is_dir() and origin.is_dir():share_missing(origin,target_path)
   continue
  if origin.suffix=='.rs':raise SystemExit('refusing shared Rust source '+str(origin))
  target_path.symlink_to(origin.resolve(),target_is_directory=origin.is_dir())
  shared.append({'private_path':str(target_path.relative_to(dest)),'frozen_logical_origin':str(origin),'resolved_origin':str(origin.resolve())})
for name in ['assets','art']:
 source=frozen/name;target=dest/name
 if not target.exists():target.mkdir()
 share_missing(source,target)
supplemental=[];includes=[];unresolved=[]
pattern=re.compile(r'include_(str|bytes)!\(\s*"([^"\\]+)"\s*\)',re.S)
for source in sorted(dest.rglob('*.rs')):
 if source.is_symlink():raise SystemExit('Rust source symlink '+str(source))
 text=source.read_text()
 all_calls=len(re.findall(r'include_(?:str|bytes)!\(',text));calls=list(pattern.finditer(text))
 if all_calls!=len(calls):unresolved.append({'source':str(source.relative_to(dest)),'nonliteral_count':all_calls-len(calls)})
 for call in calls:
  include=(source.parent/call[2]).resolve()
  # Existing shared immutable media may resolve outside the clone by design.
  if not include.exists():
   logical=source.parent/call[2];relative=logical.relative_to(dest)
   candidates=[frozen/relative,main/relative]
   origin=next((p for p in candidates if p.is_file()),None)
   if origin is None:raise SystemExit('missing include fixture '+str(relative))
   logical.parent.mkdir(parents=True,exist_ok=True);shutil.copyfile(origin,logical)
   supplemental.append({'path':str(relative),'origin':str(origin),'sha256':digest(logical),'bytes':logical.stat().st_size})
   include=logical
  includes.append({'source':str(source.relative_to(dest)),'literal':call[2],'resolved':str(include),'bytes':include.stat().st_size,'sha256':digest(include)})
shutil.copyfile(main/'rust-toolchain.toml',dest/'rust-toolchain.toml')
independent=[]
for p in sorted(dest.rglob('*.rs')):
 relative=p.relative_to(dest);original=main/relative
 if p.is_symlink() or not p.resolve().is_relative_to(dest) or (original.exists() and p.samefile(original)):raise SystemExit('source alias '+str(relative))
 independent.append(str(relative))
(dest/'target').symlink_to(main/'target',target_is_directory=True)
base={k:digest(dest/k) for k in expected}
# Preserve the default shared-target refusal; ONLY explicit opt-in permits the actual stage.
stage=Path(__file__).with_name('stage.py')
negative=subprocess.run(['python3',str(stage),str(dest)],capture_output=True,text=True)
if negative.returncode==0 or 'without explicit --allow-shared-target' not in negative.stderr:raise SystemExit('no-flag refusal control failed')
positive=subprocess.run(['python3',str(stage),str(dest),'--allow-shared-target'],capture_output=True,text=True)
if positive.returncode:raise SystemExit(positive.stderr)
changed=[{'path':p,'base_sha256':base[p],'overlay_sha256':digest(dest/p)} for p in expected if digest(dest/p)!=base[p]]
new=[p for p in ['src/private_camera_probe.rs','src/private_camera_cases.rs','src/private_camera_tests.rs','src/bin/private_camera_schedule.rs']]
for p in new:
 if (dest/p).is_symlink():raise SystemExit('overlay source alias')
new_files=[{'path':p,'sha256':digest(dest/p)} for p in new]
assert {p['path'] for p in changed}=={'src/lib.rs','src/game.rs'}
assert digest(dest/'Cargo.toml')==expected['Cargo.toml'] and digest(dest/'Cargo.lock')==expected['Cargo.lock']
metadata={'private_clone':str(dest),'base_source_manifest_sha256':x['source_manifest_sha256'],'base_archive':str(archive),'base_archive_sha256':digest(archive),'base_file_count_verified':len(expected),'base_all_files_verified_before_overlay':True,'all_cloned_Rust_independent_before_overlay':len(independent),'Rust_source_aliases':0,'changed_files':changed,'new_overlay_files':new_files,'dependencies_unchanged':True,'shared_assets_art':shared,'compile_time_includes':includes,'supplemental_fixtures':supplemental,'unresolved_include_calls':unresolved,'rust_toolchain_file_sha256':digest(dest/'rust-toolchain.toml'),'rustc':subprocess.check_output(['rustc','--version','--verbose'],cwd=dest,text=True),'rustfmt':subprocess.check_output(['rustfmt','--version'],cwd=dest,text=True),'active_toolchain':subprocess.check_output(['rustup','show','active-toolchain'],cwd=dest,text=True),'target':{'path':str(dest/'target'),'resolved':str((dest/'target').resolve()),'explicit_opt_in':True,'no_flag_control':{'exit_code':negative.returncode,'stderr':negative.stderr},'stage_command':['python3',str(stage),str(dest),'--allow-shared-target'],'stage_stdout':positive.stdout},'Cargo_invoked':False,'native_invoked':False,'GPU_work':False,'P04_004':'OPEN','next':'Await coordinator CPU/cache release; then private typecheck/controls only before native coordination.'}
(dest/'CAMERA_PREPARATION.json').write_text(json.dumps(metadata,indent=2)+'\n')
print(json.dumps({'private_clone':str(dest),'base1204_verified':True,'changed':[p['path'] for p in changed],'new':new,'Rust_independent':len(independent),'supplemental_fixtures':len(supplemental),'includes':len(includes),'unresolved_includes':unresolved,'explicit_shared_target':True,'Cargo_native':'NOT RUN'},indent=2))
