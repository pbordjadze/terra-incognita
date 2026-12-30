#!/usr/bin/env python3
"""Puts a toy on Terra's Earth: the six places a new toy's light needs, in one step.

    python3 tools/toys/terra/register.py <crate> <Struct> --id <door id> --name "<name>" --place "<place>" \
        --line "<postcard line>" --tint r,g,b --degree <n> --group <fn> ["--doc" "<the group's doc line>"] \
        [--taps <n>]

It adds the crate to toys/Cargo.toml's members and toys/terra/Cargo.toml, its name to tools/toys/terra/manifest.py's HELD (then rewrites
manifest.json), its Door to the group fn `--group` in toys/terra/src/doors/places.rs or the group file beside it
that holds it (music.rs; a new group is made in places.rs and called from doors()), its id to the `known` list in every Terra plan's restore (or Terra opens turned toward the
new light and those plans fail), and a plan toys/terra/plans/<id>.json that opens it from its light: `--taps`
taps on the light before the card comes up (1 when it stands alone; more where lights gather and part).
Running it twice changes nothing the second time.
"""
import argparse
import json
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
TERRA = ROOT / 'toys' / 'terra'


def place_of(crate: str) -> tuple[float, float]:
    for path in sorted((ROOT / 'toys' / crate / 'src').rglob('*.rs')):
        m = re.search(r'pub const PLACE: \(f64, f64\) = \(\s*(-?[\d.]+),\s*(-?[\d.]+)\s*\)', path.read_text())
        if m:
            return float(m[1]), float(m[2])
    sys.exit(f'{crate}: no `pub const PLACE: (f64, f64)` in its crate')


def members(crate: str) -> None:
    path = ROOT / 'toys' / 'Cargo.toml'
    text = path.read_text()
    m = re.search(r'^members = \[(.*)\]$', text, re.MULTILINE)
    if m is None:
        sys.exit('toys/Cargo.toml: no members line')
    if f'"{crate}"' not in m[1]:
        path.write_text(text.replace(m[0], f'members = [{m[1]}, "{crate}"]'))


def cargo(crate: str) -> None:
    path = TERRA / 'Cargo.toml'
    text = path.read_text()
    if re.search(rf'^{crate} = ', text, re.MULTILINE):
        return
    lines = text.split('\n')
    last = max(i for i, ln in enumerate(lines) if re.match(r'^\w+ = \{ path = "\.\./', ln))
    lines.insert(last + 1, f'{crate} = {{ path = "../{crate}" }}')
    path.write_text('\n'.join(lines))


def manifest(crate: str) -> None:
    path = ROOT / 'tools' / 'toys' / 'terra' / 'manifest.py'
    text = path.read_text()
    held = re.search(r"^HELD = \[(.*)\]$", text, re.MULTILINE)
    if held is None:
        sys.exit('manifest.py: no HELD line')
    if f"'{crate}'" in held[1]:
        return
    path.write_text(text.replace(held[0], f"HELD = [{held[1]}, '{crate}']"))


def group_file(group: str) -> Path:
    """The file under doors/ whose fn `group` it is (places.rs, or a group file beside it); places.rs for a new one."""
    for path in sorted((TERRA / 'src' / 'doors').glob('*.rs')):
        if re.search(rf'^(pub )?fn {group}\(\) -> Vec<Door>', path.read_text(), re.MULTILINE):
            return path
    return TERRA / 'src' / 'doors' / 'places.rs'


def door(a: argparse.Namespace) -> None:
    if a.id in door_ids():
        return
    path = group_file(a.group)
    text = path.read_text()
    r, g, b = (float(v) for v in a.tint.split(','))
    name, place, line = (json.dumps(v, ensure_ascii=False) for v in (a.name, a.place, a.line))
    entry = (f'        Door {{\n            id: "{a.id}",\n            name: {name},\n'
             f'            place: {place},\n            line: {line},\n'
             f'            at: [{a.crate}::PLACE.0, {a.crate}::PLACE.1],\n'
             f'            tint: [{r:.2f}, {g:.2f}, {b:.2f}],\n            degree: {a.degree},\n'
             f'            open: rooms::open::<{a.crate}::{a.struct}>,\n        }},\n')
    public = 'pub ' if f'pub fn {a.group}()' in text else ''
    head = f'{public}fn {a.group}() -> Vec<Door> {{\n    vec![\n'
    compact = f'{public}fn {a.group}() -> Vec<Door> {{\n    vec![Door {{\n'
    if compact in text:  # rustfmt writes a group of one door as `vec![Door { .. }]`
        start = text.index(compact)
        end = text.index('    }]\n}', start)
        text = text[:end] + '    },\n' + entry + '    ]\n}' + text[end + len('    }]\n}'):]
    else:
        if head not in text:
            if '    all\n}\n' not in text:
                sys.exit('places.rs: no `all` at the end of doors() to call a new group from')
            text = text.replace('    all\n}\n', f'    all.extend({a.group}());\n    all\n}}\n', 1)
            text = text.rstrip('\n') + f'\n\n/// {a.doc}\n{head}    ]\n}}\n'
        start = text.index(head) + len(head)
        end = text.index('    ]\n}', start)
        text = text[:end] + entry + text[end:]
    path.write_text(text)
    subprocess.run(['rustfmt', '--edition', '2021', str(path)], check=True)


def door_ids() -> list[str]:
    """Every light on the Earth (places.rs's, then the group files' beside it): a new plan knows them all, so none
    beckons."""
    doors = TERRA / 'src' / 'doors'
    files = [doors / 'places.rs'] + sorted(p for p in doors.glob('*.rs') if p.name != 'places.rs')
    return [i for p in files for i in re.findall(r'id: "(\w+)"', p.read_text())]


def plans(a: argparse.Namespace) -> None:
    for path in sorted((TERRA / 'plans').glob('*.json')):
        plan = json.loads(path.read_text())
        restore = plan.get('restore')
        if not restore or '"known"' not in restore:
            continue
        state = json.loads(restore)
        if a.id in state['known']:
            continue
        state['known'].append(a.id)
        plan['restore'] = json.dumps(state, separators=(',', ':'))
        text = path.read_text()
        path.write_text(json.dumps(plan, indent=1, ensure_ascii='\\u' in text) + '\n')
    path = TERRA / 'plans' / f'{a.id}.json'
    if path.exists():
        return
    lon, lat = place_of(a.crate)
    restore = {'camera': {'lon': round(lon, 1), 'lat': round(lat, 1), 'zoom': 1.4, 'roll': 0.0},
               'known': door_ids()}
    events = [{'t': 2.5 + 2.5 * i, 'tap': a.id} for i in range(a.taps)]
    t = events[-1]['t'] + 2.5
    events += [{'t': t, 'tap': 'card'}, {'t': t + 8.0, 'tap': 'earth'}]
    plan = {
        'strict_taps': True,
        '_': f'{a.name}, its light at {a.place}: touched, its card comes up; the card touched, it opens; '
             'the Earth mark puts it back.',
        'restore': json.dumps(restore, separators=(',', ':')),
        'seconds': t + 13, 'fps': 20, 'events': events,
        'shots': [{'t': 2.4, 'name': 'the-light'}, {'t': t - 0.2, 'name': 'card'},
                  {'t': t + 6.0, 'name': 'open'}, {'t': t + 12.0, 'name': 'back'}],
    }
    path.write_text(json.dumps(plan, indent=1, ensure_ascii=False) + '\n')


def main() -> None:
    p = argparse.ArgumentParser()
    p.add_argument('crate')
    p.add_argument('struct')
    for flag in ('--id', '--name', '--place', '--line', '--tint', '--group'):
        p.add_argument(flag, required=True)
    p.add_argument('--degree', type=int, required=True)
    p.add_argument('--doc', default='More toys for the Earth.')
    p.add_argument('--taps', type=int, default=1)
    a = p.parse_args()
    members(a.crate)
    cargo(a.crate)
    manifest(a.crate)
    door(a)
    plans(a)
    subprocess.run([sys.executable, str(ROOT / 'tools' / 'toys' / 'terra' / 'manifest.py')], check=True)


if __name__ == '__main__':
    main()
