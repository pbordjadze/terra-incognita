//! The lights beside the board, drawn on card like the chessmen: the toy's candle (three lengths, for
//! its three strengths), three flames swapped under the camera so it flickers, the smoke when one goes
//! out, and a person's lamp.

use crate::cards::{Palette, IVORY};
use crate::pen::*;

const OUT: f32 = 0.022;
const MID: f32 = 0.013;
const FINE: f32 = 0.008;
/// A candle in its dish: a pricket candlestick's dish and a wax candle `len` tall (figure units), the
/// drips down its side, the wick.
fn candle(s: &mut Sheet, p: Palette, len: f32) {
    let top = 0.12 + len;
    let mut wax = vec![[-0.075, 0.1], [0.075, 0.1]];
    for i in 0..=8 {
        let t = i as f32 / 8.0;
        wax.push([0.07 + 0.012 * (t * 9.0).sin(), 0.1 + t * len]);
    }
    wax.push([0.0, top + 0.015]);
    for i in (0..=8).rev() {
        let t = i as f32 / 8.0;
        wax.push([-0.07 - 0.01 * (t * 7.0 + 1.0).sin(), 0.1 + t * len]);
    }
    s.shape(&wax, p.light, p.ink, MID);
    // the drips
    for (x, l) in [(-0.05, 0.12), (0.04, 0.2), (0.0, 0.07)] {
        let y = top - 0.02;
        s.pen(
            &[[x, y], [x + 0.005, y - l * len.min(0.5) * 2.0]],
            &[0.014, 0.02],
            p.card,
            false,
        );
        s.line(
            &[[x + 0.012, y], [x + 0.016, y - l * len.min(0.5) * 2.0]],
            FINE * 0.7,
            p.ink,
        );
    }
    s.line(&[[0.0, top], [0.004, top + 0.04]], MID, p.ink);
    // the dish and its foot
    s.shape(&ellipse([0.0, 0.09], [0.26, 0.04], 30), p.shade, p.ink, OUT);
    s.shape(
        &[[-0.04, 0.0], [0.04, 0.0], [0.03, 0.06], [-0.03, 0.06]],
        p.deep,
        p.ink,
        MID,
    );
    s.shape(
        &ellipse([0.0, 0.015], [0.14, 0.022], 24),
        p.deep,
        p.ink,
        MID,
    );
}

/// A flame cut from card, one of three that are swapped under the camera so it flickers: a tongue of
/// light leaning with `lean`, its inner line, a dark root at the wick.
fn flame(s: &mut Sheet, lean: f32, tall: f32) {
    // round at the root, drawn up to a point: half-width sqrt(s) (1 - s)^1.3, s from root to tip
    let shape = |s: f32| s.sqrt() * (1.0 - s).powf(1.3);
    let peak = shape(0.28);
    let mut f = Vec::new();
    for i in 0..=24 {
        let t = i as f32 / 24.0;
        let y = 0.04 + t * tall;
        f.push([0.1 * shape(t) / peak + lean * t * t, y]);
    }
    for i in (1..24).rev() {
        let t = i as f32 / 24.0;
        let y = 0.04 + t * tall;
        f.push([-0.1 * shape(t) / peak + lean * t * t, y]);
    }
    s.shape(&f, 1.0, 0.1, MID);
    let inner: Vec<P> = f
        .iter()
        .map(|q| [q[0] * 0.45, 0.04 + (q[1] - 0.04) * 0.55])
        .collect();
    s.pen(
        &[inner.clone(), vec![inner[0]]].concat(),
        &[FINE],
        0.35,
        false,
    );
    s.fill(&ellipse([0.0, 0.07], [0.025, 0.04], 12), 0.2, false);
}

/// A wisp of smoke from a candle put out.
fn smoke(s: &mut Sheet) {
    let mut w = Vec::new();
    for i in 0..=40 {
        let t = i as f32 / 40.0;
        w.push([0.06 * (t * 9.0).sin() * t, 0.02 + t * 0.6]);
    }
    s.pen(&w, &[0.035, 0.05, 0.02], 0.55, true);
}

/// An iron pan lamp of the crusie kind (pans of iron or brass that burned fish oil on a wick of twisted
/// cloth; SOURCES.md), on a stand: a person's light, as the toy's is a candle.
fn lamp(s: &mut Sheet, p: Palette) {
    s.shape(
        &ellipse([0.0, 0.015], [0.15, 0.022], 24),
        p.deep,
        p.ink,
        MID,
    );
    s.shape(
        &[[-0.025, 0.02], [0.025, 0.02], [0.02, 0.2], [-0.02, 0.2]],
        p.deep,
        p.ink,
        MID,
    );
    let pan = vec![
        [-0.22, 0.26],
        [-0.18, 0.2],
        [0.1, 0.19],
        [0.24, 0.24],
        [0.3, 0.3],
        [0.12, 0.28],
        [-0.2, 0.3],
    ];
    s.shape(&pan, p.deep, p.ink, OUT);
    s.line(&[[-0.18, 0.27], [0.2, 0.265]], FINE, p.light);
    // its hook and the wick lying in the spout
    s.pen(
        &curve([-0.2, 0.29], [-0.3, 0.45], [-0.18, 0.5], 10),
        &[0.02],
        p.deep,
        true,
    );
    s.line(&[[0.22, 0.27], [0.29, 0.31]], MID, p.ink);
}

/// The other cards on the table: candles of three lengths (0 to 2), three flames (3 to 5), smoke (6),
/// the lamp (7).
pub fn draw_other(i: usize, n: usize) -> (Vec<f32>, Vec<f32>) {
    let mut s = Sheet::new(n, IVORY.card);
    match i {
        0..=2 => candle(&mut s, IVORY, [0.22, 0.46, 0.72][i]),
        7 => lamp(&mut s, IVORY),
        3..=5 => flame(&mut s, [-0.15, 0.0, 0.18][i - 3], [0.3, 0.36, 0.32][i - 3]),
        _ => smoke(&mut s),
    }
    let alpha = s.cut(n as f32 * 0.01);
    (s.tone, alpha)
}
