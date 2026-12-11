#!/usr/bin/env python3
"""Prepare an isolated checkout only. Never builds/runs or writes main."""
from pathlib import Path
import argparse, shutil
p=argparse.ArgumentParser();p.add_argument('--checkout',type=Path,required=True);a=p.parse_args()
o=Path(__file__).resolve().parent;d=a.checkout.resolve();main=Path('/home/imad/Documents/ChatGPT/RoadRash').resolve()
if d==main or not(d/'Cargo.toml').is_file():p.error('existing private checkout required; main forbidden')
files=['crates/rr_core/src/escape.rs','crates/rr_core/src/escape/oriented.rs','src/game/driving.rs','src/game/oriented_escape.rs']
for f in files+["src/verge_acceptance.rs"]:
 if (d/f).resolve()==(main/f).resolve():p.error('live main-linked source forbidden')
if (d/'src/verge_acceptance').resolve()==(main/'src/verge_acceptance').resolve():p.error('live main-linked test directory forbidden')
for f in files:shutil.copy2(o/'candidate'/f,d/f)
with(d/'crates/rr_core/src/escape.rs').open('a')as out:out.write('\n'+(o/'verification_helper.rs').read_text())
target=d/'src/verge_acceptance/feedback_physical_private.rs';target.parent.mkdir(exist_ok=True);shutil.copy2(o/'physical_feedback_private.rs',target)
p=d/'src/verge_acceptance.rs';s=p.read_text();s+='\n#[cfg(test)]\n#[path = "verge_acceptance/feedback_physical_private.rs"]\nmod feedback_physical_private;\n';p.write_text(s)
print('Prepared isolated production delta and temporary verification-only overlay; no Cargo/native executed.')
