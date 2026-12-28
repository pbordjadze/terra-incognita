#!/usr/bin/env python3
"""The Wrens' plans whose taps fall on the song's beats: the song's clock (toys/wrens/src/song.rs and
duet.rs: the first song starts 1.4 s before the toy opens, at level 0; each song rests 2.6 s after its last
phrase; a whole song sung by someone takes the next a level up) worked out here so a plan's finger sings
in time, a little early or late where a plan says so. Keep it in step with song.rs (its numbers below).

    python3 tools/toys/wrens/plans.py            # writes toys/wrens/plans/{tap,together,switches,miss}.json

Then play one: `cd toys && cargo run --release -p wrens --bin wrens-check -- play wrens/plans/tap.json out`.
"""
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
PLANS = ROOT / 'toys' / 'wrens' / 'plans'

OFFS = [0.0, 1.3, 2.3, 3.3]
PERIOD = 4.3
FILL = 0.78
REST = 2.6
START = -1.4
SIZE = [1179, 2556]
AT = [196.5, 466.0]  # the 'sheet' anchor's point (any touch sings)


def beat(level: int) -> float:
    return max(0.30 - 0.022 * level, 1.0 / 6.0)


def cycles(level: int) -> int:
    return min(4 + 2 * level, 24)


def slot_at(level: int, i: int) -> float:
    return (i // 4) * PERIOD * beat(level) + OFFS[i % 4] * beat(level)


def dur(level: int, i: int) -> float:
    k = i % 4
    nxt = PERIOD if k == 3 else OFFS[k + 1]
    return (nxt - OFFS[k]) * beat(level) * FILL


def songs(n: int, whole: list[bool]) -> list[tuple[float, int]]:
    """The first n songs' starts and levels, each a level up after a whole sung song."""
    out = []
    t0, level = START, 0
    for k in range(n):
        out.append((t0, level))
        last = cycles(level) * 4 - 1
        over = slot_at(level, last) + dur(level, last)
        t0 += over + REST
        if whole[k] if k < len(whole) else False:
            level = min(level + 1, 12)
    return out


def taps(t0: float, level: int, part: int, *, upto: int | None = None, late: float = 0.0,
         skip: set[int] | None = None, after: float = 0.0, before: float = 1e9) -> list[dict]:
    """Taps on one part's slots (0 hers, 1 his) of a song from `t0`."""
    out = []
    for i in range(cycles(level) * 4):
        if (i % 2) != part or (upto is not None and i >= upto) or (skip and i in skip):
            continue
        # a hand is never exact: a little early or late, the same each time the plan is made
        jitter = ((i * 7919 + level * 104729 + part * 31) % 61 - 30) / 1000.0
        t = round(t0 + slot_at(level, i) + late + jitter, 3)
        if after <= t <= before:
            out.append({'t': t, 'tap': AT})
    return out


def write(name: str, plan: dict) -> None:
    (PLANS / f'{name}.json').write_text(json.dumps(plan, indent=1) + '\n')
    print(f'{name}: {len(plan["events"])} events, {plan["seconds"]} s')


def main() -> None:
    # alone: the reader joins the wild pair's second song as her, sings it whole, and the next is longer
    s = songs(4, [False, True, True])
    ev = taps(*s[1], 0) + taps(*s[2], 0)
    write('tap', {
        '_': "Joining the duet: from the second song the finger sings her part on time; the wild male answers, "
             "the song runs whole and the sheet shows it as one line; the next song is longer and faster.",
        'size': SIZE, 'ppp': 3, 'seconds': 26, 'fps': 24, 'events': ev,
        'film': {'from': 0.0, 'to': 26.0, 'every': 1 / 24, 'fingers': True},
        'shots': [{'t': 8.0, 'name': 'singing'}, {'t': s[2][0] - 1.4, 'name': 'whole'}, {'t': 19.0, 'name': 'longer'}],
        'audio': True})

    # alone, out of time: her phrases stop, the male loses his cue, two of his missed and the song ends
    s = songs(3, [False, False])
    ev = taps(*s[1], 0, upto=6)
    write('miss', {
        '_': "Stopping: she sings three phrases then nothing; the male misses his cue twice and the song ends there, "
             "the holes in its line; the next song is the same length.",
        'size': SIZE, 'ppp': 3, 'seconds': 16, 'fps': 20, 'events': ev,
        'shots': [{'t': 8.6, 'name': 'stopped'}, {'t': 10.5, 'name': 'broken'}], 'audio': True})

    # the switches: the bird follows a finger that is late; then turns off, and the bird sings it all alone
    s = songs(3, [False, True])
    ev = [{'t': 1.0, 'tap': 'switches'}, {'t': 1.4, 'switch': [0, False]}, {'t': 2.4, 'tap': AT, 'inert': True}]
    ev += taps(*s[1], 0, late=0.06)
    write('switches', {
        '_': "The rules' switches: with turns off, the wild bird sings every phrase of the cycle itself, over the "
             "finger's, and the line doubles back on itself.",
        'size': [1170, 2532], 'ppp': 3, 'seconds': 12, 'fps': 20, 'events': ev,
        'shots': [{'t': 1.3, 'name': 'open'}, {'t': 5.0, 'name': 'alone'}, {'t': 9.0, 'name': 'over'}],
        'audio': True})

    # together: this phone starts a room (her part), a friend joins (his), they sing two songs, the friend's
    # line drops a moment, then the friend leaves and the bird takes his part back
    s = songs(5, [False, True, True, True])
    mine = taps(*s[1], 0) + taps(*s[2], 0) + taps(*s[3], 0)
    theirs = taps(*s[1], 1) + taps(*s[2], 1, skip=set()) + taps(*s[3], 1, before=s[3][0] + 4.0)
    leave = round(s[3][0] + 4.2, 2)
    film = {'from': 0.0, 'to': 30.0, 'every': 1 / 24, 'fingers': True}
    write('together', {
        '_': "Two phones in one room: this one starts it and sings her part, the friend joins and sings his; each "
             "hears the other a cycle on; the songs run whole and grow; the friend leaves mid-song and the wild "
             "male takes his part again. The friend's shots and film are in <out>/friend/.",
        'size': SIZE, 'ppp': 3, 'seconds': 30, 'fps': 24, 'lag': 0.12,
        'events': [{'t': 0.5, 'together': 'start'}] + mine,
        'film': film, 'audio': True,
        'shots': [{'t': 3.0, 'name': 'joined'}, {'t': 9.0, 'name': 'duet'}, {'t': round(leave + 2.0, 2), 'name': 'left'}],
        'friend': {
            'events': [{'t': 1.0, 'together': 'join'}] + theirs + [{'t': leave, 'together': 'leave'}],
            'film': film,
            'shots': [{'t': 3.0, 'name': 'joined'}, {'t': 9.0, 'name': 'duet'}],
        }})


if __name__ == '__main__':
    main()
