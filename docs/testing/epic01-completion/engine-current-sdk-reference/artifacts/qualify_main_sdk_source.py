"""Read-only ROOT artifact qualification; outputs only private receipts, never ROOT writes."""
from pathlib import Path
import hashlib,json,datetime

ROOT=Path(__file__).resolve().parents[3]
OUT=Path(__file__).resolve().parent/'current-main-sdk-reference'
OUT.mkdir(exist_ok=False)
V3=ROOT/'output/testing/epic01-camera-jump-profile-v3-candidate-attempt01'
D0=ROOT/'output/testing/epic01-native-source-d0f37ada'
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def save(name,d):(OUT/name).write_text(json.dumps(d,indent=2)+'\n')
receipt=json.loads((V3/'frozen/source-receipt.json').read_text())
checks=json.loads((V3/'frozen/checks.json').read_text())
attestation=json.loads((V3/'frozen/attestation.json').read_text())
assert receipt['source_manifest_sha256']=='72ac49a6978d2d82cd1d62b4e92d5a0ef3dc634cbe88ac5913e82b42db7c4f55'
assert checks['passed']and checks['source_manifest_sha256']==receipt['source_manifest_sha256']
assert sha(V3/'frozen/source-receipt.json')==attestation['source_receipt_sha256']
assert sha(V3/'frozen/checks.json')==attestation['checks_sha256']
assert sha(V3/'frozen/road-dash')==attestation['binary_sha256']
assert sha(ROOT/'target/release/road-dash')==attestation['binary_sha256']
lib=ROOT/'target/release/deps/libroad_dash-98347b213f2ad722.rlib'
marker=ROOT/'target/release/.fingerprint/road-dash-98347b213f2ad722/lib-road_dash'
binmarker=ROOT/'target/release/.fingerprint/road-dash-418128fb37a15e86/bin-road-dash'
binmeta=json.loads(binmarker.with_suffix('.json').read_text())
libmeta=json.loads(marker.with_suffix('.json').read_text())
fingerprint=int.from_bytes(bytes.fromhex(marker.read_text().strip()),'little')
assert any(dep[1]=='road_dash'and dep[3]==fingerprint for dep in binmeta['deps'])
release=next(c for c in checks['commands']if c['label']=='release')
assert release['exit_code']==0
assert release['before']['mismatches']==release['after']['mismatches']==[]
stamp=marker.stat().st_mtime
assert release['started_unix']<=stamp<=release['started_unix']+release['functional_wall_seconds']
save('ARTIFACT_BINDING.json',{'recorded_utc':datetime.datetime.now(datetime.timezone.utc).isoformat(),
    'scope':'Actual ROOT privateV3 release artifact, selected lab/SDK equivalent to D0; no native/currentfull-game equivalence assumed',
    'source_manifest_sha256':receipt['source_manifest_sha256'],'root_rlib':str(lib),'root_rlib_sha256':sha(lib),
    'ordinary_library_fingerprint':str(marker),'ordinary_fingerprint_u64':fingerprint,
    'binary_fingerprint':str(binmarker),'binary_declared_same_library_fingerprint':True,
    'root_release_binary_equals_attested_v3_frozen_binary':attestation['binary_sha256'],
    'library_marker_mtime_within_attested_release_command':True,'library_metadata':libmeta,
    'release_command':release['command'],'release_cwd':release['cwd'],
    'compiler':checks['compiler'],'build_environment':checks['environment'],
    'D0_frozen_binary':str(D0/'road-dash'),'D0_frozen_binary_sha256':sha(D0/'road-dash'),
    'source_receipt_sha256':sha(V3/'frozen/source-receipt.json'),'checks_sha256':sha(V3/'frozen/checks.json')})
prefixes=('src/biomechanics','src/recovery','src/human','src/models','src/animation','src/runtime',
          'src/crash_behavior','src/original_crash','crates/','content/','assets/')
selected={};mismatches=[];nonselected_src_differences=[]
forks=receipt['root_fork_files']
for relative,expected in receipt['source_files'].items():
    actual=V3/'checkout'/relative
    root_actual=ROOT/relative
    if str(root_actual)in forks:actual=root_actual
    if relative.startswith(prefixes)or relative.startswith('vendor/'):
        current=sha(actual)if actual.is_file()else None
        reference=sha(D0/relative)if(D0/relative).is_file()else None
        selected[relative]={'attested_v3_sha256':expected,'actual_compiled_path':str(actual),
                            'actual_sha256':current,'D0_sha256':reference}
        if current!=expected or reference!=expected:mismatches.append(relative)
    elif relative.startswith('src/')and actual.exists()and(D0/relative).exists()and sha(actual)!=sha(D0/relative):
        nonselected_src_differences.append(relative)
fork_mismatch=[path for path,expected in forks.items()if sha(Path(path))!=expected]
def function(text,name):
    start=text.index(name);brace=text.index('{',start);depth=1;i=brace+1
    while depth:
        depth+=(text[i]=='{')-(text[i]=='}');i+=1
    return text[start:i]
f1=function((V3/'checkout/src/lib.rs').read_text(),'pub(crate) fn configure_fixed_executor')
f2=function((D0/'src/lib.rs').read_text(),'pub(crate) fn configure_fixed_executor')
assert f1==f2
save('SELECTED_D0_SOURCE_MAP.json',{'selected':selected,'selected_file_count':len(selected),
    'selected_mismatches':mismatches,'all_actual_ROOT_forks_checked':len(forks),'root_fork_mismatches':fork_mismatch,
    'nonselected_src_differences':nonselected_src_differences,
    'configure_fixed_executor_identical_sha256':hashlib.sha256(f1.encode()).hexdigest(),
    'whole_game_or_camera_equivalence_claim':False})
status='SELECTED_SOURCE_EQUIVALENT_PENDING_ACTUAL18LAB_CALIBRATION'if not mismatches and not fork_mismatch else'UNKNOWN_DO_NOT_USE_AS_MAIN_REFERENCE'
save('STATUS.json',{'status':status,'selected_file_count':len(selected),'selected_mismatches':mismatches,
    'root_fork_mismatches':fork_mismatch,'root_target_written':False,'root_cargo_run':False})
print(json.dumps({'status':status,'selected_file_count':len(selected),'selected_mismatches':mismatches,
                  'root_fork_mismatch_count':len(fork_mismatch),'nonselected_src_differences':nonselected_src_differences}),flush=True)
