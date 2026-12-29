#!/usr/bin/env python3
"""Writes a copy of one of the kites toy's plans at half the pixels (the same points), for evidence films and
quick looks that don't fill the disk: optionally without its film, optionally with other shot times.

    python3 tools/toys/kites/half_plan.py <plan.json> <out.json> film|nofilm [t1,t2,...]

At half size the upright width is odd (589 px): tools/toys/film.sh's libx264 refuses it, so encode such a film
with `-vf "scale=trunc(iw/2)*2:-2"`.
"""
import json
import sys


def main() -> None:
    with open(sys.argv[1]) as f:
        p = json.load(f)
    p['size'] = [p['size'][0] // 2, p['size'][1] // 2]
    p['ppp'] = p['ppp'] / 2
    if sys.argv[3] == 'nofilm':
        p.pop('film', None)
    if len(sys.argv) > 4:
        p['shots'] = [float(x) for x in sys.argv[4].split(',')]
    with open(sys.argv[2], 'w') as f:
        json.dump(p, f)


if __name__ == '__main__':
    main()
