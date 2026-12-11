"""Additive first-boundary mesh-settling analysis; never launches or edits the witness."""
import argparse
import json
from pathlib import Path


def analyse(receipt):
    history = receipt.get('prior_mesh_frames', [])
    assert isinstance(history, list)
    assert len(history) <= 8
    assert receipt.get('prior_frame_count') == len(history)
    counts = [row['mesh_entities'] for row in history]
    boundary = receipt['mesh_entities_at_boundary']
    assert all(type(n) is int and n >= 0 for n in counts + [boundary])
    frames = [row['frame'] for row in history]
    assert all(type(n) is int and n > 0 for n in frames)
    assert not frames or frames == list(range(receipt['frame'] - len(frames) + 1, receipt['frame'] + 1))
    settled = ('UNKNOWN_INSUFFICIENT_PRIOR_FRAMES' if len(history) < 8
               else 'PASS' if all(n == boundary for n in counts)
               else 'FAIL_MESH_COUNT_CHANGED')
    cpu_ready = receipt.get('status') == 'PASS_FIRST_ACTUAL_MAIN_MENU_READY'
    combined = ('FAIL_CPU_READINESS' if not cpu_ready else
                'PASS_CPU_AND_SETTLED_MESH_FRAMES' if settled == 'PASS' else settled)
    return {'cpu_assets_queues_ready': cpu_ready,
            'settled_mesh_frames': settled,
            'actual_prior_frames': len(history),
            'prior_mesh_counts': counts, 'boundary_mesh_count': boundary,
            'combined_first_menu_gate': combined,
            'scope': 'first actual boundary only; eight prior completed frames plus boundary; no later-frame substitution; not GPU draw/FPS proof'}


def controls():
    r = {'status': 'PASS_FIRST_ACTUAL_MAIN_MENU_READY', 'frame': 20,
         'prior_frame_count': 8, 'mesh_entities_at_boundary': 100,
         'prior_mesh_frames': [{'frame': i, 'mesh_entities': 100} for i in range(13, 21)]}
    assert analyse(r)['settled_mesh_frames'] == 'PASS'
    r['prior_mesh_frames'][0]['mesh_entities'] = 99
    assert analyse(r)['settled_mesh_frames'] == 'FAIL_MESH_COUNT_CHANGED'
    r['prior_mesh_frames'] = r['prior_mesh_frames'][1:]
    r['prior_frame_count'] = 7
    assert analyse(r)['settled_mesh_frames'] == 'UNKNOWN_INSUFFICIENT_PRIOR_FRAMES'
    r['status'] = 'FAIL_FIRST_ACTUAL_MAIN_MENU_NOT_READY'
    assert analyse(r)['combined_first_menu_gate'] == 'FAIL_CPU_READINESS'
    r['prior_mesh_frames'] = []; r['prior_frame_count'] = 0
    assert analyse(r)['actual_prior_frames'] == 0
    return {'synthetic_controls': 5, 'status': 'PASS', 'native_executed': False}


if __name__ == '__main__':
    p = argparse.ArgumentParser(); p.add_argument('receipt', nargs='?'); p.add_argument('--controls', action='store_true')
    a = p.parse_args()
    assert a.controls or a.receipt
    print(json.dumps(controls() if a.controls else analyse(json.loads(Path(a.receipt).read_text())), indent=2, allow_nan=False))
