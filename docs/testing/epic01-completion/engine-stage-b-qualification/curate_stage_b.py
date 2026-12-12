"""Completed StageB and read-only backend investigation; originals/A stay immutable."""
from pathlib import Path
import gzip,hashlib,json,shutil,datetime

OUT=Path(__file__).resolve().parent;ROOT=OUT.parents[2]
DEST=ROOT/'docs/testing/epic01-completion/engine-stage-b-qualification'
DEST.mkdir(parents=True,exist_ok=False);files=[]
for dirname in ['stage-b','checks/013-new9a-stage-b-release','checks/014-new9a-stage-b-release-callsite',
                'checks/015-new9a-stage-b-physical-release','first-backend-diagnosis-v1',
                'first-backend-diagnosis-v2','first-backend-diagnosis-v3']:
    for path in sorted((OUT/dirname).rglob('*')):
        if path.is_file()and path.name!='probe':files.append((path,'artifacts/'+str(path.relative_to(OUT))))
for name in ['prepare_stage_b.py','amend_stage_b_callsite.py','assess_stage_b.py','analyze_first_backend.py',
             'sdk-proposals/STAGE_B_REVIEW.md','sdk-proposals/STAGE_B_PROPOSAL_PINS.json',
             'sdk-proposals/stage-b-per-joint-chart.patch','frozen/new9a-stage-b-chart/attestation.json']:
    path=OUT/name;files.append((path,'artifacts/'+name))
for name in ['Cargo.toml','Cargo.lock','rust-toolchain.toml']:
    files.append((OUT/'new9a-stage-b-chart'/name,'artifacts/source-inputs/'+name))
for path in sorted((OUT/'new9a-stage-b-chart/vendor/rapier3d-0.36.1').glob('LICENSE*')):
    if path.is_file():files.append((path,'artifacts/vendor-license/'+path.name))
records=[];bulk={}
for path,relative in files:
    data=path.read_bytes();raw_sha=hashlib.sha256(data).hexdigest();compressed=path.suffix=='.json'and len(data)>=65536
    dedup=compressed and raw_sha in bulk;stored_path=bulk[raw_sha]if dedup else relative+('.gz'if compressed else'')
    destination=DEST/stored_path
    if not dedup:
        destination.parent.mkdir(parents=True,exist_ok=True);destination.write_bytes(gzip.compress(data,compresslevel=9,mtime=0)if compressed else data)
        if compressed:bulk[raw_sha]=stored_path
    stored=destination.read_bytes();assert(gzip.decompress(stored)if compressed else stored)==data
    records.append({'original_path':str(path),'raw_sha256':raw_sha,'raw_bytes':len(data),'stored_path':stored_path,
        'stored_sha256':hashlib.sha256(stored).hexdigest(),'stored_bytes':len(stored),
        'encoding':'gzip-lossless-mtime0'if compressed else'identity','deduplicated':dedup})
assessment=json.loads((OUT/'stage-b/ASSESSMENT.json').read_text());backend=json.loads((OUT/'first-backend-diagnosis-v3/SUMMARY.json').read_text())
summary={'recorded_utc':datetime.datetime.now(datetime.timezone.utc).isoformat(),'scope':'StageB remains RED; backend diagnosis and complete negative retention, not engine qualification',
    'source_sha256':'47b8c75691c80078a4769c5c1691532a3576d310435dce9840c7822e9ce99007',
    'binary_sha256':'670445c69b07c6496166b542395e499c50024a13bcac380b5186b974c8e828a6',
    'modified_rapier_files':5,'anatomy_selector_lines':2,'original_assertions_passed':3,'original_assertions_failed':1,
    'finite_lab_rows':18,'baseline_a_to_b_exact':assessment['all9_baseline_a_to_b_bitexact_check'],
    'all6_backend_probe_peaks_match_original':all(row['instrumented_peak_f32_exact_original']for rows in backend['profiles'].values()for row in rows),
    'all6_creation_pose_binding_mismatches':sum(len(row['actual_creation_pose_binding_bit_mismatches'])for rows in backend['profiles'].values()for row in rows),
    'actual_kcc_count_all_cases':0,'baseline_and_anatomy_actual_body_collider_joint_orders_retained':True,
    'native_gpu_or_performance_claim':False,'engine03_complete':False,'stage_c_at_transfer':'separate private body-only experiment pending; not folded into B'}
(DEST/'SUMMARY.json').write_text(json.dumps(summary,indent=2)+'\n')
(DEST/'MANIFEST.json').write_text(json.dumps({'records':records,'all_lossless_roundtrips_verified':True,'copied_executables_or_asset_trees':False},indent=2)+'\n')
shutil.copyfile(__file__,DEST/'curate_stage_b.py')
(DEST/'README.md').write_text('''# StageB coordinate compatibility — original failure retained

Three original optimized controls PASS; unchanged anatomical high-speed anchor<0.05m FAILS at0.1086325m (A0.1662408m; old0.0039207176m).18finite lab rows are not acceptance. ALL9baseline A→B rows remain typed-bit-exact,0mismatches. Every non-timing field is compared against old/originalnew/A; only headless_wall_ms excluded. Bhighspeed limitexcess decreases to0.026190996rad, but peakangular reaches310.02225rad/s and15sendpoint has0sleeping/0resting versusA16sleeping/1resting, residual0.038044207m/s and0.7902786rad/s. All adverse metrics stay visible.

FinalB contains FIVE proven Rapier0.36.1 compatibility files plus2anatomy-selector lines; no numeric spec/mass/limit/motor/solver/substep/CCD/adapter/controller/content tuning. It explicitly restores old sine-half/Jacobian and old UNCAPPED Legacy limit bias ONLYon anatomy; default/baselineModern. Initial four-file inventory omitted one generic-builder callsite:013E0061 compiler failure and full9ddsource CoWarchive/pins retained, parent-approved FIFTHfile ONEline forwarding recorded beforeapply,014releasePASS,015originalphysicalfailure retained. The ambiguous shorter pattern guard asserted beforewrites and is recorded. No forcingModern workaround.

Source47b8c75691c80078a4769c5c1691532a3576d310435dce9840c7822e9ce99007; frozenbinary670445c69b07c6496166b542395e499c50024a13bcac380b5186b974c8e828a6. Actual source/binary fencesPASS. Source/assets/cache/binaries and full failed9ddarchive remain in output/testing/epic01-engine03-cpu-qualification; NOTcopied here. Originals34/18 andAd21/rawpackets unchanged.

## Read-only first-backend diagnosis

Tiny existing-rlib CPUprobes, no Cargo/game-window/GPU run, external-only firstphase snapshots afterSync/beforeStep and afterStep/beforeWriteback. V1 observer API failure retained, V2/V3correct getters only. All6old/new/B900step maxima match original exactf32bits; source+rlibfencesPASS. ALL6cases:0actual backendbody/collider/ECSrest/GlobalTransform translation or joint/parent-binding mismatches, parentless physicalbodies, actualKCCcount0. Bactualbackend chartcounts10Modern baseline/15Legacy anatomy. PostStep ECS difference is expected beforeWriteback, not a creationerror.

ALLbaseline11 BODY/COLLIDER/JOINTinsertion orders are retained by actualEntity/handles and unique restXYZ/f32bits, not guessed privateCandidate indices. Relative baselineorder sourceSPECSshorthand: BODY/COLLIDER[1..10,0]sameall3; JOINT[1..10]same. Absolute bodyhandles/fixedfloor placement and collideroffsets differ. Anatomy BODYold[0,11..15,1..10]versusnew/B[1..15,0]; colliderold[11..15,1..10,0]versusnew/B[0..15]; anatomyJOINT[11..15,1..10]sameall3. v3REPORTcorrects earlier shorthand and no-enumlabel; rawobservations remain untouched.

Actual SDKintegrationdefaults also differ old→new: contactdamping5→10, allowederror.001→.005, prediction.002→.02, corrective10→3; maxCCDsubsteps1. No alignment/tuning performed. Stock0.36autoactivates fastDynamic regardlesshardflag; sourcepath can enter CCDfixed-target convexproxy sweeps, not KCC/nonlinear for theseCapsule/Cuboids. That path eligibility is NOTa badfraction/certificate witness; no such fix is inferred or bundled.

At transfer, C is a separately approved pending body-registration-only experiment; stable Entity.index_u32 order is not oldarchetypeidentity, baselineCbitidentity not promised. No dirtytree/collider/jointsort or CCDbundle. No native/GPU/performance/feel/art/fullphysicalparity/ENGINE03closureclaim.

MANIFEST maps original absolute paths to raw/storedSHA+bytes. BulkJSON losslessly gzipcompressed and duplicate hash manifests sharestorage; every decompressroundtrip checked. Tinyprobe sources/runner/compile/run/error/f32/source/lock/license receipts are included. No executable or fullasset/source tree entersGit.
''')
print(json.dumps({'destination':str(DEST),'artifacts':len(records),'all_roundtrips_verified':True,'old_raw_packets_unchanged':True}),flush=True)
