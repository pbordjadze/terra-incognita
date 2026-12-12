#!/usr/bin/env python3
"""Every toy on Terra's globe speaks in the one narrator's voice, kept short (toys/README.md, "Words"). Fails,
naming the toy and the words, where what can be checked by machine slips: the globe card's line, the demo's line,
the rules page, the origins and the museum card's label texts, each within its length; no exclamation mark; the
rules page pointing up to the switches drawn above it ("The rules are above."); at most two questions on a rules
page; none of the brochure words (STOCK); and none of the words the voice keeps to itself (HIDDEN, kept as
hashes). The voice itself, and the fresh critic who reads every toy's new words before it merges, are the
owner's (painting-company process/voice.md). Run by ci/lint.sh.

    python3 tools/toys/words_check.py            # check
    python3 tools/toys/words_check.py --show     # print every toy's words, for a critic to read
"""
import hashlib
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
TOYS = ROOT / 'toys'
LIT = r'"((?:[^"\\]|\\.)*)"'

# The longest each may be, in characters (the rules page: in words, all its lines together).
CARD_LINE = 64
DEMO = 72
RULES_LINE = 200
RULES_WORDS = 85
QUESTIONS = 2
LABEL = 160
# The rules page's pointer up to its switches: "The rules are above.", "The switch above ..".
POINTER = re.compile(r'\b(rules?|switch(es)?)\b[^.]*\babove\b', re.IGNORECASE)
STOCK = {'magic', 'magical', 'journey', 'explore', 'immersive', 'unleash', 'delve', 'embark', 'stunning',
         'breathtaking', 'awesome', 'amazing', 'experience'}
# sha256 of each word the narrator never says (lower case), so the list itself says nothing.
HIDDEN = {
    '3a7bd3e2360a3d29eea436fcfb7e44c735d117c42d1c1835420b6b9942dd4f1b',
    'f5903f51e341a783e69ffc2d9b335048716f5f040a782a2764cd4e728b0f74d9',
    'bf141eb335060ee2aaf05c8cdeeb4a234a37418cfa086b8d414c60cbf9104f2f',
    '251bd5d862e06788516d8610c67f7688c03d79315cbbadadc6f2f2d911748f23',
    '68da4167b0cd79b79da4434a60e1adc3dbfe8dd789bb6e341e513c932f2f26b9',
    '1446de45be7bcc7e740b147e983befd74982650b542adc526f60f086846fbaf8',
    '44d3f3e9c1e19a2ff31593315ff941859567263dd5f320a2f3ddde538439d028',
    'e24ef8f938288781086e27a9433a4d0472a1dbaac31cfe54be2c3525fa30cb2e',
    '623d837ca10cf7aef45a927ba32924de5e47cff390a2ff41000ebb2260ab0889',
    '43ed5c457b799abe72e15e5ce574960937404f72402c5c15837044c1fc1a3a4a',
    '4a38989ac1848855bfe02dfeb9bd31b96fedeab9daf9c334fb9c5d443b195afc',
    '842e171d6ada00db383fcd9cabbe3eeac23fbc4956ee3fb563cf31879ba7ae2c',
    'a177ad78dae3d81798941958ad9bda2425369ea94ecf3987d14e683eb3ed997d',
    '3815914799634fbdadf211431b8e372390fa35c0d54ed510993adb5b61525f48',
    '73e37401a920a9381f643a1ab4e40266590af729c9a37c1c13a8567c633ecdc7',
    'b6ef5d1ff0d73da95e3db1dc2d8183f97ee86f054eea14dab63f12c5fae5d5da',
    '8f7b90d7f81053a4f81a72e42042e53259d9e1787a53494fd5569b527115070e',
    'cccc68c7928e63feb966db96210f5f3b085f371800b6341b27001f8374076f2b',
    'ef9638dfc31b80fd19dbd2bfddb1109eb663448fbb642dc583b36d85b6b7a853',
    '538d7d9fe78e7baac47a9fbd6f2c68845ecca72dbdc2b47b4c5a0f5620ab8e93',
    '29d8cda42c88fcf7e49d0f66bee969440926f49da5d2c575e64a40e815b86323',
    '20dd3be4a3b151d6c462944454184812250ddbb56ce8d70491e49637d4d3f2b4',
    'faffdfa6a6ce01154145d66e5d59747b718bcc86510554dfe2cbe78d88d26ae2',
    '7511d5c1bb15e125816234aadb0922610993f6315b9be64351e02ac0f78557c0',
}


def literal(s: str) -> str:
    """A Rust string literal's text, its escapes undone."""
    return re.sub(r'\\(.)', lambda m: {'n': '\n', 't': '\t'}.get(m.group(1), m.group(1)), s)


def held() -> list[tuple[str, Path]]:
    """Each toy a door on the globe opens, and its crate's directory."""
    cargo = (TOYS / 'terra' / 'Cargo.toml').read_text()
    crates = {n: (TOYS / 'terra' / p).resolve() for n, p in re.findall(r'^(\w+) = \{ path = "([^"]+)" \}', cargo, re.MULTILINE)}
    places = (TOYS / 'terra' / 'src' / 'doors' / 'places.rs').read_text()
    return [(n, crates[n]) for n in dict.fromkeys(re.findall(r'rooms::open::<(\w+)::\w+>', places)) if n in crates]


def words(source: str) -> dict[str, list[str]]:
    """A toy's words by where they show: demo, rules, origins, labels."""
    out: dict[str, list[str]] = {'demo': [], 'rules': [], 'origins': [], 'labels': []}
    for m in re.finditer(r'Demo::new\(\s*' + LIT, source):
        out['demo'].append(literal(m.group(1)))
    if not out['demo']:
        # (a demo whose line is chosen first, `Demo::new(line, ..)`: every literal in `fn demo`)
        for m in re.finditer(r'(?ms)^(\s*)fn demo\s*\(.*?^\1\}', source):
            out['demo'] += [literal(t) for t in re.findall(LIT, m.group(0)) if ' ' in literal(t)]
    for kind in ('rules', 'origins'):
        for m in re.finditer(r'(?ms)^(\s*)fn ' + kind + r'\s*\(.*?^\1\}', source):
            for lines in re.findall(r'Rules::(?:lines|new)\(\s*&\[(.*?)\]', m.group(0), re.DOTALL):
                out[kind] += [literal(s) for s in re.findall(LIT, lines)]
    for m in re.finditer(r'Exhibit::\w+\(\s*' + LIT + r'\s*,\s*' + LIT + r'\s*,\s*' + LIT, source):
        out['labels'].append(literal(m.group(3)))
    return out


def tokens(text: str) -> list[str]:
    return re.findall(r"[a-zà-ÿ]+", text.lower())


def terra_words(out: list[str], show: bool) -> list[str]:
    """Terra's own: the globe card lines, the Earth's demo, the taglines."""
    places = (TOYS / 'terra' / 'src' / 'doors' / 'places.rs').read_text()
    words_rs = (TOYS / 'terra' / 'src' / 'words.rs').read_text()
    cards = [literal(s) for s in re.findall(r'\bline:\s*' + LIT, places)]
    cards += [literal(m) for m in re.findall(r'Demo::new\(\s*' + LIT, words_rs)]
    tags = re.search(r'TAGLINES: &\[&str\] = &\[(.*?)\];', words_rs, re.DOTALL)
    if not tags:
        out.append('terra: no TAGLINES found in toys/terra/src/words.rs (has it changed shape?)')
    taglines = [literal(t) for t in re.findall(LIT, tags.group(1))] if tags else []
    if show:
        print('## terra')
        print('\n'.join([f'  card: {t}' for t in cards] + [f'  tagline: {t}' for t in taglines]))
    out += [f'terra: a globe card line is {len(t)} characters (at most {CARD_LINE}): "{t}"' for t in cards if len(t) > CARD_LINE]
    return cards + taglines


def lengths(name: str, w: dict[str, list[str]]) -> list[str]:
    """Each kind of a toy's words within its length."""
    out = [f'{name}: the demo line is {len(s)} characters (at most {DEMO}): "{s}"' for s in w['demo'] if len(s) > DEMO]
    out += [f'{name}: a museum label is {len(s)} characters (at most {LABEL}): "{s[:60]}…"' for s in w['labels'] if len(s) > LABEL]
    for kind in ('rules', 'origins'):
        out += [f'{name}: a line of its {kind} is {len(s)} characters (at most {RULES_LINE}): "{s[:60]}…"'
                for s in w[kind] if len(s) > RULES_LINE]
        n = sum(len(s.split()) for s in w[kind])
        if n > RULES_WORDS:
            out.append(f'{name}: its {kind} run to {n} words (at most {RULES_WORDS}): cut')
    return out


def shape(name: str, w: dict[str, list[str]], source: str) -> list[str]:
    """The rules page points up to the switches and asks little; nothing the toy has went unread."""
    out = []
    rules = ' '.join(w['rules'])
    if not w['rules']:
        out.append(f'{name}: no rules lines found (`fn rules` with `Rules::lines(&[...])`)')
    elif re.search(r'\bfn switches\s*\(', source) and not POINTER.search(rules):
        out.append(f'{name}: its rules never point up to the switches ("The rules are above.")')
    if rules.count('?') > QUESTIONS:
        out.append(f'{name}: {rules.count("?")} questions on its rules page (at most {QUESTIONS}): one is the voice, more is a tic')
    if re.search(r'\bfn demo\s*\(', source) and not w['demo']:
        out.append(f'{name}: has `fn demo`, but no demo line found in it')
    if re.search(r'\bfn museum\s*\(', source) and not w['labels']:
        out.append(f'{name}: has `fn museum`, but no `Exhibit::..(title, when, text)` labels found')
    return out


def never(name: str, s: str) -> list[str]:
    """No exclamation mark, no brochure word, none of the words the voice keeps to itself."""
    out = [f'{name}: an exclamation mark: "{s}"'] if '!' in s else []
    for t in tokens(s):
        if t in STOCK:
            out.append(f'{name}: a brochure word, "{t}": "{s}"')
        if hashlib.sha256(t.encode()).hexdigest() in HIDDEN:
            out.append(f'{name}: a word the narrator keeps to himself, "{t}": "{s}"')
    return out


def problems(show: bool = False) -> list[str]:
    out: list[str] = []
    every = [('terra', s) for s in terra_words(out, show)]
    toys = held()
    if not toys:
        out.append('no toys found behind the globe\'s doors (has toys/terra/src/doors/places.rs changed shape?)')
    for name, crate in toys:
        source = re.sub(r'(?m)^\s*//.*$', '', ''.join(p.read_text() for p in sorted((crate / 'src').rglob('*.rs'))))
        w = words(source)
        if show:
            print(f'\n## {name}\n' + '\n'.join(f'  {k}: {s}' for k, v in w.items() for s in v))
        out += lengths(name, w) + shape(name, w, source)
        every += [(name, s) for v in w.values() for s in v]
    for name, s in every:
        out += never(name, s)
    return out

if __name__ == '__main__':
    found = problems(show='--show' in sys.argv)
    for p in found:
        print(f'words: {p}')
    if found:
        print('Every toy speaks in the one narrator\'s voice, kept short (toys/README.md, "Words").')
        sys.exit(1)
    print(f'words: every toy on the globe speaks in the voice ({len(held())})')
