#!/usr/bin/env python3
"""Issue26 isolated native receipts; explicit binary avoids shared-target replacement."""
import argparse
import hashlib
import json
import math
import os
from pathlib import Path
import re
import subprocess
import time


def timing_verified(report, route):
    proof = report.get('timing_proof') or {}
    start, finish = proof.get('start_frame'), proof.get('finish_frame')
    seconds, place = proof.get('finish_seconds'), proof.get('finish_place')
    official = proof.get('official_finish') or {}
    stamp = official.get('stamp') or {}
    return ((report.get('completed') is True or 0 in (report.get('finished_ids') or []))
            and report.get('timing_complete') is True
            and not report.get('synthetic_segment', False)
            and type(start) is int and type(finish) is int
            and 0 < start < finish < report.get('frames', 0) - 120
            and isinstance(seconds, (float, int)) and math.isfinite(seconds) and seconds > 0
            and type(place) is int and 1 <= place <= 15
            and proof.get('runout_complete') is True
            and proof.get('finish_retained') is True
            and proof.get('solid_after_finish') is True
            and proof.get('maximum_rescues') == 0
            and proof.get('route') == route
            and official.get('racer') == 0 and official.get('on_foot') is False
            and official.get('place') == place and official.get('elapsed_seconds') == seconds
            and type(stamp.get('epoch')) is int and stamp['epoch'] >= 0
            and type(stamp.get('tick')) is int and stamp['tick'] > 0
            and type(stamp.get('sequence')) is int and stamp['sequence'] > 0)

def authority_verified(report, requested):
    trace = report.get('authority_digest') or {}
    ticks = trace.get('ticks') or []
    first, last = trace.get('first_tick'), trace.get('last_tick')
    return (trace.get('version') == 1 and str(trace.get('algorithm', '')).startswith('FNV-1a64;')
            and trace.get('requested_ticks') == requested and trace.get('complete') is True
            and trace.get('truncated') is False and trace.get('simulation_stopped') is False
            and all(trace.get(key) == 0 for key in ('gaps', 'duplicate_keys', 'missing_ids_or_bodies', 'nonfinite_fields'))
            and trace.get('work_observed_ticks') == requested
            and bool(trace.get('field_coverage')) and bool(trace.get('exclusions'))
            and type(first) is int and type(last) is int and last - first + 1 == requested
            and len(ticks) == requested
            and all(tick.get('index') == index and tick.get('tick') == first + index
                    and type(tick.get('records')) is int and tick['records'] > 0
                    and re.fullmatch('[0-9a-f]{16}', str(tick.get('digest', '')))
                    for index, tick in enumerate(ticks)))


parser = argparse.ArgumentParser()
parser.add_argument('--binary', type=Path, required=True)
parser.add_argument('--case', choices=['race', 'recovery', 'baseline'], required=True)
parser.add_argument('--track', choices=['metro', 'hills', 'valley', 'city'], default='metro')
parser.add_argument('--route', type=int, choices=[0, 1], default=0)
parser.add_argument('--timing-lines', action='store_true', help='Require a real start, retained finish and solid stopped braking run-out')
parser.add_argument('--authority-ticks', type=int, help='Read-only fixed-tick comparison window, 180..36000; unteleported race only')
parser.add_argument('--frames', type=int, default=21600)
parser.add_argument('--segment', action='store_true', help='Synthetic final-segment planner diagnostic; not full-race completion')
parser.add_argument('--label', help='Distinct evidence folder; preserves earlier receipts')
parser.add_argument('--require-complete', action='store_true', help='Fail if the recorded race does not finish')
args = parser.parse_args()
if args.authority_ticks is not None and (not 180 <= args.authority_ticks <= 36000 or args.case != 'race' or args.segment or args.timing_lines):
    parser.error('--authority-ticks requires 180..36000 ticks and an unsegmented, non-timing race')
if args.segment and args.require_complete:
    parser.error('--segment is diagnostic traversal, not --require-complete full-race acceptance')
if args.segment and args.case != 'race':
    parser.error('--segment requires --case race')
if args.timing_lines and (args.segment or args.case != 'race'):
    parser.error('--timing-lines requires an unteleported race')
if args.route and args.track in ('valley', 'city'):
    parser.error('this course has no alternate route')
root = Path(__file__).resolve().parents[1]
folder = root / 'docs/testing/issue26-racer-ai' / (Path(args.label).name if args.label else 'native-' + args.case)
if folder.exists():
    parser.error(f'Evidence folder already exists; choose a unique --label: {folder}')
folder.mkdir(parents=True, exist_ok=False)
binary = args.binary.resolve()
env = dict(os.environ, ROADDASH_TRACK=args.track, ROADDASH_VEHICLE='dynamic',
           ROADDASH_AI_SURVEY_ROUTE=str(args.route), ROADDASH_AI_SURVEY_TIMING='1' if args.timing_lines else '0',
           ROADDASH_AI_SURVEY_SEGMENT='1' if args.segment else '0',
           ROADDASH_AI_SURVEY_FRAMES=str(args.frames), ROADDASH_DHT='0', ROADDASH_UPNP='0',
           ROADDASH_SAVE_DIR=str(folder/'save'), ROADDASH_SETTINGS=str(folder/'settings.json'),
           ROADDASH_LOG_DIR=str(folder/'performance'), ROADDASH_SMOKE_ROUTE='0')
env.pop('ROADDASH_AI_AUTHORITY_TICKS', None)
if args.authority_ticks is not None:
    env['ROADDASH_AI_AUTHORITY_TICKS'] = str(args.authority_ticks)
for key in ('ROADDASH_OFFLINE_BOOT', 'ROADDASH_OFFLINE_STATE', 'ROADDASH_ONLINE_BOOT'):
    env.pop(key, None)
flags = ['--racer-ai-survey'] if args.case == 'race' else ['--smoke-test']
if args.case == 'baseline':
    flags.append('--ragdoll-baseline')
start = time.time()
with (folder/'native.txt').open('w') as log:
    result = subprocess.run([str(binary), *flags], cwd=folder, env=env,
                            stdout=log, stderr=subprocess.STDOUT, timeout=1800 if args.case == 'race' else 1200)
log = (folder/'native.txt').read_text()
errors = bool(re.search(r'\bERROR\b|panicked at|Shader compilation error', log))
receipt_path = folder/'screenshots/racer-ai.json'
report = json.loads(receipt_path.read_text()) if args.case == 'race' and receipt_path.exists() else {}
# Earlier fixture binaries used Phase::Finished, which AI slot zero does not set.
# A real recorded slot-zero finish is authoritative even in those raw receipts.
completed = (report.get('completed', False) or 0 in report.get('finished_ids', [])) if args.case == 'race' else 'Render smoke test passed:' in log
segment_passed = report.get('segment_passed', False) if args.segment else None
survey_finished = bool(report) and (completed or segment_passed or report.get('frames', 0) >= args.frames)
authority_complete = authority_verified(report, args.authority_ticks) if args.authority_ticks is not None else None
if args.authority_ticks is not None:
    survey_finished = authority_complete
receipt = dict(authority_ticks=args.authority_ticks, authority_complete=authority_complete, survey_finished=survey_finished, recorded_frames=report.get('frames'), case=args.case, track=args.track, synthetic_segment=args.segment, segment_passed=segment_passed, binary_sha256=hashlib.sha256(binary.read_bytes()).hexdigest(),
               exit_code=result.returncode, render_errors=errors, completed=completed,
               requested_frames=args.frames if args.case == 'race' else None,
               route=args.route, timing_required=args.timing_lines, timing_complete=timing_verified(report, args.route),
               timing_proof=report.get('timing_proof'),
               recorded_finished_ids=report.get('finished_ids', []),
               elapsed_seconds=time.time()-start,
               limits='Functional scripted Linux receipt, not an isolated frame-time benchmark or human approval.')
(folder/'receipt.json').write_text(json.dumps(receipt, indent=2)+'\n')
print(json.dumps(receipt), flush=True)
required_result = segment_passed if args.segment else completed
if (args.case == 'race' and not survey_finished) or result.returncode or errors or (args.timing_lines and not receipt['timing_complete']) or ((args.segment or args.case != 'race' or args.require_complete) and not required_result):
    raise SystemExit(1)
