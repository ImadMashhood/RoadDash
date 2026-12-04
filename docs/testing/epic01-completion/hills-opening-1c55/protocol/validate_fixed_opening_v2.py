#!/usr/bin/env python3
"""Version2 fixed-camera opening supplement validator; NOT a player-arrival replay."""
import argparse
import hashlib
import json
import math
from pathlib import Path
import struct
from PIL import Image

IDS = [38, 39, 40, 41, 42, 43]
ROUTES = {38: 0, 39: 1, 40: 0, 41: 1, 42: 0, 43: 1}
LIMITS = ('HOLD_W writes existing VehicleIntent buffer.held, not OS keyboard edges; no actor teleports. '
          'Raw root guides are not pixel identity. Ground-hit samples alone do not classify pavement. '
          'Contact-pair absence is not geometric overlap proof. Save/reset/model contracts use separate '
          'existing civilian13 tests. No performance, human approval, broad hardware or automatic row closure.')

def finite(v):
    if type(v) is float:
        return math.isfinite(v)
    if isinstance(v, dict):
        return all(finite(x) for x in v.values())
    if isinstance(v, list):
        return all(finite(x) for x in v)
    return True

def vector(v, length=3):
    return isinstance(v, list) and len(v) == length and all(type(x) in (int, float) and math.isfinite(x) for x in v)

def dt_valid(raw):
    try:
        seconds = raw['seconds_if_finite']
        return (type(seconds) in (int, float) and math.isfinite(seconds) and seconds > 0
                and raw.get('finite_positive') is True and isinstance(raw.get('raw_debug'), str)
                and struct.unpack('<I', struct.pack('<f', seconds))[0] == raw['raw_bits'])
    except (KeyError, TypeError, ValueError, OverflowError, struct.error):
        return False

def ref(path):
    return {'path': str(path.resolve()), 'bytes': path.stat().st_size, 'sha256': hashlib.sha256(path.read_bytes()).hexdigest()}

def validate(folder):
    folder = Path(folder).resolve()
    errors, warnings = [], []
    data = {'data_integrity_passed': False, 'literal_acceptance_status': 'pending root fixed opening image review; player-arrival replay NOT established', 'mode':'fixed-opening-v2', 'schema_version':2, 'view_station_m':500.,
            'row_closed': False, 'pixels_reviewed': False, 'errors': errors, 'warnings': warnings, 'limits': LIMITS,
            'camera_target_source_guard': 'attested capture code checks normalized active chase-camera target against unique primary window before Screenshot::window; raw normalized target value is not serialized',
            'typed_all44_census': {'raw_enumeration_available': False,
                'source_guard': 'attested observer requires exact typed TrafficId0..43 each fixed tick, errors stop it; trace enumerates only six cohort actors'}}
    trace = folder/'traffic-arrival.jsonl'
    try:
        rows = [json.loads(line) for line in trace.read_text().splitlines() if line.strip()]
        if not all(finite(row) for row in rows):
            errors.append('nonfinite JSON values')
        headers = [r for r in rows if r.get('kind') == 'header']
        if (len(headers) != 1 or headers[0].get('ids') != IDS
                or headers[0].get('requirement') != 'RFU-HILLS-06'
                or headers[0].get('maximum_racing_ticks') != 3600 or headers[0].get('cadence_fixed_ticks') != 6
                or headers[0].get('actor_writes') is not False
                or headers[0].get('schema_version') != 2 or headers[0].get('mode') != 'fixed-opening-v2'
                or headers[0].get('view_station_m') != 500. or headers[0].get('target_race_seconds') != [20.,30.]):
            errors.append('header scope/workload missing or changed')
        for row in rows:
            if row.get('kind') in ('observation_error', 'capture_error'):
                errors.append({'native_observation_error': row})
        samples = [r for r in rows if r.get('kind') == 'sample']
        ends = [r for r in rows if r.get('kind') == 'bounded_end']
        if not samples:
            raise ValueError('no actual fixed samples')
        first = samples[0]['tick']
        ticks = [r['tick'] for r in samples]
        if any(type(t) is not int for t in ticks) or ticks != sorted(set(ticks)):
            errors.append('sample ticks duplicate/out of order')
        if (len(ends) != 1 or ends[0].get('observed_racing_tick_span') != 3600
                or ends[0].get('tick') != first + 3600
                or not set(range(first, first+3600, 6)).issubset(ticks)
                or any(t < first or t >= first+3600 for t in ticks) or len(samples) > 602):
            errors.append('original3600tick bounded coverage incomplete/changed')
        stats = {i: {'samples': 0, 'known_motion': 0, 'positive_station_steps': 0, 'negative_station_steps': 0,
                     'zero_station_steps': 0, 'unknown_motion': [], 'stations': [], 'max_abs_rolling_gap_m': 0.,
                     'non_ground_active_pair_rows': [], 'max_backend_root_distance_m': 0.} for i in IDS}
        entities = {}
        for sample in samples:
            tick = sample['tick']
            if not dt_valid(sample.get('fixed_dt')):
                errors.append(f'tick{tick}: raw fixed_dt invalid/nonpositive')
            cars = sample.get('cohort', [])
            if [c.get('id') for c in cars] != IDS:
                errors.append(f'tick{tick}: exact six identities/order absent')
                continue
            player = sample.get('player') or {}
            if player.get('id') != 0 or player.get('route') != 0 or not vector(player.get('position')):
                errors.append(f'tick{tick}: real player0 route0 snapshot absent')
            for car in cars:
                i = car['id']; stat = stats[i]; stat['samples'] += 1
                if i in entities and entities[i] != car.get('entity'):
                    errors.append(f'tick{tick} id{i}: owner generation changed')
                entities[i] = car.get('entity')
                if (car.get('route') != ROUTES[i] or car.get('finite') is not True
                        or car.get('collider_disabled') is not False or car.get('rigid_body_disabled') is not False
                        or not vector(car.get('position')) or not vector(car.get('rotation'), 4)):
                    errors.append(f'tick{tick} id{i}: nonfinite/disabled/malformed actor')
                stat['stations'].append(car['station'])
                backend = car.get('backend') or {}
                if backend.get('enabled') is not True or not vector(backend.get('position')) or not vector(backend.get('rotation'), 4):
                    errors.append(f'tick{tick} id{i}: actual backend absent/disabled/malformed')
                else:
                    stat['max_backend_root_distance_m'] = max(stat['max_backend_root_distance_m'], math.dist(car['position'], backend['position']))
                motion = car.get('adjacent_fixed_motion') or {}
                if not dt_valid(motion.get('fixed_dt')):
                    errors.append(f'tick{tick} id{i}: motion dt invalid')
                if motion.get('known') is True:
                    stat['known_motion'] += 1
                    if (motion.get('from_tick') != tick-1 or not vector(motion.get('translation_delta'))
                            or not vector(motion.get('actual_velocity')) or type(motion.get('station_delta')) not in (int, float)
                            or not math.isfinite(motion['station_delta'])):
                        errors.append(f'tick{tick} id{i}: measured motion malformed')
                    else:
                        step = motion['station_delta']
                        stat['positive_station_steps' if step > 0 else 'negative_station_steps' if step < 0 else 'zero_station_steps'] += 1
                else:
                    stat['unknown_motion'].append({'tick': tick, 'reason': motion.get('reason')})
                    if tick != first or motion.get('reason') != 'no_adjacent_same_owner_sample' or 'actual_velocity' in motion:
                        errors.append(f'tick{tick} id{i}: rejected/unknown motion; retain reason')
                support = car.get('rolling_support') or []
                if car.get('rolling_support_supported_shape') is not True or len(support) != 9:
                    errors.append(f'tick{tick} id{i}: genuine stock9datum shape unsupported')
                for point in support:
                    hit = point.get('hit') or {}
                    if (not vector(point.get('datum')) or not vector(point.get('physical_bottom'))
                            or type(hit.get('entity')) is not int or any(type(hit.get(k)) not in (int, float)
                            or not math.isfinite(hit[k]) for k in ('ground_y','datum_minus_ground','physical_bottom_minus_ground'))):
                        errors.append(f'tick{tick} id{i}: real rolling support missing/malformed')
                        continue
                    stat['max_abs_rolling_gap_m'] = max(stat['max_abs_rolling_gap_m'], abs(hit['datum_minus_ground']))
                if car.get('active_pairs_maybe_truncated') is not False:
                    errors.append(f'tick{tick} id{i}: active-pair evidence truncated/unknown')
                if any(pair.get('ground') is not True for pair in car.get('active_pairs', [])):
                    stat['non_ground_active_pair_rows'].append(tick)
        for i, stat in stats.items():
            if not stat['known_motion']:
                errors.append(f'id{i}: no actual measured controller motion')
            stat['station_min_m'] = min(stat.pop('stations'), default=None)
            stat['station_max_m'] = max(c['station'] for r in samples for c in r['cohort'] if c['id'] == i)
            if stat['max_abs_rolling_gap_m'] >= .2:
                warnings.append(f'id{i}: moving Ground rolling relief reaches/exceeds existing0.2m initial authoring contract; review raw geometry, no new native threshold asserted')
            if stat['non_ground_active_pair_rows']:
                warnings.append(f'id{i}: actual nonGround active pairs exist; inspect time/owner/context, not an automatic all60s contact gate')
        data['cohort_stats'] = stats
        pending = None; requests = []; acks = []; waits = []
        for row in rows:
            kind = row.get('kind')
            if kind == 'capture_wait_started': waits.append(row)
            if kind == 'capture_request':
                if pending is not None: errors.append('multiple screenshot requests in flight')
                pending = row; requests.append(row)
            if kind == 'capture_ack':
                acks.append(row)
                if (pending is None or row.get('screenshot_entity') != pending.get('screenshot_entity')
                        or row.get('request_frame') != pending.get('request_frame') or row.get('request_tick') != pending.get('request_tick')
                        or row.get('ack_frame', -1) < row.get('request_frame', 0) or row.get('ack_tick', -1) < row.get('request_tick', 0)
                        or row.get('ready_through_last_completed_frame') is not True or row.get('dimensions_match') is not True
                        or row.get('actual_dimensions') != pending.get('dimensions') or row.get('expected_dimensions') != pending.get('dimensions')):
                    errors.append('request/ACK linkage/readiness/dimensions malformed')
                pending = None
        if pending is not None or len(requests) != 2 or len(acks) != 2 or [r.get('target_race_seconds') for r in requests] != [20.,30.]:
            errors.append('two original captures and their ACKs incomplete')
        if [w.get('target_race_seconds') for w in waits] != [20.,30.]: errors.append('two threshold wait origins absent')
        captures = []
        for request in requests:
            station = request['target_race_seconds']; path = Path(request['path']).resolve()
            if path != (folder/f'traffic-arrival-fixed-opening-{int(station)}s.png').resolve():
                errors.append('capture path outside declared unique folder'); continue
            ready = request.get('readiness') or {}; wait = request.get('capture_wait') or {}
            contract=request.get('camera_contract') or {}
            if (request.get('schema_version')!=2 or request.get('mode')!='fixed-opening-v2' or request.get('view_station_m')!=500.
                    or 'threshold_station' in request or type(request.get('actual_race_elapsed')) not in (int,float)
                    or request['actual_race_elapsed'] < station or contract.get('unparented_nonphysical') is not True
                    or contract.get('road_camera_station_m')!=468. or contract.get('road_aim_station_m')!=560.
                    or contract.get('camera_height_above_sample_m')!=12. or not vector(contract.get('expected_global_position'))
                    or not vector(contract.get('expected_global_rotation'),4) or not vector(contract.get('actual_minus_expected_translation'))
                    or type(contract.get('actual_expected_rotation_abs_dot')) not in (int,float)):
                errors.append('fixed opening2 time/schema/unparented nonphysical camera contract missing; never infer player arrival')
            if vector(contract.get('actual_minus_expected_translation')) and any(x!=0 for x in contract['actual_minus_expected_translation']):
                warnings.append({'fixed_camera_actual_minus_expected_translation':contract['actual_minus_expected_translation'],
                    'request_tick':request.get('request_tick'),'scope':'retain normal presentation deviations; review actual propagated camera, no invented tolerance/pass'})
            if (wait.get('actual_request_race_elapsed')!=request.get('actual_race_elapsed')
                    or type(wait.get('race_time_overshoot_from_target_seconds')) not in (int,float)
                    or wait['race_time_overshoot_from_target_seconds']<0 or 'station_overshoot_from_threshold_m' in wait):
                errors.append('fixed opening time wait/overshoot missing or mislabeled as player station')
            snapshot = request.get('cohort_same_request_frame') or []
            if (ready.get('ready') is not True or any(ready.get(k) is not True for k in
                    ('material_queue_settled','tangent_queue_settled','facade_sources_ready','optional_identity_ready','optional_streaming_ready','optional_catalog_ready'))
                    or ready.get('pending_roots') != 0 or [c.get('id') for c in snapshot] != IDS
                    or not vector(request.get('final_propagated_camera_position')) or not vector(request.get('final_propagated_camera_rotation'), 4)
                    or type(request.get('camera_entity')) is not int or type(request.get('primary_window')) is not int):
                errors.append('request-frame full readiness/camera/cohort malformed')
            if (wait.get('actual_request_station') != (request.get('actual_player') or {}).get('station')
                    or type(wait.get('wait_render_frames')) is not int or wait['wait_render_frames'] < 0
                    or type(wait.get('wait_fixed_ticks')) is not int or wait['wait_fixed_ticks'] < 0):
                errors.append('capture actual station/wait metadata missing')
            for car in snapshot:
                if (car.get('entity') != entities.get(car.get('id')) or car.get('route') != ROUTES.get(car.get('id'))
                        or type(car.get('station')) not in (int,float) or not math.isfinite(car['station'])
                        or not vector(car.get('authoritative_root_position'))
                        or not vector(car.get('propagated_root_position')) or car.get('collider_present') is not True
                        or car.get('collider_disabled') is not False or car.get('rigid_body_disabled') is not False):
                    errors.append('same-request-frame cohort identity/poses/enabled flags invalid')
            with Image.open(path) as image:
                image.load()
                dims = list(image.size)
            if dims != request.get('dimensions') or min(dims) <= 0: errors.append('decoded PNG dimensions mismatch')
            captures.append({'request': request, 'png': ref(path), 'decoded_dimensions': dims,
                             'pixel_review_status': 'UNREVIEWED; source root projections are guides only'})
        data['captures'] = captures
        data['both_actual_directions_observed_somewhere_in_declared_trace'] = (any(s['positive_station_steps'] for s in stats.values()) and any(s['negative_station_steps'] for s in stats.values()))
        data['capture_windows'] = []
        for request in requests:
            prior = max((s for s in samples if s['tick'] <= request['request_tick']), key=lambda row:row['tick'], default=None)
            player = request.get('actual_player') or {}
            data['capture_windows'].append({'request_tick':request['request_tick'],'actual_player':player,
                'nearest_prior_numeric_sample_tick':prior['tick'] if prior else None,
                'numeric_support_motion_sample_age_fixed_ticks':request['request_tick']-prior['tick'] if prior else None,
                'numeric_support_is_exact_request_frame':prior['tick']==request['request_tick'] if prior else False,
                'request_cohort_stations':[{'id':c['id'],'station':c['station'],'route':c['route'],
                    'signed_station_gap_from_player_m':c['station']-player['station'],
                    'root_distance_to_player_m':math.dist(c['authoritative_root_position'],player['position']) if vector(player.get('position')) else None}
                    for c in request['cohort_same_request_frame']],
                'nearest_prior_measured_motion':[{'id':c['id'],'motion':c.get('adjacent_fixed_motion')}for c in prior['cohort']] if prior else [],
                'limits':'root/station distances are measurements, not physical-envelope or pixel-spacing certification; preceding support/motion sample age retained'})
        for window,request in zip(data['capture_windows'],requests):
            window['mode']='fixed-opening-v2';window['view_station_m']=500.;window['actual_race_elapsed']=request['actual_race_elapsed']
            window['limits']='fixed camera supplement; actual player station retained, NOT a player-arrival replay; measured root distances are not pixel spacing proof'
            window['cohort_station_gaps_from_fixed_view_m']=[{'id':c['id'],'gap':c['station']-500.} for c in request['cohort_same_request_frame']]
        report = json.loads((folder/'screenshots/racer-ai.json').read_text())
        if (report.get('frames') != 4200 or report.get('hold_w_player') is not True or report.get('synthetic_segment') is not False
                or report.get('timing_required') is not False or report.get('required_proof_incomplete') is not False
                or report.get('exit_reason') != 'normal_survey_boundary' or not finite(report)):
            errors.append('original4200frame HOLD_W survey receipt rejected/incomplete')
        data['references'] = [ref(trace), ref(folder/'screenshots/racer-ai.json')]
        data['fixed_sample_count'] = len(samples)
        data['native_trace_rows'] = len(rows)
        data['data_integrity_passed'] = not errors
    except (OSError, ValueError, TypeError, KeyError, IndexError, AttributeError) as error:
        errors.append(type(error).__name__ + ': ' + str(error))
    return data

def main():
    parser=argparse.ArgumentParser(description=__doc__);parser.add_argument('--folder',type=Path,required=True);parser.add_argument('--out',type=Path,required=True);args=parser.parse_args()
    if args.out.exists(): parser.error('fresh output required')
    result=validate(args.folder);args.out.write_text(json.dumps(result,indent=2,allow_nan=False)+'\n');return 0 if result['data_integrity_passed'] else 1
if __name__=='__main__':raise SystemExit(main())
