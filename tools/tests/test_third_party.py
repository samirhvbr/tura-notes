"""The license check reads an SPDX expression as SPDX means it.

`tools/third-party.py --check` is the only thing between a GPL crate in the
lock and a binary shipped under the wrong terms, and until 1.14.2 it accepted
"(MIT OR Apache-2.0) AND GPL-3.0-only": it split on OR before AND, so the
parenthesised group became a branch of its own and "MIT" alone satisfied it.
"""
import importlib.util
from pathlib import Path
import unittest

SPEC = importlib.util.spec_from_file_location(
    'third_party', Path(__file__).resolve().parents[1] / 'third-party.py')
third_party = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(third_party)
allowed = third_party.allowed


class LicenseExpressions(unittest.TestCase):
    def test_a_forbidden_license_beside_a_group_is_refused(self):
        self.assertFalse(allowed('(MIT OR Apache-2.0) AND GPL-3.0-only'))
        self.assertFalse(allowed('GPL-3.0-only AND (MIT OR Apache-2.0)'))
        self.assertFalse(allowed('MIT AND GPL-3.0-only'))

    def test_the_parenthesised_expressions_in_todays_lock_are_accepted(self):
        for expr in (
            '(Apache-2.0 OR MIT) AND BSD-3-Clause',
            '(MIT OR Apache-2.0) AND Unicode-3.0',
            'ISC AND (Apache-2.0 OR ISC)',
            # aws-lc-sys 0.47.0
            'ISC AND (Apache-2.0 OR ISC) AND Apache-2.0 AND MIT AND BSD-3-Clause '
            'AND (Apache-2.0 OR ISC OR MIT) AND (Apache-2.0 OR ISC OR MIT-0)',
        ):
            with self.subTest(expr=expr):
                self.assertTrue(allowed(expr))

    def test_and_binds_tighter_than_or(self):
        # (GPL AND MIT) OR Apache-2.0: met by Apache-2.0 alone.
        self.assertTrue(allowed('GPL-3.0-only AND MIT OR Apache-2.0'))
        # GPL AND (MIT OR Apache-2.0): never met.
        self.assertFalse(allowed('GPL-3.0-only AND (MIT OR Apache-2.0)'))

    def test_with_is_part_of_the_term(self):
        self.assertTrue(allowed('Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT'))
        self.assertTrue(allowed('Apache-2.0 WITH LLVM-exception'))
        self.assertFalse(allowed('GPL-2.0-only WITH Classpath-exception-2.0'))
        self.assertFalse(allowed('MIT WITH LLVM-exception'))

    def test_cargo_slash_is_or(self):
        self.assertTrue(allowed('MIT/Apache-2.0'))
        self.assertTrue(allowed('Apache-2.0 / MIT'))
        self.assertFalse(allowed('GPL-3.0-only/AGPL-3.0-only'))

    def test_an_expression_that_does_not_parse_is_refused(self):
        for expr in ('', '(MIT OR Apache-2.0', 'MIT OR Apache-2.0)', 'MIT OR', 'AND MIT',
                     'MIT AND AND Apache-2.0', 'MIT Apache-2.0', 'MIT or Apache-2.0',
                     'Apache-2.0 WITH', '()', 'MIT, Apache-2.0', None):
            with self.subTest(expr=expr):
                self.assertFalse(allowed(expr))


if __name__ == '__main__':
    unittest.main()
