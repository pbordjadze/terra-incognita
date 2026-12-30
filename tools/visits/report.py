#!/usr/bin/env python3
"""Terra's play report: one page that says which toys are loved, which get left quickly, which run badly,
and which get passed over on the Earth, from what the app sends (tools/visits/: worker.js, schema.sql).

    python3 tools/visits/report.py queries [--since 2026-12-01]   # the queries, as JSON {name: sql}
    python3 tools/visits/report.py html results.json out.html     # the page, from those queries' rows
    python3 tools/visits/report.py html --sqlite visits.db out.html [--since ...]   # straight from a copy
    python3 tools/visits/report.py check                          # made-up rows through all of it (no network)

From the live database: run each query of `queries` on D1 `terra-visits` (the Cloudflare connector's D1 query,
or `wrangler d1 execute terra-visits --remote --json --command ...`), save {name: rows} as results.json, then
`html`. Everything is counts per toy, platform and day: there is nothing in the data to tell people apart.
"""
import argparse
import datetime
import html
import json
import pathlib
import re
import sqlite3
import sys

HERE = pathlib.Path(__file__).resolve().parent
# A toy with fewer visits than this is shown, but not ranked as loved, quick or slow: too few to say.
FEW = 5
# Runs badly: frames a second under this, or more than this share of slow frames, or laggy on this share.
FPS_LOW, SLOW_HIGH, LAGGY_HIGH = 45, 10.0, 0.10
# A visit shorter than this is "left quickly".
QUICK = 10
# Near the limit: the 1-in-20 frame's GPU time over this (a 60 Hz frame is 16.7 ms, less the Earth and the system).
GPU_TIGHT = 12


def queries(since):
    if not re.fullmatch(r'\d{4}-\d\d-\d\d', since):
        raise SystemExit(f'--since takes a day like 2026-12-01, not {since!r}')
    w = f"day >= '{since}'"
    return {
        'toys': f"""SELECT toy, COUNT(*) AS visits, ROUND(SUM(seconds) / 60.0, 1) AS minutes,
  ROUND(AVG(seconds)) AS avg_s, SUM(seconds < {QUICK}) AS quick, SUM(feel = 'love') AS loves,
  SUM(feel = 'meh') AS mehs, SUM(laggy) AS laggy, SUM(again) AS returns,
  SUM("left" IS NOT NULL) AS measured, SUM("left" IS NOT NULL AND first_touch_ms IS NULL) AS untouched,
  ROUND(AVG(first_touch_ms)) AS first_touch_ms, ROUND(AVG(fps)) AS fps, ROUND(AVG(slow), 1) AS slow,
  SUM(sheet > 0) AS sheet, SUM(museum > 0) AS museum, SUM(demo = 'cut') AS demo_cut,
  SUM(demo IS NOT NULL) AS demos, SUM(rounds) AS rounds, SUM("left" = 'away') AS away,
  ROUND(AVG(wait_ms)) AS wait_ms
FROM visits WHERE {w} GROUP BY toy""",
        # (a card raised by a link opens its toy by itself: left out of raised and opened, so "went in" is the
        # reader's choice)
        'cards': f"""SELECT toy, SUM(how != 'link') AS raised, SUM(how != 'link' AND opened) AS opened,
  ROUND(AVG(warm_ms)) AS warm_ms,
  SUM(how = 'link') AS links, SUM(how = 'reader') AS reader
FROM cards WHERE {w} GROUP BY toy""",
        'troubles': f"""SELECT toy, what, platform, os, COUNT(*) AS n FROM troubles WHERE {w}
GROUP BY toy, what, platform, os ORDER BY n DESC""",
        'sessions': f"""SELECT platform, COUNT(*) AS n, SUM(first) AS first, ROUND(AVG(seconds)) AS avg_s,
  ROUND(AVG(cards), 1) AS cards, ROUND(AVG(opened), 1) AS opened, ROUND(AVG(fps)) AS fps,
  SUM(opened = 0) AS none_opened
FROM sessions WHERE {w} GROUP BY platform""",
        'perf': f"""SELECT toy, platform, screen, COUNT(*) AS n, ROUND(AVG(fps)) AS fps, ROUND(AVG(slow), 1) AS slow
FROM visits WHERE {w} AND fps IS NOT NULL GROUP BY toy, platform, screen HAVING COUNT(*) >= 3""",
        'speed': f"""SELECT toy, platform, tier, COUNT(*) AS n, ROUND(AVG(gpu_ms), 1) AS gpu_ms,
  ROUND(AVG(gpu_slow_ms), 1) AS gpu_slow_ms, SUM(hot >= 2) AS hot, SUM(hot IS NOT NULL) AS heat_known
FROM visits WHERE {w} AND (gpu_ms IS NOT NULL OR hot IS NOT NULL) GROUP BY toy, platform, tier HAVING COUNT(*) >= 3""",
        'days': f"""SELECT day, COUNT(*) AS visits, ROUND(SUM(seconds) / 60.0) AS minutes FROM visits
WHERE {w} GROUP BY day ORDER BY day""",
    }


def run_sqlite(db, since):
    con = sqlite3.connect(db)
    con.row_factory = sqlite3.Row
    return {k: [dict(r) for r in con.execute(q)] for k, q in queries(since).items()}


def e(x):
    return html.escape(str(x))


def pct(a, b):
    return 100.0 * a / b if b else 0.0


def bar(v, most, label, title):
    w = 0 if not most or v <= 0 else max(2.0, 100.0 * v / most)
    return (f'<td class="num">{e(label)}</td><td class="bar" title="{e(title)}">'
            f'<span style="width:{w:.1f}%"></span></td>')


def badly(row):
    """Why a toy runs badly, if it does."""
    why = []
    if row.get('fps') is not None and row['fps'] < FPS_LOW:
        why.append(f"{row['fps']:.0f} fps")
    if row.get('slow') is not None and row['slow'] > SLOW_HIGH:
        why.append(f"{row['slow']:.0f}% slow frames")
    if not row['few'] and row['laggy_pct'] / 100 >= LAGGY_HIGH:
        why.append(f"{row['laggy_pct']:.0f}% marked laggy")
    if row['troubles']:
        why.append(f"{row['troubles']} couldn't open")
    return why


def rows_of(r):
    """Each toy's numbers, joined with its cards, and its verdicts."""
    cards = {c['toy']: c for c in r.get('cards', [])}
    troubles = {}
    for t in r.get('troubles', []):
        troubles[t['toy']] = troubles.get(t['toy'], 0) + t['n']
    out = []
    for t in r.get('toys', []):
        n = t['visits'] or 0
        c = cards.get(t['toy'], {})
        m = t.get('measured') or 0
        row = dict(t)
        row.update(
            love=pct(t['loves'] or 0, n) - pct(t['mehs'] or 0, n),
            quick_pct=pct(t['quick'] or 0, n),
            untouched_pct=pct(t.get('untouched') or 0, m) if m else None,
            laggy_pct=pct(t['laggy'] or 0, n),
            raised=c.get('raised') or 0,
            opened_pct=pct(c.get('opened') or 0, c.get('raised') or 0) if c.get('raised') else None,
            warm_ms=c.get('warm_ms'),
            troubles=troubles.get(t['toy'], 0),
            few=n < FEW,
        )
        row['badly'] = badly(row)
        out.append(row)
    return out


def table(title, note, rows, cols):
    head = ''.join(f'<th colspan="{2 if bar_ else 1}">{e(h)}</th>' for h, bar_, _ in cols)
    body = []
    for r in rows:
        cells = []
        for _, bar_, f in cols:
            cells.append(f(r) if bar_ else f'<td>{f(r)}</td>')
        body.append('<tr>' + ''.join(cells) + '</tr>')
    if not body:
        body = ['<tr><td class="none">Nothing yet.</td></tr>']
    return (f'<section><h2>{e(title)}</h2><p class="note">{e(note)}</p>'
            f'<table><thead><tr>{head}</tr></thead><tbody>{"".join(body)}</tbody></table></section>')


def name(r):
    few = ' <span class="few">few visits</span>' if r['few'] else ''
    return f'<b>{e(r["toy"])}</b>{few}'


def tiles_of(rows, sess):
    visits = sum(x['visits'] for x in rows)
    minutes = sum(x['minutes'] or 0 for x in rows)
    n_sess = sum(s['n'] for s in sess)
    first = sum(s['first'] or 0 for s in sess)
    return ''.join(f'<div class="tile"><div class="v">{e(v)}</div><div class="k">{e(k)}</div></div>' for k, v in [
        ('visits to toys', f'{visits:,}'), ('hours in toys', f'{minutes / 60:,.1f}'),
        ('times the app was opened', f'{n_sess:,}'), ('of them first launches', f'{first:,}')])


def loved_t(loved, most_min):
    return table('Loved', 'Love it minus Meh, as a share of visits; then the minutes spent.', loved, [
        ('Toy', False, name),
        ('Love − Meh', True, lambda x: bar(max(x['love'], 0), 100, f"{x['love']:+.0f}%",
                                            f"{x['loves']} loved, {x['mehs']} meh of {x['visits']} visits")),
        ('Minutes', True, lambda x: bar(x['minutes'] or 0, most_min, f"{x['minutes'] or 0:,.0f}",
                                        f"{x['visits']} visits, {x['avg_s'] or 0:.0f} s each on average")),
        ('Came back', False, lambda x: f"{pct(x['returns'] or 0, x['visits']):.0f}%"),
    ])


def quick_t(quick):
    return table('Left quickly', f'Visits shorter than {QUICK} seconds, visits with no touch at all, and how long the '
          'first touch took.', quick, [
        ('Toy', False, name),
        (f'Under {QUICK} s', True, lambda x: bar(x['quick_pct'], 100, f"{x['quick_pct']:.0f}%",
                                                 f"{x['quick']} of {x['visits']}")),
        ('Never touched', False, lambda x: '–' if x['untouched_pct'] is None else f"{x['untouched_pct']:.0f}%"),
        ('First touch', False, lambda x: '–' if x['first_touch_ms'] is None else f"{x['first_touch_ms'] / 1000:.1f} s"),
        ('Demo cut short', False, lambda x: f"{x['demo_cut'] or 0} of {x['demos'] or 0}"),
    ])


def bad_t(bad):
    return table('Runs badly', f'Under {FPS_LOW} frames a second, more than {SLOW_HIGH:.0f}% of frames slow, marked '
          f'laggy on {LAGGY_HIGH:.0%} of visits, or a phone that couldn\'t open it.', bad, [
        ('Toy', False, name),
        ('Why', False, lambda x: '<span class="flag">▲ ' + e(', '.join(x['badly'])) + '</span>'),
        ('Frames a second', False, lambda x: '–' if x['fps'] is None else f"{x['fps']:.0f}"),
        ('Toy made in', False, lambda x: '–' if x['warm_ms'] is None else f"{x['warm_ms'] / 1000:.1f} s"),
    ])


def passed_t(passed):
    return table('Passed over on the Earth', 'Cards raised, and how often the reader went in.', passed, [
        ('Toy', False, name),
        ('Went in', True, lambda x: bar(x['opened_pct'], 100, f"{x['opened_pct']:.0f}%",
                                        f"{x['raised']} cards raised")),
        ('Cards', False, lambda x: f"{x['raised']}"),
    ])


def platform_t(sess):
    return table('Each platform', 'One row a time the app was in front, launch to put away.', sess, [
        ('Platform', False, lambda s: e(s['platform'])),
        ('Opened', False, lambda s: f"{s['n']:,}"),
        ('First launches', False, lambda s: f"{s['first'] or 0:,}"),
        ('Minutes each', False, lambda s: f"{(s['avg_s'] or 0) / 60:.1f}"),
        ('Toys opened each', False, lambda s: f"{s['opened'] or 0}"),
        ('Opened none', False, lambda s: f"{pct(s['none_opened'] or 0, s['n']):.0f}%"),
        ('Earth fps', False, lambda s: '–' if s['fps'] is None else f"{s['fps']:.0f}"),
    ])


def perf_t(r):
    return table('Frame rate by device', 'Toys with three visits or more on a platform and screen size.',
          sorted(r.get('perf', []), key=lambda p: p['fps'])[:30], [
        ('Toy', False, lambda p: f'<b>{e(p["toy"])}</b>'),
        ('Where', False, lambda p: f"{e(p['platform'])}, {e(p['screen'] or '?')} screen"),
        ('Frames a second', False, lambda p: f"{p['fps']:.0f}"),
        ('Slow frames', False, lambda p: f"{p['slow']:.0f}%"),
        ('Visits', False, lambda p: f"{p['n']}"),
    ])


def speed_t(r):
    def gpu(p):
        if p['gpu_slow_ms'] is None:
            return '–'
        flag = ' <span class="flag">near the limit</span>' if p['gpu_slow_ms'] > GPU_TIGHT else ''
        return f"{p['gpu_ms']:.0f} ms, 1 in 20 {p['gpu_slow_ms']:.0f} ms{flag}"
    return table('Room to spare by phone',
                 f'The GPU\'s own time for a frame (not held to the screen\'s rate) and visits where the phone got hot, '
                 f'by phone group; over {GPU_TIGHT} ms for the 1-in-20 frame is near what a 60 Hz screen allows.',
                 sorted(r.get('speed', []), key=lambda p: -(p['gpu_slow_ms'] or 0))[:30], [
        ('Toy', False, lambda p: f'<b>{e(p["toy"])}</b>'),
        ('Phone', False, lambda p: f"{e(p['platform'])}, {e(p['tier'] or 'group unknown')}"),
        ('GPU time', False, gpu),
        ('Got hot', False, lambda p: f"{pct(p['hot'] or 0, p['heat_known']):.0f}%" if p['heat_known'] else '–'),
        ('Visits', False, lambda p: f"{p['n']}"),
    ])


def sections_of(rows, r):
    enough = [x for x in rows if not x['few']]
    sess = r.get('sessions', [])
    most_min = max([x['minutes'] or 0 for x in rows] or [0])
    loved = sorted(enough, key=lambda x: (-x['love'], -(x['minutes'] or 0)))
    quick = sorted(enough, key=lambda x: -x['quick_pct'])
    bad = sorted([x for x in rows if x['badly']], key=lambda x: (x['fps'] or 999))
    passed = sorted([x for x in rows if x['opened_pct'] is not None and x['raised'] >= FEW],
                    key=lambda x: x['opened_pct'])
    return ''.join([
        loved_t(loved, most_min),
        quick_t(quick),
        bad_t(bad),
        passed_t(passed),
        platform_t(sess),
        perf_t(r),
        speed_t(r),
    ])


def page(r, since, made_up=False):
    rows = rows_of(r)
    tiles = tiles_of(rows, r.get('sessions', []))
    sections = sections_of(rows, r)
    days = r.get('days', [])
    most_day = max([d['visits'] for d in days] or [1])
    spark = ''.join(f'<span title="{e(d["day"])}: {d["visits"]} visits, {d["minutes"]:.0f} minutes" '
                    f'style="height:{max(4, 100 * d["visits"] / most_day):.0f}%"></span>' for d in days)
    banner = '<p class="madeup">Made-up rows (the report\'s own check), not real data.</p>' if made_up else ''
    today = datetime.datetime.now(datetime.UTC).date().isoformat()
    return f'''<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1">
<title>Terraforma: how people play</title>
<style>
.viz-root {{ color-scheme: light; --surface-1: #ffffff; --surface-2: #f4f4f2; --text-primary: #191919;
  --text-secondary: #666666; --series-1: #257de0; --serious: #c4431b; --rule: #e3e3e0; }}
@media (prefers-color-scheme: dark) {{ :root:where(:not([data-theme="light"])) .viz-root {{ color-scheme: dark;
  --surface-1: #191919; --surface-2: #232322; --text-primary: #efefef; --text-secondary: #9c9c9c;
  --series-1: #338ced; --serious: #f0794f; --rule: #333331; }} }}
:root[data-theme="dark"] .viz-root {{ color-scheme: dark; --surface-1: #191919; --surface-2: #232322;
  --text-primary: #efefef; --text-secondary: #9c9c9c; --series-1: #338ced; --serious: #f0794f; --rule: #333331; }}
body {{ margin: 0; }}
.viz-root {{ background: var(--surface-1); color: var(--text-primary); font: 15px/1.45 system-ui, -apple-system,
  sans-serif; padding: 28px clamp(16px, 4vw, 48px) 64px; min-height: 100vh; box-sizing: border-box; }}
h1 {{ font-size: 26px; margin: 0 0 4px; font-weight: 650; }}
h2 {{ font-size: 18px; margin: 36px 0 2px; font-weight: 620; }}
.sub, .note {{ color: var(--text-secondary); margin: 0 0 12px; }}
.madeup {{ border: 1px solid var(--serious); color: var(--serious); padding: 8px 12px; border-radius: 6px; }}
.tiles {{ display: flex; gap: 12px; flex-wrap: wrap; margin: 18px 0 8px; }}
.tile {{ background: var(--surface-2); border-radius: 8px; padding: 12px 16px; min-width: 140px; }}
.tile .v {{ font-size: 26px; font-weight: 650; font-variant-numeric: tabular-nums; }}
.tile .k {{ color: var(--text-secondary); font-size: 13px; }}
.spark {{ display: flex; align-items: flex-end; gap: 2px; height: 48px; margin: 8px 0 0; max-width: 720px; }}
.spark span {{ flex: 1; background: var(--series-1); border-radius: 2px 2px 0 0; min-width: 2px; }}
table {{ border-collapse: collapse; width: 100%; max-width: 920px; font-variant-numeric: tabular-nums; }}
th {{ text-align: left; font-weight: 550; color: var(--text-secondary); font-size: 13px; padding: 6px 8px;
  border-bottom: 1px solid var(--rule); }}
td {{ padding: 6px 8px; border-bottom: 1px solid var(--rule); vertical-align: middle; }}
td.num {{ text-align: right; width: 4.5em; white-space: nowrap; }}
td.bar {{ width: 28%; padding-left: 0; }}
td.bar span {{ display: block; height: 10px; background: var(--series-1); border-radius: 0 4px 4px 0; }}
td.bar:hover span {{ opacity: .75; }}
.few {{ color: var(--text-secondary); font-size: 12px; font-weight: 400; margin-left: 4px; }}
.flag {{ color: var(--serious); font-weight: 550; }}
.none {{ color: var(--text-secondary); }}
</style></head>
<body><div class="viz-root">
<h1>How people play Terraforma</h1>
<p class="sub">Visits from {e(since)} to {e(today)} (days in UTC). Every number is a count of anonymous visits: nothing in
the data tells one person from another, so "loved" means visits that left it loved, not people.</p>
{banner}
<div class="tiles">{tiles}</div>
<div class="spark" role="img" aria-label="Visits each day">{spark}</div>
{sections}
</div></body></html>
'''


def made_up(db):
    """Rows like the app's, for the check: a few toys loved, one left at once, one slow."""
    import random
    rnd = random.Random(7)
    con = sqlite3.connect(db)
    con.executescript((HERE / 'schema.sql').read_text())
    toys = {'murmuration': (120, .5, .05, 60), 'bats': (90, .4, .1, 58), 'quake': (60, .3, .1, 55),
            'monarchs': (8, .05, .5, 30), 'lightning': (6, .1, .4, 60), 'mayflies': (40, .2, .2, 50)}
    for i in range(400):
        toy = rnd.choice(list(toys))
        mean, love, meh, fps = toys[toy]
        day = f'2026-12-{1 + i % 28:02d}'
        f = rnd.random()
        feel = 'love' if f < love else 'meh' if f < love + meh else None
        gpu_ms = rnd.randint(2, 6) if fps > 40 else rnd.randint(10, 18)
        con.execute('INSERT INTO visits (day, toy, seconds, again, feel, laggy, platform, "left", screen, '
                    'first_touch_ms, touches, fps, slow, demo, gpu_ms, gpu_slow_ms, hot, tier) '
                    'VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?)',
                    (day, toy, int(rnd.expovariate(1 / mean)) + 2, rnd.random() < .3, feel, fps < 40 and rnd.random() < .3,
                     rnd.choice(['ios', 'android', 'web']), rnd.choice(['back', 'pinch', 'away']), 'small',
                     None if rnd.random() < .1 else rnd.randint(300, 5000), rnd.randint(1, 40),
                     fps + rnd.randint(-5, 3), 2 if fps > 40 else 25, rnd.choice([None, 'watched', 'cut']),
                     gpu_ms, gpu_ms + rnd.randint(1, 5), rnd.choice([0, 0, 0, 1, 2]), rnd.choice(['a12-a13', 'a16-a17'])))
        con.execute('INSERT INTO cards (day, toy, how, seconds, opened, warm_ms, platform) VALUES (?,?,?,?,?,?,?)',
                    (day, toy, 'light', rnd.randint(1, 9), rnd.random() < .6, rnd.randint(50, 900), 'web'))
    for i in range(60):
        con.execute('INSERT INTO sessions (day, seconds, cards, opened, first, fps, platform) VALUES (?,?,?,?,?,?,?)',
                    ('2026-12-10', rnd.randint(20, 900), rnd.randint(0, 9), rnd.randint(0, 4), i < 12, 60,
                     rnd.choice(['ios', 'android', 'web'])))
    con.execute("INSERT INTO troubles (day, toy, what, platform, os) VALUES ('2026-12-11', 'monarchs', 'gpu', 'android', '29')")
    con.commit()


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = ap.add_subparsers(dest='cmd', required=True)
    q = sub.add_parser('queries')
    q.add_argument('--since', default='2026-11-30')
    h = sub.add_parser('html')
    h.add_argument('results', nargs='?')
    h.add_argument('out')
    h.add_argument('--sqlite')
    h.add_argument('--since', default='2026-11-30')
    c = sub.add_parser('check')
    c.add_argument('--out', default='/tmp/terra-play-report-check.html')
    a = ap.parse_args()
    if a.cmd == 'queries':
        json.dump(queries(a.since), sys.stdout, indent=1)
        print()
    elif a.cmd == 'html':
        r = run_sqlite(a.sqlite, a.since) if a.sqlite else json.loads(pathlib.Path(a.results).read_text())
        pathlib.Path(a.out).write_text(page(r, a.since))
        print(a.out)
    else:
        db = '/tmp/terra-play-report-check.db'
        pathlib.Path(db).unlink(missing_ok=True)
        made_up(db)
        r = run_sqlite(db, '2026-11-30')
        names = {x['toy']: x for x in rows_of(r)}
        assert names['monarchs']['badly'], 'the slow toy runs badly'
        assert not names['murmuration']['badly']
        assert max(rows_of(r), key=lambda x: x['love'])['toy'] == 'murmuration'
        assert max(rows_of(r), key=lambda x: x['quick_pct'])['toy'] in ('monarchs', 'lightning')
        pathlib.Path(a.out).write_text(page(r, '2026-11-30', made_up=True))
        print(f'report check: ok ({a.out})')


if __name__ == '__main__':
    main()
