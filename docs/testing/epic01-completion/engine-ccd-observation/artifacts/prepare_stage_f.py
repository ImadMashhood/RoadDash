from pathlib import Path
import json,shutil,subprocess
import run_physical_qualification as h
O=Path(__file__).resolve().parent;R=O/'stage-f-ccd-witness';R.mkdir(exist_ok=False)
B=O/'new9a-stage-e-joint-order';D=O/'new9a-stage-f-ccd-witness';T=O/'targets/new9a-stage-f-ccd-witness'
p=O/'sdk-proposals/ccd-witness';pins=json.loads((p/'PINS.json').read_text());seal=json.loads((O/'frozen/new9a-stage-e-joint-order/attestation.json').read_text())
assert h.digest(p/'actual-ccd-witness.patch')=='78706d9963381e37ceb0b1e8ecb5cbe53ac7d62e53f8ae1bc41963a1333e053b'
h.write(R/'DECISION_BEFORE_CANDIDATE.json',{'authorization':'Root approved one isolated Stage E diagnostic derivative with only CCD observer patch 78706d99','base_source':seal['exact_source_manifest_sha256'],'base_binary':seal['binary_sha256'],'patch':pins,'native_performance_allowed':False,'baseline_identity_not_promised':True})
print('hashing immutable Stage E',flush=True);before=h.manifest(B);assert before['source_manifest_sha256']==seal['exact_source_manifest_sha256'];assert h.digest(Path(seal['binary']))==seal['binary_sha256']
h.write(R/'base-before.json',before)
for a,b in [(B,D),(O/'targets/new9a-stage-e-joint-order',T)]:subprocess.run(['cp','--archive','--reflink=always',str(a),str(b)],check=True)
assert h.manifest(D)==before
with(R/'apply-patch.txt').open('w')as log:subprocess.run(['patch','--batch','--forward','-p1','-i',str(p/'actual-ccd-witness.patch')],cwd=D,stdout=log,stderr=subprocess.STDOUT,check=True)
after=h.manifest(D)
changed=[x for x in before['files_sha256']if before['files_sha256'][x]!=after['files_sha256'].get(x)]
added=sorted(set(after['files_sha256'])-set(before['files_sha256']))
assert set(changed+added)==set(pins['changes'])
for f,values in pins['changes'].items():assert h.digest(D/f)==values['proposed_sha256']
assert h.manifest(B)==before
h.write(R/'candidate-source.json',after);h.write(R/'preparation.json',{'status':'prepared','source_manifest_sha256':after['source_manifest_sha256'],'changed':changed,'added':added,'same_lock_toml_assets_all_other_files':True,'base_unchanged':True})
src=(O/'run_owned_c_release.py').read_text().replace("LABEL='new9a-stage-c-body-order'","LABEL='new9a-stage-f-ccd-witness'").replace("'94c92c21215fc1325306bd4370a6ebddf513743c740b711dbfa675797e87247d'",repr(after['source_manifest_sha256'])).replace('Single parent-coordinated continuation after unknown016termination; no retryloop or protocolchange','Approved StageF observation-only diagnostic release; no native/performance').replace('unchanged StageC continuation source','approved StageF source')
(O/'run_owned_f_release.py').write_text(src)
print(json.dumps({'prepared':str(D),'source':after['source_manifest_sha256']}),flush=True)
