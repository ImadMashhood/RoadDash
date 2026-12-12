"""Completed StageA only; keep original qualification packet and raw files immutable."""
from pathlib import Path
import gzip, hashlib, json, shutil

OUT=Path(__file__).resolve().parent;ROOT=OUT.parents[2]
DEST=ROOT/'docs/testing/epic01-completion/engine-stage-a-qualification'
DEST.mkdir(parents=True,exist_ok=False)
files=[]
for folder in [OUT/'stage-a',OUT/'checks/011-new9a-stage-a-release',OUT/'checks/012-new9a-stage-a-physical-release']:
    for path in sorted(folder.rglob('*')):
        if path.is_file():files.append((path,'artifacts/'+str(path.relative_to(OUT))))
for path in [OUT/'frozen/new9a-stage-a-simplex/attestation.json',OUT/'sdk-proposals/stage-a-simplex-only.patch',
             OUT/'prepare_stage_a.py',OUT/'assess_stage_a.py']:
    files.append((path,'artifacts/'+str(path.relative_to(OUT))))
for filename in ['Cargo.toml','Cargo.lock','rust-toolchain.toml']:
    files.append((OUT/'new9a-stage-a-simplex'/filename,'artifacts/source-inputs/'+filename))
for path in sorted((OUT/'new9a-stage-a-simplex/vendor/parry3d-0.31.1').glob('LICENSE*')):
    if path.is_file():files.append((path,'artifacts/vendor-license/'+path.name))
records=[];bulk={}
for path,relative in files:
    data=path.read_bytes();raw_sha=hashlib.sha256(data).hexdigest()
    compressed=path.suffix=='.json'and len(data)>=65536
    dedup=compressed and raw_sha in bulk
    stored_relative=bulk[raw_sha]if dedup else relative+('.gz'if compressed else'')
    dest=DEST/stored_relative
    if not dedup:
        dest.parent.mkdir(parents=True,exist_ok=True);dest.write_bytes(gzip.compress(data,compresslevel=9,mtime=0)if compressed else data)
        if compressed:bulk[raw_sha]=stored_relative
    stored=dest.read_bytes();assert (gzip.decompress(stored)if compressed else stored)==data
    records.append({'original_path':str(path),'raw_sha256':raw_sha,'raw_bytes':len(data),'stored_path':stored_relative,
                    'stored_sha256':hashlib.sha256(stored).hexdigest(),'stored_bytes':len(stored),
                    'encoding':'gzip-lossless-mtime0'if compressed else'identity','deduplicated':dedup})
assessment=json.loads((OUT/'stage-a/ASSESSMENT.json').read_text())
summary={'scope':'Completed private StageA query-correctness-only experiment, not engine qualification/performance',
         'source_sha256':'22559c60aac3f16cd3cc8b8c092803c3a4c1d5f98b1ada49f6c424b9a1f55e07',
         'binary_sha256':'d21e18330099bd801ddeaa2abd0f3271cd17506a046c1b5a2806d29340939a22',
         'original_assertions_passed':3,'original_assertions_failed':1,'finite_lab_rows':18,
         'all18_non_timing_rows_exact_original9a':all(r['all_non_timing_fields_equal']for r in assessment['comparisons']['new9a_vs_stage_a']),
         'all9_baseline_non_timing_rows_exact_original9a':all(r['all_non_timing_fields_equal']for r in assessment['comparisons']['new9a_vs_stage_a']if r['mode']=='baseline'),
         'high_speed_anchor_m':0.1662408,'unchanged_original_threshold_m':0.05,
         'native_gpu_performance_or_full_no_regression_claim':False,'original_packet_and_raw_not_rewritten':True}
(DEST/'SUMMARY.json').write_text(json.dumps(summary,indent=2)+'\n')
(DEST/'MANIFEST.json').write_text(json.dumps({'records':records,'all_gzip_roundtrips_byte_verified':True,'copied_asset_trees_or_executables':False},indent=2)+'\n')
shutil.copyfile(__file__,DEST/'curate_stage_a.py')
(DEST/'README.md').write_text('''# StageA simplex-only qualification — failed gate retained

The exact approved three Parry0.31.1 simplex swaps compiled successfully, with unchanged source fences and no reported compiler warnings. The SAME four optimized original tests yield3PASS/1FAIL: high-speed anatomical anchor0.1662408m still fails unchanged<0.05m. All18lab rows are finite. ALL18non-timing rows are typed-bit-exact to original9a, including ALL9baseline rows. Relative to old3732, the original numerical differences remain; finiteness is not acceptance.

StageA is a separately named fullCoW derivative and isolated target. Pristine exactParry0.31.1+license bytes were vendored; ONLYvoronoi_simplex3.rs differs by3self.swap replacements. Existing content/AI/specs/controllers/assets remain byte-identical, no dispatcher/chart/adapter/CCD-buffer/numeric tuning bundled. Cargo override stays on0.31.1; parsed lock permits ONLYremoved registry source/checksum metadata, no package/version/dependency changes. Cache source was original PRIVATEnew9a target, never ROOTtarget; independent inode proof is retained.

Source22559c60aac3f16cd3cc8b8c092803c3a4c1d5f98b1ada49f6c424b9a1f55e07; separate frozen binaryd21e18330099bd801ddeaa2abd0f3271cd17506a046c1b5a2806d29340939a22. Full source/assets/target/binary remain in output/testing/epic01-engine03-cpu-qualification, not copied here. Originals34d749…/18aa49… and original raw results stay immutable. Same Rust1.97.1, target-cpu=x86-64, jobs1, incremental0, unchanged original assertions and release-profile protocol.

MANIFEST.json maps original paths to exact raw/stored SHA256+bytes. Bulk JSON is lossless deterministic gzip with duplicate hash manifests stored once; every roundtrip was byte-checked. ASSESSMENT.json compares every non-timing field as typed f32/f64, excluding ONLYheadless_wall_ms; baseline rows are explicit. Logs, exact commands, source/lock/asset/pristine-license pins, dependency-isolation checks and original failure are retained.

No native/GPU profile, engine gain, human feel/art approval, current-final-source performance transfer or ENGINE03closure follows. StageB coordinate compatibility is a later separately approved experiment and is NOTaStageA result. StageB's initial four-file inventory missed a necessary fifth API forwarding site; that compile failure/source is separately preserved, and the parent approved the one-line supplement. No such compatibility change is hidden insideStageA.
''')
print(json.dumps({'destination':str(DEST),'artifacts':len(records),'all_lossless_roundtrips_verified':True,
                  'originals_untouched':True,'copied_binary_or_asset_trees':False}),flush=True)
