"""UNAPPLIED exact-main policy alignment only, from immutable E, not F tracing."""
from pathlib import Path
import json,hashlib,difflib,subprocess
P=Path(__file__).resolve().parent;O=P.parents[1];ROOT=O.parents[2];BASE=O/'new9a-stage-e-joint-order';D0=ROOT/'output/testing/epic01-native-source-d0f37ada'
seal=json.loads((O/'frozen/new9a-stage-e-joint-order/attestation.json').read_text());manifest=json.loads((O/'stage-e/candidate-source.json').read_text());assert manifest['source_manifest_sha256']==seal['exact_source_manifest_sha256']
sha=lambda b:hashlib.sha256(b).hexdigest();changes={};main_pins={}
def original(f):
 p=BASE/f;b=p.read_text()if p.exists()else None
 if b is not None:assert sha(b.encode())==manifest['files_sha256'][f]
 return b
def main(f):
 b=(ROOT/f).read_text();main_pins[f]={'current_main_sha256':sha(b.encode()),'frozen_D0_sha256':sha((D0/f).read_bytes())if(D0/f).exists()else None};assert main_pins[f]['current_main_sha256']==main_pins[f]['frozen_D0_sha256'];return b
def put(f,after):
 before=original(f);assert before!=after;changes[f]=(before,after)
# These full-file differences have only the policy API/default/serde propagation hunks.
for f in ['vendor/rapier3d-0.36.1/src/dynamics/rigid_body_components.rs','vendor/rapier3d-0.36.1/src/dynamics/rigid_body.rs','vendor/rapier3d-0.36.1/src/dynamics/mod.rs','vendor/rapier3d-0.36.1/src/dynamics/ccd/mod.rs','vendor/bevy_rapier3d-0.37.0/src/dynamics/rigid_body.rs','vendor/bevy_rapier3d-0.37.0/src/loaders/common.rs']:
 put(f,main(f))
f='vendor/rapier3d-0.36.1/src/dynamics/ccd/band_certificate.rs';helper=main(f);assert sha(helper.encode())=='92998b46a9a865b4c60625745bbbe406ecb090fbbce48f7ea92996a4601193c6';put(f,helper)
f='vendor/bevy_rapier3d-0.37.0/src/plugin/systems/rigid_body.rs';s=original(f)
old='            rb.set_soft_ccd_prediction(soft_ccd.prediction);';assert s.count(old)==1;s=s.replace(old,old+'\n            rb.set_ccd_compatibility(soft_ccd.compatibility.into());',1)
old='            builder = builder.soft_ccd_prediction(soft_ccd.prediction)';assert s.count(old)==1;s=s.replace(old,'            builder = builder\n                .soft_ccd_prediction(soft_ccd.prediction)\n                .ccd_compatibility(soft_ccd.compatibility.into())',1)
old='SoftCcd { prediction: 4.0 }';assert s.count(old)==1;s=s.replace(old,'SoftCcd { prediction: 4.0, ..Default::default() }',1);put(f,s)
f='src/biomechanics/mod.rs';s=original(f);old='SoftCcd { prediction: 0.35 }';assert s.count(old)==1;s=s.replace(old,'SoftCcd { prediction: 0.35, compatibility: CcdCompatibility::CertifiedBufferSeparation }',1);put(f,s)
f='vendor/rapier3d-0.36.1/src/dynamics/ccd/sweeps.rs';before=original(f);s=before;m=main(f)
start=s.index('fn cast_collider_pair(');end=s.index('/// Casts one convex piece',start);chunk=s[start:end]
old='    is_pseudo: bool,\n) -> Option<Real> {';assert chunk.count(old)==1;chunk=chunk.replace(old,'    is_pseudo: bool,\n    allow_buffer_certificate: bool,\n) -> Option<Real> {',1)
old='            is_pseudo,\n        ) {';assert chunk.count(old)==1;chunk=chunk.replace(old,'            is_pseudo,\n            fast,\n            co2,\n            rb2,\n            allow_buffer_certificate,\n        ) {',1);s=s[:start]+chunk+s[end:]
start=s.index('fn cast_sub_shape(');end=s.index('/// Nonlinear shape-cast fallback',start);chunk=s[start:end]
old='    is_pseudo: bool,\n) -> Option<Real> {\n';assert chunk.count(old)==1;chunk=chunk.replace(old,'    is_pseudo: bool,\n    fast: &FastColliderInfo,\n    co2: &Collider,\n    rb2: Option<&RigidBody>,\n    allow_buffer_certificate: bool,\n) -> Option<Real> {\n    let _ = (fast, co2, rb2, allow_buffer_certificate);\n',1)
a=m.index('    if 0.0 <= output.fraction && output.fraction < max_fraction {');b=m.index('    if 0.0 < output.fraction && output.fraction < max_fraction {',a);guard=m[a:b]
old='    if 0.0 < output.fraction && output.fraction < max_fraction {';assert chunk.count(old)==2;chunk=chunk.replace(old,guard+old,1);s=s[:start]+chunk+s[end:]
old='''                linear_slop,
                is_pseudo,
            ) {''';assert s.count(old)==1;s=s.replace(old,'''                linear_slop,
                is_pseudo,
                pseudo_mode == PseudoHitMode::Record,
            ) {''',1)
append=m[m.index('// candidate counters:'):];s=s.rstrip()+'\n\n'+append
assert 'diagnostic_trace'in m and 'diagnostic_trace'not in s;assert 'ccd_raw_probe'not in s
# No nonlinear query, composite query or proxy math call changes.
def section(text,start,end):return text[text.index(start):text.index(end,text.index(start))]
assert section(before,'fn fallback_nonlinear_fraction(','/// How the per-body sweep')==section(s,'fn fallback_nonlinear_fraction(','/// How the per-body sweep')
assert section(before,'        TargetKind::Composite => {','    if is_pseudo {')==section(s,'        TargetKind::Composite => {','    if is_pseudo {')
put(f,s)
patch='';pins={};format_only_files=[]
for f,(a,b)in changes.items():
 formatted=subprocess.run(['rustup','run','1.97.1','rustfmt','--edition','2024'if f.startswith('src/')else'2021','--config','skip_children=true','--emit','stdout'],input=b,text=True,capture_output=True,check=True).stdout
 if formatted!=b:format_only_files.append(f)
 b=formatted
 if f.endswith('/band_certificate.rs'):assert sha(b.encode())=='92998b46a9a865b4c60625745bbbe406ecb090fbbce48f7ea92996a4601193c6'
 patch+=''.join(difflib.unified_diff((a or '').splitlines(True),b.splitlines(True),fromfile='/dev/null'if a is None else'a/'+f,tofile='b/'+f))
 q=P/'unapplied-overlay'/f;q.parent.mkdir(parents=True,exist_ok=True);q.write_text(b)
 pins[f]={'before_sha256':None if a is None else sha(a.encode()),'proposed_after_sha256':sha(b.encode()),'added':a is None}
(P/'existing-main-policy-only.patch').write_text(patch)
record={'status':'UNAPPLIED_UNCOMPILED_REVIEW_ONLY','base_E_source_sha256':seal['exact_source_manifest_sha256'],'base_E_binary_sha256':seal['binary_sha256'],'patch_sha256':sha(patch.encode()),'files':pins,'files_with_rustfmt_wrapping_or_import_order_adjustments':format_only_files,'existing_main_D0_source_pins':main_pins,'whole_main_fork_copy':False,'F_recorder_included':False,'Parry_query_math_changes':False,'nonlinear_or_composite_query_changes':False,'new_margin_solver_rig_numeric_changes':False}
(P/'PROPOSAL_PINS.json').write_text(json.dumps(record,indent=2)+'\n');print(json.dumps({'files':len(changes),'existing':sum(a is not None for a,b in changes.values()),'new':sum(a is None for a,b in changes.values()),'patch_sha256':record['patch_sha256']}))
