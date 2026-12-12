#!/usr/bin/env python3
"""Execute an unmodified original runner while journaling only owned PID metadata."""
import json, os, runpy, subprocess, sys
from pathlib import Path

journal=Path(sys.argv[1]);script=Path(sys.argv[2]);arguments=sys.argv[3:]
OriginalPopen=subprocess.Popen

def identity(pid):
    try:
        tail=Path(f'/proc/{pid}/stat').read_text().rsplit(')',1)[1].split()
        return dict(pid=pid,ppid=int(tail[1]),pgid=int(tail[2]),sid=int(tail[3]),start_ticks=int(tail[19]),uid=Path(f'/proc/{pid}').stat().st_uid)
    except (FileNotFoundError,ProcessLookupError):
        return dict(pid=pid,already_exited=True)

class OwnedPopen(OriginalPopen):
    def __init__(self,*args,**kwargs):
        super().__init__(*args,**kwargs)
        # No argv/environment: native guest arguments contain the private code.
        with journal.open('a') as stream:
            stream.write(json.dumps(identity(self.pid),sort_keys=True)+'\n')

subprocess.Popen=OwnedPopen
sys.argv=[str(script),*arguments]
runpy.run_path(str(script),run_name='__main__')
