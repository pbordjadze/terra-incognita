#!/usr/bin/env python3
"""Decides what toys.yml does for a push (or a run started by hand): which toys are checked on Linux
and which are built as IPAs on the shared macOS runners. Prints `check=<json list>`, `shards=<json list>`
(the check job's matrix), `ipa=<json list>`, `kit` and `apk` for $GITHUB_OUTPUT.

    python3 tools/toys/ci_plan.py <event> <ref-name> <before-sha> <sha> "<head commit message>" [<toy> <ipa>]

- checked: every toy whose own directory (toys/<toy>/) changed (and Terra, which holds them); every toy when the shared parts did
  (toys/crates, toys/ios, toys/Cargo.*, tools/toys, the workflow); and every toy that names a shared crate beside
  the toys (toys/<crate>/ with no toy.json, such as toys/against, the wrong-way loop) as a path dependency when
  that crate did.
- built: on main, every toy whose own directory changed (one IPA a toy a merge: a round's merge is one
  build), plus any named; on a branch only the toys named by `[toys-ipa <toy> ...]` (or `all`) in the
  commit's first line. A run started by hand checks its `toy` (or all) and builds it when `ipa`.
  Terra is the only toy app: a toy it holds (a path dependency of toys/terra/Cargo.toml) is built as Terra,
  and a toy it doesn't hold is never built for the phone (checked on Linux only), so the shared macOS
  runners make one IPA, not one a toy.
- web: a change to toys/terra-web checks Terra; its check is followed by the web build and every toy opened in it
  (pushed to the `web` branch on main only).
- apk: Terra for Android (toys/android, toys/terra-android) is built and opened in an emulator whenever Terra is
  checked; a change to either checks Terra.
- shards: one check job a toy, except a toy with more plans than one job plays within GitHub's hour (Terra, which
  holds every toy and has a plan for each): its plans are dealt round its SHARDS jobs, each playing and flash-checking
  its own, with the tests, launch check and monkeys in the first. Nothing is skipped; it is the same check, side by side.
- kit: whether toy-kit changed (or a run started by hand): its library forms are built (no globe; web).
"""
import json
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
TOYS = sorted(p.parent.name for p in (ROOT / 'toys').glob('*/toy.json'))
# the toys linked into Terra: they ship inside it, never as their own apps
HELD = set(re.findall(r'path = "\.\./([a-z0-9_-]+)"', (ROOT / 'toys' / 'terra' / 'Cargo.toml').read_text())) & set(TOYS)
# toys whose plans are dealt across several check jobs (about a minute a plan; ~10 plans a job keeps one well
# inside the hour with its flashes)
SHARDS = {'terra': 6}
# crates beside the toys that are not toys (toys/against): the toys whose Cargo.toml names each one
USERS: dict[str, list[str]] = {}
for _t in TOYS:
    _cargo = ROOT / 'toys' / _t / 'Cargo.toml'
    for _dep in re.findall(r'path = "\.\./([a-z0-9_-]+)"', _cargo.read_text() if _cargo.exists() else ''):
        if _dep not in TOYS:
            USERS.setdefault(_dep, []).append(_t)
SHARED = ('toys/crates/', 'toys/ios/', 'toys/Cargo.', 'tools/toys/', 'tools/kit/', '.github/workflows/toys.yml')

event, ref, before, sha, message = sys.argv[1:6]
named = []
m = re.search(r'\[toys-ipa ([^\]]*)\]', message.splitlines()[0] if message else '')
if m:
    named = TOYS if m.group(1).strip() == 'all' else [t for t in m.group(1).split() if t in TOYS]

if event == 'workflow_dispatch':
    toy, ipa = (sys.argv[6:8] + ['', 'false'])[:2]
    check = [toy] if toy in TOYS else TOYS
    build = check if ipa == 'true' else []
    kit = True
else:
    try:
        if set(before) == {'0'}:
            # a new branch: everything it changed since it left main (its head commit alone may be a
            # docs line, and a kit change earlier on the branch would go unchecked)
            before = subprocess.run(['git', 'merge-base', 'origin/main', sha], check=True, capture_output=True, text=True, cwd=ROOT).stdout.strip()
        files = subprocess.run(['git', 'diff', '--name-only', before, sha], check=True, capture_output=True, text=True, cwd=ROOT).stdout.split()
    except (subprocess.CalledProcessError, OSError):
        files = subprocess.run(['git', 'show', '--name-only', '--format=', sha], check=True, capture_output=True, text=True, cwd=ROOT).stdout.split()
    own = [t for t in TOYS if any(f.startswith(f'toys/{t}/') for f in files)]
    own = sorted(set(own + [t for lib, users in USERS.items() if any(f.startswith(f'toys/{lib}/') for f in files) for t in users]))
    shared = any(f.startswith(SHARED) for f in files)
    check = TOYS if shared else own
    # Terra holds the other toys (toys/terra): a change to any of them is checked inside it too
    if own and 'terra' in TOYS and 'terra' not in check:
        check = check + ['terra']
    # Terra on the web (toys/terra-web, not a toy of its own): checked as Terra, whose check builds it
    if any(f.startswith(('toys/terra-web/', 'toys/android/', 'toys/terra-android/')) for f in files) and 'terra' not in check:
        check = check + ['terra']
    build = sorted(set((own if ref == 'main' else []) + named))
    check = sorted(set(check + build))
    kit = any(f.startswith('toys/crates/toy-kit/') for f in files)
# Terra is the only toy app: a held toy is built as Terra, any other toy not at all
build = ['terra'] if any(t == 'terra' or t in HELD for t in build) else []
check = sorted(set(check + build))
print(f'check={json.dumps(check)}')
# shard counts from 1; `part` names a dealt job and its artifact (empty for a toy checked in one job)
shards = [{'toy': t, 'shard': i, 'of': n, 'part': f'-{i}' if n > 1 else ''} for t in check for n in [SHARDS.get(t, 1)] for i in range(1, n + 1)]
print(f'shards={json.dumps(shards)}')
print(f'ipa={json.dumps(build)}')
print(f'kit={json.dumps(kit)}')
print(f'apk={json.dumps("terra" in check)}')
