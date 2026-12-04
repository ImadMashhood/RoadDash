"""Approved private StageA: same-version Parry simplex witness preservation ONLY."""
from pathlib import Path
import datetime, difflib, hashlib, json, shutil, subprocess, tomllib
import run_physical_qualification as helper

OUT=Path(__file__).resolve().parent
LABEL='new9a-stage-a-simplex'
PROFILE=OUT/LABEL
TARGET=OUT/'targets'/LABEL
RECEIPT=OUT/'stage-a'
RECEIPT.mkdir(exist_ok=False)
registry=Path('/home/imad/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/parry3d-0.31.1')
original=OUT/'new9a'
seal=json.loads((OUT/'frozen/new9a/attestation.json').read_text())
proposal=json.loads((OUT/'sdk-proposals/PINS.json').read_text())
patch=OUT/'sdk-proposals/stage-a-simplex-only.patch'
assert helper.digest(patch)==proposal['patch_sha256']
decision={'recorded_utc':datetime.datetime.now(datetime.timezone.utc).isoformat(),
          'authorization':'Parent explicitly approved private StageA only before preparation',
          'scope':'Three existing simplex self.swap calls; NO dispatcher/chart/adapter/CCD-buffer changes',
          'candidate':str(PROFILE),'isolated_target':str(TARGET),
          'original_profile':str(original),'original_binary':seal['binary'],
          'original_source_sha256':seal['exact_source_manifest_sha256'],
          'original_binary_sha256':seal['binary_sha256'],'proposal_patch_sha256':helper.digest(patch),
          'runner_sha256':helper.digest(Path(__file__)),
          'versions_flags_tests_physical_numeric_parameters':'unchanged',
          'native_gpu_or_performance_allowed':False}
helper.write(RECEIPT/'DECISION_BEFORE_CANDIDATE.json',decision)
shutil.copyfile(__file__,RECEIPT/'prepare_stage_a.py')
print('checking immutable original source',flush=True)
before=helper.manifest(original)
assert before['source_manifest_sha256']==seal['exact_source_manifest_sha256']
assert helper.digest(Path(seal['binary']))==seal['binary_sha256']
helper.write(RECEIPT/'original-before.json',before)
print('CoW clone private profile and private target',flush=True)
subprocess.run(['cp','--archive','--reflink=always',str(original),str(PROFILE)],check=True)
subprocess.run(['cp','--archive','--reflink=always',str(OUT/'targets/new9a'),str(TARGET)],check=True)
clone=helper.manifest(PROFILE)
assert clone==before
source_probe=next((OUT/'targets/new9a/release/deps').glob('libroad_dash-*.rlib'))
target_probe=TARGET/source_probe.relative_to(OUT/'targets/new9a')
assert source_probe.stat().st_ino!=target_probe.stat().st_ino
assert helper.digest(source_probe)==helper.digest(target_probe)
helper.write(RECEIPT/'cache-seed.json',{'source':str(OUT/'targets/new9a'),'destination':str(TARGET),
    'method':'cp --archive --reflink=always; private original target ONLY, no ROOTtarget',
    'probe_source_inode':source_probe.stat().st_ino,'probe_destination_inode':target_probe.stat().st_ino,
    'probe_sha256':helper.digest(source_probe),'hardlink':False})
vendored=PROFILE/'vendor/parry3d-0.31.1'
subprocess.run(['cp','--archive','--reflink=always',str(registry),str(vendored)],check=True)
pristine={str(p.relative_to(registry)):helper.digest(p)for p in sorted(registry.rglob('*'))if p.is_file()}
helper.write(RECEIPT/'pristine-parry-source.json',{'registry_source':str(registry),'version':'0.31.1',
    'license':tomllib.loads((registry/'Cargo.toml').read_text())['package']['license'],
    'files_sha256':pristine})
assert {str(p.relative_to(vendored)):helper.digest(p)for p in vendored.rglob('*')if p.is_file()}==pristine
with(RECEIPT/'apply-patch.txt').open('w')as log:
    subprocess.run(['patch','--batch','--forward','-p1','-i',str(patch)],cwd=PROFILE,stdout=log,stderr=subprocess.STDOUT,check=True)
changed=[str(p.relative_to(vendored))for p in vendored.rglob('*')if p.is_file()and helper.digest(p)!=pristine[str(p.relative_to(vendored))]]
assert changed==['src/query/gjk/voronoi_simplex3.rs'],changed
assert helper.digest(vendored/changed[0])==proposal['proposed_source_sha256']
cargo=PROFILE/'Cargo.toml'
assert cargo.read_text().count('[patch.crates-io]')==1
cargo.write_text(cargo.read_text()+'\n# StageA same-version query correctness; no physics tuning.\nparry3d = { path = "vendor/parry3d-0.31.1" }\n')
lock=PROFILE/'Cargo.lock'
old_lock_text=lock.read_text()
old_lock=tomllib.loads(old_lock_text)
needle='[[package]]\nname = "parry3d"\nversion = "0.31.1"\n'
assert old_lock_text.count(needle)==1
start=old_lock_text.index(needle)
end=old_lock_text.find('[[package]]',start+len(needle))
if end<0:end=len(old_lock_text)
block=old_lock_text[start:end]
removed=[line for line in block.splitlines()if line.startswith(('source =','checksum ='))]
assert len(removed)==2
new_block='\n'.join(line for line in block.split('\n')if not line.startswith(('source =','checksum =')))
lock.write_text(old_lock_text[:start]+new_block+old_lock_text[end:])
new_lock=tomllib.loads(lock.read_text())
expected=tomllib.loads(old_lock_text)
package=next(p for p in expected['package']if p['name']=='parry3d'and p['version']=='0.31.1')
del package['source'];del package['checksum']
assert new_lock==expected
assert len(new_lock['package'])==len(old_lock['package'])
helper.write(RECEIPT/'lock-delta.json',{'same_all_versions_and_packages':True,
    'same_all_dependency_lists':True,'only_removed_fields':removed,
    'before_sha256':hashlib.sha256(old_lock_text.encode()).hexdigest(),'after_sha256':helper.digest(lock)})
patch_text=''.join(difflib.unified_diff((original/'Cargo.toml').read_text().splitlines(True),cargo.read_text().splitlines(True),fromfile='a/Cargo.toml',tofile='b/Cargo.toml'))
patch_text+=''.join(difflib.unified_diff(old_lock_text.splitlines(True),lock.read_text().splitlines(True),fromfile='a/Cargo.lock',tofile='b/Cargo.lock'))
patch_text+=patch.read_text()
(RECEIPT/'candidate-delta.patch').write_text(patch_text)
print('hashing candidate and immutable original after',flush=True)
candidate=helper.manifest(PROFILE)
old_files=before['files_sha256'];new_files=candidate['files_sha256']
changed_existing=[p for p in old_files if new_files.get(p)!=old_files[p]]
added=[p for p in new_files if p not in old_files]
assert sorted(changed_existing)==['Cargo.lock','Cargo.toml']
assert added and all(p.startswith('vendor/parry3d-0.31.1/')for p in added)
assert before==helper.manifest(original)
assert helper.digest(Path(seal['binary']))==seal['binary_sha256']
helper.write(RECEIPT/'candidate-source.json',candidate)
helper.write(RECEIPT/'preparation.json',{'status':'prepared_approved_stage_a','candidate_source_manifest_sha256':candidate['source_manifest_sha256'],
    'changed_existing':changed_existing,'added_file_count':len(added),
    'vendored_changed_vs_pristine':changed,'all_existing_content_ai_specs_controllers_assets_identical':True,
    'unrelated_resolution_or_version_change':False,'original_source_binary_unchanged':True,
    'patch_sha256':helper.digest(RECEIPT/'candidate-delta.patch')})
print(json.dumps(json.loads((RECEIPT/'preparation.json').read_text())),flush=True)
