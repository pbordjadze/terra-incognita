#!/usr/bin/env python3
"""The iPhone frame's chrome on the Linux check's screenshots: a stand-in for toys/ios/Sources/main.swift.

The corner buttons, the demo's line, the sheet (the rules, their style's credit, switches and buttons, or the origins in their
place), the toy's title line and its label (Terra's postcard) are the frame's, set in the system's text, so a
check's frame lacks them; the check writes the chrome showing beside each shot as `<shot>.shell.json` (size,
ppp and `chrome`: toy-kit's chrome.rs as JSON). This draws them as the iPhone's frame lays them out, into
`<shot>.shell.png`, so a screenshot shows what the reader sees:

    python3 tools/kit/shell_text.py <check out dir> [...]     # every shot with a .shell.json under it

and fails (status 1, a CLASH line a shot) where the chrome would overlap itself: the title under a corner button.

Stand-ins, not the device: Inter for SF (close in width), the system's default text size (callout
16 pt, footnote 13 pt), an iPhone's 34-point bottom safe area, and a blur with a dark tint for
UIKit's ultra-thin dark material. The layout numbers are main.swift's: change both together.
"""
import json
import sys
from pathlib import Path

from PIL import Image, ImageDraw, ImageFilter, ImageFont

FONT = '/usr/share/fonts/opentype/inter/Inter-Regular.otf'
BOLD = '/usr/share/fonts/opentype/inter/Inter-SemiBold.otf'
SAFE_BOTTOM, SAFE_TOP = 34.0, 47.0


def wrap(draw, text, font, width):
    out = []
    for para in text.split('\n'):
        line = ''
        for word in para.split(' '):
            t = (line + ' ' + word).strip()
            if draw.textlength(t, font=font) <= width or not line:
                line = t
            else:
                out.append(line)
                line = word
        out.append(line)
    return out


# The sheet (Sheet.swift, index.html): the switches a row each, then the buttons and the museum's wings as doors, then
# the rules; on the origins page the wings as tabs and the chosen wing's labels.
PAD = (14, 16)
SWITCH_ROW, SW, SH = 38, 51, 31
MORE_ROW = 34
LINK = (125, 190, 255)
GOLD = (206, 164, 88)
MORE = {'demo': 'Show me', 'origins': 'Where this comes from'}


def sheet_rows(d, text, w, k):
    """The sheet's text as rows: (text, font, alpha, space before in points, line height); the rules in callout,
    a dimmer footnote after a blank line."""
    body = ImageFont.truetype(FONT, round(16 * k))
    note = ImageFont.truetype(FONT, round(13 * k))
    parts = text.split('\n\n') if text else ['']
    rows = []
    for i, p in enumerate(parts[0].split('\n') if parts[0] else []):
        for j, l in enumerate(wrap(d, p, body, (w - 2 * PAD[1]) * k)):
            rows.append((l, body, 0.95, 7 if i and not j else 0, 21))
    if len(parts) > 1:
        for i, l in enumerate(wrap(d, '\n'.join(parts[1:]), note, (w - 2 * PAD[1]) * k)):
            rows.append((l, note, 0.64, 13 if not i else 0, 18))
    return rows


def sheet_switch(d, x0, w, y, label, on, k):
    """One switch's row from `y`: its label left (dimmer when off), an iOS switch right (green when on)."""
    body = ImageFont.truetype(FONT, round(16 * k))
    mid = y + SWITCH_ROW / 2
    d.text(((x0 + PAD[1]) * k, (mid - 10) * k), label, font=body, fill=(255, 255, 255, round(255 * (0.95 if on else 0.55))))
    sx, sy = x0 + w - PAD[1] - SW, mid - SH / 2
    track = (52, 199, 89, 255) if on else (120, 120, 128, 110)
    d.rounded_rectangle([sx * k, sy * k, (sx + SW) * k, (sy + SH) * k], radius=SH / 2 * k, fill=track)
    kx, r = sx + (SW - SH / 2 if on else SH / 2), SH / 2 - 2
    d.ellipse([(kx - r) * k, (mid - r) * k, (kx + r) * k, (mid + r) * k], fill=(255, 255, 255, 255))


def sheet_links(d, x0, w, y, links, k):
    """Under a hairline from `y`, the buttons in the link colour."""
    body = ImageFont.truetype(FONT, round(16 * k))
    d.line([((x0 + PAD[1]) * k, y * k), ((x0 + w - PAD[1]) * k, y * k)], fill=(255, 255, 255, 40), width=max(1, round(k / 2)))
    y += 6
    x = x0 + PAD[1]
    for t in links:
        d.text((x * k, (y + MORE_ROW / 2 - 10) * k), t, font=body, fill=LINK + (255,))
        x += d.textlength(t, font=body) / k + 24


DOORS_H, TABS_H = 22 + 60, 36


def sheet_doors(d, x0, w, y, wings, k):
    """From `y`, "In the museum" and a tile per wing, its name under a gold rule (the frames draw a sign)."""
    small = ImageFont.truetype(FONT, round(13 * k))
    name = ImageFont.truetype(BOLD, round(12 * k))
    d.text(((x0 + PAD[1]) * k, y * k), 'In the museum', font=small, fill=(255, 255, 255, 163))
    y += 22
    n, gap = len(wings), 8
    tw = (w - 2 * PAD[1] - gap * (n - 1)) / n
    for i, wing in enumerate(wings):
        tx = x0 + PAD[1] + i * (tw + gap)
        d.rounded_rectangle([tx * k, y * k, (tx + tw) * k, (y + 52) * k], radius=14 * k, fill=(255, 255, 255, 20), outline=GOLD + (90,))
        d.line([((tx + tw / 2 - 8) * k, (y + 18) * k), ((tx + tw / 2 + 8) * k, (y + 18) * k)], fill=GOLD + (255,), width=max(1, round(k)))
        t = wing['name']
        d.text(((tx + tw / 2) * k - d.textlength(t, font=name) / 2, (y + 27) * k), t, font=name, fill=(255, 255, 255, 255))


def sheet_tabs(d, x0, y, wings, chosen, k):
    """From `y`, the wings as tabs, the chosen one on gold."""
    f = ImageFont.truetype(BOLD, round(12 * k))
    x = x0 + PAD[1]
    for wing in wings:
        t = wing['name'].upper()
        tw = d.textlength(t, font=f) / k + 20
        on = wing['kind'] == chosen
        if on:
            d.rounded_rectangle([x * k, y * k, (x + tw) * k, (y + 26) * k], radius=12 * k, fill=GOLD + (255,))
        d.text(((x + 10) * k, (y + 6) * k), t, font=f, fill=(18, 8, 24, 255) if on else (255, 255, 255, 153))
        x += tw + 4


def museum_h(doors, tabs):
    """The museum's doors' and tabs' height, in points."""
    return (DOORS_H if doors else 0) + (TABS_H if tabs else 0)


def sheet_museum(d, x0, w, y, doors, tabs, k):
    """From `y`, the museum's doors (rules page) or its tabs (origins page); returns the `y` after them."""
    if doors:
        sheet_doors(d, x0, w, y + 6, doors, k)
    if tabs:
        sheet_tabs(d, x0, y, tabs[0], tabs[1], k)
    return y + museum_h(doors, tabs)


def sheet(img, text, k, top=False, switch_text=None, more=None, doors=None, tabs=None):
    """The sheet: at most 480 points wide, centred, its foot 60 points above the screen's (or hung from the top);
    the rules, a row a switch, and under a hairline the buttons."""
    W, H = img.size[0] / k, img.size[1] / k
    w = min(W - 32, 480)
    rows = sheet_rows(ImageDraw.Draw(img), text, w, k)
    sws = [r.split('\t') for r in (switch_text or '').split('\n') if r.count('\t') == 1]
    links = [MORE[m] for m in (more or '').split('\n') if m in MORE]
    th = sum(r[3] + r[4] for r in rows)
    sw_h = (6 if rows else 0) + SWITCH_ROW * len(sws)
    more_h = (12 + MORE_ROW) if links else 0
    foot = H - 60
    h = min(th + sw_h + more_h + museum_h(doors, tabs) + 2 * PAD[0], foot - SAFE_TOP - 8)
    x0, y0 = (W - w) / 2, (SAFE_TOP + 8 if top else foot - h)
    glass(img, tuple(round(v * k) for v in (x0, y0, x0 + w, y0 + h)), k, 16)
    d = ImageDraw.Draw(img, 'RGBA')
    y = y0 + PAD[0]
    # what a finger can do first (the switches, then the buttons), then the words
    for lab, on in sws:
        sheet_switch(d, x0, w, y, lab, on == '1', k)
        y += SWITCH_ROW
    if links:
        sheet_links(d, x0, w, y + 6, links, k)
        y += more_h
    y = sheet_museum(d, x0, w, y, doors, tabs, k)
    y += 6 if rows and sws and not links else 0
    # (past the sheet's height the words scroll, as the frames' do: the rows that don't fit are not drawn)
    for t, f, a, before, lh in rows:
        y += before
        if y + lh > y0 + h - PAD[0] + 0.5:
            break
        d.text(((x0 + PAD[1]) * k, (y + lh * 0.12) * k), t, font=f, fill=(255, 255, 255, round(255 * a)))
        y += lh


def label(img, lab, k):
    """A toy's own words (Toy::label: its box, alpha, ink and lines): in its box, a heading (title 3, semibold),
    a quieter line (subheadline), the rest plain (subheadline); dark ink or light, at the label's alpha."""
    x, y, w, _h = lab['at']
    a, lines = lab['alpha'], lab['lines']
    ink = (28, 28, 30) if lab['dark'] else (255, 255, 255)
    fonts = [ImageFont.truetype(BOLD, round(20 * k)), ImageFont.truetype(FONT, round(15 * k)), ImageFont.truetype(FONT, round(15 * k))]
    alphas = [1.0, 0.6, 0.85]
    heights = [26, 20, 20]
    if a <= 0.0:
        return
    # (on a clear layer composited after: Pillow draws text whose fill has alpha 0 as if opaque)
    layer = Image.new('RGBA', img.size, (0, 0, 0, 0))
    d = ImageDraw.Draw(layer)
    for i, t in enumerate(lines):
        j = min(i, 2)
        for row in wrap(d, t, fonts[j], w * k)[:2]:
            d.text((x * k, (y + heights[j] * 0.1) * k), row, font=fonts[j], fill=ink + (round(255 * a * alphas[j]),))
            y += heights[j]
        y += 2 if i == 0 else 0
    img.paste(layer, (0, 0), layer)


def glass(img, box, k, radius, tint=0.75):
    """UIKit's ultra-thin dark material with the shell's tint (0.62 alpha; the switches' panel 0.3, drawn as 0.4), over
    `box` (pixels)."""
    g = img.crop(box).filter(ImageFilter.GaussianBlur(14 * k))
    g = Image.blend(g, Image.new("RGB", g.size, (15, 15, 17)), tint)
    mask = Image.new('L', g.size, 0)
    ImageDraw.Draw(mask).rounded_rectangle((0, 0, g.size[0] - 1, g.size[1] - 1), radius=round(radius * k), fill=255)
    img.paste(g, box[:2], mask)


def caption(img, text, k):
    """The demo's line: two lines at most, on a small dark glass as wide as it needs, its middle 74 points
    above the safe area's foot."""
    W, H = img.size[0] / k, img.size[1] / k
    pad = (8, 14)
    most = min(W - 48, 560) - 2 * pad[1]
    f = ImageFont.truetype(FONT, round(16 * k))
    d = ImageDraw.Draw(img, 'RGBA')
    if d.textlength(text, font=f) > most * k and '. ' in text:  # (too long for one: break after the first sentence)
        text = text.replace('. ', '.\n', 1)
    lines = wrap(d, text, f, most * k)[:2]
    w = max(d.textlength(t, font=f) for t in lines) / k
    lh = 21
    h = lh * len(lines)
    mid = H - SAFE_BOTTOM - 74
    x0, y0 = (W - w) / 2 - pad[1], mid - h / 2 - pad[0]
    glass(img, tuple(round(v * k) for v in (x0, y0, x0 + w + 2 * pad[1], y0 + h + 2 * pad[0])), k, 14)
    d = ImageDraw.Draw(img, 'RGBA')
    for i, t in enumerate(lines):
        tw = d.textlength(t, font=f)
        d.text(((W * k - tw) / 2, (y0 + pad[0] + i * lh + lh * 0.12) * k), t, font=f, fill=(255, 255, 255, 242))


def title_span(W, text_w, react):
    """Where the title line sits, as main.swift's `layoutTitle` (a navigation bar's title): centred on the
    screen while it fits between the corner buttons, else moved over to fit, and cut to the space they leave.
    Returns (left, width) in points."""
    lo, hi = 76.0, W - 76 - (52 if react else 0)
    w = max(min(text_w, hi - lo, 420), 0)
    return min(max((W - w) / 2, lo), hi - w), w


def title(img, text, k, react=False):
    """The toy's quiet title line (Toy::title): footnote, white at 0.55, at the top between the corner buttons."""
    W = img.size[0] / k
    f = ImageFont.truetype(FONT, round(13 * k))
    d = ImageDraw.Draw(img, 'RGBA')
    x, w = title_span(W, d.textlength(text, font=f) / k, react)
    while d.textlength(text, font=f) > w * k + 0.5 and len(text) > 2:
        text = text[:-2] + '…'
    tw = d.textlength(text, font=f) / k
    d.text(((x + (w - tw) / 2) * k, (SAFE_TOP + 14 + 4) * k), text, font=f, fill=(255, 255, 255, 140))
    return (x + (w - tw) / 2, SAFE_TOP + 14, x + (w + tw) / 2, SAFE_TOP + 14 + 20)


SYMBOL = '/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf'


def buttons(img, c, k):
    """The corner buttons (Controls.swift `layoutControls`): back at the top left when shown, the info mark at the
    top right, the reaction 52 points to its left while the toy takes one; 44-point glass discs."""
    W = img.size[0] / k
    top = SAFE_TOP + 4
    boxes = {}
    f = ImageFont.truetype(SYMBOL, round(18 * k))
    react = c.get('reaction')
    glyph = '\u2665' if react and react.get('feel') == 'love' else '\u2661'
    spots = [('back', 16, '\u2039', c.get('back') is not None and c.get('back_shown')),
             ('info', W - 60, 'i', c.get('mark', {}).get('what', 'none') != 'none'),
             ('reaction', W - 112, glyph, react is not None)]
    for name, x, g, shown in spots:
        if not shown:
            continue
        boxes[name] = (x, top, x + 44, top + 44)
        glass(img, tuple(round(v * k) for v in (x, top, x + 44, top + 44)), k, 22)
        d = ImageDraw.Draw(img, 'RGBA')
        d.text(((x + 22) * k, (top + 22) * k), g, font=f, fill=(255, 255, 255, 235), anchor='mm')
    return boxes


def meets(a, b):
    """Whether two boxes (points) overlap."""
    return a[0] < b[2] and b[0] < a[2] and a[1] < b[3] and b[1] < a[3]


def sheet_text(sh):
    """The sheet's text as the frame sets it: the lines, then a blank line and the dimmer notes (the toy's own,
    then its style's credit)."""
    notes = ([sh['note']] if sh['note'] else []) + ([sh['style']['credit']] if sh.get('style') else [])
    labels = [
        f"{e['title']}\n{e['by']}\n{e['how']}" + (f"\n{e['see']['label']} \u2197" if e.get('see') else '')
        for e in sh.get('exhibits', [])
    ]
    body = '\n'.join(sh['lines'] + labels)
    return body + ('\n\n' + '\n'.join(notes) if notes else '')


def draw(img, c, k):
    """Everything the chrome `c` shows, over the shot; returns what of it overlaps (the title under a corner
    button), in words."""
    if c.get('label'):
        label(img, c['label'], k)
    sh = c.get('sheet')
    if sh:
        rules = sh['page'] == 'rules'
        switches = ''.join(f"{s['label']}\t{1 if s['on'] else 0}\n" for s in sh['switches']) if rules else None
        wings = sh.get('wings', [])
        more = ('demo\n' if sh['demo'] else '') + ('origins\n' if sh['origins'] and not wings else '') if rules else None
        doors = wings if rules else None
        tabs = (wings, sh.get('wing')) if not rules and len(wings) > 1 else None
        sheet(img, sheet_text(sh), k, sh['top'], switches, more, doors, tabs)
    boxes = buttons(img, c, k)
    clashes = []
    if c.get('title'):
        t = title(img, c['title'], k, c.get('reaction') is not None)
        clashes += [f'the title runs under the {name} button' for name, b in boxes.items() if meets(t, b)]
    if c.get('caption'):
        caption(img, c['caption'], k)
    return clashes


def main():
    clashed = False
    for root in sys.argv[1:] or ['.']:
        for j in sorted(Path(root).rglob('*.shell.json')):
            s = json.loads(j.read_text())
            shot = j.with_name(j.name[: -len('.shell.json')] + '.png')
            img = Image.open(shot).convert('RGB')
            for clash in draw(img, s['chrome'], s['ppp']):
                print(f'CLASH {shot}: {clash}', file=sys.stderr)
                clashed = True
            out = j.with_name(j.name[: -len('.shell.json')] + '.shell.png')
            img.save(out)
            print(out)
    sys.exit(1 if clashed else 0)


if __name__ == '__main__':
    main()
