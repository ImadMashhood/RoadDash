"""Approved private StageB: exactly per-anatomical ADR236 coordinate compatibility."""
from pathlib import Path
import datetime, difflib, hashlib, json, shutil, subprocess, tomllib
import run_physical_qualification as helper

OUT=Path(__file__).resolve().parent
LABEL='new9a-stage-b-chart'
PROFILE=OUT/LABEL
TARGET=OUT/'targets'/LABEL
RECEIPT=OUT/'stage-b'
RECEIPT.mkdir(exist_ok=False)
registry=Path('/home/imad/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/rapier3d-0.36.1')
original=OUT/'new9a-stage-a-simplex'
seal=json.loads((OUT/'frozen/new9a-stage-a-simplex/attestation.json').read_text())
proposal=json.loads((OUT/'sdk-proposals/STAGE_B_PROPOSAL_PINS.json').read_text())
patch=OUT/'sdk-proposals/stage-b-per-joint-chart.patch'
assert helper.digest(patch)==proposal['patch_sha256']
helper.write(RECEIPT/'DECISION_BEFORE_CANDIDATE.json',{
    'recorded_utc':datetime.datetime.now(datetime.timezone.utc).isoformat(),
    'authorization':'Parent explicitly approved StageB exactly as reviewed before preparation',
    'scope':'Only4ADR236compatibilityfiles+2lineanatomyselector+same-version pathlock source',
    'candidate':str(PROFILE),'isolated_target':str(TARGET),'base_profile':str(original),
    'base_source_sha256':seal['exact_source_manifest_sha256'],'base_binary_sha256':seal['binary_sha256'],
    'patch_sha256':helper.digest(patch),'runner_sha256':helper.digest(Path(__file__)),
    'legacy_behavior':'Restore old sine-half/Jacobian/UNCAPPED old Legacy limit bias; explicit semantic compatibility',
    'baseline_and_default':'Modern unchanged, all9baseline non-timing fields must be explicitly compared',
    'no_numeric_tuning_solver_substep_ccd_adapter_controller_content_changes':True,
    'native_gpu_performance_allowed':False})
shutil.copyfile(__file__,RECEIPT/'prepare_stage_b.py')
print('checking immutable StageA base',flush=True)
before=helper.manifest(original)
assert before['source_manifest_sha256']==seal['exact_source_manifest_sha256']
assert helper.digest(Path(seal['binary']))==seal['binary_sha256']
helper.write(RECEIPT/'base-before.json',before)
print('CoW clone private StageA source+target',flush=True)
subprocess.run(['cp','--archive','--reflink=always',str(original),str(PROFILE)],check=True)
subprocess.run(['cp','--archive','--reflink=always',str(OUT/'targets/new9a-stage-a-simplex'),str(TARGET)],check=True)
assert helper.manifest(PROFILE)==before
source_probe=next((OUT/'targets/new9a-stage-a-simplex/release/deps').glob('libroad_dash-*.rlib'))
target_probe=TARGET/source_probe.relative_to(OUT/'targets/new9a-stage-a-simplex')
assert source_probe.stat().st_ino!=target_probe.stat().st_ino
assert helper.digest(source_probe)==helper.digest(target_probe)
helper.write(RECEIPT/'cache-seed.json',{'source':str(OUT/'targets/new9a-stage-a-simplex'),
    'destination':str(TARGET),'method':'private CoW only, no ROOTtarget',
    'probe_source_inode':source_probe.stat().st_ino,'probe_destination_inode':target_probe.stat().st_ino,
    'probe_sha256':helper.digest(source_probe),'hardlink':False})
vendored=PROFILE/'vendor/rapier3d-0.36.1'
subprocess.run(['cp','--archive','--reflink=always',str(registry),str(vendored)],check=True)
pristine={str(p.relative_to(registry)):helper.digest(p)for p in sorted(registry.rglob('*'))if p.is_file()}
assert {str(p.relative_to(vendored)):helper.digest(p)for p in vendored.rglob('*')if p.is_file()}==pristine
helper.write(RECEIPT/'pristine-rapier-source.json',{'registry_source':str(registry),'version':'0.36.1',
    'license':tomllib.loads((registry/'Cargo.toml').read_text())['package']['license'],'files_sha256':pristine})
with(RECEIPT/'apply-patch.txt').open('w')as log:
    subprocess.run(['patch','--batch','--forward','-p1','-i',str(patch)],cwd=PROFILE,stdout=log,stderr=subprocess.STDOUT,check=True)
changed=sorted(str(p.relative_to(vendored))for p in vendored.rglob('*')if p.is_file()and helper.digest(p)!=pristine[str(p.relative_to(vendored))])
assert changed==sorted(proposal['runtime_rapier_files']),changed
for rel,pin in proposal['runtime_rapier_files'].items():
    assert pristine[rel]==pin['pristine_sha256']
    assert helper.digest(vendored/rel)==pin['proposed_main_sha256']
anatomy=PROFILE/'src/biomechanics/mod.rs'
assert helper.digest(original/'src/biomechanics/mod.rs')==proposal['anatomy_constructor_only']['before_sha256']
assert helper.digest(anatomy)==proposal['anatomy_constructor_only']['proposed_sha256']
cargo=PROFILE/'Cargo.toml'
assert cargo.read_text().count('[patch.crates-io]')==1
cargo.write_text(cargo.read_text()+'\n# StageB per-anatomical old coordinate semantics; defaults remain Modern.\nrapier3d = { path = "vendor/rapier3d-0.36.1" }\n')
lock=PROFILE/'Cargo.lock'
old_lock_text=lock.read_text();old_lock=tomllib.loads(old_lock_text)
needle='[[package]]\nname = "rapier3d"\nversion = "0.36.1"\n'
assert old_lock_text.count(needle)==1
start=old_lock_text.index(needle);end=old_lock_text.find('[[package]]',start+len(needle))
if end<0:end=len(old_lock_text)
block=old_lock_text[start:end]
removed=[line for line in block.splitlines()if line.startswith(('source =','checksum ='))]
assert len(removed)==2
new_block='\n'.join(line for line in block.split('\n')if not line.startswith(('source =','checksum =')))
lock.write_text(old_lock_text[:start]+new_block+old_lock_text[end:])
new_lock=tomllib.loads(lock.read_text());expected=tomllib.loads(old_lock_text)
package=next(p for p in expected['package']if p['name']=='rapier3d'and p['version']=='0.36.1')
del package['source'];del package['checksum']
assert new_lock==expected
assert len(new_lock['package'])==len(old_lock['package'])
helper.write(RECEIPT/'lock-delta.json',{'same_all_versions_packages_dependency_lists':True,
    'only_removed_fields':removed,'before_sha256':hashlib.sha256(old_lock_text.encode()).hexdigest(),
    'after_sha256':helper.digest(lock)})
patch_text=''
for filename in ['Cargo.toml','Cargo.lock']:
    patch_text+=''.join(difflib.unified_diff((original/filename).read_text().splitlines(True),(PROFILE/filename).read_text().splitlines(True),fromfile='a/'+filename,tofile='b/'+filename))
patch_text+=patch.read_text();(RECEIPT/'candidate-delta.patch').write_text(patch_text)
print('hashing candidate and unchanged StageA base',flush=True)
candidate=helper.manifest(PROFILE)
old_files=before['files_sha256'];new_files=candidate['files_sha256']
changed_existing=sorted(p for p in old_files if new_files.get(p)!=old_files[p])
added=[p for p in new_files if p not in old_files]
assert changed_existing==['Cargo.lock','Cargo.toml','src/biomechanics/mod.rs']
assert added and all(p.startswith('vendor/rapier3d-0.36.1/')for p in added)
assert helper.manifest(original)==before
assert helper.digest(Path(seal['binary']))==seal['binary_sha256']
helper.write(RECEIPT/'candidate-source.json',candidate)
helper.write(RECEIPT/'preparation.json',{'status':'prepared_approved_stage_b',
    'candidate_source_manifest_sha256':candidate['source_manifest_sha256'],
    'changed_existing':changed_existing,'added_file_count':len(added),'vendored_changed_vs_pristine':changed,
    'other_existing_content_ai_controllers_assets_identical':True,'anatomy_only_exact_selector_patch':True,
    'numeric_specs_limits_motors_solver_substeps_ccd_tuning':False,'baseline_default_chart':'Modern',
    'legacy_uncapped_bias_explicit':True,'unrelated_resolution_or_version_change':False,
    'base_stage_a_source_binary_unchanged':True,'patch_sha256':helper.digest(RECEIPT/'candidate-delta.patch')})
print(json.dumps(json.loads((RECEIPT/'preparation.json').read_text())),flush=True)
