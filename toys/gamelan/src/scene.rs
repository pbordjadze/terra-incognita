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
pub fn sorot(b: &mut Brush, c: [f32; 2], r: f32, lit: f32, spin: f32) {
    if lit <= 0.02 {
        return;
    }
    let n = 14;
    let len = r * (0.18 + 0.55 * lit);
    for (step, col) in [(0.0, GOLD[0]), (0.35, GOLD[1])] {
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
pub fn sound_rings(b: &mut Brush, c: [f32; 2], r: f32, since: f32, beat: f32) {
    if since > 1.4 {
        return;
    }
    for k in 0..2 {
        let s = since - k as f32 * 0.18;
        if s < 0.0 {
            continue;
        }
        let rr = r * (1.08 + s * 0.55);
        let w = r * 0.07 * (1.0 - s / 1.4).max(0.0);
        if w < 0.3 {
            continue;
        }
        // the ombak: the ring swells and thins with the beat
        let wob = 1.0 + 0.45 * (since * beat * TAU).sin();
        b.paint(GOLD[1 + k]);
        b.ring(c, rr, w * wob);
    }
}

/// What a stroke leaves: the sound's rings if it rang, a dull grey ring, quickly gone, if it was dead.
pub fn answer(b: &mut Brush, c: [f32; 2], r: f32, p: &Piece, beat: f32) {
    if p.dead {
        if p.since < 0.35 {
            let u = p.since / 0.35;
            b.paint([0.42, 0.4, 0.44]);
            b.ring(c, r * (1.05 + 0.35 * u), r * 0.09 * (1.0 - u) + 0.6);
        }
    } else {
        sound_rings(b, c, r, p.since, beat);
    }
}

/// A key of the saron: a bronze bar seen from above, its two pins, struck lighter.
fn key(b: &mut Brush, x: f32, y: f32, w: f32, h: f32, p: &Piece) {
    let lift = if p.struck() > 0.3 { 0 } else { 1 };
    // the pins (laid first: they're on top of the bar)
    b.paint(INK);
    b.disc([x + w * 0.5, y + h * 0.14], w * 0.08);
    b.disc([x + w * 0.5, y + h * 0.86], w * 0.08);
    b.paint(GOLD[0]);
    b.disc([x + w * 0.5, y + h * 0.14], w * 0.13);
    b.disc([x + w * 0.5, y + h * 0.86], w * 0.13);
    // a key still ringing: short strokes of gold either side, fading as it dies away
    if !p.dead && p.since < 2.4 {
        let u = 1.0 - p.since / 2.4;
        b.paint(GOLD[0]);
        for side in [-1.0f32, 1.0] {
            let cx = x + w * 0.5 + side * w * 0.72;
            b.line(
                [cx, y + h * 0.35],
                [cx + side * w * 0.1, y + h * 0.65],
                1.2 + 1.8 * u,
            );
        }
    }
    // a dead stroke leaves a dull mark a moment
    if p.dead && p.since < 0.5 {
        b.paint(BRONZE[3]);
        b.ellipse([x + w * 0.5, y + h * 0.5], w * 0.22, h * 0.12, 0.0);
    }
    // outline, then the gradation's steps from the middle out (the bar's camber)
    b.paint(INK);
    b.frame_rect(x, y, w, h, 1.6);
    let steps = [BRONZE[0], BRONZE[1], BRONZE[2]];
    for (i, _) in steps.iter().enumerate() {
        b.paint(steps[(i + lift).min(2)]);
        let inset = w * 0.28 * (1.0 - (i + 1) as f32 / 3.0);
        b.rect(x + inset, y, w - inset * 2.0, h);
    }
}

/// The saron: seven keys over its carved trough, the mallet over the key it strikes.
pub fn saron(b: &mut Brush, size: [f32; 2], keys: &[Piece; 7], mallet: (usize, f32)) {
    let [w, d] = size;
    let left = w * 0.08;
    let span = w * 0.84;
    let kw = span / 7.0;
    let top = d * 0.86;
    // the mallet: its head and handle, raised before a stroke
    let (mk, lift) = mallet;
    let mx = left + kw * (mk as f32 + 0.5);
    let my = d * 0.5 + lift * d * 0.16;
    let head = [mx, my + d * 0.03];
    b.paint(WOOD[0]);
    b.ellipse(head, kw * 0.3, d * 0.038, 0.25);
    b.paint(INK);
    b.ellipse(head, kw * 0.36, d * 0.052, 0.25);
    b.paint(WOOD[1]);
    b.line([mx + kw * 0.2, my], [mx + kw * 1.3, my - d * 0.32], 3.2);
    b.paint(INK);
    b.line([mx + kw * 0.2, my], [mx + kw * 1.3, my - d * 0.32], 5.6);
    // the keys, lower notes longer
    for (i, p) in keys.iter().enumerate() {
        let len = d * (0.42 - 0.025 * i as f32);
        let x = left + kw * i as f32 + kw * 0.08;
        let y = top - len - (d * 0.42 - len) * 0.5;
        let c = [x + kw * 0.42, y + len * 0.5];
        key(b, x, y, kw * 0.84, len, p);
        answer(b, c, len * 0.55, p, 0.0);
        sorot(b, c, kw * 0.55, p.lit, i as f32);
    }
    trough(b, left - w * 0.03, d * 0.12, span + w * 0.06, d * 0.3);
}

/// A carved trough or frame (rancakan): vermilion, gold carving in a band, outlined.
fn trough(b: &mut Brush, x: f32, y: f32, w: f32, h: f32) {
    // the carving: gold curls along the band (circles in steps), laid before the red behind them
    let n = ((w / h) * 2.2) as usize;
    for k in 0..n {
        let cx = x + w * (k as f32 + 0.5) / n as f32;
        let cy = y + h * 0.52;
        b.paint(INK);
        b.ring([cx, cy], h * 0.2, 1.4);
        b.paint(GOLD[0]);
        b.disc([cx - h * 0.05, cy + h * 0.05], h * 0.07);
        b.paint(GOLD[2]);
        b.disc([cx, cy], h * 0.2);
    }
    b.paint(INK);
    b.frame_rect(x, y, w, h, 2.0);
    b.line([x, y + h * 0.18], [x + w, y + h * 0.18], 1.4);
    b.line([x, y + h * 0.86], [x + w, y + h * 0.86], 1.4);
    b.paint(GOLD[1]);
    b.rect(x, y + h * 0.86, w, h * 0.14);
    b.paint(RED[0]);
    b.rect(x, y + h * 0.55, w, h * 0.31);
    b.paint(RED[1]);
    b.rect(x, y + h * 0.18, w, h * 0.37);
    b.paint(RED[2]);
    b.rect(x, y, w, h * 0.18);
    // its feet
    b.paint(INK);
    b.rect(x + w * 0.04, y - h * 0.25, w * 0.06, h * 0.25);
    b.rect(x + w * 0.9, y - h * 0.25, w * 0.06, h * 0.25);
}

/// A bossed gong seen face on: its boss, its face in rings of steps, its rim.
pub fn gong_face(b: &mut Brush, c: [f32; 2], r: f32, p: &Piece, beat: f32) {
    // (beat 0: the halves in tune, no ombak)
    let lift = if p.struck() > 0.3 { 0 } else { 1 };
    // the boss, its highlight first
    b.paint(WHITE);
    b.disc([c[0] - r * 0.07, c[1] + r * 0.07], r * 0.05);
    b.paint(INK);
    b.outline(c, r * 0.22, r * 0.22, 1.8);
    stepped_disc(b, c, r * 0.22, &BRONZE[..3], lift);
    if p.dead && p.since < 0.5 {
        b.paint(BRONZE[3]);
        b.disc([c[0], c[1] - r * 0.4], r * 0.12);
    }
    // the face, a ring of a lighter step, and the rim
    b.paint(INK);
    b.ring(c, r * 0.62, 1.2);
    b.outline(c, r, r, 2.2);
    b.paint(GOLD[0]);
    b.ring(c, r * 0.9, r * 0.04);
    let face = [BRONZE[1 + lift.min(1)], BRONZE[2], BRONZE[3]];
    for (i, col) in face.iter().enumerate() {
        b.paint(*col);
        b.disc(c, r * (0.62 + 0.19 * i as f32));
    }
    answer(b, c, r, p, beat);
}

/// The gong frame (gayor): the gong ageng in the middle, two kempul either side, hung by cords from a
/// carved crossbar on two posts.
pub fn gongs(b: &mut Brush, size: [f32; 2], gong: &Piece, kempul: &[Piece; 2], ombak: bool) {
    let on = if ombak { 1.0 } else { 0.0 };
    let [w, d] = size;
    let bar = d * 0.9;
    let gc = [w * 0.5, d * 0.47];
    let gr = d * 0.34;
    let kc = [[w * 0.2, d * 0.58], [w * 0.8, d * 0.58]];
    let kr = d * 0.15;
    // the cords
    b.paint(INK);
    for c in [gc, kc[0], kc[1]] {
        let r = if c == gc { gr } else { kr };
        b.line(
            [c[0] - r * 0.3, c[1] + r * 0.95],
            [c[0] - r * 0.15, bar],
            1.6,
        );
        b.line(
            [c[0] + r * 0.3, c[1] + r * 0.95],
            [c[0] + r * 0.15, bar],
            1.6,
        );
    }
    gong_face(b, gc, gr, gong, 1.3 * on);
    for (i, p) in kempul.iter().enumerate() {
        gong_face(b, kc[i], kr, p, 2.2 * on);
    }
    sorot(b, gc, gr, gong.lit, 0.0);
    for (i, p) in kempul.iter().enumerate() {
        sorot(b, kc[i], kr, p.lit, 0.4);
    }
    // the crossbar with its curled ends, and the posts
    b.paint(INK);
    b.frame_rect(w * 0.04, bar - d * 0.03, w * 0.92, d * 0.075, 2.0);
    for x in [w * 0.04, w * 0.96] {
        b.ring([x, bar + d * 0.005], d * 0.06, 2.0);
    }
    b.paint(GOLD[1]);
    for x in [w * 0.04, w * 0.96] {
        b.disc([x, bar + d * 0.005], d * 0.06);
    }
    b.paint(GOLD[0]);
    b.rect(w * 0.04, bar + d * 0.02, w * 0.92, d * 0.025);
    b.paint(RED[1]);
    b.rect(w * 0.04, bar - d * 0.03, w * 0.92, d * 0.075);
    for x in [w * 0.06, w * 0.94] {
        b.paint(INK);
        b.frame_rect(x - w * 0.018, d * 0.05, w * 0.036, bar - d * 0.08, 1.8);
        b.paint(RED[2]);
        b.rect(x - w * 0.018, d * 0.05, w * 0.036, bar - d * 0.08);
    }
}

/// A kenong (or the kethuk): a kettle gong sitting on crossed cords in its box, its boss up.
fn kettle(b: &mut Brush, c: [f32; 2], r: f32, p: &Piece, beat: f32) {
    let lift = if p.struck() > 0.3 { 0 } else { 1 };
    // the boss on top, then the shoulder, then the body
    b.paint(WHITE);
    b.disc([c[0] - r * 0.12, c[1] + r * 0.62], r * 0.07);
    b.paint(INK);
    b.outline([c[0], c[1] + r * 0.55], r * 0.3, r * 0.2, 1.6);
    b.paint(BRONZE[lift]);
    b.ellipse([c[0], c[1] + r * 0.55], r * 0.3, r * 0.2, 0.0);
    if p.dead && p.since < 0.5 {
        b.paint(BRONZE[3]);
        b.ellipse([c[0], c[1] + r * 0.28], r * 0.28, r * 0.1, 0.0);
    }
    b.paint(INK);
    b.outline([c[0], c[1] + r * 0.32], r * 0.95, r * 0.36, 2.0);
    b.paint(BRONZE[lift + 1]);
    b.ellipse([c[0], c[1] + r * 0.32], r * 0.95, r * 0.36, 0.0);
    b.paint(INK);
    b.outline(c, r, r * 0.55, 2.0);
    b.paint(BRONZE[2]);
    b.ellipse([c[0], c[1] - r * 0.12], r * 0.8, r * 0.36, 0.0);
    b.paint(BRONZE[3]);
    b.ellipse(c, r, r * 0.55, 0.0);
    answer(b, [c[0], c[1] + r * 0.2], r, p, beat);
}

/// The kenong's frame: five kenong in a row and the small kethuk at the end, in their carved box.
pub fn kenongs(b: &mut Brush, size: [f32; 2], kenong: &[Piece; 5], kethuk: &Piece, ombak: bool) {
    let beat = if ombak { 3.1 } else { 0.0 };
    let [w, d] = size;
    let r = (w * 0.068).min(d * 0.2);
    let y = d * 0.4;
    for (i, p) in kenong.iter().enumerate() {
        let c = [w * (0.13 + 0.135 * i as f32), y];
        sorot(b, [c[0], c[1] + r * 0.3], r * 1.05, p.lit, i as f32);
        kettle(b, c, r, p, beat);
    }
    let kc = [w * 0.86, y - r * 0.25];
    sorot(b, [kc[0], kc[1] + r * 0.2], r * 0.72, kethuk.lit, 2.0);
    kettle(b, kc, r * 0.62, kethuk, 0.0);
    trough(b, w * 0.04, d * 0.06, w * 0.92, y - d * 0.09);
}

/// The kendhang lying on its stand: the big head on the left, the small one on the right, its lacing.
pub fn kendhang(b: &mut Brush, size: [f32; 2], heads: &[Piece; 2]) {
    let [w, d] = size;
    let y = d * 0.36;
    let (x0, x1) = (w * 0.2, w * 0.7);
    let (r0, r1) = (d * 0.24, d * 0.18);
    // the heads, face on (a little turned toward the player)
    for (i, (x, r)) in [(x0, r0), (x1, r1)].into_iter().enumerate() {
        let p = &heads[i];
        let lift = if p.struck() > 0.3 { 0 } else { 1 };
        sorot(b, [x, y], r * 1.05, p.lit, i as f32);
        b.paint(INK);
        b.outline([x, y], r * 0.34, r, 2.0);
        if p.dead && p.since < 0.5 {
            b.paint(WOOD[2]);
            b.ellipse([x, y], r * 0.15, r * 0.4, 0.0);
        }
        b.paint([WHITE, [0.92, 0.84, 0.66], [0.78, 0.68, 0.5]][lift]);
        b.ellipse([x, y], r * 0.2, r * 0.7, 0.0);
        b.paint([0.85, 0.75, 0.56]);
        b.ellipse([x, y], r * 0.34, r, 0.0);
        answer(b, [x, y], r, p, 0.0);
    }
    // the lacing: Vs of hide from head to head
    b.paint(INK);
    let n = 7;
    for k in 0..n {
        let u = k as f32 / (n - 1) as f32 * 2.0 - 1.0;
        b.line(
            [x0, y + u * r0 * 0.9],
            [(x0 + x1) * 0.5, y + u * (r0 + r1) * 0.42],
            1.3,
        );
        b.line(
            [x1, y + u * r1 * 0.9],
            [(x0 + x1) * 0.5, y + u * (r0 + r1) * 0.42],
            1.3,
        );
    }
    b.paint(WHITE);
    for k in 0..n {
        let u = k as f32 / (n - 1) as f32 * 2.0 - 1.0;
        b.line(
            [x0, y + u * r0 * 0.9],
            [(x0 + x1) * 0.5, y + u * (r0 + r1) * 0.42],
            2.8,
        );
    }
    // the barrel: wider toward the big head, in steps of wood
    let body = |b: &mut Brush, s: f32| {
        b.poly(&[
            [x0, y - r0 * s],
            [(x0 + x1) * 0.45, y - (r0 * 1.12) * s],
            [x1, y - r1 * s],
            [x1, y + r1 * s],
            [(x0 + x1) * 0.45, y + (r0 * 1.12) * s],
            [x0, y + r0 * s],
        ]);
    };
    for (i, s) in [0.45, 0.78, 1.0].iter().enumerate() {
        b.paint(WOOD[i]);
        body(b, *s);
    }
    b.paint(INK);
    body(b, 1.06);
    // the stand
    b.paint(RED[1]);
    b.rect(x0 - w * 0.02, d * 0.04, w * 0.03, y - d * 0.06);
    b.rect(x1 - w * 0.01, d * 0.04, w * 0.03, y - d * 0.06);
    b.rect(w * 0.1, d * 0.03, w * 0.72, d * 0.05);
    b.paint(INK);
    b.rect(
        x0 - w * 0.02 - 1.5,
        d * 0.04,
        w * 0.03 + 3.0,
        y - d * 0.06 + 1.5,
    );
    b.rect(
        x1 - w * 0.01 - 1.5,
        d * 0.04,
        w * 0.03 + 3.0,
        y - d * 0.06 + 1.5,
    );
    b.rect(
        w * 0.1 - 1.5,
        d * 0.03 - 1.5,
        w * 0.72 + 3.0,
        d * 0.05 + 3.0,
    );
    // the ketipung, the small drum beside it
    let kx = w * 0.87;
    b.paint(INK);
    b.outline([kx, y * 0.8], d * 0.04, d * 0.1, 1.6);
    b.paint([0.85, 0.75, 0.56]);
    b.ellipse([kx, y * 0.8], d * 0.04, d * 0.1, 0.0);
    b.paint(WOOD[1]);
    b.rect(kx, y * 0.8 - d * 0.1, w * 0.06, d * 0.2);
    b.paint(INK);
    b.rect(
        kx - 1.5,
        y * 0.8 - d * 0.1 - 1.5,
        w * 0.06 + 3.0,
        d * 0.2 + 3.0,
    );
}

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
}

fn station_angle(k: usize) -> f32 {
    // beat k (1 to 16) round from the top, clockwise on the screen (y down): the gong (16) at the top
    -PI * 0.5 + (k as f32 / 16.0) * TAU
}

pub fn wheel(b: &mut Brush, w: &Wheel) {
    let c = w.c;
    let r = w.r;
    let p = |a: f32, rr: f32| [c[0] + a.cos() * rr, c[1] + a.sin() * rr];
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
        let (col, size): ([f32; 3], f32) = match k {
            16 => (BRONZE[1], 0.11),
            4 | 8 | 12 => (GREEN[1], 0.075),
            6 | 10 | 14 => (RED[0], 0.07),
            _ if k % 2 == 1 => (GOLD[1], 0.045),
            _ => (NIGHT[0], 0.03),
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

/// Where a finger came down: a ring of gold opening from it (grey for a dead stroke), gone in half a second.
pub fn finger(b: &mut Brush, q: [f32; 2], since: f32, dead: bool) {
    if since > 0.45 {
        return;
    }
    let u = since / 0.45;
    let r = 10.0 + 34.0 * u;
    let w = 5.0 * (1.0 - u) + 0.8;
    if dead {
        b.paint([0.5, 0.48, 0.52]);
        b.ring(q, r * 0.7, w);
    } else {
        b.paint(GOLD[0]);
        b.ring(q, r, w);
        b.paint(INK);
        b.ring(q, r, w + 2.0);
    }
}
