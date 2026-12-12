#!/usr/bin/env python3
"""The web page's text is readable over the brightest toy, and the page can be zoomed (painting-company
steam-press/LOG.md › Access 1 and 2: the glass over a bright toy left the note, a tab, the link and the door sign at
2.3 to 3.3:1; `user-scalable=no` stopped a phone's reader zooming in).

    python3 tools/toys/web_access_check.py [toys/terra-web/index.html]   # exits 1 on any failure

- **Contrast**: every colour a rule in the page's <style> gives text on the glass (`#card`, `#caption`, `#reacts`,
  `.glass`) is put over the glass (`--glass`) over pure white, the brightest a toy behind it can be (the blur and
  saturation can't make white brighter), and over black. WCAG 1.4.3: 4.5:1, or 3:1 for large text (24px, or
  18.66px bold); a sign hidden from readers beside its name is a graphic (1.4.11, 3:1). A rule's own opaque
  background is the backdrop instead, and an `opacity` rule dims the text it holds.
- **Text size**: every font size in the page's <style> is in rem (WCAG 1.4.4), so the browser's own text size
  setting reaches the words as Dynamic Type and Android's font scale reach the phones' (access 3: every size was px,
  and a reader's larger text changed nothing); the root caps it where the kit does (`min(100%, 27.2px)`: toy-kit
  chrome.rs, 1.7), and the page tells the kit the size (`{ text: { scale } }`), so Terra's card makes room for it.
  A glyph in a box of fixed size is the exception (`FIXED`).
- **Zoom**: the viewport meta says neither `user-scalable=no` nor a `maximum-scale` (WCAG 1.4.4); the canvas keeps
  the page's pinches to itself with `touch-action: none`, so a pinch on the Earth still turns it.
"""
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
ON_GLASS = ('#card', '#caption', '#reacts', '.glass')
# rules whose text is a graphic beside its name, hidden from readers: 3:1 (WCAG 1.4.11)
GRAPHICS = {'#card .doors b': "a museum wing's sign, aria-hidden beside the wing's name"}
# rules whose font size is a glyph's in a box of fixed size, not words: px
FIXED = {'#react': 'the reaction disc: one heart in a 36px disc'}
CHROME = ROOT / 'toys/crates/toy-kit/src/chrome.rs'
WHITE = (255.0, 255.0, 255.0, 1.0)
BLACK = (0.0, 0.0, 0.0, 1.0)


def colour(text):
    """An `rgba(…)`, `rgb(…)` or `#rgb`/`#rrggbb` as (r, g, b, a), or None for anything else (inherit, var(…))."""
    text = text.strip()
    m = re.fullmatch(r'rgba?\(\s*([\d.]+)\s*,\s*([\d.]+)\s*,\s*([\d.]+)\s*(?:,\s*([\d.]+)\s*)?\)', text)
    if m:
        return (float(m[1]), float(m[2]), float(m[3]), float(m[4]) if m[4] else 1.0)
    m = re.fullmatch(r'#([0-9a-fA-F]{3}|[0-9a-fA-F]{6})', text)
    if m:
        h = m[1] if len(m[1]) == 6 else ''.join(c * 2 for c in m[1])
        return (float(int(h[0:2], 16)), float(int(h[2:4], 16)), float(int(h[4:6], 16)), 1.0)
    return None


def over(top, below):
    """`top` composited over the opaque `below`."""
    a = top[3]
    return (top[0] * a + below[0] * (1 - a), top[1] * a + below[1] * (1 - a), top[2] * a + below[2] * (1 - a), 1.0)


def luminance(c):
    def lin(v):
        v /= 255.0
        return v / 12.92 if v <= 0.04045 else ((v + 0.055) / 1.055) ** 2.4

    return 0.2126 * lin(c[0]) + 0.7152 * lin(c[1]) + 0.0722 * lin(c[2])


def ratio(a, b):
    la, lb = sorted((luminance(a), luminance(b)))
    return (lb + 0.05) / (la + 0.05)


def rules(css):
    """(selector, {property: value}) for each rule, comments dropped."""
    css = re.sub(r'/\*.*?\*/', '', css, flags=re.DOTALL)
    for m in re.finditer(r'([^{}]+)\{([^{}]*)\}', css):
        props = {}
        for decl in m[2].split(';'):
            if ':' in decl:
                k, v = decl.split(':', 1)
                props[k.strip()] = v.strip()
        for sel in m[1].split(','):
            yield ' '.join(sel.split()), props


def size(props):
    """The rule's font size (px) and whether it's bold, or (16, False) where it sets none."""
    px, bold = 16.0, False
    m = re.search(r'([\d.]+)(px|rem)\b', props.get('font-size', '') or props.get('font', ''))
    if m:
        px = float(m[1]) * (16.0 if m[2] == 'rem' else 1.0)
    w = re.match(r'(\d{3}|bold)\b', props.get('font', '')) or re.match(r'(\d{3}|bold)', props.get('font-weight', ''))
    if w:
        bold = w[1] == 'bold' or int(w[1]) >= 700
    return px, bold


def ink(sel, props, base):
    """The colour a rule gives its text (a colour of its own, or the glass's dimmed by its opacity), or None."""
    text = colour(props.get('color', ''))
    dim = float(props['opacity']) if 'opacity' in props and sel != '.glass' else None
    if text is None and dim is None:
        return None
    text = text or base
    return (*text[:3], text[3] * dim) if dim is not None else text


def judge(sel, props, text, glass, bad):
    """The rule's text over the glass over white and over black (or over its own opaque background)."""
    own = colour(props.get('background', ''))
    px, bold = size(props)
    need = 3.0 if sel in GRAPHICS or px >= 24 or (bold and px >= 18.66) else 4.5
    for name, behind in (('white', WHITE), ('black', BLACK)):
        back = over(glass, behind)
        if own:
            back = over(own, back)
        got = ratio(over(text, back), back)
        if got < need:
            bad.append(f'{sel}: {got:.2f}:1 over the glass over {name}, needs {need}:1 ({px:g}px)')


def contrast(css, bad):
    every = list(rules(css))
    glass = colour(next((p['--glass'] for s, p in every if s == ':root' and '--glass' in p), ''))
    base = colour(next((p['color'] for s, p in every if s == '.glass' and 'color' in p), ''))
    if glass is None or base is None:
        bad.append("the glass's colours aren't rgba(…) or #hex: has the page's <style> moved?")
        return
    checked = 0
    for sel, props in every:
        # (a button given only a background, as a picked menu item: the glass's own ink over it; a switch's
        # track and knob are no text)
        text = ink(sel, props, base) if sel.startswith(ON_GLASS) else None
        if text is None and sel.startswith(ON_GLASS) and 'button' in sel and colour(props.get('background', '')):
            text = base
        if text is not None:
            judge(sel, props, text, glass, bad)
            checked += 1
    if not checked:
        bad.append('no text on the glass found: has the page\'s <style> moved?')


def text_size(css, html, bad):
    every = list(rules(css))
    for sel, props in every:
        for k in ('font-size', 'font'):
            # (a font's size is its first length, before any /line-height; a font-size is all of it)
            v = props.get(k, '')
            # (a bare number in a font is its weight, never its size)
            sizes = re.finditer(r'(?:^|\s)([\d.]+[a-z%]+|calc\([^)]*\)|(?:xx?-)?(?:small|large)|medium|smaller|larger)(?=/|\s|$)', v)
            m = next(sizes, None)
            got = m[1] if m else (v if k == 'font-size' and v else None)
            if got and not re.fullmatch(r'[\d.]+rem', got) and not (sel == 'html' and k == 'font-size') and sel not in FIXED:
                bad.append(f"{sel}: {k} {got}: a reader's larger text won't reach it (rem)")
    # the kit's largest text scale (`set_text_scale`'s clamp) × the browser's default 16px is the root's cap
    m = re.search(r'scale\.clamp\(1\.0, ([\d.]+)\)', CHROME.read_text())
    if not m:
        bad.append("no `scale.clamp(1.0, …)` in toy-kit chrome.rs: where does the kit cap the text size now?")
        return
    cap = f'min(100%, {float(m[1]) * 16:g}px)'
    root = next((p['font-size'] for s, p in every if s == 'html' and 'font-size' in p), None)
    if root != cap:
        bad.append(f'the root font size is {root!r}, not {cap!r} (the reader\'s size, capped where the kit caps it)')
    if f'Math.min({float(m[1]):g}, ' not in html:
        bad.append(f'the page\'s textScale is not capped at the kit\'s {float(m[1]):g}')
    if not re.search(r'send\(\{\s*text:\s*\{\s*scale\s*\}\s*\}\)', html):
        bad.append("the page never tells the kit the reader's text size (send({ text: { scale } }))")


def zoom(html, bad):
    m = re.search(r'<meta name="viewport" content="([^"]*)"', html)
    if not m:
        bad.append('no viewport meta')
        return
    if re.search(r'user-scalable\s*=\s*(no|0)', m[1]) or 'maximum-scale' in m[1]:
        bad.append(f'the viewport stops zooming: "{m[1]}"')
    if not re.search(r'canvas\s*\{[^}]*touch-action:\s*none', html):
        bad.append('the canvas has no `touch-action: none`: a pinch on the Earth would zoom the page instead')


def main():
    path = Path(sys.argv[1]) if len(sys.argv) > 1 else ROOT / 'toys/terra-web/index.html'
    html = path.read_text()
    style = re.search(r'<style>(.*?)</style>', html, re.DOTALL)
    bad = []
    if style:
        contrast(style[1], bad)
        text_size(style[1], html, bad)
    else:
        bad.append('no <style> in the page')
    zoom(html, bad)
    for line in bad:
        print(f'{path.name}: {line}')
    sys.exit(1 if bad else 0)


if __name__ == '__main__':
    main()
