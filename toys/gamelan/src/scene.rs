//! What is painted: each player's instrument, upright for them, at their edge of the pane; the wheel of the
//! gongan in the middle where they meet; the night behind, in rays. Every function lays its marks in the
//! glass painter's order (`pane.rs`): outlines and highlights first, the flat colours behind them, the
//! lightest step of a gradation before the darker ones round it, and what stands behind laid after what
//! stands in front.
//!
//! The look is gambar kaca's (SOURCES.md): black outline, flat enamel colours stacked one after another,
//! gradations in steps ("nyungging"), the vermilion and gold of a gamelan's carved frames, and the rays
//! ("sorot") of Javanese carving round what is about to be struck.

use crate::pane::Brush;
use std::f32::consts::{PI, TAU};

pub const INK: [f32; 3] = [0.05, 0.035, 0.03];
pub const GOLD: [[f32; 3]; 4] = [
    [0.99, 0.88, 0.5],
    [0.94, 0.73, 0.28],
    [0.8, 0.55, 0.17],
    [0.58, 0.36, 0.11],
];
pub const RED: [[f32; 3]; 3] = [[0.94, 0.38, 0.24], [0.79, 0.17, 0.11], [0.55, 0.08, 0.07]];
pub const GREEN: [[f32; 3]; 3] = [[0.56, 0.77, 0.46], [0.24, 0.55, 0.36], [0.1, 0.32, 0.23]];
pub const BRONZE: [[f32; 3]; 4] = [
    [0.99, 0.85, 0.58],
    [0.87, 0.64, 0.33],
    [0.69, 0.45, 0.2],
    [0.46, 0.28, 0.11],
];
pub const NIGHT: [[f32; 3]; 4] = [
    [0.19, 0.24, 0.48],
    [0.12, 0.15, 0.35],
    [0.07, 0.09, 0.23],
    [0.04, 0.05, 0.14],
];
pub const WOOD: [[f32; 3]; 3] = [[0.62, 0.38, 0.2], [0.45, 0.25, 0.12], [0.3, 0.16, 0.08]];
pub const WHITE: [f32; 3] = [0.97, 0.95, 0.86];
pub const PINK: [[f32; 3]; 3] = [[0.99, 0.82, 0.8], [0.95, 0.58, 0.6], [0.78, 0.32, 0.4]];
pub const SKIN: [f32; 3] = [0.75, 0.52, 0.36];

/// Each seat's colour, in `cycle::PARTS`' order (the saron, the kendhang, the gongs, the kenong): its musician's coat in the dark
/// step, its cues, its rings and its player's finger marks in the light one, and its stations on the wheel.
pub const SEAT: [[f32; 3]; 4] = [
    [0.42, 0.84, 1.0],
    [1.0, 0.7, 0.24],
    [1.0, 0.42, 0.32],
    [0.52, 0.88, 0.5],
];
pub const COAT: [[f32; 3]; 4] = [
    [0.13, 0.19, 0.46],
    [0.5, 0.29, 0.05],
    [0.48, 0.09, 0.09],
    [0.08, 0.34, 0.2],
];
/// What the toy's own seats' cues and rings are painted in: a quiet grey, no seat's colour.
pub const QUIET: [f32; 3] = [0.4, 0.39, 0.44];

/// A colour a step darker (the inner step of a gradation behind it).
pub fn darker(c: [f32; 3]) -> [f32; 3] {
    [c[0] * 0.66, c[1] * 0.66, c[2] * 0.66]
}

/// How a seat's instrument is painted this frame: in its seat's colour (`col`) where a person plays it, in
/// the quiet blue where the toy does; `toy` the toy is playing it (its musician's hands on the beaters);
/// `nod` how far the musicians' heads are bowed on the beat (0 to 1, deeper on the gong); `glance` where their
/// eyes go across (-1 left to 1 right, their player's left and right: toward the drum when it calls).
#[derive(Clone, Copy, Debug)]
pub struct Look {
    pub col: [f32; 3],
    pub coat: [f32; 3],
    pub toy: bool,
    pub nod: f32,
    pub glance: f32,
}

impl Look {
    /// The colour of this seat's cues and rings: the seat's own where a person plays it; where the toy
    /// does, the quiet grey leaning a little toward the seat's colour, so its cues still read on a phone.
    pub fn ink(&self) -> [f32; 3] {
        if self.toy {
            let k = 0.35;
            [0, 1, 2].map(|i| QUIET[i] + (self.col[i] - QUIET[i]) * k)
        } else {
            self.col
        }
    }
}

/// Whether a cue colour is a toy's seat's (greyed, its rings thinner): the seats' own colours are far from grey.
fn muted(col: [f32; 3]) -> bool {
    let hi = col[0].max(col[1]).max(col[2]);
    let lo = col[0].min(col[1]).min(col[2]);
    hi - lo < 0.3
}

/// What a piece of an instrument is doing: about to be struck (`lit`, 0 to 1 as its moment nears), how long
/// since it was struck (s), and whether that was a dead stroke.
#[derive(Clone, Copy, Debug)]
pub struct Piece {
    pub lit: f32,
    pub since: f32,
    pub dead: bool,
}

impl Default for Piece {
    fn default() -> Piece {
        Piece {
            lit: 0.0,
            since: 99.0,
            dead: false,
        }
    }
}

impl Piece {
    /// The struck glow: 1 at the stroke, gone in a fifth of a second (never a flash of the screen: a piece
    /// lightens by a step).
    pub fn struck(&self) -> f32 {
        if self.dead {
            0.0
        } else {
            (1.0 - self.since / 0.22).clamp(0.0, 1.0)
        }
    }
}

/// A gradation in steps: discs from the lightest (smallest, laid first) outward to the darkest.
pub fn stepped_disc(b: &mut Brush, c: [f32; 2], r: f32, steps: &[[f32; 3]], lift: usize) {
    let n = steps.len();
    for (i, col) in steps.iter().enumerate() {
        let k = (i + lift).min(n - 1);
        let _ = col;
        b.paint(steps[k]);
        let rr = r * (0.42 + 0.58 * (i + 1) as f32 / n as f32);
        b.disc(
            [
                c[0] - r * 0.12 * (1.0 - (i + 1) as f32 / n as f32),
                c[1] + r * 0.12 * (1.0 - (i + 1) as f32 / n as f32),
            ],
            rr,
        );
    }
}

/// The rays round a piece about to be struck: gold, longer as its moment nears.
pub fn sorot(b: &mut Brush, c: [f32; 2], r: f32, lit: f32, spin: f32, col: [f32; 3]) {
    if lit <= 0.02 {
        return;
    }
    let n = 14;
    let len = r * (0.1 + 0.6 * lit);
    for (step, col) in [(0.0, col), (0.35, darker(col))] {
        b.paint(col);
        for k in 0..n {
            let a = spin + k as f32 / n as f32 * TAU;
            let w = 0.09;
            let r0 = r * 1.02;
            let r1 = r0 + len * (1.0 - step * 0.5);
            let p = |rr: f32, aa: f32| [c[0] + aa.cos() * rr, c[1] + aa.sin() * rr];
            b.poly(&[p(r0, a - w), p(r1, a), p(r0, a + w)]);
        }
        let _ = step;
    }
}

/// The struck body's sound, painted as two rings in steps going out from it.
pub fn sound_rings(b: &mut Brush, c: [f32; 2], r: f32, since: f32, beat: f32, col: [f32; 3]) {
    if since > 1.4 {
        return;
    }
    for k in 0..2 {
        let s = since - k as f32 * 0.18;
        if s < 0.0 {
            continue;
        }
        let rr = r * (1.08 + s * 0.55);
        // the toy's own strokes ring thinner than a player's
        let thin = if muted(col) { 0.5 } else { 1.0 };
        let w = r * 0.07 * thin * (1.0 - s / 1.4).max(0.0);
        if w < 0.3 {
            continue;
        }
        // the ombak: the ring swells and thins with the beat
        let wob = 1.0 + 0.45 * (since * beat * TAU).sin();
        b.paint(if k == 0 { col } else { darker(col) });
        b.ring(c, rr, w * wob);
    }
}

/// What a stroke leaves: the sound's rings going out if it rang; if it was dead, the cue's rays bent and
/// drooping in the seat's colour (the stroke that went wrong), short and gone in under a second.
pub fn answer(b: &mut Brush, c: [f32; 2], r: f32, p: &Piece, beat: f32, col: [f32; 3]) {
    if !p.dead {
        sound_rings(b, c, r, p.since, beat, col);
        return;
    }
    if p.since >= DEAD {
        return;
    }
    let u = p.since / DEAD;
    let w = 3.2 * (1.0 - u) + 1.4;
    let n = 6;
    for (wide, paint) in [(0.0, col), (2.6, INK)] {
        b.paint(paint);
        for k in 0..n {
            let a = PI * 0.1 + k as f32 / n as f32 * TAU;
            let q = |rr: f32, aa: f32| [c[0] + aa.cos() * rr, c[1] + aa.sin() * rr];
            // out from the rim, then broken off sideways and sagging (y is away from the player)
            let r0 = r * 0.92;
            let r1 = r * (1.12 + 0.06 * u);
            let mid = q(r1, a);
            let end = [
                mid[0] + (a + 1.3).cos() * r * 0.12,
                mid[1] - r * (0.1 + 0.1 * u),
            ];
            b.line(q(r0, a), mid, w + wide);
            b.line(mid, end, w + wide);
        }
    }
}

/// A dead stroke's smudge on the struck body, laid before it: a dark blot in uneven lobes, edged in the
/// seat's colour (the beater landing on a body still held, the sound smothered).
pub fn smudge(b: &mut Brush, c: [f32; 2], r: f32, p: &Piece, col: [f32; 3]) {
    if !p.dead || p.since >= DEAD {
        return;
    }
    let k = r * (1.0 - 0.35 * p.since / DEAD);
    let lobes = [
        (0.0, 0.0, 0.5),
        (0.36, 0.14, 0.3),
        (-0.32, 0.2, 0.28),
        (0.1, -0.36, 0.27),
        (-0.24, -0.26, 0.22),
    ];
    for (paint, grow) in [(INK, 1.0), (col, 1.22)] {
        b.paint(paint);
        for (dx, dy, m) in lobes {
            b.disc([c[0] + dx * k, c[1] + dy * k], m * k * grow);
        }
    }
}

/// How long a dead stroke's mark stays (s).
pub const DEAD: f32 = 0.85;

/// The wheel of the gongan, in the middle where the players meet: sixteen stations round its rim (the
/// kethuk's gold seeds, the kenong's green, the kempul's red, the gong's bronze at the top), the hand
/// going round with the beat, jasmine for each passage the table has held, and a lotus.
pub struct Wheel<'a> {
    pub c: [f32; 2],
    pub r: f32,
    /// how far round the gongan (0 to 1, the gong at 1)
    pub at: f32,
    /// stations just played well (0 to 1 each)
    pub bloom: &'a [f32; 16],
    /// passages held (0 to 3)
    pub held: u32,
    /// the irama: 1 lancar, 2 tanggung (the hand's tail doubles)
    pub density: u32,
    pub lotus_open: f32,
    /// the seats the toy is playing (their stations painted quieter)
    pub toy: [bool; 4],
    /// dead strokes lately: where round the gongan each landed (0 to 1), how long ago (s), whose seat
    pub misses: &'a [(f32, f32, usize); 4],
}

/// How long a dead stroke's mark stays on the wheel (s).
const MISS: f32 = 1.3;

fn station_angle(k: usize) -> f32 {
    // beat k (1 to 16) round from the top, clockwise on the screen (y down): the gong (16) at the top
    -PI * 0.5 + (k as f32 / 16.0) * TAU
}

/// The wheel's marks of dead strokes: a crooked tick in its seat's colour across the rim where each landed,
/// between the stations, so the stroke is seen off the beat.
fn miss_ticks(b: &mut Brush, c: [f32; 2], r: f32, misses: &[(f32, f32, usize); 4]) {
    let p = |a: f32, rr: f32| [c[0] + a.cos() * rr, c[1] + a.sin() * rr];
    for &(at, since, seat) in misses {
        if since >= MISS {
            continue;
        }
        let a = station_angle(0) + at * TAU;
        let wd = 4.0 * (1.0 - since / MISS) + 1.2;
        let pts = [
            p(a, r * 0.66),
            p(a + 0.07, r * 0.8),
            p(a - 0.05, r * 0.92),
            p(a + 0.03, r * 1.06),
        ];
        for (paint, wide) in [(SEAT[seat.min(3)], 0.0), (INK, 2.8)] {
            b.paint(paint);
            for k in 0..3 {
                b.line(pts[k], pts[k + 1], wd + wide);
            }
        }
    }
}

pub fn wheel(b: &mut Brush, w: &Wheel) {
    let c = w.c;
    let r = w.r;
    let p = |a: f32, rr: f32| [c[0] + a.cos() * rr, c[1] + a.sin() * rr];
    miss_ticks(b, c, r, w.misses);
    // the hand: from the middle to the beat now
    let a = station_angle(0) + w.at * TAU;
    b.paint(INK);
    b.disc(c, r * 0.07);
    b.paint(GOLD[0]);
    b.line(c, p(a, r * 0.76), 2.6);
    b.paint(INK);
    b.line(c, p(a, r * 0.78), 5.0);
    if w.density > 1 {
        b.paint(GOLD[0]);
        b.disc(p(a - 0.2, r * 0.72), r * 0.035);
    }
    // the stations
    for k in 1..=16usize {
        let pos = p(station_angle(k), r * 0.86);
        let bl = w.bloom[k - 1];
        // each station in the colour of the seat that strikes it: the gong and the kempul the gongs' seat,
        // the kenong and the kethuk the kenong's (the wela, beat 2, no one's)
        let (seat, size): (Option<usize>, f32) = match k {
            16 => (Some(2), 0.11),
            4 | 8 | 12 => (Some(3), 0.075),
            6 | 10 | 14 => (Some(2), 0.07),
            _ if k % 2 == 1 => (Some(3), 0.045),
            _ => (None, 0.03),
        };
        let col = match seat {
            Some(i) if w.toy[i] => darker(SEAT[i]),
            Some(i) => SEAT[i],
            None => NIGHT[0],
        };
        if bl > 0.05 {
            // a jasmine flower opens on a station played well
            b.paint(GOLD[0]);
            b.disc(pos, r * 0.025);
            b.paint(WHITE);
            for j in 0..5 {
                let aa = j as f32 / 5.0 * TAU;
                b.disc(
                    [
                        pos[0] + aa.cos() * r * 0.045 * bl,
                        pos[1] + aa.sin() * r * 0.045 * bl,
                    ],
                    r * 0.035 * bl,
                );
            }
        }
        b.paint(col);
        b.disc(pos, r * size);
        b.paint(INK);
        b.disc(pos, r * (size + 0.018));
    }
    // the lotus: eight petals, opening with the passages held
    let open = 0.45 + 0.55 * w.lotus_open;
    for (ring, cols) in [(0usize, &PINK[0]), (1, &PINK[1])] {
        b.paint(INK);
        let rr = r * (0.46 + 0.16 * ring as f32) * open;
        for j in 0..8 {
            let aa = (j as f32 + 0.5 * ring as f32) / 8.0 * TAU;
            b.outline_turned(p(aa, rr * 0.55), rr * 0.5, rr * 0.22, 1.4, aa);
        }
        b.paint(*cols);
        for j in 0..8 {
            let aa = (j as f32 + 0.5 * ring as f32) / 8.0 * TAU;
            let q = p(aa, rr * 0.55);
            b.ellipse(q, rr * 0.5, rr * 0.22, aa);
        }
    }
    // the garland: a third of the rim's jasmine for each passage held
    for k in 0..48usize {
        let third = k / 16;
        if (third as u32) >= w.held {
            continue;
        }
        let aa = station_angle(0) + (k as f32 + 0.5) / 48.0 * TAU;
        let q = p(aa, r * 1.02);
        b.paint(WHITE);
        b.disc(q, r * 0.03);
        b.paint(GREEN[2]);
        b.disc(q, r * 0.045);
    }
    // the rim and the face
    b.paint(INK);
    b.ring(c, r * 0.95, 2.0);
    b.paint(GOLD[2]);
    b.ring(c, r * 0.95, r * 0.03);
    b.paint(INK);
    b.ring(c, r, 2.4);
    for (i, col) in [NIGHT[0], NIGHT[1]].iter().enumerate() {
        b.paint(*col);
        b.disc(c, r * (0.7 + 0.3 * i as f32));
    }
}

/// The jasmine buds along a player's edge: the table's passages held (tally marks, in the picture).
pub fn bud(b: &mut Brush, q: [f32; 2], won: bool) {
    b.paint(if won { WHITE } else { NIGHT[0] });
    b.disc(q, 3.8);
    b.paint(INK);
    b.disc(q, 5.2);
}

/// The night behind everything: rays from the middle in alternating blues (laid last of all), and the
/// pane's painted border.
pub fn night(b: &mut Brush, size: [f32; 2], c: [f32; 2], border: f32) {
    let [w, h] = size;
    // the border: a black line, a gold band, a red band
    b.paint(INK);
    b.frame_rect(border, border, w - border * 2.0, h - border * 2.0, 2.0);
    b.paint(GOLD[2]);
    b.frame_rect(
        border * 0.55,
        border * 0.55,
        w - border * 1.1,
        h - border * 1.1,
        border * 0.4,
    );
    b.paint(RED[2]);
    b.rect(0.0, 0.0, w, border * 0.4);
    b.rect(0.0, h - border * 0.4, w, border * 0.4);
    b.rect(0.0, 0.0, border * 0.4, h);
    b.rect(w - border * 0.4, 0.0, border * 0.4, h);
    // the rays
    let n = 36;
    let far = w.hypot(h);
    for k in 0..n {
        if k % 2 == 0 {
            continue;
        }
        let a0 = k as f32 / n as f32 * TAU;
        let a1 = (k + 1) as f32 / n as f32 * TAU;
        b.paint(NIGHT[2]);
        b.poly(&[
            c,
            [c[0] + a0.cos() * far, c[1] + a0.sin() * far],
            [c[0] + a1.cos() * far, c[1] + a1.sin() * far],
        ]);
    }
    b.paint(NIGHT[3]);
    b.rect(0.0, 0.0, w, h);
}

/// Where a finger came down, in its seat's colour: the fingertip's dot, and a ring opening from it if the
/// stroke rang, closing on it if it was dead; gone in about half a second.
pub fn finger(b: &mut Brush, q: [f32; 2], since: f32, dead: bool, col: [f32; 3]) {
    if since > 0.55 {
        return;
    }
    let u = since / 0.55;
    let r = if dead {
        30.0 - 18.0 * u
    } else {
        12.0 + 34.0 * u
    };
    let w = 5.5 * (1.0 - u) + 1.0;
    if since < 0.18 {
        b.paint(col);
        b.disc(q, 7.0);
        b.paint(INK);
        b.disc(q, 9.0);
    }
    b.paint(col);
    b.ring(q, r, w);
    b.paint(INK);
    b.ring(q, r, w + 2.4);
}

/// A musician sitting cross-legged on the far side of an instrument, facing its player: a blangkon (the
/// headcloth, its bun at the back, as Yogyakarta ties it), a dark jacket and a batik cloth. `base` is the
/// middle of the lap, `s` the figure's size (points from lap to crown), `hands` where each hand is (the
/// beaters, whoever plays the seat), and `look` its coat, its nod and its glance.
pub fn musician(b: &mut Brush, base: [f32; 2], s: f32, hands: [[f32; 2]; 2], look: &Look) {
    let [x, y] = base;
    let coat = look.coat;
    // the head bows a little on each beat, keeping time
    let head = [x, y + s * (0.78 - 0.07 * look.nod)];
    let hr = s * 0.13;
    face(b, x, head, hr, look.glance);
    // the arms, in front of the body: shoulder to hand, the hands
    let sh = shoulders(base, s);
    for k in 0..2 {
        b.paint(SKIN);
        b.disc(hands[k], s * 0.045);
        b.paint(INK);
        b.disc(hands[k], s * 0.045 + 1.4);
    }
    for k in 0..2 {
        b.paint(coat);
        b.line(sh[k], hands[k], s * 0.075);
        b.paint(INK);
        b.line(sh[k], hands[k], s * 0.075 + 2.6);
    }
    // the jacket's buttons and its edge, the jacket
    b.paint(GOLD[0]);
    for k in 0..3 {
        b.disc([x + s * 0.03, y + s * (0.5 - 0.09 * k as f32)], s * 0.016);
    }
    b.paint(INK);
    b.line([x, y + s * 0.6], [x + s * 0.04, y + s * 0.16], 1.5);
    b.paint(coat);
    b.poly(&[
        [x - s * 0.2, y + s * 0.6],
        [x + s * 0.2, y + s * 0.6],
        [x + s * 0.26, y + s * 0.14],
        [x - s * 0.26, y + s * 0.14],
    ]);
    b.paint(INK);
    b.poly(&[
        [x - s * 0.22, y + s * 0.63],
        [x + s * 0.22, y + s * 0.63],
        [x + s * 0.285, y + s * 0.12],
        [x - s * 0.285, y + s * 0.12],
    ]);
    // the batik cloth over the crossed legs: its pattern in brown steps (sogan)
    for k in 0..4 {
        let cx = x + s * (-0.27 + 0.18 * k as f32);
        b.paint(GOLD[2]);
        b.disc([cx, y + s * 0.03], s * 0.03);
        b.paint(WOOD[2]);
        b.ring([cx, y + s * 0.03], s * 0.06, s * 0.02);
    }
    b.paint(INK);
    b.outline([x, y + s * 0.04], s * 0.38, s * 0.12, 2.0);
    b.paint([0.66, 0.48, 0.3]);
    b.ellipse([x, y + s * 0.04], s * 0.38, s * 0.12, 0.0);
}

/// Where a hand reaching from `from` toward `to` gets to, no farther than `reach`.
pub fn reach(from: [f32; 2], to: [f32; 2], reach: f32) -> [f32; 2] {
    let d = [to[0] - from[0], to[1] - from[1]];
    let l = d[0].hypot(d[1]);
    if l <= reach || l < 1e-3 {
        to
    } else {
        [from[0] + d[0] / l * reach, from[1] + d[1] / l * reach]
    }
}

/// A musician's shoulders, for `reach`: left and right.
pub fn shoulders(base: [f32; 2], s: f32) -> [[f32; 2]; 2] {
    [
        [base[0] - s * 0.17, base[1] + s * 0.56],
        [base[0] + s * 0.17, base[1] + s * 0.56],
    ]
}

/// A short beater in a musician's hand, pointing at `to`: its handle and its padded head.
pub fn beater(b: &mut Brush, hand: [f32; 2], to: [f32; 2], len: f32) {
    let d = [to[0] - hand[0], to[1] - hand[1]];
    let l = d[0].hypot(d[1]).max(1e-3);
    let tip = [hand[0] + d[0] / l * len, hand[1] + d[1] / l * len];
    b.paint(WOOD[0]);
    b.disc(tip, len * 0.2);
    b.paint(INK);
    b.disc(tip, len * 0.2 + 1.6);
    b.paint(WOOD[1]);
    b.line(hand, tip, 2.4);
    b.paint(INK);
    b.line(hand, tip, 4.6);
}

/// A musician's head: the face's marks, the blangkon, the face and neck.
fn face(b: &mut Brush, x: f32, head: [f32; 2], hr: f32, glance: f32) {
    // the face's marks first: eyes (looking across with `glance`), brows, moustache
    b.paint(INK);
    for side in [-1.0f32, 1.0] {
        b.ellipse(
            [
                x + side * hr * 0.38 + glance * hr * 0.1,
                head[1] + hr * 0.05,
            ],
            hr * 0.13,
            hr * 0.08,
            0.0,
        );
        b.line(
            [x + side * hr * 0.18, head[1] + hr * 0.26],
            [x + side * hr * 0.6, head[1] + hr * 0.2],
            1.1,
        );
        b.line(
            [x + side * hr * 0.05, head[1] - hr * 0.4],
            [x + side * hr * 0.42, head[1] - hr * 0.48],
            1.4,
        );
    }
    b.paint(WHITE);
    for side in [-1.0f32, 1.0] {
        b.ellipse(
            [x + side * hr * 0.38, head[1] + hr * 0.05],
            hr * 0.22,
            hr * 0.12,
            0.0,
        );
    }
    // the blangkon: its batik dots, its gold edge, the cloth
    b.paint(GOLD[1]);
    for k in 0..5 {
        let a = PI * (0.2 + 0.15 * k as f32);
        b.disc(
            [
                x + a.cos() * hr * 0.75,
                head[1] + hr * 0.35 + a.sin() * hr * 0.55,
            ],
            hr * 0.07,
        );
    }
    b.paint(GOLD[0]);
    b.arc(
        [x, head[1] + hr * 0.2],
        hr * 0.98,
        hr * 1.1,
        PI * 0.02,
        PI * 0.98,
    );
    b.paint(INK);
    b.outline([x, head[1]], hr, hr * 1.08, 1.8);
    b.paint([0.22, 0.14, 0.1]);
    b.arc([x, head[1] + hr * 0.2], 0.0, hr * 1.05, 0.0, PI);
    b.disc([x, head[1] + hr * 1.2], hr * 0.32);
    b.paint(SKIN);
    b.ellipse(head, hr, hr * 1.08, 0.0);
    b.rect(x - hr * 0.35, head[1] - hr * 1.5, hr * 0.7, hr * 0.6);
}
