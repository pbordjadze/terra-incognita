#!/usr/bin/env python3
"""Every toy on Terra's globe played with someone else wears its mark, and no toy played alone does: Terra's
`doors/play.rs` names each toy for two or for a group (its light then wears a hairline orbit with beads), and a
toy's code says how it is played. A toy whose crate uses the kit's seats (several people on one screen) or
plays together (`together`, a link, a gift, a room of phones, the world's one shared game, or a round held
by the whole table, `rounds::Play::Together` or `Rules::together(`, in code, not comments) must be named in
play.rs; one named there must use one of them. Fails, naming the toy. Ids in play.rs not yet on the globe are
games still coming and are left alone. Run by ci/lint.sh.

    python3 tools/toys/company_check.py
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
TOYS = ROOT / "toys"
# what a toy played with others uses of the kit (toy-kit seats.rs, together.rs and the lines built on it)
LINES = ("seats", "together", "gift", "room", "world")
PATH = re.compile(r"\btoy_kit::(\w+)::")
USE = re.compile(r"\buse\s+toy_kit::\{(.*?)\};", re.DOTALL)


def held_crates() -> dict[str, Path]:
    """Each crate Terra links, by name, and its directory."""
    cargo = (TOYS / "terra" / "Cargo.toml").read_text()
    pat = r'^(\w+) = \{ path = "([^"]+)" \}'
    return {
        name: (TOYS / "terra" / path).resolve()
        for name, path in re.findall(pat, cargo, re.MULTILINE)
    }


def doors() -> dict[str, str]:
    """Each door's id and the crate it opens."""
    places = (TOYS / "terra" / "src" / "doors" / "places.rs").read_text()
    out = {}
    for block in re.split(r"\bDoor \{", places)[1:]:
        i = re.search(r'id: "(\w+)"', block)
        o = re.search(r"open: rooms::open::<(\w+)::", block)
        if i and o:
            out[i.group(1)] = o.group(1)
    return out


def named() -> set[str]:
    """The ids play.rs names for company (every quoted id inside `fn company`)."""
    src = (TOYS / "terra" / "src" / "doors" / "play.rs").read_text()
    body = src[src.index("pub fn company") :]
    # (to the match's last arm: the crowd study's match above it ends in `_ => Company::Alone` too)
    body = body[: body.index("\n}\n")]
    body = body[: body.rindex("_ => Company::Alone")]
    return set(re.findall(r'"(\w+)"', body))


# a round held or lost by the whole table, as a token in the code (not a comment's words)
TOGETHER = re.compile(r"\bPlay::Together\b|\bRules::together\(")
# a string literal (kept: a `//` in it is no comment) or a line comment (dropped)
STRING_OR_COMMENT = re.compile(r'"(?:\\.|[^"\\])*"|//[^\n]*')


def code(src: str) -> str:
    """The Rust source without its `//` comments (doc comments too)."""
    return STRING_OR_COMMENT.sub(lambda m: m[0] if m[0].startswith('"') else "", src)


def plays_with_others(crate: Path) -> bool:
    """Whether the crate's code names one of the kit's lines for play with others: `toy_kit::seats::…`, or
    `seats` among the names a `use toy_kit::{…};` brings in at its top level (nested braces and all)."""
    for f in (crate / "src").rglob("*.rs"):
        src = f.read_text()
        if any(m in LINES for m in PATH.findall(src)):
            return True
        # a table's game on the kit's rounds held or lost together (Ringing's band: its seats are its ropes)
        if TOGETHER.search(code(src)):
            return True
        for group in USE.findall(src):
            depth, top = 0, ""
            for ch in group:
                depth += ch == "{"
                depth -= ch == "}"
                top += ch if depth == 0 and ch not in "{}" else " "
            if any(p.strip().split(":")[0] in LINES for p in top.split(",")):
                return True
    return False


def main() -> int:
    crates, company, bad = held_crates(), named(), []
    for toy, crate in sorted(doors().items()):
        path = crates.get(crate)
        if path is None:
            continue
        shared = plays_with_others(path)
        if shared and toy not in company:
            bad.append(
                f"{toy}: played with others ({crate} uses seats or plays together), not named in doors/play.rs"
            )
        if toy in company and not shared:
            bad.append(
                f"{toy}: named for company in doors/play.rs, but {crate} uses no seats and plays nothing together"
            )
    for b in bad:
        print(f"company_check: {b}")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
