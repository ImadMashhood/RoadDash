"""Lossless bounded original historical pair curation; no assets or binaries copied."""
from pathlib import Path
import gzip, hashlib, json, shutil

ROOT=Path(__file__).resolve().parents[3]
OUT=Path(__file__).resolve().parent
FORWARD=ROOT/'output/testing/epic01-engine03-forward-port-audit'
DEST=ROOT/'docs/testing/epic01-completion/engine-original-pair-qualification'
DEST.mkdir(parents=True,exist_ok=False)
files=[]
def add(path,relative):
    if not path.is_file():raise FileNotFoundError(path)
    files.append((path,relative))
for name in ['ARCHIVES.json','EXTRACTED_TREE_VERIFICATION.json','FINAL_PROFILE_PINS.json',
             'SUMMARY.json','PURE_TESTS.json','RELEASE_BUILDS.json','PHYSICAL_RESULTS.json',
             'ORIGINAL_LAB_COMPARISON.json','ORIGINAL_INITIAL_PROPERTIES.json',
             'ORIGINAL_PEAK_SUMMARY.json','ORIGINAL_PEAK_SUMMARY-v1-f64-premise.json',
             'PHYSICAL_PROTOCOL_AMENDMENT.json','REPAIR_PROPOSAL_BEFORE_PATCH.json',
             'NEXT_QUALIFICATION_COMMANDS.md','REPORT.md','QUALIFICATION_GAPS.md']:
    add(OUT/name,'artifacts/cpu/'+name)
for attempt in sorted((OUT/'checks').iterdir()):
    if attempt.name[:3] not in {f'{i:03d}'for i in range(1,11)}:continue
    for path in sorted(attempt.rglob('*')):
        if path.is_file():add(path,'artifacts/cpu/'+str(path.relative_to(OUT)))
for dirname in ['original-peak-diagnosis','original-peak-diagnosis-v2','original-peak-diagnosis-v3']:
    for path in sorted((OUT/dirname).rglob('*')):
        if path.is_file()and path.name!='probe':add(path,'artifacts/cpu/'+str(path.relative_to(OUT)))
for label in ['old3732','new9a']:
    add(OUT/'frozen'/label/'attestation.json','artifacts/cpu/frozen/'+label+'/attestation.json')
    for filename in ['Cargo.toml','Cargo.lock','rust-toolchain.toml']:
        add(OUT/label/filename,'artifacts/source-inputs/'+label+'/'+filename)
for name in ['COMPARISON.json','QUALIFICATION_PINS.json','content-git-object-inventory.json',
             'art-git-object-inventory.json','assets-git-object-inventory.json',
             'crates-git-object-inventory.json','common-visibility-only.patch','REPORT.md']:
    add(FORWARD/name,'artifacts/forward-port/'+name)
for path in sorted((OUT/'sdk-proposals').iterdir()):
    if path.is_file():add(path,'historical-proposal/'+path.name)

records=[];bulk={}
for path,relative in files:
    data=path.read_bytes();raw_sha=hashlib.sha256(data).hexdigest()
    compressed=path.suffix=='.json'and len(data)>=65536
    deduplicated=compressed and raw_sha in bulk
    if deduplicated:
        stored_relative=bulk[raw_sha]
    else:
        stored_relative=relative+('.gz'if compressed else'')
        destination=DEST/stored_relative;destination.parent.mkdir(parents=True,exist_ok=True)
        stored=gzip.compress(data,compresslevel=9,mtime=0)if compressed else data
        destination.write_bytes(stored)
        if compressed:bulk[raw_sha]=stored_relative
    stored=(DEST/stored_relative).read_bytes()
    assert (gzip.decompress(stored)if compressed else stored)==data
    records.append({'original_path':str(path),'original_relative_to_workspace':str(path.relative_to(ROOT)),
                    'raw_sha256':raw_sha,'raw_bytes':len(data),'stored_path':stored_relative,
                    'stored_sha256':hashlib.sha256(stored).hexdigest(),'stored_bytes':len(stored),
                    'encoding':'gzip-lossless-mtime0'if compressed else'identity','deduplicated':deduplicated})
summary={'scope':'Original historical full-game CPU qualification; no native/GPU/performance/human approval',
         'old_ref':'3732f179c6885e848960d3a5424e08a34ad27650',
         'new_first_port_ref':'9a6618ebdd414f4471daf14fd938f9c892ab8e11',
         'compiler':'rustc1.97.1; explicit target-cpu=x86-64; jobs1; incremental0',
         'release_builds':json.loads((OUT/'RELEASE_BUILDS.json').read_text()),
         'physical_results':json.loads((OUT/'PHYSICAL_RESULTS.json').read_text()),
         'original_source_and_binary_remain_in_output':True,'copied_asset_or_executable_bytes':0,
         'original_failure_preserved':True,'candidate_a':'Running separately; not an original result or a qualified comparison',
         'engine03_complete':False}
(DEST/'SUMMARY.json').write_text(json.dumps(summary,indent=2)+'\n')
(DEST/'MANIFEST.json').write_text(json.dumps({'scope':'Lossless byte-for-byte evidence transfer; bulk duplicate hash manifests share storage',
    'records':records,'copied_binaries_or_full_asset_trees':False},indent=2)+'\n')
shutil.copyfile(__file__,DEST/'curate_original_pair.py')
(DEST/'README.md').write_text('''# Original historical engine-pair CPU qualification

Original old3732 passes all4selected original physical tests. Original first Bevy20 port9a passes3and FAILS1: anatomical high-speed anchor0.1662408m violates its unchanged<0.05m assertion. Both original labs produce18finite rows; finiteness does not clear the failure. Both locked release builds/typechecks and pure domain tests passed with unchanged source/assets and zero reported compiler warnings on the final successful passes. ENGINE03 remains open.

This is an actual full historical producer pair, not the current final game. Exact refs are in SUMMARY.json. Original old/new content32, art4343, crates66 Git objects match; five shader families are API-translated. The same two-file bounded visibility palette and same read-only timestamp/phase observer overlay were applied to both. No later AI/content/physics tuning or SDK compatibility fix was imported before original failure measurement. Full inventories and actual runtime file/asset SHA manifests are preserved, not inferred from population counts.

## Physical results and immutable controls

Four original optimized tests: drop/hinge boundedness; wall/high-speed boundedness; actual180tick visual/physics differential; full crash/run/remount visual differential. Old4PASS/new3PASS1FAIL. Each command ran exactly1test and retained its original assertions. Before either run, parent explicitly amended BOTH profiles to --release to reuse release dependencies and test the eventual optimized runtime; prepared default-debug commands remain UNRUN. PHYSICAL_PROTOCOL_AMENDMENT preserves that decision and flags.

Actual900step18row labs retain every metric and non-timing comparison. High-speed baseline anchor old0.046063438m/new0.065090716m; anatomical old0.0039207176m/new0.1662408m. The baseline difference is a recorded metric, not a separate failed original assertion. Max limit metric old0.21973735rad/new0.8921564rad (new anatomical pileup). Unchanged authored counts11/16, substeps3/4 and extra solver iterations0/8 are retained. Numeric differences must be assessed; finite rows are insufficient. No headless timing is interpreted as engine FPS/gain.

Original frozen executables and source/art/asset trees remain under output/testing/epic01-engine03-cpu-qualification. They are NOT copied here. Old binary34d7490420a1e9d8d902de0608e30915af926aeab78223f49e3136ed12a46970; new18aa49f18ffa1594d6985c1bd18f26576b779e9b7758ee4749bad3ba5c369753. Exact build/compiler/source/lock/asset receipts and attestations are included. Build durations are compiler walltime, not game performance.

## Actual pose/joint/CCD diagnosis

Tiny rustc-only probes link the existing exact original rlibs and call public lab::fixture(EjectionHigh), then900ordinary App updates without observer physics writes. V1 observer API failure is retained; V2 actual pose/joint and V3 actual contact/CCD source, compiler commands, rlib hashes, raw outputs and before-after fences are preserved. ALL4original peak values match by typedf32bits. The earlier JSON-f64 lexical comparison premise is preserved separately and explicitly superseded; no epsilon was introduced.

Captured initial11/16body keys, typedf32 transforms/velocities, shape types, mass components, damping, hard/soft CCD fields, local anchors and numeric limits match across originals. This states only the fields checked, not complete solver-state equivalence. Actual new anatomical peak: upper-torso part11 versus part0 at iteration110/fixed1.816666703s, nearly longitudinal0.166m separation; authored angular coordinates at that endpoint remain within limits. HardCCDflagfalse/softprediction0.35m; backend motion-activeflagtrue is NOT proof hardCCD ran. Its exact Cuboid-floor pair is inactive/0solver contacts at that endpoint. Old anatomical max is part1/iteration56/3.9207mm with active predictive Cuboid-floor contact. These facts do not independently establish the cause.

## Reading retained evidence

SUMMARY.json is concise. MANIFEST.json maps EVERY original absolute/workspace path to copied storage, raw SHA256/bytes and stored SHA256/bytes. JSON>=64KiB is losslessly gzip-compressed; identical bulk hash manifests share the first stored copy. Decompression is byte-checked during curation. Small logs/receipts/sources stay plain. Empty logs are preserved. No raw executable, full source blob or9GBasset tree is copied into Git.

Original source/check/module/runner/collector failures remain visible under artifacts. historical-proposal is the proposal as reviewed BEFORE StageA preparation, not a statement of current candidate status. The approved simplex-only StageA is running separately and pending; no candidate result is folded into originals. No automatic chart/adapter/CCD-buffer bundling.

No native window/GPU timestamp profile, hardware verification, human art/feel approval, measured engine gain, current-final-source performance transfer, or complete migration no-regression claim follows from this CPU qualification.
''')
print(json.dumps({'destination':str(DEST),'original_artifacts':len(records),'unique_stored_files':len({r['stored_path']for r in records}),
                  'all_lossless_roundtrips_verified':True,'binary_and_asset_copy':False}),flush=True)
