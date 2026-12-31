import json
from pathlib import Path
import sys
import tempfile
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import internal_test_badges as badges


class InternalTestBadges(unittest.TestCase):
    def env(self, **changes):
        base = dict(GITHUB_SHA='a' * 40, GITHUB_RUN_NUMBER='10', GITHUB_RUN_ATTEMPT='1',
                    GITHUB_SERVER_URL='https://github.com', GITHUB_REPOSITORY='urustc/urustc',
                    GITHUB_RUN_ID='100')
        return dict(base, **changes)

    def result(self, **changes):
        result = dict(passed=10603, total=10603, revision='a' * 40,
                      run_number=10, run_attempt=1,
                      run_url='https://github.com/urustc/urustc/actions/runs/100')
        return dict(result, **changes)

    def test_record_requires_a_complete_success_and_keeps_source(self):
        log = '===== ALL TESTS PASSED SUCCESSFULLY! (10603 / 10603) =====\n'
        self.assertEqual(badges.record(log, self.env()), self.result())
        for changed in ['===== TEST SUMMARY: 10602 / 10603 TESTS PASSED =====',
                        log.replace('10603 /', '10602 /')]:
            with self.assertRaises(ValueError):
                badges.record(changed, self.env())

    def test_publication_uses_report_count_and_refuses_an_old_run(self):
        with tempfile.TemporaryDirectory() as tmp:
            self.assertTrue(badges.publish(self.result(), tmp, 'a' * 40))
            folder = Path(tmp) / 'internal-tests'
            self.assertIn('10,603 / 10,603', (folder / 'tests.svg').read_text())
            self.assertIn('10,603', (folder / 'cpp.svg').read_text())
            self.assertIn('/actions/runs/100', (folder / 'report.md').read_text())
            self.assertFalse(badges.publish(self.result(run_number=9), tmp, 'a' * 40))
            self.assertTrue(badges.publish(self.result(run_attempt=2), tmp, 'a' * 40))
            self.assertEqual(json.loads((folder / 'results.json').read_text())['run_attempt'], 2)
            with self.assertRaises(ValueError):
                badges.publish(self.result(), tmp, 'b' * 40)

    def test_record_rust_course_splits_manifest_and_hosted(self):
        log = (
            'rust-tokens: 51/51 passed (51 text, 0 native)\n'
            'rust-closures: 1716/1716 passed (709 text, 1007 native)\n'
            'rust-cargo-builds: 1861/1861 installed checks passed\n'
            'rust-macos: 3476/3476 installed checks passed (2 compiled only)\n'
        )
        recorded = badges.record_rust_course(log, self.env())
        self.assertEqual(recorded['manifest']['passed'], 1767)
        self.assertEqual(recorded['hosted']['passed'], 5337)
        with self.assertRaises(ValueError):
            badges.record_rust_course('rust-tokens: 50/51 passed (50 text, 0 native)\n', self.env())
        with self.assertRaises(ValueError):
            badges.record_rust_course(log + 'rust-tokens: 51/51 passed (51 text, 0 native)\n', self.env())

    def test_record_unit_and_pa_suites(self):
        doc = 'test result: ok. 357 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out\n'
        lib = (
            'test result: ok. 137 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out\n'
            'test result: ok. 1204 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out\n'
        )
        unit = badges.record_unit(doc, lib, self.env())
        self.assertEqual(unit['passed'], 1698)
        self.assertEqual(unit['doc_passed'], 357)
        self.assertEqual(unit['lib_passed'], 1341)
        with self.assertRaises(ValueError):
            badges.record_unit(doc.replace('ok. 357 passed; 0 failed', 'FAILED. 356 passed; 1 failed'), lib, self.env())

        c_log = 'pa38 tests/general: PASS (719/719)\npa38 tests/abi: PASS (19/19)\npa40 tests: PASS (8/8)\n'
        c_rec = badges.record_pa_suite(c_log, 'c-i386', self.env())
        self.assertEqual(c_rec['passed'], 746)
        arm_rec = badges.record_pa_suite('pa39 tests: PASS (166/166)\n', 'aarch64', self.env())
        self.assertEqual(arm_rec['passed'], 166)
        with self.assertRaises(ValueError):
            badges.record_pa_suite('pa39 tests: FAIL (165/166)\n', 'aarch64', self.env())

    def test_publish_all_writes_badges_by_category_and_overview(self):
        with tempfile.TemporaryDirectory() as tmp:
            artifact = Path(tmp) / 'artifact'
            target = Path(tmp) / 'badges'
            artifact.mkdir()
            (artifact / 'internal-tests.json').write_text(json.dumps(self.result(passed=12434, total=12434)))
            (artifact / 'rust-tests.json').write_text(json.dumps(badges.record_rust_course(
                'rust-tokens: 51/51 passed (51 text, 0 native)\n'
                'rust-cargo-builds: 1861/1861 installed checks passed\n', self.env())))
            (artifact / 'c-i386-tests.json').write_text(json.dumps(badges.record_pa_suite(
                'pa38 tests/general: PASS (828/828)\npa40 tests: PASS (8/8)\n', 'c-i386', self.env())))
            (artifact / 'aarch64-tests.json').write_text(json.dumps(badges.record_pa_suite(
                'pa39 tests: PASS (166/166)\n', 'aarch64', self.env())))
            (artifact / 'unit-tests.json').write_text(json.dumps(badges.record_unit(
                'test result: ok. 357 passed; 0 failed; 0 ignored;\n',
                'test result: ok. 1341 passed; 0 failed; 0 ignored;\n', self.env())))

            self.assertTrue(badges.publish_all(artifact, target, 'a' * 40))
            out = target / 'internal-tests'
            for slug, expected in [
                ('rust', '51'),
                ('rust-hosted', '1,861'),
                ('cpp', '12,434'),
                ('c-arch', '1,002'),
                ('unit', '1,698'),
            ]:
                svg = (out / f'{slug}.svg').read_text()
                self.assertIn(expected, svg)
                self.assertTrue((out / f'{slug}.md').is_file())
            overview = (out / 'report.md').read_text()
            self.assertIn('17,046 / 17,046', overview)
            self.assertIn('[rust.md](rust.md)', overview)
            self.assertIn('[c-arch.md](c-arch.md)', overview)


if __name__ == '__main__':
    unittest.main()
