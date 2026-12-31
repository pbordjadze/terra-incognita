//! Where a promotion is chosen: a panel holding the piece's two faces, right beside the square it is
//! going to, inside the board. It goes on the chooser's own side of the square (between it and them)
//! first, then level with it to either side, then beyond it; of those it takes the first that covers no
//! piece, and if every one would, the first that fits (the panel lies over the board's pieces for the
//! moment the choice takes, and never over the square itself).

use crate::game::{xy, From};
use crate::layout::{view, Layout};
use crate::table::{Choice, Table};

/// The panel's half size for a square's size.
pub fn half(l: &Layout) -> [f64; 2] {
    [l.sq[0] * 1.2, l.sq[1] * 0.62]
}

/// How far the panel's brass frame reaches past it, points.
pub const FRAME: f64 = 3.5;

/// A piece's half size on the board, points.
pub fn piece_half(l: &Layout) -> [f64; 2] {
    [l.sq[0] * 0.42, l.sq[1] * 0.46]
}

/// The panel's middle and half size, table points (seat 0's view).
pub fn panel(t: &Table, l: &Layout, c: &Choice) -> ([f64; 2], [f64; 2]) {
    let h = half(l);
    // everything in the chooser's own frame: their edge at the bottom (the board is centred, so a
    // reflection keeps it where it is)
    let mine = |p: [f64; 2]| if c.seat == 0 { p } else { l.mirror(p) };
    let cell = |sq: u8| {
        let (x, y) = xy(sq);
        let (vx, vy) = view(t.bottom, x, y);
        mine(l.cell(vx, vy))
    };
    let to = cell(c.plain.to);
    let from = match c.plain.from {
        From::Board(f) => Some(f),
        From::Hand(_) => None,
    };
    let others: Vec<[f64; 2]> = (0..81u8)
        .filter(|&sq| Some(sq) != from && sq != c.plain.to && t.game.pos.at(sq).is_some())
        .map(cell)
        .collect();
    let piece = piece_half(l);
    let (hx, hy) = (h[0] + FRAME, h[1] + FRAME);
    let over = |m: [f64; 2], p: [f64; 2]| {
        (p[0] - m[0]).abs() < hx + piece[0] && (p[1] - m[1]).abs() < hy + piece[1]
    };
    // the board's wood bounds it: the grid and its border
    let (x0, x1) = (
        l.grid[0] - l.border * 0.5,
        l.grid[0] + l.sq[0] * 9.0 + l.border * 0.5,
    );
    let (y0, y1) = (
        l.grid[1] - l.border * 0.5,
        l.grid[1] + l.sq[1] * 9.0 + l.border * 0.5,
    );
    let fit = |m: [f64; 2]| [m[0].clamp(x0 + hx, x1 - hx), m[1].clamp(y0 + hy, y1 - hy)];
    // just clear of the square: toward the chooser, level each side, then beyond
    let (dx, dy) = (hx + piece[0] + 1.0, hy + piece[1] + 1.0);
    let places = [
        [to[0], to[1] + dy],
        [to[0] + dx, to[1]],
        [to[0] - dx, to[1]],
        [to[0], to[1] - dy],
    ];
    let fitting: Vec<[f64; 2]> = places
        .iter()
        .map(|&m| fit(m))
        .filter(|&m| !over(m, to))
        .collect();
    let mid = fitting
        .iter()
        .copied()
        .find(|&m| others.iter().all(|&p| !over(m, p)))
        .or_else(|| fitting.first().copied())
        .unwrap_or(places[0]);
    (mine(mid), h)
}
