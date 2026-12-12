"""Run one original-animal hit/near 60/120 case against an explicitly frozen release."""
import argparse
import datetime
import hashlib
import json
import math
import os
from pathlib import Path
import runpy
import signal
import subprocess
import time

from PIL import Image

ROOT = Path(__file__).resolve().parents[4]


def digest(path):
    h = hashlib.sha256()
    with path.open('rb') as stream:
        for block in iter(lambda: stream.read(1048576), b''):
            h.update(block)
    return h.hexdigest()


def legal_study_failures(report):
    """Independent opt-in protocol checks; original outcome checks still run."""
    failures = []
    study = report.get('extra_real_input_variant') or {}
    if (report.get('verifier') != 'extra-real-input-cow-yield-diagnostic/v1'
            or report.get('original_e_only_16_case_protocol') is not False
            or study.get('protocol') != 'extra-real-input-cow-yield-diagnostic/v1'):
        failures.append('requested extra-real-input protocol missing/mismatched')
    if (study.get('completed') is not True or study.get('stage') != 'Done'
            or study.get('owned_keys_requested_OFF') is not True):
        failures.append('requested legal-yield study incomplete or keys not OFF')
    if (study.get('declared_reverse_m') != 2.5
            or study.get('transition_overflow_count') != 0):
        failures.append('legal-yield profile/evidence bounds mismatch')
    return failures


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--receipt', type=Path, required=True)
    parser.add_argument('--species', choices=['mount', 'cow'], required=True)
    parser.add_argument('--baseline', action='store_true')
    parser.add_argument('--mode', choices=['hit', 'near'], default='hit')
    parser.add_argument('--speed', type=int, choices=[60, 120], default=60)
    parser.add_argument('--tag', required=True)
    parser.add_argument('--legal-yield-study', action='store_true',
                        help='Explicit extra S2.5m/W/OFF Cow-hit diagnostic; not original E-only matrix coverage')
    parser.add_argument('--cow-motion-study', action='store_true',
                        help='Read-only actual Cow gait census in an original Cow near case; original verdict unchanged')
    parser.add_argument('--cow-gait-view', action='store_true',
                        help='Supplementary close-camera Cow near census; NOT original16-case refresh')
    parser.add_argument('--respawn-diagnostics', action='store_true',
                        help='Read-only selected NPC standing-blocker/contact observations in a hit case')
    parser.add_argument('--fall-render-witness', action='store_true',
                        help='Bounded read-only public RenderApp/main-world mounted-hit diagnostic; no capture delay')
    args = parser.parse_args()
    if args.fall_render_witness and (args.species != 'mount' or args.mode != 'hit'):
        parser.error('--fall-render-witness requires --species mount --mode hit')
    if args.respawn_diagnostics and args.mode != 'hit':
        parser.error('--respawn-diagnostics requires --mode hit')
    if args.cow_gait_view and (args.species != 'cow' or args.mode != 'near'):
        parser.error('--cow-gait-view requires --species cow --mode near')
    if args.cow_motion_study and (args.species != 'cow' or args.mode != 'near'):
        parser.error('--cow-motion-study is valid only with --species cow --mode near')
    if args.legal_yield_study and (args.species != 'cow' or args.mode != 'hit'):
        parser.error('--legal-yield-study is valid only with --species cow --mode hit')
    if not args.tag or any(c not in 'abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789-_.' for c in args.tag):
        parser.error('tag must be a simple unique label')
    receipt = json.loads(args.receipt.read_text())
    binary = Path(receipt['binary'])
    helpers = runpy.run_path(str(ROOT / 'docs/testing/epic01-completion/scripts/run_native14.py'), run_name='animal_source_import')
    files, source = helpers['source_snapshot'](ROOT)
    assert source == receipt['source_manifest_sha256']
    assert digest(binary) == receipt['binary_sha256']
    out = ROOT / 'docs/testing/epic01-completion/animal-contact-pilot' / args.tag
    raw = ROOT / 'output/testing' / ('epic01-animal-' + args.tag)
    out.mkdir(exist_ok=False)
    raw.parent.mkdir(parents=True, exist_ok=True)
    raw.mkdir(exist_ok=False)
    captures = raw / 'captures'  # The game creates this fresh directory.
    case = 'animal-' + args.species + '-' + args.mode + str(args.speed)
    overrides = {
        'ROADDASH_NATIVE_ACCEPTANCE': case, 'ROADDASH_ANIMAL_OUT': str(captures),
        'ROADDASH_TRACK': 'hills', 'ROADDASH_VEHICLE': 'dynamic',
        'ROADDASH_RACE_SEED': '25', 'ROADDASH_QUALITY': 'high',
        'ROADDASH_DHT': '0', 'ROADDASH_UPNP': '0',
        'ROADDASH_SAVE_DIR': str(raw / 'save'),
        'ROADDASH_SETTINGS': str(raw / 'settings.json'),
        'ROADDASH_LOG_DIR': str(raw / 'performance'),
    }
    if args.respawn_diagnostics:
        overrides['ROADDASH_CAPTURE_RECOVERY_CONTACTS'] = '1'
    if args.legal_yield_study:
        overrides['ROADDASH_ANIMAL_YIELD_STUDY'] = '1'
    if args.cow_gait_view:
        overrides['ROADDASH_ANIMAL_COW_GAIT_VIEW'] = '1'
    if args.cow_motion_study:
        overrides['ROADDASH_ANIMAL_COW_MOTION'] = '1'
    if args.fall_render_witness:
        overrides['ROADDASH_MOUNT_FALL_RENDER_WITNESS'] = '1'
    env = {k: v for k, v in os.environ.items() if not k.startswith('ROADDASH_')}
    env.update(overrides)
    command = [str(binary), '--hills', '--smoke-test']
    if args.baseline:
        command.append('--ragdoll-baseline')
    record = {
        'started_utc': datetime.datetime.now(datetime.timezone.utc).isoformat(),
        'case': case, 'baseline': args.baseline, 'command': command,
        'binary': str(binary), 'binary_sha256_before': digest(binary),
        'source_manifest_sha256_before': source, 'source_files': files,
        'runner_sha256': digest(Path(__file__)), 'overrides': overrides,
        'measurement_wall_limit_seconds': 180, 'external_cleanup_bound_seconds': 200,
        'coverage': ('one extra-real-input Cow-hit diagnostic, outside original E-only16-case protocol'
                     if args.legal_yield_study else 'supplementary close-camera Cow gait view, not original16-case refresh'
                     if args.cow_gait_view else 'one original actor case from the16-case matrix; not aggregate completion'),
        'legal_yield_study': args.legal_yield_study,
        'respawn_diagnostics_requested': args.respawn_diagnostics,
        'cow_motion_study_requested': args.cow_motion_study,
        'read_only_fall_render_witness_requested': args.fall_render_witness,
        'diagnostic_run_is_not_bitwise_D0_replay': args.fall_render_witness,
        'supplementary_close_gait_view': args.cow_gait_view,
        'original_16_case_protocol': not args.cow_gait_view and not args.legal_yield_study,
        'cow_motion_original_verdict_preserved': True,
        'mode': args.mode, 'speed_kmh': args.speed,
        'human_or_performance_claim': False, 'raw_folder': str(raw),
    }
    child = None
    start = time.monotonic()
    last = 0

    def interrupted(number, _frame):
        record['wrapper_signal'] = number
        raise KeyboardInterrupt

    signal.signal(signal.SIGTERM, interrupted)
    signal.signal(signal.SIGINT, interrupted)
    try:
        with (raw / 'native.txt').open('w') as log:
            child = subprocess.Popen(command, cwd=raw, env=env, stdout=log,
                                     stderr=subprocess.STDOUT, start_new_session=True)
            record['child_pid'] = child.pid
            print('ANIMAL_START', case, args.baseline, child.pid, flush=True)
            while child.poll() is None:
                elapsed = time.monotonic() - start
                if elapsed > 200:
                    raise subprocess.TimeoutExpired(command, 200)
                if elapsed - last >= 15:
                    last = elapsed
                    print('ANIMAL_PROGRESS', round(elapsed), 'captures', len(list(captures.glob('*.png'))), flush=True)
                time.sleep(.25)
            record['native_exit_code'] = child.returncode
    except (KeyboardInterrupt, subprocess.TimeoutExpired) as error:
        record['interruption'] = type(error).__name__
        if child is not None and child.poll() is None:
            os.killpg(child.pid, signal.SIGKILL)
            child.wait()
            record['owned_process_group_killed'] = True
            record['native_exit_code'] = child.returncode
    finally:
        record['wall_seconds_functional_only'] = time.monotonic() - start
        record['source_manifest_sha256_after'] = helpers['source_snapshot'](ROOT)[1]
        record['binary_sha256_after'] = digest(binary)
        record['finished_utc'] = datetime.datetime.now(datetime.timezone.utc).isoformat()
        native = raw / 'native.txt'
        if native.exists():
            text = native.read_text(errors='replace')
            (out / 'native.txt').write_text(text)
            record['runtime_error_lines'] = [line for line in text.splitlines() if ' ERROR ' in line or 'panicked at' in line]
        record['raw_manifest'] = [{'path': str(p), 'bytes': p.stat().st_size, 'sha256': digest(p)}
                                  for p in sorted(captures.glob('*')) if p.is_file()]
        (out / 'execution.json').write_text(json.dumps(record, indent=2) + '\n')

    failures = []
    report_path = captures / 'animal-native-pilot.json'
    report = {}
    if report_path.exists():
        try:
            report = json.loads(report_path.read_text())
        except (OSError, json.JSONDecodeError) as error:
            failures.append('native report could not be decoded: ' + str(error))
    if report:
        (out / report_path.name).write_text(json.dumps(report, indent=2) + '\n')
    if record.get('native_exit_code') != 0:
        failures.append('native exit is not zero')
    if not report or report.get('case') != case or not report.get('native_case_completed'):
        failures.append('requested original native case incomplete')
    if args.legal_yield_study:
        failures.extend(legal_study_failures(report))
    elif report.get('extra_real_input_variant'):
        failures.append('unrequested extra-real-input variant')
    common_fields = ['finite', 'acknowledged_pngs_nonempty_on_disk']
    hit_fields = ['observed_contact_and_separation', 'independent_contact_outcome',
                  'independent_cleanup_outcome', 'independent_recovery_outcome',
                  'separate_physical_batches', 'original_part_entities_retired',
                  'restored_root_and_child_colliders_valid', 'rider_fell', 'rider_recovered']
    for field in common_fields + (hit_fields if args.mode == 'hit' else []):
        if report.get(field) is not True:
            failures.append(field)
    if report.get('requested_mode') != args.mode or not math.isclose(report.get('requested_speed_kmh', 0), args.speed, abs_tol=.001):
        failures.append('requested mode/speed receipt mismatch')
    if args.speed == 120 and report.get('actual_speed_and_carry_recorded') is not True:
        failures.append('actual120 speed/carry evidence missing')
    if args.mode == 'near':
        near = report.get('near_pass') or {}
        for field in ['completed', 'was_fully_behind', 'target_unchanged', 'rider_no_fall_no_rescue', 'closest_view_requested']:
            if near.get(field) is not True:
                failures.append('near_' + field)
        if not isinstance(near.get('minimum_interval_clearance_lower_m'), (float, int)) or near['minimum_interval_clearance_lower_m'] <= 0:
            failures.append('near_full_geometry_positive_clearance')
        for field in ['fully_ahead_tick', 'brake_press_tick', 'brake_release_tick', 'actual_brake_tick', 'actual_stopped_tick']:
            if type(near.get(field)) is not int:
                failures.append('near_' + field)
        if report.get('rider_fell') is not False:
            failures.append('near_rider_fell')
        if any(report.get(field) is not None for field in ['real_pair_observed', 'animal_knockdown', 'natural_restoration']):
            failures.append('near_selected_contact_or_lifecycle_transition')
    setup = report.get('setup') or {}
    expected_name = 'Hills mounted cowboy 5' if args.species == 'mount' else 'Hills crossing cattle herd 0 member 12'
    if (setup.get('source_name') != expected_name or setup.get('baseline') is not args.baseline
            or setup.get('original_crossing_cow_roots') != 40 or setup.get('original_mounted_roots') != 11):
        failures.append('original actor/rig/roster integrity')
    expected_cowboy = (11 if args.baseline else 16) if args.species == 'mount' else 0
    if report.get('expected_animal_physical_parts') != 10 or report.get('expected_cowboy_physical_parts') != expected_cowboy:
        failures.append('physical batch expectations')
    if report.get('errors') or report.get('foreign_contacts') or record.get('runtime_error_lines'):
        failures.append('runtime errors or foreign interference')
    if args.mode == 'hit':
        for field in ['real_pair_observed', 'animal_knockdown', 'natural_restoration']:
            if type(report.get(field)) is not int:
                failures.append(field + ' missing real fixed tick')
    captures_report = report.get('captures') or []
    expected_labels = ({'pre-contact', 'separated-physical-bodies', 'natural-animal-restoration', 'rider-recovered'}
                       if args.mode == 'hit' else {'pre-pass', 'closest-pass', 'clear-pass', 'braked-and-stopped-after-pass'})
    if {c.get('label') for c in captures_report} != expected_labels:
        failures.append('four distinct expected capture stages')
    decoded = []
    for capture in captures_report:
        path = Path(capture['file'])
        try:
            with Image.open(path) as picture:
                picture.load()
                size = list(picture.size)
            assert size == [capture['width'], capture['height']]
            assert all(v > 0 and math.isfinite(v) for v in size)
            assert capture['ready_through_ack'] is True and capture['dimensions_match'] is True
            decoded.append({'path': str(path), 'size': size, 'sha256': digest(path)})
        except (OSError, AssertionError, KeyError) as error:
            failures.append('PNG invalid: ' + str(error))
    if record['source_manifest_sha256_before'] != record['source_manifest_sha256_after'] or record['binary_sha256_before'] != record['binary_sha256_after']:
        failures.append('source/binary changed during native run')
    # The optional census has its own explicit status. It neither promotes nor
    # fails the original40s near-case contact/clearance/readiness verdict.
    motion = report.get('actual_cow_motion') or {}
    motion_schema = motion.get('schema') == 'actual-standing-cow-driver-motion/v1'
    motion_outcome = bool(args.cow_motion_study and motion_schema
                          and motion.get('two_periods_observed_ready') is True
                          and not motion.get('errors'))
    summary = {'case': case, 'baseline': args.baseline, 'passed': not failures,
               'legal_yield_study': args.legal_yield_study,
               'respawn_diagnostics_requested': args.respawn_diagnostics,
               'original_pilot_passed': not failures,
               'supplementary_close_gait_view': {
                   'requested': args.cow_gait_view,
                   'native_report_present': bool(report.get('supplementary_cow_gait')),
                   'completion': 'unverified; requires separate identity, phase, PNG decoding and visual review',
                   'human_approval': False},
               'cow_motion_study': {
                   'requested': args.cow_motion_study, 'report_present': bool(motion),
                   'schema_valid': motion_schema, 'two_ready_periods_observed': motion_outcome,
                   'rows_count': motion.get('rows_count'), 'errors': motion.get('errors'),
                   'original_verdict_preserved': True,
                   'human_or_performance_approval': False},
               'coverage': record['coverage'],
               'extra_input_outcome': (report.get('extra_real_input_variant') or {}).get('completed'),
               'failures': failures, 'decoded_images': decoded, 'full_matrix_claim': False,
               'contact_outcome': report.get('independent_contact_outcome'),
               'near_pass_outcome': (report.get('near_pass') or {}).get('completed'),
               'mode': args.mode, 'speed_kmh': args.speed,
               'cleanup_outcome': report.get('independent_cleanup_outcome'),
               'recovery_outcome': report.get('independent_recovery_outcome')}
    (out / 'summary.json').write_text(json.dumps(summary, indent=2) + '\n')
    print('ANIMAL_END', case, args.baseline, 'passed', summary['passed'], 'native_exit', record.get('native_exit_code'), flush=True)
    return 0 if summary['passed'] else 1


if __name__ == '__main__':
    raise SystemExit(main())
