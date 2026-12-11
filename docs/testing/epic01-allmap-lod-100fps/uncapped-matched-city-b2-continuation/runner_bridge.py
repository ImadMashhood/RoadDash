#!/usr/bin/env python3
"""Read-only diagnostic bridge; calls existing runner, never changes contaminant decisions."""
import json,sys,time
from pathlib import Path
ROOT=Path(__file__).resolve().parents[4]
sys.path.insert(0,str(ROOT/'tools'))
import run_performance_profiles as runner
original=runner.processes
def observed_processes(exclude=()):
    found=original(exclude)
    if found:
        with (Path(__file__).resolve().parent/'CONTAMINANT_OBSERVATIONS.jsonl').open('a')as stream:
            stream.write(json.dumps(dict(timestamp=time.time(),exclude=list(exclude),result=found))+'\n')
    return found
runner.processes=observed_processes
runner.main()
