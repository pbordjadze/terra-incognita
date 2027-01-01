//! The crossing in one panel, hung on two threads in front of the sweep: a strip of cream card in an ink
//! border, as a comic strip's panel (Laverde pictured his shorts as one), with the whole creek in it,
//! bank to bank, a stake for every metre, the lizard's own small card riding along it, the run's trail
//! behind it (yellow where the steps were sweet, white where full, dark where a foot was caught), and the
//! red flag at the furthest yet, the mark to beat, dropped in afresh when a go passes it. It is how far,
//! and how well, at a glance; the creek below is the close shot.

use crate::puppet::Pose;
use crate::run::{Mark, CREEK};
use crate::set::{card, shade, Hand};

const INK: [f32; 3] = [0.14, 0.1, 0.07];
const CREAM: [f32; 3] = [0.99, 0.96, 0.86];
const TOKEN: [f32; 3] = [0.5, 0.42, 0.17];

/// The panel's place on the glass (px): left and right ends of the water, its middle line, and a point.
struct Panel {
    x0: f32,
    x1: f32,
    y: f32,
    u: f32,
}

impl Panel {
    fn x(&self, m: f64) -> f32 {
        self.x0 + (self.x1 - self.x0) * (m / CREEK).clamp(0.0, 1.03) as f32
    }
}

/// The strip, drawn flat on the far plane. `best` and `best_t` are the flag's place and when it moved.
pub fn strip(h: &mut Hand, p: &Pose, marks: &[Mark], best: f64, best_t: f64) {
    let (w, ht) = (h.v.size[0] as f32, h.v.size[1] as f32);
    let u = w / 390.0;
    let y = ht * 0.105;
    let (l, r) = (w * 0.06, w * 0.94);
    // the two threads it hangs on, then the panel: ink, and the cream card inside it
    for x in [l + 34.0 * u, r - 34.0 * u] {
        h.flat([x, -4.0], [x, y - 32.0 * u], 0.9 * u, INK, 1.0);
    }
    h.flat([l + 34.0 * u, y], [r - 34.0 * u, y], 36.0 * u, INK, 1.0);
    h.flat([l + 34.0 * u, y], [r - 34.0 * u, y], 33.0 * u, CREAM, 1.0);
    let pn = Panel {
        x0: l + 40.0 * u,
        x1: r - 40.0 * u,
        y: y + 12.0 * u,
        u,
    };
    // the banks at either end, the far one with its trees, and the water between
    h.flat(
        [l + 16.0 * u, pn.y + 2.0 * u],
        [pn.x0, pn.y + 2.0 * u],
        7.0 * u,
        card::EARTH,
        1.0,
    );
    h.flat(
        [pn.x1, pn.y + 2.0 * u],
        [r - 16.0 * u, pn.y + 2.0 * u],
        7.0 * u,
        card::EARTH,
        1.0,
    );
    for (dx, dy, rr) in [(6.0, -12.0, 8.0), (16.0, -16.0, 9.0), (25.0, -11.0, 7.0)] {
        h.flat(
            [pn.x1 + dx * u, pn.y + dy * u],
            [pn.x1 + dx * u, pn.y + dy * u],
            rr * u,
            card::FAR,
            1.0,
        );
    }
    h.flat([pn.x0, pn.y], [pn.x1, pn.y], 6.0 * u, card::WATER, 1.0);
    // a stake a metre, a taller one at five
    for i in 1..10 {
        let x = pn.x(i as f64);
        let tall = if i == 5 { 7.0 } else { 4.0 };
        h.flat(
            [x, pn.y + 7.0 * u],
            [x, pn.y + (7.0 + tall) * u],
            0.9 * u,
            INK,
            1.0,
        );
    }
    trail(h, &pn, marks);
    flag(h, &pn, best, p.t - best_t);
    token(h, &pn, p);
}

/// The run's trail along the strip's water.
fn trail(h: &mut Hand, pn: &Panel, marks: &[Mark]) {
    let u = pn.u;
    for m in marks {
        let (col, r) = match m.kind {
            2 => (card::SUN, 2.6),
            1 => (card::FOAM, 1.9),
            3 | 4 => (card::DEEP, 2.8),
            _ => (shade(card::SKIN, 0.75), 1.5),
        };
        let x = pn.x(m.x);
        h.flat([x, pn.y], [x, pn.y], 1.3 * r * u, col, 1.0);
    }
}

/// The red flag at the furthest yet; dropped in from above when it moves.
fn flag(h: &mut Hand, pn: &Panel, best: f64, since: f64) {
    if best < 0.2 {
        return;
    }
    let u = pn.u;
    let x = pn.x(best);
    let d = (since / 0.45).clamp(0.0, 1.0) as f32;
    let drop = (1.0 - d) * (1.0 - d) * 40.0 * u;
    let foot = pn.y + 4.0 * u - drop;
    let top = foot - 30.0 * u;
    h.flat([x, foot], [x, top], 1.4 * u, card::STICK, 1.0);
    for j in 0..4 {
        let yy = top + 2.6 * u * j as f32 + 2.0 * u;
        let len = 15.0 * u * (1.0 - j as f32 / 4.5);
        h.flat([x, yy], [x + len, yy + 1.0 * u], 2.4 * u, card::FLAG, 1.0);
    }
}

/// The lizard's own small card on the strip: upright on the water while it runs, under it once sunk,
/// hopping on the far bank once across.
fn token(h: &mut Hand, pn: &Panel, p: &Pose) {
    let u = pn.u * 1.7;
    let x = pn.x(p.x);
    let (dy, lean) = match p.stage {
        2 => (5.0, 0.0),
        3 => (-6.0 * (p.since * 6.0).sin().abs() as f32, 0.5),
        _ => (-1.5 * (p.t * 18.0).sin() as f32, 0.6),
    };
    let base = [x, pn.y - 6.0 * u + dy * u];
    let head = [base[0] + 7.0 * u, base[1] - (3.0 + 7.0 * lean) * u];
    let col = if p.stage == 2 {
        shade(TOKEN, 0.7)
    } else {
        TOKEN
    };
    h.flat(
        base,
        [base[0] - 15.0 * u, base[1] + 2.0 * u],
        1.6 * u,
        col,
        1.0,
    );
    h.flat(base, head, 3.4 * u, col, 1.0);
    h.flat(head, [head[0] + 5.0 * u, head[1]], 2.4 * u, col, 1.0);
    h.flat(
        [head[0] + 1.0 * u, head[1] - 0.8 * u],
        [head[0] + 1.0 * u, head[1] - 0.8 * u],
        1.1 * u,
        card::SUN,
        1.0,
    );
    if p.stage == 2 {
        // the water closed over it: a line of water drawn across the card
        h.flat(
            [x - 10.0 * u, pn.y],
            [x + 14.0 * u, pn.y],
            3.0 * u,
            card::WATER,
            1.0,
        );
    }
}
