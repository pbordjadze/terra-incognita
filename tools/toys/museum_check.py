#!/usr/bin/env python3
"""Every toy on Terra's globe has its museum card (`Toy::museum`, toy-kit museum.rs `Exhibit`): the sheet's museum
wings, a wall label for the film or process its look follows, for the real thing it shows and for the place where it
happens, each with a way to go and see the original (an https link, opened in the system's browser; nothing of the original
is bundled). Fails, naming the toy, when one of the toys Terra's doors open (toys/terra/src/doors/places.rs) has
no `fn museum`, no `Exhibit::real(` or `Exhibit::place(` with a `.see(` link (nor `Exhibit::look(`, for a toy with
`fn style`), or a link that is not https. A sound
label (`Exhibit::sound(`) is asked of every toy whose sound follows a period voice once it is revoiced: when
tools/toys/voices_check.py is present, a toy off its REVOICING list needs one too. Every look, sound and real label
says where on the Earth its work comes from, for that wing's globe in Terra (toys/terra/src/halls): `.at(lon, lat)`
(where the film was made, the instrument or machine came from, the study was done) or `.here()` (the label names
nowhere else: the toy's own place). A traditional game's label (`Exhibit::game(`, its light in the Games wing)
needs `.at(lon, lat)` where the game began and a `.see(` link. Run by ci/lint.sh.

    python3 tools/toys/museum_check.py
"""
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
TOYS = ROOT / 'toys'
SEE = re.compile(r'\.see\(\s*"(?:[^"\\]|\\.)*"\s*,\s*"([^"]*)"')


def held_crates() -> dict[str, Path]:
    """Each crate Terra links, by name, and its directory."""
    cargo = (TOYS / 'terra' / 'Cargo.toml').read_text()
    return {name: (TOYS / 'terra' / path).resolve() for name, path in re.findall(r'^(\w+) = \{ path = "([^"]+)" \}', cargo, re.MULTILINE)}


def revoicing() -> set[str] | None:
    """The toys still to be revoiced (voices_check.py's REVOICING), or None without that check."""
    voices = ROOT / 'tools' / 'toys' / 'voices_check.py'
    if not voices.exists():
        return None
    m = re.search(r'REVOICING\s*=\s*[\{\[\(]([^\}\]\)]*)', voices.read_text())
    return set(re.findall(r'[\'"](\w+)[\'"]', m.group(1))) if m else set()


def labels(source: str, kind: str) -> list[str]:
    """Each `Exhibit::<kind>(` label in the source, up to the next label or the function's end."""
    return re.findall(rf'Exhibit::{kind}\((.*?)(?=Exhibit::|\n\s*\]|\n    \}})', source, re.DOTALL)


def title_of(found: str) -> str:
    """The label's title, quoted, for a message ('' if it can't be read)."""
    title = re.match(r'\s*"((?:[^"\\]|\\.)*)"', found)
    return f' "{title.group(1)}"' if title else ''


def places_said(name: str, source: str) -> list[str]:
    """Where each label says its work comes from, for its wing's globe in Terra (toys/terra/src/halls)."""
    out = []
    for kind in ('look', 'sound', 'real'):
        for found in labels(source, kind):
            if not re.search(r'\.at\(|\.here\(\)', found):
                out.append(f'{name}: its `Exhibit::{kind}(` label{title_of(found)} says nowhere: add `.at(lon, lat)` where it comes from, or `.here()`')
    # a game's label is the light in the Games wing: it names where the game began, never the toy's own place
    for found in labels(source, 'game'):
        if not re.search(r'\.at\(', found) or not re.search(r'\.see\(', found):
            out.append(f'{name}: its `Exhibit::game(` label{title_of(found)} needs `.at(lon, lat)` where the game began and a `.see(` link')
    return out


def problems() -> list[str]:
    places = (TOYS / 'terra' / 'src' / 'doors' / 'places.rs').read_text()
    opened = re.findall(r'rooms::open::<(\w+)::\w+>', places)
    crates = held_crates()
    unvoiced = revoicing()
    out = []
    if not opened:
        out.append('no doors found in toys/terra/src/doors/places.rs (has its shape changed?)')
    for name in opened:
        crate = crates.get(name)
        if crate is None:
            out.append(f'{name}: a door opens it, but toys/terra/Cargo.toml does not link it by path')
            continue
        # (comment lines left out, so a label only mentioned in one does not count)
        source = re.sub(r'(?m)^\s*//.*$', '', ''.join(p.read_text() for p in sorted((crate / 'src').rglob('*.rs'))))
        where = crate.relative_to(ROOT)
        if not re.search(r'\bfn museum\s*\(', source):
            out.append(f'{name}: no `fn museum` (Toy::museum) in {where}/src')
            continue
        # (a look label for a toy drawn in a style from animation's history: one in its own look has none)
        kinds = ('look', 'real', 'place') if re.search(r'\bfn style\s*\(', source) else ('real', 'place')
        for kind in kinds:
            found = labels(source, kind)
            if not found:
                out.append(f'{name}: no `Exhibit::{kind}(` label')
            elif not any(SEE.search(f) for f in found):
                out.append(f'{name}: its `Exhibit::{kind}(` label has no `.see(` link to the original')
        if unvoiced is not None and name not in unvoiced and not labels(source, 'sound'):
            out.append(f'{name}: revoiced, but no `Exhibit::sound(` label for its voice')
        out += places_said(name, source)
        for url in SEE.findall(source):
            if not url.startswith('https://'):
                out.append(f'{name}: a museum link is not https: {url}')
    return out


if __name__ == '__main__':
    found = problems()
    for p in found:
        print(f'museum: {p}')
    if found:
        print('Every toy on Terra\'s globe has its museum card: a label for its look, the real thing and its place, each with a link (toys/README.md).')
        sys.exit(1)
    print(f'museum: every toy on the globe has its card ({len(re.findall("rooms::open::", (TOYS / "terra/src/doors/places.rs").read_text()))})')
