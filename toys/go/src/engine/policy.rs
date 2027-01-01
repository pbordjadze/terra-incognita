//! The playouts' policy: how a game is played out to the end at random, but not too foolishly. It is
//! MoGo's default policy as Gelly and Silver describe it (2011, `SOURCES.md`), four rules in order after
//! each of the opponent's moves:
//!
//! 1. if that move put some of our stones in atari, save them (take a stone of the chain that threatens,
//!    or extend where the chain gets two liberties or more);
//! 2. else, if one of the eight points round it matches a simple pattern for a hane or a cut, play one;
//! 3. else, if any of the opponent's stones there can be taken, take them;
//! 4. else play at random, never in one of our own eyes.
//!
//! The patterns are this file's own, written from the game's ordinary shapes (MoGo's own set is in
//! Gelly, Wang, Munos and Teytaud, 2006, which was not read here): a 3×3 window round the candidate point,
//! looked up in a table of every arrangement of its eight neighbours (empty, ours, theirs, the edge).

use crate::game::board::{Board, BLACK, CELLS, EDGE, EMPTY, WHITE};
use crate::game::Color;
use std::sync::OnceLock;

/// A small, fast random generator (xorshift64*), seeded: the same seed plays the same games.
#[derive(Clone, Copy, Debug)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng(seed.max(1).wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }
    #[inline]
    pub fn bits(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    #[inline]
    pub fn below(&mut self, n: usize) -> usize {
        (((self.bits() >> 32) * n as u64) >> 32) as usize
    }
    pub fn unit(&mut self) -> f32 {
        (self.bits() >> 40) as f32 / (1u64 << 24) as f32
    }
}

/// The patterns, as 3×3 pictures with the candidate in the middle: `X` ours (the side to play), `O`
/// theirs, `.` empty, `#` the edge, `x` not ours, `o` not theirs, `?` anything.
const PATTERNS: &[[&str; 3]] = &[
    // hane: reach round the head of their stone, with ours behind
    ["XO?", "...", "???"],
    ["XO.", ".?.", "???"],
    // hane under a stone that has ours on both sides
    ["XOX", "...", "???"],
    // cut: between two of their stones that touch only at a corner, with ours beside
    ["XO?", "O.?", "?x?"],
    ["XO?", "O.x", "?x?"],
    // the second cut: through a diagonal, our stones on either side
    ["?X?", "O.O", "xxx"],
    // on the edge: block their crawl along the first line
    ["XO?", "X..", "###"],
    ["?X?", "O.?", "###"],
    ["?OX", "o.?", "###"],
];

/// The neighbours' order in a window's index, from the top left.
fn window_points(b: &Board, p: u16) -> [u16; 8] {
    let w = b.width() as u16;
    [
        p - w - 1,
        p - w,
        p - w + 1,
        p - 1,
        p + 1,
        p + w - 1,
        p + w,
        p + w + 1,
    ]
}

/// A table of every 3×3 arrangement round an empty point (four kinds a neighbour, two bits each, for
/// the side to play), true where a pattern matches in any of its eight turns and mirrors.
/// Builds the pattern table now (it is built on first use otherwise): for a toy's `warm`, so the first
/// playout of a frame doesn't pay for it.
pub fn ready() {
    let _ = table();
}

fn table() -> &'static [bool] {
    static T: OnceLock<Vec<bool>> = OnceLock::new();
    T.get_or_init(|| {
        let mut t = vec![false; 1 << 16];
        for pat in PATTERNS {
            for k in 0..8 {
                let g = turn(pat, k);
                mark(&g, 0, 0, &mut t);
            }
        }
        t
    })
}

/// The pattern's eight neighbours turned by `k` (four rotations, then mirrored).
fn turn(pat: &[&str; 3], k: usize) -> [u8; 8] {
    let cell = |r: usize, c: usize| pat[r].as_bytes()[c];
    let at = |r: i32, c: i32| -> u8 {
        // rotate (r, c) about the middle k times, mirroring past 4
        let (mut r, mut c) = (r - 1, c - 1);
        if k >= 4 {
            c = -c;
        }
        for _ in 0..(k % 4) {
            let t = r;
            r = c;
            c = -t;
        }
        cell((r + 1) as usize, (c + 1) as usize)
    };
    let order = [
        (0, 0),
        (0, 1),
        (0, 2),
        (1, 0),
        (1, 2),
        (2, 0),
        (2, 1),
        (2, 2),
    ];
    let mut out = [b'?'; 8];
    for (i, &(r, c)) in order.iter().enumerate() {
        out[i] = at(r, c);
    }
    out
}

/// Marks every index the pattern's neighbours `g` from `i` on can take.
fn mark(g: &[u8; 8], i: usize, index: usize, t: &mut [bool]) {
    if i == 8 {
        t[index] = true;
        return;
    }
    // 0 empty, 1 ours, 2 theirs, 3 edge
    let kinds: &[usize] = match g[i] {
        b'.' => &[0],
        b'X' => &[1],
        b'O' => &[2],
        b'#' => &[3],
        b'x' => &[0, 2, 3],
        b'o' => &[0, 1, 3],
        _ => &[0, 1, 2, 3],
    };
    for &k in kinds {
        mark(g, i + 1, index | (k << (2 * i)), t);
    }
}

/// Whether the empty point `p` matches a pattern for `color` to play.
pub fn pattern(b: &Board, p: u16, color: Color) -> bool {
    let me = color.cell();
    let mut index = 0usize;
    for (i, q) in window_points(b, p).iter().enumerate() {
        let k = match b.get(*q) {
            EMPTY => 0,
            EDGE => 3,
            c if c == me => 1,
            _ => 2,
        };
        index |= k << (2 * i);
    }
    table()[index]
}

/// A move that would leave the mover's own new chain in atari (and isn't a capture): played only when
/// nothing else is left.
pub fn self_atari(b: &Board, p: u16, color: Color) -> bool {
    let me = color.cell();
    let mut libs = 0u32;
    let mut first = 0u16;
    for q in b.around(p) {
        match b.get(q) {
            EMPTY => {
                if libs == 0 {
                    first = q;
                    libs = 1;
                } else if q != first {
                    return false;
                }
            }
            EDGE => {}
            c if c == me => {
                if b.atari_at(q).is_none() {
                    return false;
                }
            }
            _ => {
                if b.atari_at(q) == Some(p) {
                    return false;
                }
            }
        }
    }
    true
}

/// The candidates rule 1 finds (saving our chains the last move put in atari), into `out`.
fn saves(b: &Board, last: u16, color: Color, out: &mut Vec<u16>) {
    let me = color.cell();
    for q in b.around(last) {
        if b.get(q) != me {
            continue;
        }
        let Some(lib) = b.atari_at(q) else { continue };
        // take a stone of a chain next to ours that is itself in atari
        if b.chain_len(q) <= 6 {
            for s in b.chain_stones(q) {
                for r in b.around(s) {
                    let c = b.get(r);
                    if c != me && (c == BLACK || c == WHITE) {
                        if let Some(l) = b.atari_at(r) {
                            if !out.contains(&l) {
                                out.push(l);
                            }
                        }
                    }
                }
            }
        }
        // or run out at the liberty, if it gives two or more
        let mut room = 0;
        for r in b.around(lib) {
            match b.get(r) {
                EMPTY => room += 1,
                c if c == me && b.chain(r) != b.chain(q) && b.atari_at(r).is_none() => room += 2,
                _ => {}
            }
        }
        if room >= 2 && !out.contains(&lib) {
            out.push(lib);
        }
    }
}

/// The candidates rule 3 finds: the opponent's chains by the last move that are in atari.
fn captures(b: &Board, last: u16, color: Color, out: &mut Vec<u16>) {
    let them = color.other().cell();
    let mut look = [last; 5];
    look[1..].copy_from_slice(&b.around(last));
    for q in look {
        if b.get(q) == them {
            if let Some(l) = b.atari_at(q) {
                if !out.contains(&l) {
                    out.push(l);
                }
            }
        }
    }
}

/// One move for `color` by the four rules, or None to pass (no move is left but filling our eyes).
pub fn choose(b: &Board, color: Color, rng: &mut Rng, work: &mut Vec<u16>) -> Option<u16> {
    if let Some(last) = b.last {
        work.clear();
        saves(b, last, color, work);
        if let Some(p) = pick(b, color, rng, work) {
            return Some(p);
        }
        work.clear();
        let w = b.width() as u16;
        for q in [
            last - w - 1,
            last - w,
            last - w + 1,
            last - 1,
            last + 1,
            last + w - 1,
            last + w,
            last + w + 1,
        ] {
            if b.get(q) == EMPTY && pattern(b, q, color) {
                work.push(q);
            }
        }
        if let Some(p) = pick(b, color, rng, work) {
            return Some(p);
        }
        work.clear();
        captures(b, last, color, work);
        if let Some(p) = pick(b, color, rng, work) {
            return Some(p);
        }
    }
    random(b, color, rng)
}

/// A random one of `cands` that is legal and not a self-atari, removing the ones that aren't.
fn pick(b: &Board, color: Color, rng: &mut Rng, cands: &mut Vec<u16>) -> Option<u16> {
    while !cands.is_empty() {
        let i = rng.below(cands.len());
        let p = cands.swap_remove(i);
        if b.legal(p, color).is_ok() && !self_atari(b, p, color) {
            return Some(p);
        }
    }
    None
}

/// A random legal move not in our own eye, nor a self-atari of more than one stone if any other is left.
fn random(b: &Board, color: Color, rng: &mut Rng) -> Option<u16> {
    let e = b.empties();
    let n = e.len();
    if n == 0 {
        return None;
    }
    let start = rng.below(n);
    let mut fallback = None;
    for k in 0..n {
        let p = e[(start + k) % n];
        if b.is_eye(p, color) || b.legal(p, color).is_err() {
            continue;
        }
        if self_atari(b, p, color) {
            fallback.get_or_insert(p);
            continue;
        }
        return Some(p);
    }
    fallback
}

/// Plays `b` out to the end with the policy, writing into `first` the ply each point was first played
/// at (and by which colour, in `who`) from `ply` on; returns Black's area count less White's and how many
/// moves it took.
pub fn playout(
    b: &mut Board,
    rng: &mut Rng,
    ply: u16,
    first: &mut [u16; CELLS],
    who: &mut [u8; CELLS],
    work: &mut Vec<u16>,
) -> (i32, u32) {
    let most = 3 * b.size() * b.size() + 20;
    let mut moves = 0u32;
    b.passes = 0;
    while b.passes < 2 && (moves as usize) < most {
        let c = b.to_play;
        match choose(b, c, rng, work) {
            Some(p) => {
                if who[p as usize] == 0 {
                    who[p as usize] = c.cell();
                    first[p as usize] = ply + moves as u16;
                }
                b.play_with(p, c, &mut |_| {});
            }
            None => b.pass(),
        }
        moves += 1;
    }
    (crate::game::score::area_quick(b), moves)
}
