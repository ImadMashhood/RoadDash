#!/usr/bin/env python3
"""Explicit byte-preserving private-source freshness step; never invokes Cargo."""
from pathlib import Path
import argparse,hashlib,json,os,time
p=argparse.ArgumentParser();p.add_argument('clone',type=Path);p.add_argument('--receipt',type=Path,required=True);a=p.parse_args();clone=a.clone.resolve();main=Path('/home/imad/Documents/ChatGPT/RoadRash').resolve()
if clone==main or main in clone.parents:raise SystemExit('refusing main source mtimes')
if a.receipt.exists():raise SystemExit('fresh unique receipt required')
paths={clone/'Cargo.toml',clone/'Cargo.lock'}
for tree in ['src','crates','vendor']:
 for candidate in (clone/tree).rglob('*'):
  if candidate.is_file() and (candidate.suffix=='.rs' or candidate.name in ['Cargo.toml','Cargo.lock']):paths.add(candidate)
before={}
for path in sorted(paths):
 relative=path.relative_to(clone)
 if path.is_symlink() or not path.resolve().is_relative_to(clone):raise SystemExit('source alias '+str(relative))
 original=main/relative
 if original.exists() and path.samefile(original):raise SystemExit('source hardlink '+str(relative))
 before[str(relative)]=hashlib.sha256(path.read_bytes()).hexdigest()
for path in paths:os.utime(path,None)
after={str(path.relative_to(clone)):hashlib.sha256(path.read_bytes()).hexdigest() for path in sorted(paths)}
if before!=after:raise SystemExit('unexpected byte change during timestamp refresh')
a.receipt.parent.mkdir(parents=True,exist_ok=True);a.receipt.write_text(json.dumps({'scope':'private Rust/Cargo mtimes only; no Cargo/native/main source writes','clone':str(clone),'files':before,'files_count':len(before),'all_bytes_preserved':True,'source_digest_sha256':hashlib.sha256(json.dumps(before,sort_keys=True).encode()).hexdigest(),'refreshed_unix':time.time()},indent=2)+'\n');print('Private source/Cargo mtimes refreshed; bytes unchanged; Cargo NOT invoked')
