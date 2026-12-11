#!/usr/bin/env python3
"""Prepare or exec the ORIGINAL frozen Metro1 timing/recovery helper. No native by default."""
import argparse
import datetime
import hashlib
import json
import os
from pathlib import Path
import re
import runpy
import sys

FROZEN = Path('/home/imad/Documents/ChatGPT/RoadRash/output/testing/epic01-native-source-c8010d9b')
SOURCE = 'c8010d9b0e06517afce1d8d962d2f6f3990929e06089236ee02f284ffafbb557'
BINARY_SHA = 'd49faff1e5c7c28030165cd0ee9d4c7f9cfb5a049f68a927732ecd67595daf65'
HELPER_SHA = 'f1a17fe6bea70b138f5609b2595b66f302ec648089a3f627c37140c9fcf71489'
AI_RUNNER_SHA = '5a2a7dee4b9ae057ca91845b49e2f50433cec2e73ff718837cd78125eea882b2'
HELPER = FROZEN/'docs/testing/epic01-completion/scripts/run_recovery_acceptance.py'
ATTESTATION = FROZEN/'docs/testing/epic01-completion/completion-corrections-standing-skin-local-binary.json'
BUILD = FROZEN/'docs/testing/epic01-completion/completion-corrections-attempt13-phase2/checks.json'
BINARY = FROZEN/'road-dash'

def sha(path):
    with path.open('rb') as stream:
        return hashlib.file_digest(stream, 'sha256').hexdigest()

def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('--tag', default='current-c801-metro1-timing-attempt01')
    p.add_argument('--execute', action='store_true', help='Only after Root grants an exclusive native window.')
    a = p.parse_args()
    if re.fullmatch(r'[A-Za-z0-9][A-Za-z0-9_.-]*', a.tag) is None:
        p.error('tag must be a simple unique component')
    if sha(HELPER) != HELPER_SHA or sha(FROZEN/'tools/run_racer_ai_checks.py') != AI_RUNNER_SHA:
        p.error('frozen original runner/helper mutated')
    attestation = json.loads(ATTESTATION.read_text())
    build = json.loads(BUILD.read_text())
    # Import definitions only, without calling main or launching a native process.
    original = runpy.run_path(str(HELPER), run_name='frozen_recovery_preflight')
    files, source = original['source_snapshot']()
    canonical = hashlib.sha256(json.dumps(build['source_files'], sort_keys=True).encode()).hexdigest()
    if (source != SOURCE or files != build['source_files'] or canonical != SOURCE
            or build['source_manifest_sha256'] != SOURCE
            or attestation['source_manifest_sha256'] != SOURCE
            or attestation['binary_sha256'] != BINARY_SHA or sha(BINARY) != BINARY_SHA):
        p.error('source/build/attestation/binary fence mismatch; nothing launched')
    label = 'epic01-' + a.tag + '-metro-route1-timing'
    output = FROZEN/'docs/testing/epic01-completion/recovery-native'/label
    raw = FROZEN/'docs/testing/issue26-racer-ai'/label
    coordinator = Path(__file__).resolve().parent/(a.tag+'-execution')
    if output.exists() or raw.exists() or coordinator.exists():
        p.error('unique outputs required; no overwrite/retry')
    command = [sys.executable, str(HELPER), '--mode', 'metro1', '--track', 'metro',
               '--tag', a.tag, '--attestation', str(ATTESTATION),
               '--source-receipt', str(BUILD), '--binary', str(BINARY), '--execute']
    plan = {'preparation_only': not a.execute, 'source_sha256': source,
            'source_file_count': len(files), 'binary_sha256': BINARY_SHA,
            'helper_sha256': HELPER_SHA, 'original_ai_runner_sha256': AI_RUNNER_SHA,
            'attestation_sha256': sha(ATTESTATION), 'build_receipt_sha256': sha(BUILD),
            'coordinator_sha256': sha(Path(__file__).resolve()), 'command': command,
            'original_native_validation': ['race', 'metro', 'route1', '36000frames',
                                            'timing-lines', 'require-complete'],
            'synthetic_segment_or_authority_window': False,
            'environment': 'All inherited ROADDASH_* removed; original helper sets Dynamic/seed25/offline/terminal-only captures and isolated state. Production quality/executor/cache defaults unset.',
            'original_child_timeout_seconds': 1800, 'original_helper_outer_timeout_seconds': 1850,
            'process_ownership': 'exec replaces this coordinator with the pinned original helper; no extra surviving coordinator. Helper owns its fresh process group, records PID and performs TERM10s then KILL/reap10s on timeout/interruption. No process-name matching.',
            'raw_folder': str(raw), 'final_receipt': str(output/'execution.json'),
            'coordinator_preflight_folder': str(coordinator),
            'no_runtime_assertions_or_threshold_changes': True,
            'performance_human_or_closure_claim': False,
            'scope': 'One original unteleported Metro route1 timing/flow/recovery case. Route0/other branches, human balance and matched costs remain independent.'}
    print(json.dumps(plan, indent=2), flush=True)
    if not a.execute:
        return 0
    coordinator.mkdir(parents=True, exist_ok=False)
    plan['started_utc'] = datetime.datetime.now(datetime.timezone.utc).isoformat()
    plan['exec_pid'] = os.getpid()
    plan['status'] = 'handed_to_original_helper; final outcome only in final_receipt'
    (coordinator/'preflight.json').write_text(json.dumps(plan, indent=2)+'\n')
    clean = {k: v for k, v in os.environ.items() if not k.startswith('ROADDASH_')}
    os.chdir(FROZEN)
    os.execve(sys.executable, command, clean)
    return 1

if __name__ == '__main__':
    raise SystemExit(main())
