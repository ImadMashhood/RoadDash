"""Authorized fifth-file plumbing; preserve failed four-file source before mutation."""
from pathlib import Path
import datetime, difflib, hashlib, subprocess
import run_physical_qualification as h

r=Path(__file__).resolve().parent
profile=r/'new9a-stage-b-chart';receipt=r/'stage-b'
rel='src/dynamics/solver/joint_constraint/generic_joint_constraint.rs'
source=profile/'vendor/rapier3d-0.36.1'/rel
old=source.read_text()
# The initial shorter guard found TWO sites (linear and angular), asserted, and
# wrote nothing. Keep that failed-closed tooling observation explicitly.
h.write(receipt/'CALLSITE_TOOLING_GUARD.json',{'first_short_pattern_matches':old.count('                    [joint.limits[i].min, joint.limits[i].max],\n                    joint.softness,'),
    'first_guard_asserted_before_any_write':True,'source_before_sha256':h.digest(source),
    'correction':'Qualify with actual angular i-DIM argument; never patch linear call.'})
needle='                    i - DIM,\n                    [joint.limits[i].min, joint.limits[i].max],\n                    joint.softness,'
assert old.count(needle)==1
new=old.replace(needle,'                    i - DIM,\n                    [joint.limits[i].min, joint.limits[i].max],\n                    joint.angular_coordinate_chart,\n                    joint.softness,')
patch=''.join(difflib.unified_diff(old.splitlines(True),new.splitlines(True),fromfile='a/vendor/rapier3d-0.36.1/'+rel,tofile='b/vendor/rapier3d-0.36.1/'+rel))
(receipt/'fifth-callsite-supplement.patch').write_text(patch)
archive=r/'failed-source-archives/stage-b-013-9dd9d76d';archive.parent.mkdir(exist_ok=True)
decision={'recorded_utc':datetime.datetime.now(datetime.timezone.utc).isoformat(),
    'authorization':'Parent approved necessary fifth-file API callsite forwarding before application',
    'reason':'013E0061 missing chart arg; four-file inventory omitted lowercase-only reference',
    'failed_source_manifest_sha256':'9dd9d76de447c9a07d2c5d08fc3cca6aa0671099d00509be36e4430ee0b24281',
    'failed_source_archive':str(archive),'fifth_file':rel,
    'only_change':'Pass joint.angular_coordinate_chart after unchanged limits; never forceModern',
    'before_sha256':hashlib.sha256(old.encode()).hexdigest(),
    'after_sha256':hashlib.sha256(new.encode()).hexdigest(),
    'supplement_patch_sha256':hashlib.sha256(patch.encode()).hexdigest(),
    'main_reference_sha256':h.digest(Path('vendor/rapier3d-0.36.1')/rel),
    'numeric_tuning_or_other_behavior':False,'next_attempt':'014-new9a-stage-b-release-callsite'}
h.write(receipt/'FIFTH_FILE_DECISION_BEFORE_APPLY.json',decision)
print('preserving failed9dd source archive',flush=True)
subprocess.run(['cp','--archive','--reflink=always',str(profile),str(archive)],check=True)
before=h.manifest(archive)
assert before['source_manifest_sha256']==decision['failed_source_manifest_sha256']
h.write(receipt/'failed-013-archive-manifest.json',before)
source.write_text(new)
after=h.manifest(profile);a=before['files_sha256'];b=after['files_sha256']
changed=[p for p in a if a[p]!=b[p]]
assert changed==['vendor/rapier3d-0.36.1/'+rel]
assert a.keys()==b.keys()
h.write(receipt/'candidate-source-after-callsite.json',after)
h.write(receipt/'callsite-correction.json',{'status':'exact_approved_fifth_file_forwarding_only',
    'failed_source_archive_sha256':before['source_manifest_sha256'],
    'new_source_manifest_sha256':after['source_manifest_sha256'],
    'changed_since_failed013':changed,'total_modified_rapier_files':5,'anatomy_selector_lines':2,
    'legacy_uncapped_bias_explicit':True,'baseline_default':'Modern'})
print(after['source_manifest_sha256'],flush=True)
