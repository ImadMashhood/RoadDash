"""Observe an existing Hills race and capture only its exact X11 client window.
No game launch, input, focus, desktop capture, source mutation or automatic retry.
"""
import argparse, datetime, hashlib, json, os, re, subprocess, sys, time
from pathlib import Path

def utc(): return datetime.datetime.now(datetime.timezone.utc).isoformat()
def digest(path): return hashlib.sha256(path.read_bytes()).hexdigest()
def game_windows(pid):
    result = subprocess.run(['wmctrl','-lpG'],capture_output=True,text=True,timeout=5)
    windows=[]
    for line in result.stdout.splitlines():
        row=line.split(None,8)
        if len(row)>=8 and row[2].isdigit() and int(row[2])==pid:
            windows.append(dict(id=row[0],pid=pid,x=int(row[3]),y=int(row[4]),
                                width=int(row[5]),height=int(row[6]),title=row[8]if len(row)>8 else''))
    return windows

def latest_complete_row(path):
    with path.open('rb')as file:
        file.seek(max(0,path.stat().st_size-131072))
        lines=file.read().splitlines()
    for line in reversed(lines):
        try: return json.loads(line)
        except (json.JSONDecodeError,UnicodeDecodeError): pass
    return None

p=argparse.ArgumentParser(description=__doc__)
p.add_argument('--raw-folder',type=Path,required=True)
p.add_argument('--binary',type=Path,required=True)
p.add_argument('--sha256',required=True)
p.add_argument('--out',type=Path,required=True)
p.add_argument('--timeout',type=float,default=900.)
p.add_argument('--execute',action='store_true')
a=p.parse_args()
plan=dict(target_progress_m=[400.,550.],eligible_window_m=[400.,650.],
          method='ImageMagick import -window EXACT_PID_MATCHED_X11_CLIENT_ID',
          telemetry='existing flushed performance-PID.jsonl, 1-second publication, no extra game telemetry',
          limitations='No civilian Traffic IDs/poses exist in these perf rows. Captures need visual review; no mesh-count/vehicle-identity or signed-speed inference. Capture timing is bracketed, not frame-exact; not performance evidence.')
if not a.execute:
    print(json.dumps(dict(preparation_only=True,raw_folder=str(a.raw_folder),out=str(a.out),plan=plan),indent=2));sys.exit(0)
binary=a.binary.resolve()
if digest(binary)!=a.sha256: p.error('binary hash mismatch')
identity=(binary.stat().st_ino,binary.stat().st_size,binary.stat().st_mtime_ns)
a.out.mkdir(parents=True,exist_ok=False)
record=dict(started_utc=utc(),binary=str(binary),binary_sha256=a.sha256,
            script_sha256=digest(Path(__file__)),raw_folder=str(a.raw_folder.resolve()),
            display=os.environ.get('DISPLAY'),plan=plan,captures=[],status='waiting',
            manual_visual_review='pending; does not establish visible vehicle identities or motion by itself')
receipt=a.out/'capture-receipt.json'
def save(): receipt.write_text(json.dumps(record,indent=2)+'\n')
save();deadline=time.monotonic()+a.timeout
stream=None;perf=None;pid=None;position=0;last_row=None
try:
    while time.monotonic()<deadline and len(record['captures'])<2:
        if perf is None:
            matches=list((a.raw_folder/'performance').glob('performance-*.jsonl'))
            if not matches: time.sleep(.1);continue
            if len(matches)!=1: raise RuntimeError('ambiguous native performance PID; refusing another window')
            perf=matches[0];pid=int(re.fullmatch(r'performance-(\d+)\.jsonl',perf.name)[1])
            if not os.path.samefile(Path('/proc')/str(pid)/'exe',binary):
                raise RuntimeError('performance PID does not execute the expected immutable binary')
            record.update(performance_file=str(perf.resolve()),native_pid=pid,
                          proc_exe=os.readlink(Path('/proc')/str(pid)/'exe'))
            stream=perf.open();save()
        position=stream.tell();line=stream.readline()
        if not line or not line.endswith('\n'):
            stream.seek(position)
            if not (Path('/proc')/str(pid)).exists(): record['status']='native_exited_before_two_captures';break
            time.sleep(.1);continue
        row=json.loads(line);last_row=row
        progress=row.get('player_progress_m')
        if row.get('player_route')!=0 or row.get('racing')is not True or not isinstance(progress,(int,float)): continue
        player=next((item for item in row.get('rider_pace',[])if item.get('id')==0),None)
        if player is None or player.get('recovery_stage')!='Riding' or player.get('wasted')is not None: continue
        if progress>650.: record['status']='opening_window_passed_before_two_captures';break
        newest=latest_complete_row(perf)
        if newest is None or newest.get('elapsed_s')!=row.get('elapsed_s'):
            continue  # Never capture against historical rows when attaching late.
        target=plan['target_progress_m'][len(record['captures'])]
        if progress<target or progress<400.: continue
        # Separate captures must use separately published telemetry observations.
        if record['captures'] and row.get('elapsed_s')==record['captures'][-1]['before_telemetry'].get('elapsed_s'):continue
        windows=game_windows(pid)
        if not windows: continue
        window=max(windows,key=lambda item:item['width']*item['height'])
        props=subprocess.run(['xprop','-id',window['id'],'_NET_WM_PID','WM_NAME','WM_CLASS'],capture_output=True,text=True,timeout=5)
        match=re.search(r'_NET_WM_PID\(CARDINAL\)\s*=\s*(\d+)',props.stdout)
        if not match or int(match[1])!=pid: raise RuntimeError('window PID verification failed')
        if identity!=(binary.stat().st_ino,binary.stat().st_size,binary.stat().st_mtime_ns): raise RuntimeError('frozen binary changed')
        shot=a.out/f'opening-{len(record["captures"])+1}.png'
        before=utc();started=time.monotonic()
        capture=subprocess.run(['import','-window',window['id'],str(shot)],capture_output=True,text=True,timeout=15)
        after=utc();new_row=latest_complete_row(perf)
        entry=dict(target_progress_m=target,window=window,xprop=props.stdout,
                   before_utc=before,after_utc=after,capture_wall_seconds=time.monotonic()-started,
                   before_telemetry=row,after_telemetry=new_row,
                   telemetry_file_mtime_ns=perf.stat().st_mtime_ns,
                   telemetry_timestamp_limit='Latest published row only; one-second publication is not frame synchronization',
                   source_line_offset=position,source_line_sha256=hashlib.sha256(line.encode()).hexdigest(),
                   capture_command=['import','-window',window['id'],str(shot)],returncode=capture.returncode,
                   stderr=capture.stderr,filename=shot.name)
        if capture.returncode or not shot.is_file()or shot.stat().st_size==0:
            record['failed_capture']=entry;raise RuntimeError('window capture failed; no desktop fallback')
        entry.update(png_sha256=digest(shot),png_bytes=shot.stat().st_size)
        record['captures'].append(entry);record['status']='two_captures_pending_visual_review'if len(record['captures'])==2 else'one_capture';save()
    else:
        if len(record['captures'])<2:record['status']='monitor_timeout'
except Exception as error:
    record.update(status='capture_error',error=repr(error))
finally:
    if stream:stream.close()
    record.update(finished_utc=utc(),last_observed_telemetry=last_row,
                  two_captures_obtained=len(record['captures'])==2)
    save()
print(json.dumps({key:record[key]for key in('status','two_captures_obtained','native_pid')if key in record},indent=2))
sys.exit(0 if len(record['captures'])==2 else 1)
