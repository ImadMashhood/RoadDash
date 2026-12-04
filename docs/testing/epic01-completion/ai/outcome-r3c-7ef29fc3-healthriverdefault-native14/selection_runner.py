#!/usr/bin/env python3
"""One explicitly selected original case using the unchanged revision3 validator.
Each case retains the original timeout, isolation, cleanup and evidence rules.
"""
import hashlib
import importlib.util
from pathlib import Path
import sys
import json
import shutil

canonical=Path(__file__).with_name('run_native14.py')
expected='24083422f0b876a6b4e75dd0d8e69cb670afa6286232ee580d3472dfc669362b'
assert hashlib.sha256(canonical.read_bytes()).hexdigest()==expected, 'canonical validator changed'
assert len(sys.argv)>2 and sys.argv[1]=='--case-key', 'explicit --case-key required'
key=sys.argv[2]
spec=importlib.util.spec_from_file_location('native14_original_revision3',canonical)
runner=importlib.util.module_from_spec(spec);spec.loader.exec_module(runner)
selected=[case for case in runner.PLAN if case['key']==key]
assert len(selected)==1, 'case must be one of the original fourteen'
runner.PLAN=selected
sys.argv=[str(canonical)]+sys.argv[3:]
root=Path(sys.argv[sys.argv.index('--root')+1]) if '--root' in sys.argv else runner.DEFAULT_ROOT
tag=sys.argv[sys.argv.index('--tag')+1]
source_bytes=Path(__file__).read_bytes()
result=runner.main()
out=root/'docs/testing/epic01-completion/ai'/(tag+'-native14')
manifest_path=out/'provenance.json'
if manifest_path.exists():
    manifest=json.loads(manifest_path.read_text())
    shutil.copyfile(manifest_path,out/'provenance-canonical.json')
    (out/'selection_runner.py').write_bytes(source_bytes)
    manifest['canonical_terminal_status']=manifest['status']
    if result==0: manifest['status']='selected_original_case_passed'
    manifest['selection_wrapper']={'key':key,'selected_count':1,'original_count':14,'canonical_runner_sha256':expected,'script':'selection_runner.py','script_sha256':hashlib.sha256(source_bytes).hexdigest(),'canonical_exit_code':result,'limits':'Only this original case selected; all original validators/timeouts/cleanup unchanged. This is not a fourteen-case aggregate.'}
    manifest_path.write_text(json.dumps(manifest,indent=2)+'\n')
sys.exit(result)
