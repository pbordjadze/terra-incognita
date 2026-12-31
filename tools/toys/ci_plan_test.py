#!/usr/bin/env python3
"""ci_plan.py's decisions on a small made-up repository, so a change to it can't quietly stop checking or
building something (steam press: regression; run by ci/lint.sh):

    python3 tools/toys/ci_plan_test.py      # exits 1 if a decision is wrong

Each case is a push to main or a branch touching some paths; the toys are Terra, Frost and Bats (which Terra
holds) and Swell (which it doesn't). Two of these were bugs once: a change to toys/terra-web alone checked nothing,
and a change to a held toy built that toy's IPA instead of Terra's. Then Terra's plans: how many jobs they are
dealt round, and which a branch that changed only a held toy plays (its own and Terra's, never fewer on main).
"""
import json
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

PLAN = Path(__file__).resolve().parent / 'ci_plan.py'

# (what the push touches, the ref, the commit's first line) -> what is checked, what is built, kit, apk
CASES = [
    (['toys/frost/src/lib.rs'], 'main', 'Frost: a fix', ['frost', 'terra'], ['terra'], False, True),
    (['toys/frost/src/lib.rs'], 'claude/x', 'Frost: a fix', ['frost', 'terra'], [], False, True),
    (['toys/swell/src/lib.rs'], 'main', 'Swell: a fix', ['swell', 'terra'], [], False, True),
    (['toys/terra-web/index.html'], 'claude/x', 'The page', ['terra'], [], False, True),
    (['toys/android/app/a.kt'], 'claude/x', 'Android', ['terra'], [], False, True),
    (['toys/crates/toy-kit/src/lib.rs'], 'claude/x', 'Kit', ['bats', 'frost', 'swell', 'terra'], [], True, True),
    (['tools/toys/x.py'], 'claude/x', 'A tool', ['bats', 'frost', 'swell', 'terra'], [], False, True),
    (['toys/frost/src/lib.rs'], 'claude/x', '[toys-ipa frost] Frost', ['frost', 'terra'], ['terra'], False, True),
    (['toys/swell/src/lib.rs'], 'claude/x', '[toys-ipa swell] Swell', ['swell', 'terra'], [], False, True),
    (['README.md'], 'main', 'Docs', [], [], False, False),
]


# Terra's plans in the made-up repository: Bats has sixteen, Frost two, and one is Terra's own
TERRA_PLANS = ['bats'] + [f'bats-{i:02}' for i in range(1, 16)] + ['frost', 'frost-two', 'start']
ALL = sorted(TERRA_PLANS)
# (what the push touches, the ref) -> Terra's jobs, and the plans they play between them
SHARD_CASES = [
    (['toys/frost/src/lib.rs'], 'main', 2, ALL),
    (['toys/frost/src/lib.rs'], 'claude/x', 1, ['frost', 'frost-two', 'start']),
    (['toys/frost/src/lib.rs', 'toys/terra/plans/frost.json'], 'claude/x', 1, ['frost', 'frost-two', 'start']),
    (['toys/terra/plans/bats-03.json'], 'claude/x', 1, ['bats-03', 'start']),
    (['toys/bats/src/lib.rs'], 'claude/x', 2, sorted(['start'] + [p for p in TERRA_PLANS if p.startswith('bats')])),
    (['toys/frost/src/lib.rs', 'toys/terra/src/doors.rs'], 'claude/x', 2, ALL),
    (['toys/frost/src/lib.rs', 'toys/crates/toy-kit/src/lib.rs'], 'claude/x', 2, ALL),
    (['toys/frost/src/lib.rs', 'toys/terra-web/index.html'], 'claude/x', 2, ALL),
    (['toys/swell/src/lib.rs'], 'claude/x', 1, ['start']),
    (['toys/frost/src/lib.rs', 'Globe/geo.png'], 'claude/x', 2, ALL),
    (['toys/frost/src/lib.rs', 'rust-toolchain.toml'], 'claude/x', 2, ALL),
]


# a toy, Owl, joining Terra as tools/toys/terra/register.py does it: the files before and after
LOCK = '# lock\nversion = 4\n\n[[package]]\nname = "terra"\nversion = "0.1.0"\ndependencies = [\n "bats",\n "frost",\n%s]\n\n' \
       '[[package]]\nname = "wgpu"\nversion = "%s"\nsource = "registry+https://github.com/rust-lang/crates.io-index"\n%s'
OWL_LOCK = '\n[[package]]\nname = "owl"\nversion = "0.1.0"\n'
PLAN_START = '{"restore": "{\\"camera\\":{\\"lon\\":1},\\"known\\":[%s]}", "seconds": %s}\n'
PLACES = ('fn doors() -> Vec<Door> {\n    all.extend(a());\n    all\n}\n\nfn a() -> Vec<Door> {\n    vec![\n        Door {\n'
          '            id: "frost",\n        },\n        Door {\n            id: "bats",\n        },\n    ]\n}\n')
JOIN_BASE = {
    'toys/Cargo.toml': '[workspace]\nmembers = ["terra", "frost", "bats", "swell"]\n\n[profile.release]\nopt-level = 3\n',
    'toys/Cargo.lock': LOCK % ('', '29.0.0', ''),
    'toys/terra/manifest.json': '{\n "_": "note",\n "files": {\n  "geo.png": "Globe/geo.png"\n }\n}\n',
    'toys/terra/src/doors/places.rs': PLACES,
    'toys/frost/src/lib.rs': 'pub const PLACE: (f64, f64) = (-120.0, 45.0);\n',
    'toys/bats/src/lib.rs': 'pub const PLACE: (f64, f64) = (10.0, 50.0);\n',
    'tools/toys/terra/manifest.py': "OWN = {}\nHELD = ['frost', 'bats']\nprint(1)\n",
    'toys/terra/plans/start.json': PLAN_START % ('\\"frost\\",\\"bats\\"', 10),
    'toys/terra/plans/frost.json': PLAN_START % ('\\"frost\\"', 10),
}
JOIN = {
    'toys/owl/toy.json': '{}\n',
    'toys/owl/plans/a.json': '{}\n',
    'toys/Cargo.toml': '[workspace]\nmembers = ["terra", "frost", "bats", "swell", "owl"]\n\n[profile.release]\nopt-level = 3\n',
    'toys/Cargo.lock': LOCK % (' "owl",\n', '29.0.0', OWL_LOCK),
    'toys/terra/Cargo.toml': '[dependencies]\nfrost = { path = "../frost" }\nbats = { path = "../bats" }\nowl = { path = "../owl" }\n',
    'toys/terra/manifest.json': '{\n "_": "note",\n "files": {\n  "geo.png": "Globe/geo.png",\n  "owl.png": "toys/owl/data/owl.png"\n }\n}\n',
    'toys/terra/src/doors/places.rs': PLACES.replace('    all\n}', '    all.extend(owls());\n    all\n}', 1)
    + '\n/// The owls.\nfn owls() -> Vec<Door> {\n    vec![Door {\n        id: "owl",\n        at: [owl::PLACE.0, owl::PLACE.1],\n    }]\n}\n',
    'toys/owl/src/lib.rs': 'pub const PLACE: (f64, f64) = (15.0, 48.0);\n',
    'tools/toys/terra/manifest.py': "OWN = {}\nHELD = ['frost', 'bats', 'owl']\nprint(1)\n",
    'toys/terra/plans/start.json': PLAN_START % ('\\"frost\\",\\"bats\\",\\"owl\\"', 10),
    'toys/terra/plans/owl.json': '{}\n',
    'toys/terra/plans/frost.json': PLAN_START % ('\\"frost\\",\\"owl\\"', 10),
}
JOIN_PLACES = JOIN['toys/terra/src/doors/places.rs']
# (what more the joining changes, beside JOIN) -> what is checked (None: every toy), and Terra's plans (None: all)
OWL = ['owl', 'terra']
# Owl's light is near Bats' (so Bats' Terra plans are played), far from Frost's
BATS_TOO = sorted(['owl', 'start'] + [p for p in TERRA_PLANS if p.startswith('bats')])
JOIN_CASES = [
    ({}, OWL, BATS_TOO),
    ({'toys/Cargo.toml': JOIN['toys/Cargo.toml'].replace('opt-level = 3', 'opt-level = 2')}, None, None),
    ({'toys/Cargo.lock': LOCK % (' "owl",\n', '29.0.1', OWL_LOCK)}, None, None),
    ({'tools/toys/terra/manifest.py': JOIN['tools/toys/terra/manifest.py'].replace('print(1)', 'print(2)')}, None, None),
    # (Terra itself changed: Terra checked whole)
    ({'toys/terra/src/doors/places.rs': JOIN['toys/terra/src/doors/places.rs'].replace('a()', 'b()')}, OWL, None),
    # (a plan changed past its known list: played, as any changed plan)
    ({'toys/terra/plans/start.json': PLAN_START % ('\\"frost\\",\\"bats\\",\\"owl\\"', 11)}, OWL, BATS_TOO),
    # (a plan knowing a light that was already there, beside the new one: a change, played)
    ({'toys/terra/plans/frost.json': PLAN_START % ('\\"frost\\",\\"bats\\",\\"owl\\"', 10)}, OWL, sorted(BATS_TOO + ['frost'])),
    # (places.rs doing more than adding Owl's door: Terra itself changed)
    ({'toys/terra/src/doors/places.rs': JOIN_PLACES + 'fn more() {}\n'}, OWL, None),
]


def git(repo, *args):
    return subprocess.run(['git', *args], cwd=repo, check=True, capture_output=True, text=True).stdout.strip()


def write(path, text):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text)


def repo_at(root):
    (root / 'tools' / 'toys').mkdir(parents=True)
    shutil.copy(PLAN, root / 'tools' / 'toys' / 'ci_plan.py')
    for toy in ('terra', 'frost', 'bats', 'swell'):
        write(root / 'toys' / toy / 'toy.json', '{}\n')
        write(root / 'toys' / toy / 'plans' / 'a.json', '{}\n')
    (root / 'toys' / 'terra' / 'plans' / 'a.json').unlink()
    for plan in TERRA_PLANS:
        write(root / 'toys' / 'terra' / 'plans' / f'{plan}.json', '{}\n')
    write(root / 'toys' / 'terra' / 'Cargo.toml', '[dependencies]\nfrost = { path = "../frost" }\nbats = { path = "../bats" }\n')
    for path, text in JOIN_BASE.items():
        write(root / path, text)
    git(root, 'init', '-q', '-b', 'main')
    git(root, 'add', '-A')
    git(root, '-c', 'user.name=t', '-c', 'user.email=t@t', 'commit', '-qm', 'base')
    git(root, 'update-ref', 'refs/remotes/origin/main', 'HEAD')


def decide(root, paths, ref, message):
    before = git(root, 'rev-parse', 'HEAD')
    for p in paths:
        write(root / p, f'{p} {before}\n')
    git(root, 'add', '-A')
    git(root, '-c', 'user.name=t', '-c', 'user.email=t@t', 'commit', '-qm', message)
    sha = git(root, 'rev-parse', 'HEAD')
    out = subprocess.run([sys.executable, str(root / 'tools' / 'toys' / 'ci_plan.py'), 'push', ref, before, sha, message],
                         cwd=root, check=True, capture_output=True, text=True).stdout
    got = dict(line.split('=', 1) for line in out.splitlines())
    return json.loads(got['check']), json.loads(got['ipa']), json.loads(got['kit']), json.loads(got['apk']), json.loads(got['shards'])


def join(root, more):
    """Owl joins Terra on a branch (and `more`): what is checked, and the plans Terra plays."""
    git(root, 'checkout', '-q', '-B', 'case', 'origin/main')
    before = git(root, 'rev-parse', 'HEAD')
    for path, text in {**JOIN, **more}.items():
        write(root / path, text)
    git(root, 'add', '-A')
    git(root, '-c', 'user.name=t', '-c', 'user.email=t@t', 'commit', '-qm', 'Owl joins')
    sha = git(root, 'rev-parse', 'HEAD')
    out = subprocess.run([sys.executable, str(root / 'tools' / 'toys' / 'ci_plan.py'), 'push', 'claude/x', before, sha, 'Owl'],
                         cwd=root, check=True, capture_output=True, text=True).stdout
    got = dict(line.split('=', 1) for line in out.splitlines())
    plans = sorted(p for j in json.loads(got['shards']) if j['toy'] == 'terra' for p in j['plans'].split())
    return json.loads(got['check']), plans


def joins(root):
    """The joining cases' wrong decisions."""
    bad = []
    # a toy joining Terra checks that toy and Terra (its plans not any one toy's, and the new toy's), not every
    # toy; anything more than joining is a change as before
    for more, check, plans in JOIN_CASES:
        got = join(root, more)
        want = (check or ['bats', 'frost', 'owl', 'swell', 'terra'], plans or sorted(ALL + ['owl']))
        if got != want:
            bad.append(f'Owl joining Terra (and {list(more)}): checked {got[0]}, Terra played {got[1]}; want {want}')
    # only a joining file outside any toy's folder (Swell added to HELD): Terra is still checked
    only = ('tools/toys/terra/manifest.py',)
    git(root, 'checkout', '-q', '-B', 'case', 'origin/main')
    before = git(root, 'rev-parse', 'HEAD')
    write(root / only[0], JOIN_BASE[only[0]].replace("'bats']", "'bats', 'swell']"))
    git(root, 'add', '-A')
    git(root, '-c', 'user.name=t', '-c', 'user.email=t@t', 'commit', '-qm', 'HELD only')
    sha = git(root, 'rev-parse', 'HEAD')
    out = subprocess.run([sys.executable, str(root / 'tools' / 'toys' / 'ci_plan.py'), 'push', 'claude/x', before, sha, 'HELD'],
                         cwd=root, check=True, capture_output=True, text=True).stdout
    got = json.loads(dict(line.split('=', 1) for line in out.splitlines())['check'])
    if 'terra' not in got:
        bad.append(f'only HELD changed: checked {got}, want Terra among them')
    return bad


def main():
    bad = []
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        repo_at(root)
        for paths, ref, message, check, ipa, kit, apk in CASES:
            # (each from main: a branch is judged on all it changed since it left main)
            git(root, 'checkout', '-q', '-B', 'case', 'origin/main')
            got = decide(root, paths, ref, message)[:4]
            if got != (check, ipa, kit, apk):
                bad.append(f'{paths} on {ref} ({message!r}): got check={got[0]} ipa={got[1]} kit={got[2]} apk={got[3]}, '
                           f'want check={check} ipa={ipa} kit={kit} apk={apk}')
        for paths, ref, jobs, plans in SHARD_CASES:
            # (each from main: Terra's plans are judged on all the branch changed since it left main)
            git(root, 'checkout', '-q', '-B', 'case', 'origin/main')
            terra = [j for j in decide(root, paths, ref, 'Plans')[4] if j['toy'] == 'terra']
            dealt = [p for j in terra for p in j['plans'].split()]
            got = (len(terra), sorted(dealt), all(j['of'] == len(terra) for j in terra))
            if got != (jobs, plans, True) or len(dealt) != len(set(dealt)):
                bad.append(f'{paths} on {ref}: Terra got {len(terra)} jobs playing {dealt}, want {jobs} playing {plans}')
        # a branch whose first push changed Terra and whose next changed only Frost (the first's run cancelled by the
        # second's) still plays every Terra plan
        git(root, 'checkout', '-q', '-B', 'case', 'origin/main')
        decide(root, ['toys/terra/src/doors.rs'], 'claude/x', 'Terra')
        terra = [j for j in decide(root, ['toys/frost/src/lib.rs'], 'claude/x', 'Frost')[4] if j['toy'] == 'terra']
        if sorted(p for j in terra for p in j['plans'].split()) != ALL:
            bad.append('a branch that changed Terra in an earlier push played only some of its plans')
        bad += joins(root)
        # a branch that changed Frost merges in a main that changed the kit (already checked on main): Frost and
        # Terra are checked, against the merged kit, not every toy
        git(root, 'checkout', '-q', '-B', 'case', 'origin/main')
        decide(root, ['toys/frost/src/lib.rs'], 'claude/x', 'Frost')
        git(root, 'checkout', '-q', '-B', 'kit-main', 'origin/main')
        decide(root, ['toys/crates/toy-kit/src/lib.rs'], 'main', 'Kit')
        git(root, 'update-ref', 'refs/remotes/origin/main', 'HEAD')
        git(root, 'checkout', '-q', 'case')
        before = git(root, 'rev-parse', 'HEAD')
        git(root, '-c', 'user.name=t', '-c', 'user.email=t@t', 'merge', '-q', '--no-edit', 'kit-main')
        sha = git(root, 'rev-parse', 'HEAD')
        out = subprocess.run([sys.executable, str(root / 'tools' / 'toys' / 'ci_plan.py'), 'push', 'claude/x', before, sha, 'Merge main'],
                             cwd=root, check=True, capture_output=True, text=True).stdout
        got = json.loads(dict(line.split('=', 1) for line in out.splitlines())['check'])
        if got != ['frost', 'terra']:
            bad.append(f'a branch merging in a main that changed the kit: checked {got}, want [frost, terra]')
        git(root, 'update-ref', 'refs/remotes/origin/main', git(root, 'rev-parse', 'main'))
    for line in bad:
        print(line)
    n = len(CASES) + len(SHARD_CASES) + 1 + len(JOIN_CASES) + 2
    print(f'ci_plan: {n - len(bad)} of {n} decisions right')
    return 1 if bad else 0


if __name__ == '__main__':
    sys.exit(main())
