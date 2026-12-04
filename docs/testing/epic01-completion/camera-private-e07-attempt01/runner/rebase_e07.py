from pathlib import Path
import difflib,hashlib,json,subprocess,tarfile
main=Path('/home/imad/Documents/ChatGPT/RoadRash');clone=main.parent/'RoadDash-camera-epic01-1c993ffe';out=clone/'camera-evidence/rebase-e07d-source-only-attempt02';out.mkdir(parents=True,exist_ok=False)
old_receipt=json.loads((main/'docs/testing/epic01-completion/completion-corrections-attempt05-phase1/checks.json').read_text());new_receipt=json.loads((main/'docs/testing/epic01-completion/cattle-sdk-focused-attempt06/checks.json').read_text());old=old_receipt['source_files'];new=new_receipt['source_files'];digest=lambda data:hashlib.sha256(data).hexdigest();wanted='e07d178a6a9a769748129c93ff2d11b1394487bfec2202ea168bf66e860bb710';assert digest(json.dumps(new,sort_keys=True).encode())==wanted
changed=[p for p in sorted(old.keys()|new.keys()) if old.get(p)!=new.get(p)];expected=['docs/third_party/ASSETS.csv','src/environment.rs','src/environment/crossing_motion.rs','src/environment/crossing_motion/tests.rs'];assert changed==expected
prior=json.loads((clone/'camera-evidence/controls-attempt01/receipt.json').read_text());prior_map=prior['source_files']
for relative,h in prior_map.items():assert digest((clone/relative).read_bytes()) in ({h,new[relative]} if relative in expected else {h}),'private drift '+relative
for relative,h in new.items():assert digest((main/relative).read_bytes())==h,'canonical main drift '+relative
old_tar=Path(old_receipt['source_archive']);new_tar=Path(new_receipt['source_archive'])
with tarfile.open(old_tar) as before,tarfile.open(new_tar) as after:
 base_game_before=before.extractfile('src/game.rs').read();base_game_after=after.extractfile('src/game.rs').read();assert base_game_before==base_game_after;full_diff=[]
 for relative in changed:
  before_data=before.extractfile(relative).read();after_data=after.extractfile(relative).read();assert digest(before_data)==old[relative] and digest(after_data)==new[relative]
  full_diff.extend(difflib.unified_diff(before_data.decode().splitlines(True),after_data.decode().splitlines(True),fromfile='base1c/'+relative,tofile='basee07/'+relative))
  target=clone/relative;assert not target.is_symlink() and target.resolve().is_relative_to(clone) and not target.samefile(main/relative);target.write_bytes(after_data)
(out/'canonical-base.diff').write_text(''.join(full_diff));source_after={p:digest((clone/p).read_bytes()) for p in prior_map};base_projected={p:(new[p] if p in ['src/lib.rs','src/game.rs'] else source_after[p]) for p in new};assert base_projected==new and digest(json.dumps(base_projected,sort_keys=True).encode())==wanted
private_text=(clone/'src/game.rs').read_text()
def camera_slice(text):return text[text.index('pub fn camera('):text.index('/// Avoid a rival\'s helmet',text.index('pub fn camera('))]
camera=camera_slice(private_text);stripped=camera.replace('    mut camera_probe: Option<ResMut<crate::CameraDecision>>,\n','').replace('        let probe_previous_camera = *transform;\n','');marker='            if let Some(ref mut camera_probe) = camera_probe {';i=stripped.index(marker);brace=stripped.index('{',i);depth=0;quoted=False;escape=False;finish=None
for j in range(brace,len(stripped)):
 c=stripped[j]
 if quoted:
  if escape:escape=False
  elif c=='\\':escape=True
  elif c=='"':quoted=False
  continue
 if c=='"':quoted=True;continue
 if c=='{':depth+=1
 elif c=='}':
  depth-=1
  if depth==0:finish=j+1;break
assert finish is not None
if stripped[finish:finish+1]=='\n':finish+=1
stripped=stripped[:i]+stripped[finish:];base_camera=camera_slice(base_game_after.decode())
def fmt(text):
 result=subprocess.run(['rustfmt','--edition','2024','--emit','stdout'],input=text,text=True,capture_output=True);assert result.returncode==0,result.stderr;return result.stdout
normalized_base=fmt(base_camera);normalized_stripped=fmt(stripped);assert normalized_base==normalized_stripped,'non-diagnostic camera body difference';(out/'camera-functional-base.rs').write_text(normalized_base);(out/'camera-functional-overlay-stripped.rs').write_text(normalized_stripped)
private_changed=[p for p in source_after if source_after[p]!=prior_map[p]];assert sorted(private_changed)==expected
for p in ['src/lib.rs','src/game.rs','src/private_camera_probe.rs','src/private_camera_cases.rs','src/private_camera_tests.rs','src/bin/private_camera_schedule.rs']:assert source_after[p]==prior_map[p]
(out/'rebased-source.json').write_text(json.dumps(source_after,indent=2)+'\n');metadata={'status':'SOURCE ONLY rebase; not compiled/tested/native validated','old_base':old_receipt['source_manifest_sha256'],'old_compiled_camera_source':prior['source_manifest_sha256'],'new_base':wanted,'base_file_count':len(new),'canonical_main_all1204_hashes_matched':True,'canonical_changed_files_exact':changed,'new_archive':str(new_tar),'new_archive_sha256':digest(new_tar.read_bytes()),'rebased_camera_source_sha256':digest(json.dumps(source_after,sort_keys=True).encode()),'base_equivalence_with_only_two_overlay_files_projected_back':True,'private_changed_files_since_aa77':private_changed,'all_six_overlay_files_unchanged':True,'upstream_entire_game_unchanged':True,'upstream_camera_function_sha256':digest(base_camera.encode()),'private_camera_function_sha256':digest(camera.encode()),'producer_only_inverse_normalization_identical_to_upstream':True,'normalized_functional_camera_sha256':digest(normalized_base.encode()),'Cargo_native_GPU':False,'CPU':'Root focused06 owns slot; await handoff and full main checks/freeze before native','mtime_policy':'Byte-preserving private Rust/Cargo refresh immediately before each later build; helper prepared separately','current_base_limits':'v3 SDK/optional-Time correction: root strictClippy PASS,16focused tests running at assignment; full/native validation not claimed','prior_rebase_attempt':'First source-only attempt copied exact4 files but normalized slice included following doc comments; syntax slice corrected, no source/behavior difference.'};(out/'receipt.json').write_text(json.dumps(metadata,indent=2)+'\n');print(json.dumps({k:v for k,v in metadata.items() if k in ['new_base','base_file_count','canonical_changed_files_exact','rebased_camera_source_sha256','producer_only_inverse_normalization_identical_to_upstream','Cargo_native_GPU']},indent=2))
