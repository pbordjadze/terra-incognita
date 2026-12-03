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


def wasm(bad):
    for path in tracked('toys/*/src/*.rs', 'toys/*/src/**/*.rs'):
        rel = path.relative_to(ROOT)
        # a toy's own code: not the kit (it holds the platform's clock), not its tools
        if rel.parts[1] in ('crates', 'terra-android') or 'bin' in rel.parts or rel.name.endswith('tests.rs'):
            continue
        lines = path.read_text().splitlines()
        tests_from = next((i for i, line in enumerate(lines) if line.strip() == '#[cfg(test)]'), len(lines))
        for i, line in enumerate(lines):
            if i >= tests_from or line.lstrip().startswith('//') or not WASM_UNSAFE.search(line):
                continue
            if 'wasm-ok' in line or (i > 0 and 'wasm-ok' in lines[i - 1]):
                continue
            if any(WASM_GATE.search(above) for above in lines[max(0, i - 12):i]):
                continue
            bad.append(f'{rel}:{i + 1}: a thread or the system clock with no wasm32 gate (a browser panics): {line.strip()}')


def main():
    bad = []
    pipefail(bad)
    squares(bad)
    wasm(bad)
    for line in bad:
        print(line)
    if bad:
        print(f'regressions: {len(bad)} line(s) would bring back a fixed bug (rules: ci/regressions.py)')
        return 1
    print('regressions: none')
    return 0


if __name__ == '__main__':
    sys.exit(main())
