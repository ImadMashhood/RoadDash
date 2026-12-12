#!/usr/bin/env python3
"""Analyze15 individually valid cases plus ONE missing-case continuation; original coordinator remains FAILED."""
import hashlib
import json
import math
from pathlib import Path
import statistics

HERE = Path(__file__).resolve().parent


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def main():
    after = json.loads((HERE/'AFTER.json').read_text())
    assert after['status'] == 'MISSING_CASE_CAPTURED' and after['native_exit']==0
    original=HERE.parent/'uncapped-matched-primary-attempt03'
    original_after=json.loads((original/'AFTER.json').read_text())
    assert original_after['status']=='FAILED' and original_after['completed_cases']==12 and not original_after['pin_mismatches']
    partial=json.loads((original/'INDIVIDUALLY_VALIDATED_15_CASES.json').read_text())
    assert partial['individually_valid_cases']==15
    receipts=partial['rows']+[json.loads((HERE/'CASE_RECEIPT.json').read_text())]
    (HERE/'COMBINED_CASE_RECEIPTS.json').write_text(json.dumps(receipts,indent=2)+'\n')
    assert len(receipts) == 16
    rows = []
    for receipt in receipts:
        source = receipt['summary']
        runtime = source.get('runtime')
        assert runtime is not None, (receipt['folder'], source.get('runtime_error'))
        raw = runtime['raw_frame_distribution_ms']
        assert raw and raw['samples'] > 600
        assert all(isinstance(raw[key], (int, float)) and math.isfinite(raw[key]) and raw[key] >= 0
                   for key in ['p50', 'p95', 'p99', 'maximum'])
        assert source['exit_code'] == 0 and not source['contaminants']
        assert receipt['actual_window']['window']['present_mode'] == 'AutoNoVsync'
        assert receipt['actual_window']['gpu_profile_requested'] == '0'
        row = dict(binary=receipt['binary_label'], repeat=receipt['logical_repeat'],
                   track=source['track'], order_block=receipt['order_block'],
                   duration_s=source['duration_s'], raw_frame_distribution_ms=raw,
                   budget_10ms_pass=raw['p95'] <= 10.0,
                   window_distributions_ms=runtime['window_distributions_ms'],
                   requested_fixed_executor=source['environment']['ROADDASH_FIXED_EXECUTOR'],
                   fixed_steps_per_render_frame=runtime['fixed_steps_per_render_frame'],
                   invalid_or_partial_lines=runtime['invalid_or_partial_lines'],
                   folder=receipt['folder'], summary_sha256=sha(Path(receipt['folder'])/'summary.json'),
                   actual_window_sha256=sha(Path(receipt['folder'])/'ACTUAL_UNCAPPED_WINDOW.json'))
        rows.append(row)
    maps = {}
    for track in ['hills', 'metro', 'valley', 'city']:
        before = sorted([row for row in rows if row['track'] == track and row['binary'] == 'baseline'], key=lambda row: row['repeat'])
        candidate = sorted([row for row in rows if row['track'] == track and row['binary'] == 'source04'], key=lambda row: row['repeat'])
        assert len(before) == len(candidate) == 2
        assert [row['repeat'] for row in before] == [1, 2] == [row['repeat'] for row in candidate]
        a = [row['raw_frame_distribution_ms']['p95'] for row in before]
        b = [row['raw_frame_distribution_ms']['p95'] for row in candidate]
        changes = [(new / old - 1.) * 100. for old, new in zip(a, b)]
        maps[track] = dict(baseline_p95_ms=a, source04_p95_ms=b,
                          paired_p95_change_percent=changes,
                          baseline_median_of_two_run_p95_ms=statistics.median(a),
                          source04_median_of_two_run_p95_ms=statistics.median(b),
                          candidate_both_repeats_within_10ms=all(value <= 10. for value in b),
                          candidate_any_repeat_within_10ms=any(value <= 10. for value in b),
                          both_repeats_improve=all(value < 0 for value in changes),
                          both_repeats_regress_over_5_percent=all(value > 5. for value in changes))
    result = dict(status='15_INDIVIDUAL_CASES_PLUS_ONE_CONTINUATION_ANALYZED_ORIGINAL_COORDINATOR_FAILED', completed_individual_cases=16, original_coordinator_status='FAILED', original_aggregate_cases=12, original_individually_completed_cases=15, continuation_cases=1, maps=maps, rows=rows,
                  source04_all_four_maps_both_repeats_within10ms=all(row['candidate_both_repeats_within_10ms'] for row in maps.values()),
                  controls=dict(frames=1800, race_seed=25, load_jobs=2, fixed_executor='multi',
                                production_default_fixed_executor='single',
                                gpu_profile=False, actual_window='1440x900 scale1 AutoNoVsync',
                                source_order='baseline1 -> source04_1 -> source04_2 -> baseline2 (last City interrupted) -> ONLY missing baseline2 City continuation',
                                raw_skip_racing_frames=180, cold_cache_certified=False),
                  limitations=['Short opening race, not full-route100FPS certification',
                               'Manual60Hz step per render plus multi executor differ from normal production single/real-wall cadence',
                               'Two repeated observations per binary/map; no formal confidence interval or sole-LOD attribution',
                               'Combined-source comparison includes documented non-LOD corrections',
                               'Original coordinator FAILED; final CityB2 separately continued after pidfd indexer stop, all originals retained',
                               'GPU timestamps disabled; missing GPU duration remains unknown'],
                  continuation_after_sha256=sha(HERE/'AFTER.json'),
                  original_failed_coordinator_after_sha256=sha(original/'AFTER.json'),
                  all_receipts_sha256=sha(HERE/'COMBINED_CASE_RECEIPTS.json'))
    (HERE/'ANALYSIS.json').write_text(json.dumps(result, indent=2)+'\n')
    print(json.dumps(dict(status=result['status'], maps=maps), indent=2))


if __name__ == '__main__':
    main()
