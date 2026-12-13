#!/usr/bin/env python3
"""Checks that keep fixed bugs fixed, where the bug was a kind of line anyone could write again (painting-company
steam-press/LOG.md › Regression 1). Each rule names the bug that taught it.

    python3 ci/regressions.py        # lists every line that breaks a rule; exits 1 if there is any

- **pipefail** (the toys' plans failed silently for days, PR 71; Adrift's plans (retired Dec 3, 2026), testflight's store check and
  `ci_plan.py` still could): every workflow sets `defaults: run: shell: bash`, which GitHub runs as
  `bash -eo pipefail`. Without it a step's script runs as `bash -e`, and a failing command piped into `tee`
  passes. No step may set `shell:` to anything else.
- **pow of a square** (Elkmont's engraving could go NaN on the phone, a902bcc6): WGSL's `pow(x, y)` is undefined
  for a negative `x`, and Metal's fast `pow` gives NaN there. A square is written as a product, never as
  `pow(x, 2.0)`. A line that must keep one says why with `// pow-ok: <reason>`.
- **no thread or clock on the web** (Murmuration and Nazaré panicked in the browser, a8c903f8; Frost waited on
  the GPU there, b4567b31): a toy's own code (not its tests, benches or tools) calls `std::thread::spawn`,
  `thread::scope`, `Instant::now` or `SystemTime::now` only under `#[cfg(not(target_arch = "wasm32"))]` (within
  the twelve lines above), or with `// wasm-ok: <reason>` on the line or just above it. A toy's clock is
  `toy_kit::wall_clock()`.
- **no stopwatch on the wall clock** (Acqua Alta painted a whole square a frame on the web, perf 2; Victoria
  never opened there, PR 105): on the web `toy_kit::wall_clock()` is the frame's time and stands still within a
  frame, so work timed on it (`wall_clock() - start`) seems to take nothing, or a whole frame. Time work with
  `toy_kit::work_clock()`. A toy's own code subtracts from `wall_clock()` only under
  `#[cfg(not(target_arch = "wasm32"))]` (the twelve lines above) or with `// wall-ok: <reason>` (a time
  measured across frames, from one frame's clock to a later one's, is fine there and says so). Only a
  subtraction on the line that reads the clock is caught.
- **WGSL's bit operators stand alone** (Monarchs' pencil drew nothing in Chrome, Dec 3, 2026: Tint refused
  `k.x * 73856093u ^ k.y * 19349663u`, which naga, and so every Linux check and the phone, accepted): WGSL gives
  `^`, `|` and `&` no precedence against any other operator, and a shift none against arithmetic or another
  shift, so each needs its operands in parentheses (`(a * b) ^ (c * d)`, `(a & b) == 0u`, `x << (n + 1u)`).
  Checked in every `.wgsl` file and every Rust raw string holding a shader.
- **a float wrapped is not yet an index** (Strokkur's sound panicked in the browser, Dec 3, 2026: its wow's
  `(at - lag).rem_euclid(n as f32)` rounded up to `n` itself when the lag was a hair past the write point, and
  read past the delay line): a value a toy's own code wraps with a float `rem_euclid(.. as f32/f64)` and then
  casts `as usize` within the next six lines is wrapped again there (`% n`) or clamped (`.min(n - 1)`), or the
  cast's line says `// wrap-ok: <reason>`.
- **"this phone" is not every reader's** (Terra told a desktop browser a toy "can't run on this phone", the bug
  hunt, Dec 3, 2026; fixed in walkthrough 3): Terra's toys run on phones, tablets and the web from one source, so
  a toy's own words never say "this phone"; "this device" or "here" is true everywhere. A string that is a phone's
  alone says why with `// phone-ok: <reason>` on its line or just above.
"""
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def tracked(*patterns):
    out = subprocess.run(['git', 'ls-files', *patterns], capture_output=True, text=True, check=True, cwd=ROOT).stdout
    return [ROOT / p for p in out.split()]


def pipefail(bad):
    for path in tracked('.github/workflows/*.yml'):
        text = path.read_text()
        if not re.search(r'^defaults:\n  run:\n    shell: bash\s*$', text, re.MULTILINE):
            bad.append(f'{path.relative_to(ROOT)}: no `defaults: run: shell: bash` (a failure piped into tee passes)')
        for n, line in enumerate(text.splitlines(), 1):
            m = re.match(r'\s+shell:\s*(.*?)\s*$', line)
            if m and m.group(1) != 'bash':
                bad.append(f'{path.relative_to(ROOT)}:{n}: `shell: {m.group(1)}` runs without pipefail')


POW_SQUARE = re.compile(r'\bpow\s*\(')


def pow_args(line, start):
    """The text of the call's two arguments from the `(` at `start`, or None if it runs past the line."""
    depth, args, cur = 0, [], ''
    for ch in line[start:]:
        if ch == '(':
            depth += 1
            if depth == 1:
                continue
        elif ch == ')':
            depth -= 1
            if depth == 0:
                return args + [cur.strip()]
        elif ch == ',' and depth == 1:
            args.append(cur.strip())
            cur = ''
            continue
        cur += ch
    return None


def squares(bad):
    for path in tracked('*.wgsl'):
        for n, line in enumerate(path.read_text().splitlines(), 1):
            if 'pow-ok' in line:
                continue
            for m in POW_SQUARE.finditer(line):
                args = pow_args(line, m.end() - 1)
                if args and len(args) == 2 and re.fullmatch(r'(vec[234]<f32>|vec[234]f)?\(?\s*2(\.0*)?\s*\)?', args[1]):
                    bad.append(f'{path.relative_to(ROOT)}:{n}: pow({args[0]}, 2.0) : pow is undefined below 0 (NaN on a phone), so write the square as a product')


WASM_UNSAFE = re.compile(r'\bthread::(spawn|scope)\b|\bInstant::now\b|\bSystemTime::now\b')
WASM_GATE = re.compile(r'cfg\(not\(target_arch\s*=\s*"wasm32"\)\)')


def own_code():
    """Each toy's own source (not the kit, which holds the platform's clock, nor its tools and tests): its path,
    relative path, lines, and the line its tests start at."""
    for path in tracked('toys/*/src/*.rs', 'toys/*/src/**/*.rs'):
        rel = path.relative_to(ROOT)
        if rel.parts[1] in ('crates', 'terra-android') or 'bin' in rel.parts or rel.name.endswith('tests.rs'):
            continue
        lines = path.read_text().splitlines()
        tests_from = next((i for i, line in enumerate(lines) if line.strip() == '#[cfg(test)]'), len(lines))
        yield path, rel, lines, tests_from


def wasm(bad):
    for path, rel, lines, tests_from in own_code():
        for i, line in enumerate(lines):
            if i >= tests_from or line.lstrip().startswith('//') or not WASM_UNSAFE.search(line):
                continue
            if 'wasm-ok' in line or (i > 0 and 'wasm-ok' in lines[i - 1]):
                continue
            if any(WASM_GATE.search(above) for above in lines[max(0, i - 12):i]):
                continue
            bad.append(f'{rel}:{i + 1}: a thread or the system clock with no wasm32 gate (a browser panics): {line.strip()}')


WALL_STOPWATCH = re.compile(r'wall_clock\(\)\s*-')


def stopwatch(bad):
    for path, rel, lines, tests_from in own_code():
        for i, line in enumerate(lines[:tests_from]):
            if line.lstrip().startswith('//') or not WALL_STOPWATCH.search(line):
                continue
            if 'wall-ok' in line or (i > 0 and 'wall-ok' in lines[i - 1]):
                continue
            if any(WASM_GATE.search(above) for above in lines[max(0, i - 12):i]):
                continue
            bad.append(f'{rel}:{i + 1}: work timed on wall_clock, which stands still within a web frame (use work_clock): {line.strip()}')


WGSL_TOKEN = re.compile(r'\s*(0x[0-9a-fA-F]+[iu]?|\d+\.?\d*(?:e[+-]?\d+)?[fhiu]?|\.\d+(?:e[+-]?\d+)?[fh]?|[A-Za-z_]\w*'
                         r'|<<=|>>=|<<|>>|<=|>=|==|!=|&&|\|\||->|[-+*/%^&|]=|[-+*/%<>^&|!~=.,;:@{}()\[\]])')
BINARY = {'^', '|', '&', '<<', '>>', '+', '-', '*', '/', '%', '<', '>', '<=', '>=', '==', '!=', '&&', '||'}
LOGIC = {'<', '>', '<=', '>=', '==', '!=', '&&', '||'}
# what ends one expression and starts the next at the same depth
SEPARATORS = {',', ';', '=', ':', '{', '}', '->', '+=', '-=', '*=', '/=', '%=', '^=', '&=', '|=', '<<=', '>>='}
RAW_STRING = re.compile(r'(?<![\w"])r(#*)"(.*?)"\1', re.DOTALL)


def untemplated(tokens):
    """The tokens with each template list (`vec3<f32>`, `array<vec2<f32>, 4>`) dropped, so its `<`, `>` and `>>`
    aren't read as operators."""
    out, i = [], 0
    while i < len(tokens):
        if i + 1 < len(tokens) and re.fullmatch(r'[A-Za-z_]\w*', tokens[i]) and tokens[i + 1] == '<':
            depth, j = 0, i + 1
            while j < len(tokens):
                depth += {'<': 1, '>': -1, '>>': -2}.get(tokens[j], 0)
                if depth <= 0:
                    break
                j += 1
            if depth == 0 and not set(tokens[i + 2:j]) & {'&&', '||', '==', '+', '*', '/', ';'}:
                out.append(tokens[i])
                i = j + 1
                continue
        out.append(tokens[i])
        i += 1
    return out


def mixed(tokens):
    """Whether an expression (no brackets left in it) mixes a bit operator with another, as WGSL refuses."""
    for part in ' '.join(tokens).split('\0'):
        ops, operand = [], False
        for x in part.split():
            if x in BINARY and operand:
                ops.append(x)
                operand = False
            else:
                operand = x not in BINARY and x not in ('!', '~', '.')
        kinds = set(ops)
        shifts = [x for x in ops if x in ('<<', '>>')]
        if (kinds & {'^', '|', '&'} and len(kinds) > 1) or (shifts and (len(shifts) > 1 or kinds - LOGIC - {'<<', '>>'})):
            return True
    return False


def wgsl_mixes(text):
    """The lines (1-based, with their text) of a shader's source where a bit operator lacks its parentheses."""
    text = re.sub(r'/\*.*?\*/', lambda m: '\n' * m.group().count('\n'), re.sub(r'//[^\n]*', '', text), flags=re.DOTALL)
    found = []
    for n, line in enumerate(text.splitlines(), 1):
        stack, bad = [[]], False
        for x in untemplated([m.group(1) for m in WGSL_TOKEN.finditer(line)]):
            if x in ('(', '['):
                stack.append([])
            elif x in (')', ']') and len(stack) > 1:
                bad |= mixed(['\0' if y in SEPARATORS else y for y in stack.pop()])
                stack[-1].append('X')
            else:
                stack[-1].append(x)
        if bad or mixed(['\0' if y in SEPARATORS else y for y in stack[0]]):
            found.append((n, line.strip()))
    return found


def wgsl(bad):
    for path in tracked('*.wgsl'):
        for n, line in wgsl_mixes(path.read_text()):
            bad.append(f'{path.relative_to(ROOT)}:{n}: a bit operator mixed with another without parentheses (Chrome and Safari refuse the shader): {line}')
    for path in tracked('*.rs'):
        text = path.read_text()
        for m in RAW_STRING.finditer(text):
            if not re.search(r'@(fragment|vertex|compute)|\bfn \w+\(', m.group(2)):
                continue
            first = text.count('\n', 0, m.start(2))
            for n, line in wgsl_mixes(m.group(2)):
                bad.append(f'{path.relative_to(ROOT)}:{first + n}: a bit operator mixed with another without parentheses (Chrome and Safari refuse the shader): {line}')


FLOAT_WRAP = re.compile(r'let\s+(\w+)\s*=.*\.rem_euclid\([^)]*\bas\s+f(32|64)\)')


def float_wraps(bad):
    for path, rel, lines, tests_from in own_code():
        for i, line in enumerate(lines[:tests_from]):
            m = FLOAT_WRAP.search(line)
            if not m:
                continue
            cast = re.compile(rf'\b{m.group(1)}(\.floor\(\)|\.round\(\))?\s+as\s+usize')
            for j in range(i + 1, min(i + 7, tests_from)):
                if cast.search(lines[j]) and not re.search(r'%|\.min\(|wrap-ok', lines[j]):
                    bad.append(f'{rel}:{j + 1}: a float wrapped with rem_euclid can equal its divisor; wrap the index again: {lines[j].strip()}')


THIS_PHONE = re.compile(r'"[^"]*\bthis phone\b[^"]*"', re.IGNORECASE)


def this_phone(bad):
    for path, rel, lines, tests_from in own_code():
        for i, line in enumerate(lines[:tests_from]):
            if line.lstrip().startswith('//') or not THIS_PHONE.search(line):
                continue
            if 'phone-ok' in line or (i > 0 and 'phone-ok' in lines[i - 1]):
                continue
            bad.append(f'{rel}:{i + 1}: words that say "this phone", shown on the web and a tablet too: {line.strip()}')


def main():
    bad = []
    pipefail(bad)
    squares(bad)
    wasm(bad)
    stopwatch(bad)
    wgsl(bad)
    float_wraps(bad)
    this_phone(bad)
    for line in bad:
        print(line)
    if bad:
        print(f'regressions: {len(bad)} line(s) would bring back a fixed bug (rules: ci/regressions.py)')
        return 1
    print('regressions: none')
    return 0


if __name__ == '__main__':
    sys.exit(main())
