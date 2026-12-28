#!/usr/bin/env python3
"""ci_plan.py's decisions on a small made-up repository, so a change to it can't quietly stop checking or
building something (steam press: regression; run by ci/lint.sh):

    python3 tools/toys/ci_plan_test.py      # exits 1 if a decision is wrong

Each case is a push to main or a branch touching some paths; the toys are Terra, Frost (which Terra holds)
and Swell (which it doesn't). Two of these were bugs once: a change to toys/terra-web alone checked nothing,
and a change to a held toy built that toy's IPA instead of Terra's.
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
    (['toys/crates/toy-kit/src/lib.rs'], 'claude/x', 'Kit', ['frost', 'swell', 'terra'], [], True, True),
    (['tools/toys/x.py'], 'claude/x', 'A tool', ['frost', 'swell', 'terra'], [], False, True),
    (['toys/frost/src/lib.rs'], 'claude/x', '[toys-ipa frost] Frost', ['frost', 'terra'], ['terra'], False, True),
    (['toys/swell/src/lib.rs'], 'claude/x', '[toys-ipa swell] Swell', ['swell', 'terra'], [], False, True),
    (['README.md'], 'main', 'Docs', [], [], False, False),
    # a crate beside the toys that is no toy (toys/against): the toys that name it are checked
    (['toys/against/src/lib.rs'], 'claude/x', 'A loop', ['swell', 'terra'], [], False, True),
]


def git(repo, *args):
    return subprocess.run(['git', *args], cwd=repo, check=True, capture_output=True, text=True).stdout.strip()


def write(path, text):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text)


def repo_at(root):
    (root / 'tools' / 'toys').mkdir(parents=True)
    shutil.copy(PLAN, root / 'tools' / 'toys' / 'ci_plan.py')
    for toy in ('terra', 'frost', 'swell'):
        write(root / 'toys' / toy / 'toy.json', '{}\n')
    write(root / 'toys' / 'terra' / 'Cargo.toml', '[dependencies]\nfrost = { path = "../frost" }\n')
    write(root / 'toys' / 'swell' / 'Cargo.toml', '[dependencies]\nagainst = { path = "../against" }\n')
    git(root, 'init', '-q', '-b', 'main')
    git(root, 'add', '-A')
    git(root, '-c', 'user.name=t', '-c', 'user.email=t@t', 'commit', '-qm', 'base')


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
    return json.loads(got['check']), json.loads(got['ipa']), json.loads(got['kit']), json.loads(got['apk'])


def main():
    bad = []
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        repo_at(root)
        for paths, ref, message, check, ipa, kit, apk in CASES:
            got = decide(root, paths, ref, message)
            if got != (check, ipa, kit, apk):
                bad.append(f'{paths} on {ref} ({message!r}): got check={got[0]} ipa={got[1]} kit={got[2]} apk={got[3]}, '
                           f'want check={check} ipa={ipa} kit={kit} apk={apk}')
    for line in bad:
        print(line)
    print(f'ci_plan: {len(CASES) - len(bad)} of {len(CASES)} decisions right')
    return 1 if bad else 0


if __name__ == '__main__':
    sys.exit(main())
