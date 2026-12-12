"""Run the original world observer against a frozen source/binary receipt."""
import argparse
import datetime
import json
import os
from pathlib import Path
import runpy
import shutil
import signal
import subprocess
import time

from PIL import Image

ROOT = Path(__file__).resolve().parents[4]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--receipt', type=Path, required=True)
    parser.add_argument('--tag', required=True)
    parser.add_argument('--stage', help='Exact original label; omitted means original full plan')
    args = parser.parse_args()
    if not args.tag or any(c not in 'abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789-_.' for c in args.tag):
        parser.error('tag must be a unique simple label')
    helpers = runpy.run_path(str(ROOT / 'docs/testing/epic01-completion/scripts/run_native14.py'), run_name='world_helpers')
    digest, snapshot = helpers['digest'], helpers['source_snapshot']
    receipt = json.loads(args.receipt.read_text())
    binary = Path(receipt['binary'])
    files, source = snapshot(ROOT)
    if source != receipt['source_manifest_sha256'] or digest(binary) != receipt['binary_sha256']:
        parser.error('frozen source/binary mismatch')
    out = ROOT / 'docs/testing/epic01-completion/world' / args.tag
    raw = ROOT / 'output/testing' / ('epic01-world-' + args.tag)
    out.mkdir(exist_ok=False)
    raw.mkdir(exist_ok=False)
    captures = raw / 'captures'
    overrides = dict(ROADDASH_ENCOUNTER_SURVEY='1', ROADDASH_ENCOUNTER_SURVEY_OUT=str(captures),
                     ROADDASH_TRACK='hills', ROADDASH_VEHICLE='dynamic', ROADDASH_RACE_SEED='25',
                     ROADDASH_QUALITY='high', ROADDASH_DHT='0', ROADDASH_UPNP='0',
                     ROADDASH_SAVE_DIR=str(raw / 'save'), ROADDASH_SETTINGS=str(raw / 'settings.json'),
                     ROADDASH_LOG_DIR=str(raw / 'performance'))
    if args.stage is not None:
        overrides['ROADDASH_ENCOUNTER_STAGE'] = args.stage
    env = {k: v for k, v in os.environ.items() if not k.startswith('ROADDASH_')}
    env.update(overrides)
    command = [str(binary), '--hills', '--smoke-test']
    record = dict(started_utc=datetime.datetime.now(datetime.timezone.utc).isoformat(),
                  binary=str(binary), binary_sha256_before=digest(binary), source_files=files,
                  source_manifest_sha256_before=source, command=command, overrides=overrides,
                  runner_sha256=digest(Path(__file__)), raw_folder=str(raw), selected_stage=args.stage,
                  full_plan_claim=args.stage is None, camera_assisted_not_ordinary_traversal=True,
                  performance_or_human_claim=False)
    child = None
    started = time.monotonic()

    def interrupted(number, _frame):
        record['wrapper_signal'] = number
        raise KeyboardInterrupt

    for sig in (signal.SIGINT, signal.SIGTERM, signal.SIGHUP):
        signal.signal(sig, interrupted)
    try:
        with (raw / 'native.txt').open('w') as log:
            child = subprocess.Popen(command, cwd=raw, env=env, stdout=log, stderr=subprocess.STDOUT, start_new_session=True)
            record['child_pid'] = child.pid
            print('WORLD_START', child.pid, args.stage or 'full-plan', flush=True)
            last = 0
            bound = 240 if args.stage is not None else 1800
            while child.poll() is None:
                elapsed = time.monotonic() - started
                if elapsed > bound:
                    raise subprocess.TimeoutExpired(command, bound)
                if elapsed - last >= 15:
                    last = elapsed
                    print('WORLD_PROGRESS', round(elapsed), len(list(captures.glob('*.png'))), flush=True)
                time.sleep(.25)
            record['native_exit_code'] = child.returncode
    except (KeyboardInterrupt, subprocess.TimeoutExpired) as error:
        record['interruption'] = type(error).__name__
        if child is not None and child.poll() is None:
            os.killpg(child.pid, signal.SIGKILL)
            child.wait()
            record.update(native_exit_code=child.returncode, owned_process_group_killed=True)
    finally:
        record['source_manifest_sha256_after'] = snapshot(ROOT)[1]
        record['binary_sha256_after'] = digest(binary)
        record['wall_seconds_functional_only'] = time.monotonic() - started
        text = (raw / 'native.txt').read_text(errors='replace')
        (out / 'native.txt').write_text(text)
        record['runtime_error_lines'] = [line for line in text.splitlines() if ' ERROR ' in line or 'panicked at' in line]
        record['raw_manifest'] = [dict(path=str(p), bytes=p.stat().st_size, sha256=digest(p)) for p in sorted(captures.glob('*')) if p.is_file()]
        (out / 'execution.json').write_text(json.dumps(record, indent=2) + '\n')
    report_path = captures / 'observer-report.json'
    report = json.loads(report_path.read_text()) if report_path.exists() else {}
    if report_path.exists() and report_path.stat().st_size < 10000000:
        shutil.copyfile(report_path, out / report_path.name)
    failures = []
    if record.get('native_exit_code') != 0 or record['runtime_error_lines'] or record.get('interruption'):
        failures.append('native_exit_or_runtime_error')
    if source != record['source_manifest_sha256_after'] or record['binary_sha256_before'] != record['binary_sha256_after']:
        failures.append('source_or_binary_changed')
    if args.stage is None:
        if report.get('full_plan_completed') is not True or report.get('observer_plan_completed') is not True or len(report.get('outcomes', [])) != 25:
            failures.append('original_full_plan_incomplete')
    else:
        outcomes = report.get('outcomes', [])
        if report.get('independent_stage_completed') is not True or report.get('full_plan_completed') is not False or report.get('observer_plan_completed') is not False or report.get('selected_scope') != 'independent_single_stage' or len(outcomes) != 1 or outcomes[0].get('label') != args.stage:
            failures.append('exact_original_stage_incomplete')
        if args.stage.startswith('mount-') and not (outcomes or [{}])[0].get('cycle', {}).get('observed_full_active_cycle'):
            failures.append('full_active_cycle_missing')
    acknowledgements = report.get('capture_acknowledgements', [])
    images = sorted(captures.glob('*.png'))
    if not acknowledgements or len(images) != len(acknowledgements) or any(not a.get('ready_through_ack') or a.get('acknowledgement') is None for a in acknowledgements):
        failures.append('capture_acknowledgements_incomplete')
    for path in images:
        with Image.open(path) as picture:
            picture.load()
            if picture.width <= 0 or picture.height <= 0:
                failures.append('invalid_image_dimensions')
    summary = dict(passed=not failures, failures=failures, selected_stage=args.stage,
                   full_plan_completed=report.get('full_plan_completed'), decoded_images=len(images),
                   human_or_performance_claim=False)
    (out / 'summary.json').write_text(json.dumps(summary, indent=2) + '\n')
    print(json.dumps(summary), flush=True)
    return 0 if summary['passed'] else 1


if __name__ == '__main__':
    raise SystemExit(main())
