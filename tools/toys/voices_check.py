#!/usr/bin/env python3
"""Every toy on Terra's globe has its own sound (painting-company, the period voices): fails, naming the
toy, when one of the toys Terra's doors open (toys/terra/src/doors/*.rs) has no `fn synth` in its
crate, no plan that records its sound (`"audio": true`), or no account of its sound in its SOURCES.md
(a heading or line beginning "The sound"). What a toy's sound should be is in docs/voices.md. Run by
ci/lint.sh.

    python3 tools/toys/voices_check.py
"""
import json
import re
import sys

from switches_check import ROOT, TOYS, held_crates


def problems() -> list[str]:
    places = ''.join(p.read_text() for p in sorted((TOYS / 'terra' / 'src' / 'doors').glob('*.rs')))
    opened = re.findall(r'rooms::open::<(\w+)::\w+>', places)
    crates = held_crates()
    out = []
    if not opened:
        out.append('no doors found in toys/terra/src/doors/*.rs (has its shape changed?)')
    for name in opened:
        crate = crates.get(name)
        if crate is None:
            out.append(f'{name}: a door opens it, but toys/terra/Cargo.toml does not link it by path')
            continue
        source = ''.join(p.read_text() for p in (crate / 'src').rglob('*.rs'))
        if not re.search(r'\bfn synth\s*\(', source):
            out.append(f'{name}: no `fn synth` (Toy::synth) in {crate.relative_to(ROOT)}/src')
        plans = sorted((crate / 'plans').glob('*.json'))
        if not any(json.loads(p.read_text()).get('audio') for p in plans):
            out.append(f'{name}: no plan in {(crate / "plans").relative_to(ROOT)} records its sound ("audio": true)')
        sources = crate / 'SOURCES.md'
        if not sources.exists() or not re.search(r'^(#+ |- \*\*)The sound', sources.read_text(), re.MULTILINE):
            out.append(f'{name}: {sources.relative_to(ROOT)} has no "The sound" heading or line')
    return out


if __name__ == '__main__':
    found = problems()
    for p in found:
        print(f'voices: {p}')
    if found:
        print('Every toy on Terra\'s globe has its own sound, voiced in its style\'s period means (docs/voices.md).')
        sys.exit(1)
    print(f'voices: every toy on the globe has its sound ({len(re.findall("rooms::open::", "".join(p.read_text() for p in sorted((TOYS / "terra/src/doors").glob("*.rs")))))})')
