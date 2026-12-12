#!/usr/bin/env python3
"""Exercise the real receipt validator in an isolated child, never the game."""
import json
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest


class ReceiptGateTests(unittest.TestCase):
    def run_fixture(self, report=None, *, segment=False, case='race', timing=False, authority=False):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            (root / 'tools').mkdir()
            runner = root / 'tools/run_racer_ai_checks.py'
            shutil.copy2(Path(__file__).with_name('run_racer_ai_checks.py'), runner)
            binary = root / 'fake_game'
            binary.write_text('Isolated test identity; never executed.\n')
            child = root / 'fixture_child.py'
            child.write_text(
                'import json, runpy, subprocess, sys\n'
                'from pathlib import Path\n'
                'from unittest.mock import patch\n'
                + f'expected_binary = {str(binary.resolve())!r}\n'
                + f'report = {report!r}\n'
                + 'def fake_game(command, **kwargs):\n'
                '    assert command[0] == expected_binary, command\n'
                '    assert command[1] in ("--racer-ai-survey", "--smoke-test"), command\n'
                '    folder = Path(kwargs["cwd"])\n'
                '    if report is not None:\n'
                '        (folder / "screenshots").mkdir()\n'
                '        (folder / "screenshots/racer-ai.json").write_text(json.dumps(report))\n'
                '    return subprocess.CompletedProcess(command, 0)\n'
                'sys.argv = sys.argv[1:]\n'
                'with patch("subprocess.run", side_effect=fake_game):\n'
                '    runpy.run_path(sys.argv[0], run_name="__main__")\n'
            )
            command = [sys.executable, str(child), str(runner), '--binary', str(binary),
                       '--case', case, '--frames', '180']
            if authority:
                command += ['--authority-ticks', '180']
            if segment:
                command.append('--segment')
            if timing:
                command.append('--timing-lines')
            result = subprocess.run(command, capture_output=True, text=True, check=False)
            receipts = list(root.glob('docs/testing/issue26-racer-ai/*/receipt.json'))
            self.assertEqual(len(receipts), 1, (result.returncode, result.stdout, result.stderr))
            return result.returncode, json.loads(receipts[0].read_text())

    def test_clean_process_exit_without_survey_is_not_a_pass(self):
        code, receipt = self.run_fixture()
        self.assertNotEqual(code, 0)
        self.assertFalse(receipt['survey_finished'])
        self.assertEqual(receipt['exit_code'], 0)

    def test_short_survey_is_not_a_completed_sample_window(self):
        code, _ = self.run_fixture({'frames': 90, 'completed': False})
        self.assertNotEqual(code, 0)

    def test_complete_window_and_early_real_finish_are_accepted(self):
        for report in [{'frames': 180, 'completed': False},
                       {'frames': 90, 'completed': False, 'finished_ids': [0]}]:
            code, receipt = self.run_fixture(report)
            self.assertEqual(code, 0)
            self.assertTrue(receipt['survey_finished'])

    def test_early_segment_result_remains_separate_from_race_completion(self):
        code, receipt = self.run_fixture({'frames': 90, 'segment_passed': True}, segment=True)
        self.assertEqual(code, 0)
        self.assertTrue(receipt['segment_passed'])
        self.assertFalse(receipt['completed'])

    def test_finish_flag_does_not_replace_start_and_solid_braking_evidence(self):
        for report in [{'frames': 400, 'completed': True},
                       {'frames': 400, 'completed': True, 'timing_complete': True}]:
            code, receipt = self.run_fixture(report, timing=True)
            self.assertNotEqual(code, 0)
            self.assertFalse(receipt['timing_complete'])

    def test_complete_timing_receipt_rejects_ghosting_rescue_or_changed_result(self):
        proof = dict(start_frame=10, finish_frame=200, finish_seconds=120., finish_place=3,
                     runout_complete=True, finish_retained=True, solid_after_finish=True,
                     maximum_rescues=0, route=0,
                     official_finish=dict(racer=0, on_foot=False, place=3, elapsed_seconds=120.,
                                          stamp=dict(epoch=0, tick=300, sequence=20)))
        report = dict(frames=400, completed=True, timing_complete=True, timing_proof=proof)
        code, receipt = self.run_fixture(report, timing=True)
        self.assertEqual(code, 0)
        self.assertTrue(receipt['timing_complete'])
        for field, invalid in [('start_frame', None), ('solid_after_finish', False),
                               ('finish_retained', False), ('maximum_rescues', 1), ('route', 1),
                               ('official_finish', None),
                               ('official_finish', dict(proof['official_finish'], place=4)),
                               ('official_finish', dict(proof['official_finish'], racer=1))]:
            code, _ = self.run_fixture(dict(report, timing_proof=dict(proof, **{field: invalid})), timing=True)
            self.assertNotEqual(code, 0, field)

    def test_authority_window_requires_every_actual_tick_and_valid_fields(self):
        trace = dict(version=1, algorithm='FNV-1a64; test', requested_ticks=180,
                     complete=True, truncated=False, simulation_stopped=False,
                     gaps=0, duplicate_keys=0, missing_ids_or_bodies=0, nonfinite_fields=0,
                     work_observed_ticks=180, field_coverage=['test field'], exclusions='test limits',
                     first_tick=450, last_tick=629,
                     ticks=[dict(index=i, tick=450+i, digest='0123456789abcdef', records=16) for i in range(180)])
        report = dict(frames=20, completed=False, authority_digest=trace)
        code, receipt = self.run_fixture(report, authority=True)
        self.assertEqual(code, 0)
        self.assertTrue(receipt['authority_complete'])
        for key, invalid in [('complete',False),('gaps',1),('duplicate_keys',1),
                             ('truncated',True),('missing_ids_or_bodies',1),('nonfinite_fields',1),
                             ('ticks',trace['ticks'][:-1]),('last_tick',630),('work_observed_ticks',179),
                             ('ticks',[dict(tick,index=99) if i==30 else tick for i,tick in enumerate(trace['ticks'])])]:
            code, _ = self.run_fixture(dict(report,authority_digest=dict(trace,**{key:invalid})),authority=True)
            self.assertNotEqual(code,0,key)
        code, _ = self.run_fixture(dict(frames=180,completed=True),authority=True)
        self.assertNotEqual(code,0)


if __name__ == '__main__':
    unittest.main()
