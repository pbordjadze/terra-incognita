#!/usr/bin/env python3
"""Every toy on Terra's globe is drawn in its own style from animation's history (toys/README.md): fails,
naming the toy, when one of the toys Terra's doors open (toys/terra/src/doors/*.rs) has no `fn style`
(Toy::style, the info sheet's "Drawn in the style of ..." line), no `info::Style { name: "..", .. }` declared in
its crate, a style another toy on the globe already has, or no row in docs/voices.md's table of the toys (its
door's name first, then the style and the sound voiced in its period's means). A style is done the long way,
with the original's tools and process, not as a filter: that is the reviewer's to judge, not this check's.
Run by ci/lint.sh.

    python3 tools/toys/styles_check.py
"""
import re
import sys

from switches_check import ROOT, TOYS, held_crates

STYLE = re.compile(r'\bStyle\s*\{\s*name:\s*"((?:[^"\\]|\\.)*)"')


def doors() -> list[tuple[str, str]]:
    """Each toy a door opens: its crate's name and the door's name."""
    places = ''.join(p.read_text() for p in sorted((TOYS / 'terra' / 'src' / 'doors').glob('*.rs')))
    out = []
    for block in re.split(r'\bDoor\s*\{', places)[1:]:
        name = re.search(r'\bname:\s*"((?:[^"\\]|\\.)*)"', block)
        crate = re.search(r'rooms::open::<(\w+)::\w+>', block)
        if name and crate:
            out.append((name.group(1), crate.group(1)))
    return out


def voiced_rows() -> dict[str, str]:
    """docs/voices.md's table of the toys: each row's toy and its style column."""
    text = (ROOT / 'docs' / 'voices.md').read_text()
    table = text.split('## The toys', 1)[-1]
    rows = {}
    for line in table.splitlines():
        cells = [c.strip() for c in line.strip().strip('|').split('|')]
        if line.startswith('|') and len(cells) >= 2 and not set(cells[0]) <= set('-: '):
            rows[cells[0]] = cells[1]
    return rows


def problems() -> list[str]:
    opened = doors()
    crates = held_crates()
    rows = voiced_rows()
    out = []
    if not opened:
        out.append('no doors found in toys/terra/src/doors/*.rs (has its shape changed?)')
    seen: dict[str, str] = {}
    for door, name in opened:
        crate = crates.get(name)
        if crate is None:
            out.append(f'{name}: a door opens it, but toys/terra/Cargo.toml does not link it by path')
            continue
        # (comment lines left out, so a style only mentioned in one does not count)
        source = re.sub(r'(?m)^\s*//.*$', '', ''.join(p.read_text() for p in sorted((crate / 'src').rglob('*.rs'))))
        where = crate.relative_to(ROOT)
        if not re.search(r'\bfn style\s*\(', source):
            out.append(f'{name}: no `fn style` (Toy::style) in {where}/src: every toy is drawn in a style from animation\'s history')
            continue
        styles = sorted(set(STYLE.findall(source)))
        if not styles:
            out.append(f'{name}: `fn style` but no `Style {{ name: "..", .. }}` declared in {where}/src')
            continue
        for style in styles:
            if style in seen:
                out.append(f'{name}: its style "{style}" is already {seen[style]}\'s: each toy has its own')
            else:
                seen[style] = name
        if door not in rows:
            out.append(f'{name}: no row for "{door}" in docs/voices.md\'s table of the toys (its style and its period sound)')
        elif rows[door].lower() in ('', 'none'):
            out.append(f'{name}: its row in docs/voices.md names no style')
    return out


if __name__ == '__main__':
    found = problems()
    for p in found:
        print(f'styles: {p}')
    if found:
        print('Every toy on Terra\'s globe is drawn in its own style from animation\'s history, with its sound in that '
              'style\'s period means (docs/voices.md, toys/README.md).')
        sys.exit(1)
    print(f'styles: every toy on the globe has its own style ({len(doors())})')
