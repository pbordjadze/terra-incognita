#!/usr/bin/env python3
"""Terra's acknowledgements: the data, the font and every Rust crate the app links, with the notices their
licences ask to travel with the app (MIT and BSD ask for theirs in every copy; CC BY and ODbL for credit).

    cd toys && cargo fetch            # the crates' own licence files, from the registry
    python3 tools/toys/notices.py     # writes ACKNOWLEDGEMENTS.md and toys/ios/Settings.bundle/
    python3 tools/toys/notices.py --check   # fails if either is out of date with Cargo.lock or DATA below

Run it whenever Cargo.lock changes or a toy brings data with a licence that asks for credit (add its line to
DATA). ACKNOWLEDGEMENTS.md is the page the owner's site serves for the store listing; the Settings bundle is
the same text in the iPhone's own Settings app (Settings › Apps › Terra Forma › Acknowledgements), the
canonical place for it, which toys/ios/build.sh copies into the app.
"""
import json
import plistlib
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
OUT_MD = ROOT / 'ACKNOWLEDGEMENTS.md'
OUT_BUNDLE = ROOT / 'toys' / 'ios' / 'Settings.bundle'

# The data Terra ships and the credit each source asks for (tools/globe, tools/ocean, the toys' SOURCES.md).
DATA = [
    ('Natural Earth', 'Coasts, borders, rivers, lakes, regions and places. Public domain. naturalearthdata.com'),
    ('GEBCO', ('Elevation and the sea floor: the GEBCO_08 Grid (GEBCO Compilation Group), as NASA Visible '
     'Earth\'s elevation and bathymetry images. gebco.net')),
    ('NASA Earth Observatory', ('Blue Marble Next Generation (the ground) and Earth at Night 2016 (the night '
     'lights: Joshua Stevens, using Suomi NPP VIIRS data from Miguel Román, NASA GSFC). Public domain.')),
    ('NSIDC', 'Sea Ice Index, version 4 (G02135): the months\' sea ice. nsidc.org'),
    ('NOAA Global Drifter Program', ('Near-surface current climatology (Laurindo, Mariano and Lumpkin, 2017, '
     'Deep-Sea Research I 124), version 3.10. This study used data collected and made freely available by the '
     'NOAA Global Drifter Program (aoml.noaa.gov/phod/gdp), accessed from erddap.aoml.noaa.gov/gdp. '
     'CC BY 4.0.')),
    ('OpenStreetMap', ('Shibuya Crossing (The Scramble) and Flagstaff\'s streets and lights (Dark Sky): '
     '© OpenStreetMap contributors, ODbL 1.0. openstreetmap.org/copyright')),
    ('ISPRA and EMODnet Physics', 'The Lido tide gauge, Venice, November 2019 (Acqua Alta), CC BY-SA 4.0.'),
    ('Libertinus Serif', 'The type. SIL Open Font License 1.1; its licence follows below.'),
    ('Yuji Syuku', ('The shogi pieces\' names, written in it (Kinuta Font Factory). Copyright 2021 The Yuji Project '
     'Authors (github.com/Kinutafontfactory/Yuji). SIL Open Font License 1.1.')),
    ('LXGW WenKai TC', ('The characters carved on the xiangqi discs and the river, drawn from LXGW WenKai TC Bold '
     '(LXGW and its contributors, github.com/lxgw/LxgwWenkaiTC) as pictures; the font itself is not bundled. '
     'SIL Open Font License 1.1.')),
]


def crates():
    """The crates Terra links on the iPhone (normal dependencies only), each with its licence and text."""
    meta = json.loads(subprocess.run(
        ['cargo', 'metadata', '--format-version', '1', '--locked', '--filter-platform', 'aarch64-apple-ios'],
        cwd=ROOT / 'toys', capture_output=True, text=True, check=True).stdout)
    nodes = {n['id']: n for n in meta['resolve']['nodes']}
    pkgs = {p['id']: p for p in meta['packages']}
    root = next(p['id'] for p in meta['packages'] if p['name'] == 'terra')
    seen, stack = set(), [root]
    while stack:
        i = stack.pop()
        if i in seen:
            continue
        seen.add(i)
        # (normal dependencies only, and not a proc-macro's: those run at build time and aren't in the app)
        stack += [d['pkg'] for d in nodes[i]['deps'] if any(k['kind'] is None for k in d['dep_kinds'])
                  and not any('proc-macro' in t['kind'] for t in pkgs[d['pkg']]['targets'])]
    out = []
    for p in sorted((pkgs[i] for i in seen if pkgs[i]['source']), key=lambda p: (p['name'], p['version'])):
        folder = Path(p['manifest_path']).parent
        files = sorted(f for f in folder.iterdir() if f.is_file() and f.name.upper().startswith(('LICENSE', 'LICENCE', 'COPYING', 'NOTICE')))
        texts = [f.read_text(errors='replace').strip() for f in files]
        out.append((p['name'], p['version'], p['license'] or 'see its repository', texts))
    return out


MIT = """Copyright (c) the {name} developers

Permission is hereby granted, free of charge, to any person obtaining a copy of this software and associated
documentation files (the "Software"), to deal in the Software without restriction, including without limitation
the rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and to
permit persons to whom the Software is furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all copies or substantial portions of
the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO
THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT,
TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE."""


def chosen(name, lic, texts, apache):
    """The one licence text a crate's notice carries: MIT's (or another short permissive one) where it is
    offered, since that is the licence this app takes it under; Apache-2.0's otherwise. A crate published
    without its licence file gets the standard text of the licence it names."""
    for t in texts:
        if 'Permission is hereby granted' in t or 'Redistribution and use' in t or 'Permission to use' in t:
            return t
    if texts:
        return texts[0]
    return MIT.format(name=name) if 'MIT' in lic else apache


def build():
    cs = crates()
    apache = next(t for *_, texts in cs for t in texts if 'Apache License' in t and 'Version 2.0' in t)
    groups = {}
    for name, version, lic, texts in cs:
        groups.setdefault(chosen(name, lic, texts, apache), []).append(f'{name} {version} ({lic})')
    font = (ROOT / 'Globe' / 'fonts' / 'OFL-Libertinus.txt').read_text().strip()
    md = ['# Terra Forma: Acknowledgements', '',
          ('Terra Forma is built on other people\'s work: open data about the Earth, a typeface, and open-source '
          'code. Thank you to all of them.'), '', '## Data and type', '']
    md += [f'- **{n}.** {d}' for n, d in DATA]
    md += ['', '## Code', '', (f'Terra Forma is written in Rust and links these {len(cs)} open-source crates. '
           'Each is used under the MIT licence where it offers one; the notices their licences ask for follow, '
           'grouped where crates share the same text.'), '']
    for text, names in sorted(groups.items(), key=lambda g: g[1][0]):
        md += ['### ' + ', '.join(names), '']
        md += ['```', text, '```', '']
    md += ['## Libertinus Serif', '', '```', font, '```', '']
    pane = [{'Type': 'PSGroupSpecifier', 'Title': 'Data and type',
             'FooterText': '\n\n'.join(f'{n}. {d}' for n, d in DATA)}]
    for text, names in sorted(groups.items(), key=lambda g: g[1][0]):
        pane.append({'Type': 'PSGroupSpecifier', 'Title': ', '.join(names), 'FooterText': text})
    pane.append({'Type': 'PSGroupSpecifier', 'Title': 'Libertinus Serif', 'FooterText': font})
    root = {'PreferenceSpecifiers': [
        {'Type': 'PSChildPaneSpecifier', 'Title': 'Acknowledgements', 'File': 'Acknowledgements'}]}
    return {
        OUT_MD: '\n'.join(md),
        OUT_BUNDLE / 'Root.plist': plistlib.dumps(root).decode(),
        OUT_BUNDLE / 'Acknowledgements.plist': plistlib.dumps({'PreferenceSpecifiers': pane}).decode(),
    }


def main():
    files = build()
    if '--check' in sys.argv:
        stale = [str(p.relative_to(ROOT)) for p, t in files.items() if not p.exists() or p.read_text() != t]
        if stale:
            sys.exit('out of date (python3 tools/toys/notices.py): ' + ', '.join(stale))
        return
    for p, t in files.items():
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text(t)
        print(p.relative_to(ROOT))


if __name__ == '__main__':
    main()
