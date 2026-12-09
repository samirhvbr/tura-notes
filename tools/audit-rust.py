#!/usr/bin/env python3
"""Audit every tracked Cargo.lock, and check whether chrono is used on any target.

The workspace lock is not the only one: `tools/updater-verify` has its own, and
until 1.12.24 nothing audited it. It carried serde_json 1.0.151 and a yanked
serde through the advisories of December 2026 and nobody saw. Every lock git
tracks is audited now, so the next one added is covered without anyone
remembering to list it.
"""

import subprocess
import sys
from pathlib import Path

root = Path(__file__).resolve().parents[1]
packages = subprocess.check_output(
    ["cargo", "tree", "--color", "never", "--locked", "--workspace", "--all-features", "--target", "all",
     "--prefix", "none", "--format", "{p}"],
    cwd=root, text=True,
).splitlines()
if not packages:
    sys.exit("cargo tree returned no packages")

audit = ["cargo", "audit", "--deny", "warnings"]
# Cargo locks serde_with's optional chrono adapter even when no workspace
# feature builds it. If any target starts using it, report the advisory again.
if not any(package.startswith("chrono v") for package in packages):
    audit.extend(["--ignore", "RUSTSEC-2026-0543"])
failed = subprocess.run(audit, cwd=root).returncode != 0

# The other locks are audited from their own directory, so the workspace's
# `.cargo/audit.toml` exemptions do not reach them, and with the database the
# first run just fetched.
tracked = subprocess.check_output(["git", "ls-files", "-z"], cwd=root, text=True).split("\0")
others = sorted(p for p in tracked if Path(p).name == "Cargo.lock" and p != "Cargo.lock")
for lock in others:
    print(f"\naudit-rust: {lock}", flush=True)
    if subprocess.run(["cargo", "audit", "--deny", "warnings", "--no-fetch"],
                      cwd=root / Path(lock).parent).returncode != 0:
        failed = True
sys.exit(1 if failed else 0)
