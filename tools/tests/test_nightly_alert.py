#!/usr/bin/env python3
"""`tools/nightly-alert.sh` opens, comments on and closes the one nightly issue.

The alert exists because a red nightly went unnoticed for days three times
(ADR-113), so an alert that silently stops deciding right is the same failure
again. A fake `gh` first on the path answers the three reads the script makes
(the failed jobs of a run, the latest scheduled crash run, the open issue) and
records every call, so each decision is checked without touching GitHub. The
`--jq` filters themselves are GitHub's shape, not ours; the real drill in
ADR-113 is what exercises them.
"""
import json
import os
from pathlib import Path
import stat
import subprocess
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[2]
SCRIPT = ROOT / 'tools/nightly-alert.sh'

FAKE_GH = r'''#!/usr/bin/env python3
import json, os, re, sys
args = sys.argv[1:]
with open(os.environ['FAKE_LOG'], 'a') as log:
    log.write(json.dumps(args) + '\n')
def out(text):
    if text:
        print(text)
if args[:1] == ['api']:
    run = re.search(r'/runs/(\d+)/jobs', args[1]).group(1)
    out(os.environ.get('FAKE_FAILED_' + run, ''))
elif args[:2] == ['run', 'list']:
    out(os.environ.get('FAKE_CRASH', ''))
elif args[:2] == ['issue', 'list']:
    out(os.environ.get('FAKE_ISSUE', ''))
'''

CRASH_GREEN = '900 success https://example.test/runs/900 2026-12-09T03:46:51Z'
CRASH_RED = '901 failure https://example.test/runs/901 2026-12-09T03:46:51Z'


def run(**env):
    with tempfile.TemporaryDirectory() as d:
        bin_dir = Path(d) / 'bin'
        bin_dir.mkdir()
        gh = bin_dir / 'gh'
        gh.write_text(FAKE_GH)
        gh.chmod(gh.stat().st_mode | stat.S_IEXEC)
        log = Path(d) / 'calls'
        full = dict(os.environ, PATH=f'{bin_dir}{os.pathsep}{os.environ["PATH"]}',
                    FAKE_LOG=str(log), GH_REPO='owner/repo', RUN_ID='100',
                    ASSIGNEE='owner', FAKE_CRASH=CRASH_GREEN)
        full.pop('NIGHTLY_ALERT_DRY_RUN', None)
        full.update(env)
        r = subprocess.run(['bash', str(SCRIPT)], env=full, capture_output=True, text=True)
        calls = [json.loads(line) for line in log.read_text().splitlines()] if log.exists() else []
        writes = [c for c in calls if c[:2] in (['issue', 'create'], ['issue', 'comment'],
                                                ['issue', 'close'], ['label', 'create'])]
        return r, writes


def body(call):
    return call[call.index('--body') + 1]


class NightlyAlert(unittest.TestCase):
    def test_a_red_night_opens_one_labelled_issue_naming_the_failed_job(self):
        r, writes = run(FAKE_FAILED_100='dependency advisories\nrust (macos-latest)')
        self.assertEqual(r.returncode, 0, r.stdout + r.stderr)
        create = [w for w in writes if w[:2] == ['issue', 'create']]
        self.assertEqual(len(create), 1, writes)
        c = create[0]
        self.assertEqual(c[c.index('--title') + 1], 'Nightly CI is failing')
        self.assertEqual(c[c.index('--label') + 1], 'nightly-ci')
        self.assertEqual(c[c.index('--assignee') + 1], 'owner')
        self.assertIn('- `dependency advisories`', body(c))
        self.assertIn('- `rust (macos-latest)`', body(c))
        self.assertIn('https://github.com/owner/repo/actions/runs/100', body(c))

    def test_a_second_red_night_comments_instead_of_opening_another(self):
        r, writes = run(FAKE_FAILED_100='dependency advisories', FAKE_ISSUE='7')
        self.assertEqual(r.returncode, 0, r.stdout + r.stderr)
        self.assertEqual([w[:3] for w in writes], [['issue', 'comment', '7']])

    def test_a_red_crash_night_is_reported_even_when_ci_is_green(self):
        r, writes = run(FAKE_CRASH=CRASH_RED, FAKE_FAILED_901='crash-save-loop (windows-latest)')
        self.assertEqual(r.returncode, 0, r.stdout + r.stderr)
        create = [w for w in writes if w[:2] == ['issue', 'create']]
        self.assertEqual(len(create), 1, writes)
        self.assertIn('- `crash-save-loop (windows-latest)`', body(create[0]))

    def test_a_green_night_closes_the_open_issue_and_otherwise_writes_nothing(self):
        r, writes = run(FAKE_ISSUE='7')
        self.assertEqual(r.returncode, 0, r.stdout + r.stderr)
        self.assertEqual([w[:3] for w in writes], [['issue', 'comment', '7'], ['issue', 'close', '7']])
        r, writes = run()
        self.assertEqual(r.returncode, 0, r.stdout + r.stderr)
        self.assertEqual(writes, [])


if __name__ == '__main__':
    unittest.main()
