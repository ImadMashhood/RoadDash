#!/usr/bin/env python3
"""Compare private candidate data against an already executed, hash-pinned oracle.

Never executes reference code. Keep all table-dependent inputs/outputs private.
The receipt is a provenance input and must itself be independently reviewed.
"""
import argparse
import hashlib
import itertools
import json
from pathlib import Path


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def require(condition, message):
    if not condition:
        raise ValueError(message)


def compare(candidate_path, trace_path, plan_path, receipt_path, spec_path):
    receipt = json.loads(receipt_path.read_text())
    for path, key in [(trace_path, 'private_table_dependent_trace_sha256'),
                      (plan_path, 'plan_sha256'), (spec_path, 'spec_sha256')]:
        require(sha(path) == receipt[key], f'hash mismatch: {key}')
    require(receipt['passed'] is True, 'oracle run failed')
    plan = json.loads(plan_path.read_text())
    require(plan['matrix_spec_ids'] == list(range(1, 16)), 'SPEC coverage')
    require(plan['matrix_synthetic_riders'] == [50, 75, 145, 200], 'rider coverage')
    require(plan['input_bits_64'] == [b for b in [1, 0, 2, 3] for _ in range(16)], 'input coverage')
    candidate = json.loads(candidate_path.read_text())
    require(candidate['schema_version'] == 1, 'candidate schema')
    rows = [json.loads(line) for line in trace_path.read_text().splitlines()]
    oracle = {}
    synthetic = {}
    for row in rows:
        if 'synthetic' in row:
            key = row['synthetic']
            require(key not in synthetic, 'duplicate synthetic observation')
            synthetic[key] = row
        else:
            key = (row['spec_id'], row['rider_value'], row['tick'])
            require(key not in oracle, 'duplicate oracle tick')
            oracle[key] = row
    keys = set(itertools.product(range(1, 16), [50, 75, 145, 200], range(64)))
    require(set(oracle) == keys, 'oracle matrix incomplete or extra')
    seen = set()
    cases = set()
    comparisons = 0
    for case in candidate['cases']:
        case_key = (case['spec_id'], case['rider_value'])
        require(case_key not in cases, 'duplicate candidate case')
        cases.add(case_key)
        require([s['tick'] for s in case['steps']] == list(range(64)), 'candidate tick order')
        for step in case['steps']:
            key = (*case_key, step['tick'])
            require(key in oracle and key not in seen, f'unexpected candidate tick {key}')
            seen.add(key)
            observed = oracle[key]
            require(step['bits'] == observed['bits'] == plan['input_bits_64'][step['tick']], f'input mismatch {key}')
            for channel in ['memory', 'output']:
                value = step['state'][channel]
                require(type(value) is int and -(2**31) <= value < 2**31, f'not i32 {key} {channel}')
                require(value == observed['observed'][channel], f'FIRST MISMATCH {key} {channel}')
                comparisons += 1
    require(seen == keys, 'candidate matrix incomplete')
    controls = {c['name']: c for c in plan['synthetic_controls']}
    require(len(controls) == len(plan['synthetic_controls']) == 15, 'control plan coverage')
    require(set(synthetic) == set(controls), 'oracle synthetic coverage')
    checked = set()
    scalar_checks = 0
    for control in candidate['synthetic']:
        name = control['name']
        require(name in controls and name not in checked, 'unexpected/duplicate synthetic')
        checked.add(name)
        require(control['steps_count'] == len(controls[name]['inputs']) == len(synthetic[name]['steps']), 'synthetic call coverage')
        for index, channel in enumerate(['memory', 'output']):
            require(type(control['state'][channel]) is int and -(2**31) <= control['state'][channel] < 2**31, f'not synthetic i32 {name} {channel}')
            require(control['state'][channel] == synthetic[name]['steps'][-1][channel] == controls[name]['expected'][index], f'FIRST MISMATCH synthetic {name} {channel}')
            scalar_checks += 1
    require(checked == set(controls), 'candidate synthetic coverage')
    return {'passed': True, 'cases': len(cases), 'ticks': len(seen),
            'observed_channel_comparisons': comparisons, 'synthetic_scalar_checks': scalar_checks,
            'retail_executions_in_this_comparison': 0,
            'hashes': {label: sha(path) for label, path in [('candidate', candidate_path), ('trace', trace_path), ('plan', plan_path), ('oracle_receipt', receipt_path), ('spec', spec_path)]}}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ['candidate', 'trace', 'plan', 'receipt', 'spec']:
        parser.add_argument('--' + name, required=True, type=Path)
    args = parser.parse_args()
    try:
        result = compare(args.candidate, args.trace, args.plan, args.receipt, args.spec)
    except (ValueError, KeyError, TypeError, OSError) as error:
        print(json.dumps({'passed': False, 'first_error': str(error)}))
        return 1
    print(json.dumps(result, indent=2))
    return 0


if __name__ == '__main__':
    raise SystemExit(main())
