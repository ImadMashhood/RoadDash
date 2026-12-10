"""Fabricated all-zero comparator protocol tests, not native rule evidence."""
import copy
import json
from pathlib import Path
import tempfile
import unittest
from compare_reference_drive import compare, sha


class Protocol(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.root = Path(self.tmp.name)
        self.bits = [v for v in [1, 0, 2, 3] for _ in range(16)]
        self.plan = {'matrix_spec_ids': list(range(1, 16)), 'matrix_synthetic_riders': [50, 75, 145, 200], 'input_bits_64': self.bits,
                     'synthetic_controls': [{'name': str(i), 'inputs': [0], 'expected': [0, 0]} for i in range(15)]}
        state = {'memory': 0, 'output': 0}
        self.candidate = {'schema_version': 1, 'cases': [], 'synthetic': [{'name': str(i), 'steps_count': 1, 'state': state.copy()} for i in range(15)]}
        rows = [{'synthetic': str(i), 'steps': [state.copy()]} for i in range(15)]
        for spec in range(1, 16):
            for rider in [50, 75, 145, 200]:
                self.candidate['cases'].append({'spec_id': spec, 'rider_value': rider, 'steps': [{'tick': t, 'bits': b, 'state': state.copy()} for t, b in enumerate(self.bits)]})
                rows += [{'spec_id': spec, 'rider_value': rider, 'tick': t, 'bits': b, 'observed': state.copy()} for t, b in enumerate(self.bits)]
        (self.root/'trace').write_text('\n'.join(json.dumps(r) for r in rows))
        (self.root/'plan').write_text(json.dumps(self.plan))
        (self.root/'spec').write_bytes(b'synthetic test bytes; NOT a retail SPEC')
        (self.root/'receipt').write_text(json.dumps({'passed': True, 'private_table_dependent_trace_sha256': sha(self.root/'trace'), 'plan_sha256': sha(self.root/'plan'), 'spec_sha256': sha(self.root/'spec')}))

    def run_candidate(self, candidate):
        (self.root/'candidate').write_text(json.dumps(candidate))
        return compare(*(self.root/name for name in ['candidate', 'trace', 'plan', 'receipt', 'spec']))

    def rejects(self, change):
        candidate = copy.deepcopy(self.candidate)
        change(candidate)
        with self.assertRaises(ValueError):
            self.run_candidate(candidate)

    def test_complete_synthetic_protocol(self):
        result = self.run_candidate(self.candidate)
        self.assertEqual((result['observed_channel_comparisons'], result['synthetic_scalar_checks']), (7680, 30))

    def test_omitted_case(self):
        self.rejects(lambda c: c['cases'].pop())

    def test_duplicate_case(self):
        self.rejects(lambda c: c['cases'].append(c['cases'][0]))

    def test_first_scalar_mismatch(self):
        self.rejects(lambda c: c['cases'][0]['steps'][0]['state'].update(memory=1))

    def test_tick_order(self):
        self.rejects(lambda c: c['cases'][0]['steps'].reverse())

    def test_input_mismatch(self):
        self.rejects(lambda c: c['cases'][0]['steps'][0].update(bits=2))

    def test_missing_synthetic(self):
        self.rejects(lambda c: c['synthetic'].pop())

    def test_boolean_not_integer(self):
        self.rejects(lambda c: c['synthetic'][0]['state'].update(memory=False))

    def test_unpinned_trace(self):
        (self.root/'trace').write_text('{}')
        with self.assertRaisesRegex(ValueError, 'hash mismatch'):
            self.run_candidate(self.candidate)


if __name__ == '__main__':
    unittest.main()
