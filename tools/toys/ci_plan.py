#!/usr/bin/env python3
"""Decides what toys.yml does for a push (or a run started by hand): which toys are checked on Linux
and which are built as IPAs on the shared macOS runners. Prints `check=<json list>`, `shards=<json list>`
(the check job's matrix), `ipa=<json list>`, `kit` and `apk` for $GITHUB_OUTPUT.

    python3 tools/toys/ci_plan.py <event> <ref-name> <before-sha> <sha> "<head commit message>" [<toy> <ipa>]

- checked: every toy whose own directory (toys/<toy>/) changed (and Terra, which holds them); every toy when the shared parts did
  (toys/crates, toys/ios, toys/Cargo.*, tools/toys, the workflow).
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
- shards: one check job a toy, except a toy with more plans than one job plays well inside GitHub's hour (Terra, which
  holds every toy and has a plan for each): its plans are dealt round one job for every PLANS_A_JOB of them, so the
  jobs grow with the toys instead of each job growing past the hour, each playing and flash-checking its own, with the
  tests, launch check and monkeys in the first: the same check, side by side.
- Terra's plans on a branch: when all the branch changed since main is toys Terra holds (their own directories, and
  perhaps Terra's plans for them), it plays its plans that aren't any one toy's (the first launch, the info, every
  light, the museum, hops and pinches) and the changed toys' own (`<toy>.json`, `<toy>-*.json`), not every toy's; its
  tests, launch check and monkeys run whole. On main, and when the branch changed anything else (Terra itself, the kit,
  the tools, the globe's data, Rust's version), it plays every plan. A toy's change can't reach another toy's plan, which opens only that toy.
- a toy joining Terra (tools/toys/terra/register.py): what it adds to the workspace's members, Cargo.lock (the new
  crates, and Terra's needing them), Terra's dependencies and manifest, a door in places.rs, together.rs or far_lands.rs (lines added, none
  changed), manifest.py's HELD and every Terra plan's `known` list is not a change to the shared parts or to Terra:
  the new toy is checked, and Terra, playing its plans that aren't any one toy's, the new toy's own, and those of
  the toys whose lights are near enough to gather with the new one's (NEAR_DEG), as for a change to a toy (on
  main, all of Terra's). It once checked every toy (each one's own, unchanged, alone), past
  600 job-minutes a toy at 50 toys, and so on for each of the ~110 coming. Anything more than adding is a change.
- kit: whether toy-kit changed (or a run started by hand): its library forms are built (no globe; web).
"""
import ast
import json
import re
import subprocess
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
TOYS = sorted(p.parent.name for p in (ROOT / 'toys').glob('*/toy.json'))
# the toys linked into Terra: they ship inside it, never as their own apps
HELD = set(re.findall(r'path = "\.\./([a-z0-9_-]+)"', (ROOT / 'toys' / 'terra' / 'Cargo.toml').read_text())) & set(TOYS)
# plans a check job plays (about a minute and a half a plan with its flashes, Dec 2026: ten keep a job, with the first
# job's tests and monkeys, well inside the hour); a toy with more is dealt across more jobs
PLANS_A_JOB = 10
SHARED = ('toys/crates/', 'toys/ios/', 'toys/Cargo.', 'tools/toys/', 'tools/kit/', '.github/workflows/toys.yml')



def show(rev, path):
    """The file at `rev`, or None where it isn't."""
    r = subprocess.run(['git', 'show', f'{rev}:{path}'], check=False, capture_output=True, text=True, cwd=ROOT)
    return r.stdout if r.returncode == 0 else None


def grown(old, new, key):
    """Whether `new` is `old` with only entries added under `key` (a dict's keys, or a list's items)."""
    a, b = old.get(key), new.get(key)
    rest = {k: v for k, v in old.items() if k != key} == {k: v for k, v in new.items() if k != key}
    if isinstance(a, dict) and isinstance(b, dict):
        return rest and all(b.get(k) == v for k, v in a.items())
    return rest and isinstance(a, list) and isinstance(b, list) and all(x in b for x in a)


def lock_grown(old, new):
    """Cargo.lock: every package as it was but Terra's dependencies, which may grow; the new ones the workspace's
    own (no source: a new crate from outside, or a version moved, may reach every toy)."""
    key = lambda p: (p['name'], p['version'])
    was = {key(p): p for p in old.get('package', [])}
    now = {key(p): p for p in new.get('package', [])}
    if {k: v for k, v in old.items() if k != 'package'} != {k: v for k, v in new.items() if k != 'package'} or not was.keys() <= now.keys():
        return False
    same = all(now[k] == p or (k[0] == 'terra' and grown(p, now[k], 'dependencies')) for k, p in was.items())
    return same and all('source' not in now[k] for k in now.keys() - was.keys())


def held_grown(old, new):
    """manifest.py: HELD's line alone changed, and only grew."""
    line = lambda t: next((ln for ln in t.splitlines() if ln.startswith('HELD = [')), None)
    a, b = line(old), line(new)
    if a is None or b is None or old.replace(a, '') != new.replace(b, ''):
        return False
    was, now = ast.literal_eval(a.split('=', 1)[1].strip()), ast.literal_eval(b.split('=', 1)[1].strip())
    return set(was) <= set(now)


def known_grown(old, new, fresh):
    """A Terra plan whose only change is its restore's `known` list gaining the new lights (`fresh`), no others."""
    a, b = json.loads(old), json.loads(new)
    ra, rb = json.loads(a.pop('restore', 'null') or 'null'), json.loads(b.pop('restore', 'null') or 'null')
    if a != b or not isinstance(ra, dict) or not isinstance(rb, dict) or not grown(ra, rb, 'known'):
        return False
    return set(rb['known']) - set(ra['known']) <= fresh and len(rb['known']) == len(set(rb['known']))


def door_ids(text):
    return re.findall(r'\bid: "(\w+)"', text)


def doors_added(old, new):
    """places.rs: new doors (each a whole `Door { .. }`, perhaps in a new group fn that doors() extends with) and
    nothing else: with them taken out, the rest the same but for spaces and commas (rustfmt's rewrapping)."""
    fresh = set(door_ids(new)) - set(door_ids(old))
    if not fresh or not set(door_ids(old)) <= set(door_ids(new)):
        return False
    for i in fresh:
        at = new.index(f'id: "{i}"')
        start = new.rindex('Door {', 0, at)
        depth, end = 0, start
        for end in range(start, len(new)):
            depth += {'{': 1, '}': -1}.get(new[end], 0)
            if depth == 0 and new[end] == '}':
                break
        new = new[:start] + new[end + 1:]
    groups = re.findall(r'fn (\w+)\(\) -> Vec<Door> \{\s*vec!\[[\s,]*\]\s*\}', new)
    for g in groups:
        if f'fn {g}()' in old:
            continue
        new = re.sub(r'(///[^\n]*\n)*fn ' + g + r'\(\) -> Vec<Door> \{\s*vec!\[[\s,]*\]\s*\}', '', new)
        new = new.replace(f'all.extend({g}());', '')
    bare = lambda t: re.sub(r'[\s,]', '', t)
    return bare(old) == bare(new)


# a toy joining Terra: the file, and how it may change and still be only that
JOINING = {
    'toys/Cargo.toml': lambda a, b: grown(tomllib.loads(a).get('workspace', {}), tomllib.loads(b).get('workspace', {}), 'members')
    and {k: v for k, v in tomllib.loads(a).items() if k != 'workspace'} == {k: v for k, v in tomllib.loads(b).items() if k != 'workspace'},
    'toys/Cargo.lock': lambda a, b: lock_grown(tomllib.loads(a), tomllib.loads(b)),
    'toys/terra/Cargo.toml': lambda a, b: grown(tomllib.loads(a), tomllib.loads(b), 'dependencies'),
    'toys/terra/manifest.json': lambda a, b: grown(json.loads(a), json.loads(b), 'files'),
    'toys/terra/src/doors/places.rs': doors_added,
    'toys/terra/src/doors/together.rs': doors_added,
    'toys/terra/src/doors/far_lands.rs': doors_added,
    'tools/toys/terra/manifest.py': held_grown,
}


def joining(files, a, b):
    """Those of `files` that between commits `a` and `b` only took in a new toy (JOINING; a Terra plan's `known`).
    Whatever can't be judged (a picture, a file that won't parse) is a change."""
    doors = [f for f in JOINING if f.startswith('toys/terra/src/doors/')]
    fresh = set(door_ids(''.join(show(b, f) or '' for f in doors))) - set(door_ids(''.join(show(a, f) or '' for f in doors)))
    plan = lambda f: f.startswith('toys/terra/plans/') and f.endswith('.json')
    out = set()
    for f in files:
        test = JOINING.get(f) or ((lambda x, y: known_grown(x, y, fresh)) if plan(f) else None)
        if test is None:
            continue
        if judged(test, a, b, f):
            out.add(f)
    return out


def judged(test, a, b, f):
    """`test` on file `f` at commits `a` and `b`: any failure to judge it (a picture, a file that won't parse) leaves
    it a change, which checks more, never less."""
    try:
        old, new = show(a, f), show(b, f)
        return old is not None and new is not None and bool(test(old, new))
    except Exception:  # noqa: BLE001 whatever fails to judge leaves the file a change: more checked, never less
        return False


def held_at(rev):
    """The toys Terra holds at commit `rev` (its Cargo.toml's path dependencies)."""
    return set(re.findall(r'path = "\.\./([a-z0-9_-]+)"', show(rev, 'toys/terra/Cargo.toml') or ''))


def place(toy):
    """A toy's place (lon, lat) from its `pub const PLACE`, or None (a toy of the whole globe)."""
    for path in sorted((ROOT / 'toys' / toy / 'src').rglob('*.rs')):
        m = re.search(r'pub const PLACE: \(f64, f64\) = \(\s*(-?[\d.]+),\s*(-?[\d.]+)\s*\)', path.read_text())
        if m:
            return float(m[1]), float(m[2])
    return None


# a new light may gather with lights this near (degrees of arc), and a touch meant for one of theirs then lands on the
# gathering: their Terra plans are played too (doors.rs GATHER is 2.6 lights' sizes, ~8 degrees at a plan's zoom)
NEAR_DEG = 20.0


def near(new, held):
    """The held toys whose lights a new one's may gather with: those within NEAR_DEG, and any with no place."""
    import math
    def arc(p, q):
        (x1, y1), (x2, y2) = [(math.radians(a), math.radians(b)) for a, b in (p, q)]
        c = math.sin(y1) * math.sin(y2) + math.cos(y1) * math.cos(y2) * math.cos(x1 - x2)
        return math.degrees(math.acos(max(-1.0, min(1.0, c))))
    spots = [place(t) for t in new]
    out = set()
    for t in held:
        q = place(t)
        if q is None or any(p is None or arc(p, q) <= NEAR_DEG for p in spots):
            out.add(t)
    return out


def owner(plan):
    """The held toy a Terra plan is about (`<toy>.json`, `<toy>-*.json`), or None for one about Terra itself."""
    return next((t for t in HELD if plan == t or plan.startswith(t + '-')), None)


def branch_files(files, sha):
    """This push's files and all the branch changed since it left main, less what only took in a new toy (judged
    against main), and the toys it brought onto Terra's Earth; None when git can't say."""
    try:
        base = subprocess.run(['git', 'merge-base', 'origin/main', sha], check=True, capture_output=True, text=True, cwd=ROOT).stdout.strip()
        since = subprocess.run(['git', 'diff', '--name-only', base, sha], check=True, capture_output=True, text=True, cwd=ROOT).stdout.split()
    except (subprocess.CalledProcessError, OSError):
        return None
    every = sorted(set(files + since))
    plain = joining(every, base, sha)
    return [f for f in every if f not in plain], held_at(sha) - held_at(base)


def only_toys(files):
    """Whether every file is in a toy's own directory or is one of Terra's plans: anything else (Terra, the globe's
    data, Rust's version, the tools, the frames) may move every toy's pictures."""
    toys = set(TOYS) - {'terra'}
    plan = lambda f: f.startswith('toys/terra/plans/') and f.endswith('.json')
    return all(plan(f) or any(f.startswith(f'toys/{t}/') for t in toys) for f in files)


def terra_focus(files, own, shared, ref, sha):
    """Terra's plans for this push: None for all of them, or the names of those it plays (see the docstring). Judged
    on everything the branch changed since it left main, not this push alone: a run cancelled by the next push would
    otherwise leave a change to Terra itself never played whole."""
    if ref == 'main' or shared or 'terra' not in TOYS:
        return None
    got = branch_files(files, sha)
    if got is None:
        return None
    files, newcomers = got
    if not only_toys(files):
        return None
    held = HELD - {'terra'}
    changed = {Path(f).stem for f in files if f.startswith('toys/terra/plans/')}
    touched = {t for t in held if any(f.startswith(f'toys/{t}/') for f in files)}
    touched |= near(newcomers, held) if newcomers else set()
    plans = sorted(p.stem for p in (ROOT / 'toys' / 'terra' / 'plans').glob('*.json'))
    mine = [p for p in plans if owner(p) is None or owner(p) in touched or p in changed]
    return mine if len(mine) < len(plans) else None


def plans_of(toy, focus):
    names = sorted(p.stem for p in (ROOT / 'toys' / toy / 'plans').glob('*.json'))
    return focus if toy == 'terra' and focus is not None else names


event, ref, before, sha, message = sys.argv[1:6]
focus = None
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
    unknown = False
    try:
        if set(before) == {'0'} or ref != 'main':
            # a branch: everything it changed since it left main, judged from where it meets main now (a new
            # branch's head commit alone may be a docs line, and a kit change earlier on the branch would go
            # unchecked; and a push that merges main in brings main's own changes, already checked there, which
            # judged from the last push made every toy's check run again, Dec 30 2026). A toy the branch touches
            # is still checked, against the kit as merged; a branch that changes the kit still checks every toy.
            before = subprocess.run(['git', 'merge-base', 'origin/main', sha], check=True, capture_output=True, text=True, cwd=ROOT).stdout.strip()
        files = subprocess.run(['git', 'diff', '--name-only', before, sha], check=True, capture_output=True, text=True, cwd=ROOT).stdout.split()
    except (subprocess.CalledProcessError, OSError):
        # what changed can't be told (no main to meet, or a lost commit): check every toy rather than guess
        files = subprocess.run(['git', 'show', '--name-only', '--format=', sha], check=True, capture_output=True, text=True, cwd=ROOT).stdout.split()
        unknown = True
    own = [t for t in TOYS if any(f.startswith(f'toys/{t}/') for f in files)]
    plain = joining(files, before, sha)
    shared = any(f.startswith(SHARED) for f in files if f not in plain)
    check = TOYS if shared or unknown else own
    # Terra holds the other toys (toys/terra): a change to any of them is checked inside it too
    # (and so is a push of joining files alone, outside any toy's folder: HELD, members, the lock, which were
    # shared before and must not go unchecked)
    if (own or plain) and 'terra' in TOYS and 'terra' not in check:
        check = check + ['terra']
    # Terra on the web (toys/terra-web, not a toy of its own): checked as Terra, whose check builds it
    if any(f.startswith(('toys/terra-web/', 'toys/android/', 'toys/terra-android/')) for f in files) and 'terra' not in check:
        check = check + ['terra']
    build = sorted(set((own if ref == 'main' else []) + named))
    check = sorted(set(check + build))
    kit = any(f.startswith('toys/crates/toy-kit/') for f in files)
    focus = terra_focus(files, own, shared, ref, sha)
# Terra is the only toy app: a held toy is built as Terra, any other toy not at all
build = ['terra'] if any(t == 'terra' or t in HELD for t in build) else []
check = sorted(set(check + build))
print(f'check={json.dumps(check)}')
# shard counts from 1; `part` names a dealt job and its artifact (empty for a toy checked in one job); `plans` the
# job's own share of its toy's plans this push plays, by name: every n-th from its own (all of the toy's, unless
# Terra's are focused)
shards = []
for t in check:
    names = plans_of(t, focus)
    n = max(1, -(-len(names) // PLANS_A_JOB))
    shards += [{'toy': t, 'shard': i, 'of': n, 'part': f'-{i}' if n > 1 else '', 'plans': ' '.join(names[i - 1::n])} for i in range(1, n + 1)]
print(f'shards={json.dumps(shards)}')
print(f'ipa={json.dumps(build)}')
print(f'kit={json.dumps(kit)}')
print(f'apk={json.dumps("terra" in check)}')
