#!/usr/bin/env python3
"""ONE exact Source06 existing Hills survey; original gates and600s cap."""
import hashlib
import json
import os
from pathlib import Path
import signal
import struct
import subprocess
import sys
import time

HERE=Path(__file__).resolve().parent
ROOT=HERE.parents[3]
EXPECTED_BINARY='2d51b2bbedf021316651970e38cb21c2bfd843f42f46334977e0ddcd4a38319a'
EXPECTED_SOURCE='bb5b08583de6cb49b01e534a8cdbbab80d0f9f312c1d439bd7173a3914ba5b7a'


def sha(path):return hashlib.sha256(path.read_bytes()).hexdigest()
def write(path,value):path.write_text(json.dumps(value,indent=2)+'\n')
def assets():
    rows={}
    for base in ['assets','art/props/mesh_assets','art/buildings/mesh_assets']:
        for path in sorted((ROOT/base).rglob('*')):
            if path.is_file() or path.is_symlink():
                row=dict(kind='symlink'if path.is_symlink()else'file')
                if path.is_symlink():row['target']=os.readlink(path)
                if path.is_file():row.update(sha256=sha(path),bytes=path.stat().st_size)
                rows[str(path.relative_to(ROOT))]=row
    return rows
def processes():
    return subprocess.check_output(['ps','-eo','pid=,comm=,args='],text=True)


def main():
    assert '--execute'in sys.argv
    out=HERE/'native01';assert not out.exists(),'preserve original attempt'
    attest=ROOT/'output/testing/epic01-allmap-lod-100fps/source06-release-attestation.json'
    a=json.loads(attest.read_text());assert a['binary_sha256']==EXPECTED_BINARY and a['source_manifest_sha256']==EXPECTED_SOURCE
    binary=Path(a['binary']);assert sha(binary)==EXPECTED_BINARY
    source=Path(a['source_receipt']);s=json.loads(source.read_text())
    assert s['source_manifest_sha256']==EXPECTED_SOURCE and s['source_file_count']==1222
    expected=dict(s['source_files']);expected.update(s['other_inputs'])
    before_source={path:sha(ROOT/path)for path in expected}
    assert before_source==expected,[path for path in expected if before_source[path]!=expected[path]]
    before_assets=assets()
    out.mkdir();(out/'screenshots').mkdir();(out/'temp').mkdir()
    write(out/'ASSETS_BEFORE.json',before_assets)
    command=[str(binary),'--hills-revision-survey']
    env={key:value for key,value in os.environ.items()if not key.startswith('ROADDASH_')}
    env.update(ROADDASH_TRACK='hills',ROADDASH_RACE_SEED='25',ROADDASH_HILLS_DELIVERY='1',
               ROADDASH_HILLS_PERF='0',ROADDASH_GPU_PROFILE='0',ROADDASH_LOAD_PROFILE='1',
               ROADDASH_LOAD_JOBS='2',ROADDASH_SETTINGS=str(out/'settings.json'),
               ROADDASH_SAVE_DIR=str(out/'save'),ROADDASH_LOG_DIR=str(out/'logs'),
               ROADDASH_DHT='0',ROADDASH_UPNP='0',TMPDIR=str(out/'temp'))
    pins={str(attest):sha(attest),str(source):sha(source),str(binary):EXPECTED_BINARY,
          str(HERE/'PROTOCOL.md'):sha(HERE/'PROTOCOL.md'),str(Path(__file__).resolve()):sha(Path(__file__).resolve())}
    before=dict(command=command,pins=pins,source=expected,source_sha256=EXPECTED_SOURCE,
                binary_sha256=EXPECTED_BINARY,expected_captures=26,outer_wall_cap_seconds=600,
                original_native_frame_watchdog_exclusive=4590,
                env={key:value for key,value in env.items()if key.startswith('ROADDASH_')or key=='TMPDIR'},
                processes_before=processes(),asset_paths=len(before_assets),
                scope='Functional existing camera/fall survey under allowed concurrent CPU compilers; no FPS claim',
                started_utc=time.strftime('%Y-%m-%dT%H:%M:%SZ',time.gmtime()))
    write(out/'BEFORE.json',before)
    start=time.monotonic();timeout=False;signals=[]
    with(out/'stdout.log').open('w')as stdout,(out/'stderr.log').open('w')as stderr:
        child=subprocess.Popen(command,cwd=out,env=env,stdout=stdout,stderr=stderr,start_new_session=True)
        write(out/'PROCESS.json',dict(pid=child.pid,pgid=child.pid,command=command))
        try:code=child.wait(timeout=600)
        except subprocess.TimeoutExpired:
            timeout=True;signals.append('SIGTERM');os.killpg(child.pid,signal.SIGTERM)
            try:code=child.wait(timeout=10)
            except subprocess.TimeoutExpired:
                signals.append('SIGKILL');os.killpg(child.pid,signal.SIGKILL);code=child.wait(timeout=5)
    after_source={path:sha(ROOT/path)for path in expected};after_assets=assets()
    write(out/'ASSETS_AFTER.json',after_assets)
    source_mismatches=[path for path in expected if after_source[path]!=expected[path]]
    asset_mismatches=[path for path in before_assets.keys()|after_assets.keys()if before_assets.get(path)!=after_assets.get(path)]
    pin_mismatches=[path for path,digest in pins.items()if sha(Path(path))!=digest]
    images=[]
    for path in sorted((out/'screenshots').glob('*.png')):
        raw=path.read_bytes();assert raw[:8]==b'\x89PNG\r\n\x1a\n'
        images.append(dict(file=path.name,sha256=sha(path),width=struct.unpack_from('>I',raw,16)[0],height=struct.unpack_from('>I',raw,20)[0],decoded=False,visually_reviewed=False))
    try:os.killpg(child.pid,0);group_gone=False
    except ProcessLookupError:group_gone=True
    report_path=out/'screenshots/hills-revision.json'
    report=json.loads(report_path.read_text())if report_path.exists()else None
    result=dict(status='NATIVE_PASS_PENDING_VISUAL_REVIEW'if code==0 and not timeout and not source_mismatches and not asset_mismatches and not pin_mismatches and len(images)==26 else'FAILED',
                native_exit=code,timeout=timeout,signals=signals,process_group_gone=group_gone,
                wall_seconds=time.monotonic()-start,source_mismatches=source_mismatches,
                asset_mismatches=asset_mismatches,pin_mismatches=pin_mismatches,images=images,
                report=report,processes_after=processes(),
                limits=['No FPS/hardware/human-art claim','Images do not isolate420–480m fade or identify per-tree active LOD/GPU draw'])
    write(out/'AFTER.json',result)
    print(json.dumps({key:result[key]for key in ['status','native_exit','timeout','signals','process_group_gone','wall_seconds','source_mismatches','asset_mismatches','pin_mismatches']}),flush=True)
    return 0 if result['status']=='NATIVE_PASS_PENDING_VISUAL_REVIEW' else 1


if __name__=='__main__':raise SystemExit(main())
