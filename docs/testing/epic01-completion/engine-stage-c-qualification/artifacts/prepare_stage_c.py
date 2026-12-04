"""Approved isolated pending-body registration ONLY; no whole-main adapter copy."""
from pathlib import Path
import datetime,difflib,hashlib,json,shutil,subprocess,tomllib
import run_physical_qualification as h

OUT=Path(__file__).resolve().parent;LABEL='new9a-stage-c-body-order'
PROFILE=OUT/LABEL;TARGET=OUT/'targets'/LABEL;RECEIPT=OUT/'stage-c'
RECEIPT.mkdir(exist_ok=False)
BASE=OUT/'new9a-stage-b-chart'
REGISTRY=Path('/home/imad/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/bevy_rapier3d-0.37.0')
proposal=json.loads((OUT/'sdk-proposals/STAGE_C_PROPOSAL_PINS.json').read_text())
seal=json.loads((OUT/'frozen/new9a-stage-b-chart/attestation.json').read_text())
patch=OUT/'sdk-proposals/stage-c-body-registration-only.patch'
assert h.digest(patch)==proposal['patch_sha256']
h.write(RECEIPT/'DECISION_BEFORE_CANDIDATE.json',{
    'recorded_utc':datetime.datetime.now(datetime.timezone.utc).isoformat(),
    'authorization':'Parent approved exact pending-body sort patch6c6858 before candidate preparation',
    'scope':'Only collect/sort actual Entity.index_u32()/iterate pending body registrations',
    'base_profile':str(BASE),'base_source_sha256':seal['exact_source_manifest_sha256'],
    'base_binary_sha256':seal['binary_sha256'],'candidate':str(PROFILE),'isolated_target':str(TARGET),
    'patch_sha256':h.digest(patch),'runner_sha256':h.digest(Path(__file__)),
    'baseline_effects':'Global canonical order may change BOTH rigs; report all baseline/awake/angular metrics, no bitidentity promise',
    'old_archetype_order_identity_claim':False,
    'no_ccd_dirty_tree_collider_joint_sort_numeric_settings_change':True,
    'native_gpu_or_performance_allowed':False})
shutil.copyfile(__file__,RECEIPT/'prepare_stage_c.py')
print('checking immutable StageB',flush=True);before=h.manifest(BASE)
assert before['source_manifest_sha256']==seal['exact_source_manifest_sha256']
assert h.digest(Path(seal['binary']))==seal['binary_sha256']
h.write(RECEIPT/'base-before.json',before)
print('private CoW source and target clone',flush=True)
subprocess.run(['cp','--archive','--reflink=always',str(BASE),str(PROFILE)],check=True)
subprocess.run(['cp','--archive','--reflink=always',str(OUT/'targets/new9a-stage-b-chart'),str(TARGET)],check=True)
assert h.manifest(PROFILE)==before
source_probe=max((OUT/'targets/new9a-stage-b-chart/release/deps').glob('libroad_dash-*.rlib'),key=lambda p:p.stat().st_mtime_ns)
target_probe=TARGET/source_probe.relative_to(OUT/'targets/new9a-stage-b-chart')
assert source_probe.stat().st_ino!=target_probe.stat().st_ino
assert h.digest(source_probe)==h.digest(target_probe)
h.write(RECEIPT/'cache-seed.json',{'method':'CoW PRIVATEStageB target only, never ROOTtarget','source':str(OUT/'targets/new9a-stage-b-chart'),
    'destination':str(TARGET),'source_inode':source_probe.stat().st_ino,'destination_inode':target_probe.stat().st_ino,
    'sha256':h.digest(source_probe),'hardlink':False})
vendor=PROFILE/'vendor/bevy_rapier3d-0.37.0'
subprocess.run(['cp','--archive','--reflink=always',str(REGISTRY),str(vendor)],check=True)
pristine={str(p.relative_to(REGISTRY)):h.digest(p)for p in sorted(REGISTRY.rglob('*'))if p.is_file()}
assert {str(p.relative_to(vendor)):h.digest(p)for p in vendor.rglob('*')if p.is_file()}==pristine
h.write(RECEIPT/'pristine-adapter-source.json',{'registry':str(REGISTRY),'version':'0.37.0',
    'license':tomllib.loads((REGISTRY/'Cargo.toml').read_text())['package']['license'],'files_sha256':pristine})
with(RECEIPT/'apply-patch.txt').open('w')as log:
    subprocess.run(['patch','--batch','--forward','-p1','-i',str(patch)],cwd=PROFILE,stdout=log,stderr=subprocess.STDOUT,check=True)
changed=[str(p.relative_to(vendor))for p in vendor.rglob('*')if p.is_file()and h.digest(p)!=pristine[str(p.relative_to(vendor))]]
assert changed==['src/plugin/systems/rigid_body.rs'],changed
assert h.digest(vendor/changed[0])==proposal['proposed_file_sha256']
cargo=PROFILE/'Cargo.toml';assert cargo.read_text().count('[patch.crates-io]')==1
cargo.write_text(cargo.read_text()+'\n# StageC pending-body registration order only; all builder fields unchanged.\nbevy_rapier3d = { path = "vendor/bevy_rapier3d-0.37.0" }\n')
lock=PROFILE/'Cargo.lock';old_lock_text=lock.read_text();old_lock=tomllib.loads(old_lock_text)
needle='[[package]]\nname = "bevy_rapier3d"\nversion = "0.37.0"\n';assert old_lock_text.count(needle)==1
start=old_lock_text.index(needle);end=old_lock_text.find('[[package]]',start+len(needle))
if end<0:end=len(old_lock_text)
block=old_lock_text[start:end];removed=[line for line in block.splitlines()if line.startswith(('source =','checksum ='))]
assert len(removed)==2
new_block='\n'.join(line for line in block.split('\n')if not line.startswith(('source =','checksum =')))
lock.write_text(old_lock_text[:start]+new_block+old_lock_text[end:]);new_lock=tomllib.loads(lock.read_text())
expected=tomllib.loads(old_lock_text);package=next(p for p in expected['package']if p['name']=='bevy_rapier3d'and p['version']=='0.37.0')
del package['source'];del package['checksum'];assert new_lock==expected
h.write(RECEIPT/'lock-delta.json',{'only_removed_fields':removed,'all_versions_packages_dependency_lists_unchanged':True,
    'before_sha256':hashlib.sha256(old_lock_text.encode()).hexdigest(),'after_sha256':h.digest(lock)})
delta=''
for name in ['Cargo.toml','Cargo.lock']:
    delta+=''.join(difflib.unified_diff((BASE/name).read_text().splitlines(True),(PROFILE/name).read_text().splitlines(True),fromfile='a/'+name,tofile='b/'+name))
delta+=patch.read_text();(RECEIPT/'candidate-delta.patch').write_text(delta)
print('hashing candidate and unchanged StageB',flush=True);candidate=h.manifest(PROFILE)
old_files=before['files_sha256'];new_files=candidate['files_sha256']
changed_existing=sorted(p for p in old_files if new_files.get(p)!=old_files[p]);added=[p for p in new_files if p not in old_files]
assert changed_existing==['Cargo.lock','Cargo.toml']
assert added and all(p.startswith('vendor/bevy_rapier3d-0.37.0/')for p in added)
assert h.manifest(BASE)==before
assert h.digest(Path(seal['binary']))==seal['binary_sha256']
h.write(RECEIPT/'candidate-source.json',candidate)
h.write(RECEIPT/'preparation.json',{'status':'prepared_approved_stage_c','candidate_source_manifest_sha256':candidate['source_manifest_sha256'],
    'changed_existing':changed_existing,'added_file_count':len(added),'vendored_changed_vs_pristine':changed,
    'all_existing_builder_numeric_rig_control_content_ai_assets_unchanged':True,
    'no_dirty_tree_collider_joint_sort_ccd_bundle':True,'only_pending_body_order_changed':True,
    'baseline_bitidentity_not_promised':True,'old_archetype_order_match_not_claimed':True,
    'stage_b_source_binary_unchanged':True,'patch_sha256':h.digest(RECEIPT/'candidate-delta.patch')})
print(json.dumps(json.loads((RECEIPT/'preparation.json').read_text())),flush=True)
