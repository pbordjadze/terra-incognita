//! The picture, painted as the lacquer of Marquis Yi's tomb is painted: on a ground of black lacquer
//! (carbon black in lacquer), figures in red lacquer (cinnabar in lacquer) and yellow (pararealgar in
//! gelatin), laid with a brush in strokes. Every filled shape here is laid as the painter laid it, in
//! overlapping strokes of the brush across it, each a little different in its load of colour; outlines
//! and patterns are single strokes that swell and thin. The gloss of the polished ground over it all is
//! `gloss.wgsl`'s.

use crate::bells::{Cast, Rack, COUNT};
use toy_kit::paint::Painter;

/// The palette: cinnabar, a darker cinnabar for shadowed strokes, pararealgar yellow, the black ground's
/// own (for lines painted black over red).
pub const RED: [f32; 4] = [0.62, 0.09, 0.05, 1.0];
pub const DEEP: [f32; 4] = [0.40, 0.05, 0.03, 1.0];
pub const YELLOW: [f32; 4] = [0.80, 0.56, 0.16, 1.0];
pub const BLACK: [f32; 4] = [0.025, 0.018, 0.014, 1.0];

/// A bell's state in the picture: how hard it rings (0..1, by its sound's decay), and its last strike.
#[derive(Clone, Copy, Debug, Default)]
pub struct Ring {
    pub energy: f32,
    pub t60: f32,
    pub at: f64,
    pub x: f32,
    /// how strongly the round wants this bell now (0..1, rising to 1 on its beat): it glows gold
    pub want: f32,
    /// a miss on this bell (0..1): its bronze goes dull, and above a half it shudders
    pub dull: f32,
    /// this frame's shudder across (points), and the answer whose miss last dulled it
    pub shake: f64,
    pub dulled: f64,
}

/// A cloud scroll drawn out of a struck point: the sound, painted as the Chu painters drew air.
#[derive(Clone, Copy, Debug)]
pub struct Curl {
    pub p: [f64; 2],
    pub born: f64,
    pub dir: f64,
    pub size: f64,
    pub yellow: bool,
}

/// A mallet seen striking (a painted player's or a finger's).
#[derive(Clone, Copy, Debug)]
pub struct Mallet {
    pub p: [f64; 2],
    pub born: f64,
    pub pole: bool,
    pub from_left: bool,
}

/// How the round took a finger's strike.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Landing {
    /// a note of the answer, struck right
    Hit,
    /// the wrong bell or point in the answer's bar
    Wrong,
    /// free play, outside any answer
    Free,
}

/// Where a finger's strike landed: a burst of strokes from the point, brighter than any painted player's.
#[derive(Clone, Copy, Debug)]
pub struct Spark {
    pub p: [f64; 2],
    pub born: f64,
    pub landing: Landing,
}

/// A point of the answer still to strike: where, how strong its mark, whether struck right or wrong (or
/// let pass), and while its beat comes, how far the closing ring has to go (1 a beat away, 0 now; below
/// zero, not closing).
#[derive(Clone, Copy, Debug)]
pub struct Hint {
    pub p: [f64; 2],
    pub strength: f32,
    pub hit: bool,
    pub wrong: bool,
    pub closing: f32,
    /// how wide the closing ring starts (points): about the bell's own width
    pub reach: f64,
}

/// Everything drawn, for one frame.
pub struct Frame<'a> {
    /// the painted players: stance, pole tip, lean
    pub players: [(crate::players::Stance, [f64; 2], f64); 2],
    pub rack: &'a Rack,
    pub rings: &'a [Ring; COUNT],
    pub curls: &'a [Curl],
    pub mallets: &'a [Mallet],
    pub cast: Cast,
    pub t: f64,
    pub ppp: f64,
    /// the drum's beat (0..1, 1 at its stroke), the score held, and how the last go ended (fading 1..0)
    pub drum: f32,
    pub score: u32,
    pub wiped: f32,
    pub wiped_score: u32,
    /// the hints: where the call struck (points), how strong, and whether each was answered right or wrong
    pub hints: &'a [Hint],
    pub sparks: &'a [Spark],
    /// the beat: the bar (0 call, 1 answer, 2 breath), its beat, how far past it
    pub beat: (usize, usize, f64),
}

/// A small, fixed wobble of a stroke's load: the same stroke always the same (the painting holds still
/// between frames), different from its neighbours.
pub(crate) fn load(k: u32) -> f32 {
    let mut x = k.wrapping_mul(0x9E37_79B9) ^ 0x85EB_CA6B;
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    (x & 0xFFFF) as f32 / 65535.0
}

pub(crate) fn tint(c: [f32; 4], k: u32, by: f32, a: f32) -> [f32; 4] {
    let w = 1.0 + (load(k) - 0.5) * by;
    [c[0] * w, c[1] * w, c[2] * w, c[3] * a]
}

pub(crate) fn px(p: [f64; 2], ppp: f64) -> [f32; 2] {
    [(p[0] * ppp) as f32, (p[1] * ppp) as f32]
}

/// A brush stroke along `pts` (points), swelling from `r0` to its middle's `r1` and thinning to `r0` again.
pub(crate) fn brush(pa: &mut Painter, pts: &[[f64; 2]], r0: f64, r1: f64, ppp: f64, c: [f32; 4]) {
    let n = pts.len();
    if n < 2 {
        return;
    }
    for k in 0..n - 1 {
        let u = (k as f64 + 0.5) / (n - 1) as f64;
        let r = r0 + (r1 - r0) * (std::f64::consts::PI * u).sin();
        pa.line(
            px(pts[k], ppp),
            px(pts[k + 1], ppp),
            (r * ppp) as f32,
            (0.6 * ppp) as f32,
            c,
        );
    }
}

/// A beam of the rack: a band of red lacquer with a yellow lozenge pattern, bronze caps at its ends. On
/// the top beam the score: a lozenge filled with gold for each answer held, from the middle outward, all
/// fading when a go is lost.
fn beam(pa: &mut Painter, f: &Frame, y: f64, thick: f64, top: bool) {
    let ppp = f.ppp;
    let w = f.rack.size[0];
    let (x0, x1) = (w * 0.02, w * 0.98);
    let n = 14;
    for k in 0..n {
        let a = x0 + (x1 - x0) * k as f64 / n as f64;
        let b = x0 + (x1 - x0) * (k + 1) as f64 / n as f64;
        pa.line(
            px([a, y], ppp),
            px([b, y], ppp),
            (thick * 0.5 * ppp) as f32,
            (0.8 * ppp) as f32,
            tint(RED, 500 + k as u32, 0.2, 1.0),
        );
    }
    let m = 22;
    for k in 0..m {
        let a = x0 + (x1 - x0) * (k as f64 + 0.5) / m as f64;
        let d = (x1 - x0) / m as f64 * 0.36;
        let pts = [
            [a - d, y],
            [a, y - thick * 0.3],
            [a + d, y],
            [a, y + thick * 0.3],
            [a - d, y],
        ];
        brush(pa, &pts, 0.35, 0.6, ppp, YELLOW);
    }
    let (held, a) = if f.score > 0 {
        (f.score, 1.0)
    } else {
        (f.wiped_score, f.wiped)
    };
    if top && a > 0.0 {
        for k in 0..(held as usize).min(m) {
            let j = if k % 2 == 0 {
                m / 2 + k / 2
            } else {
                m / 2 - 1 - k / 2
            };
            let q = [x0 + (x1 - x0) * (j as f64 + 0.5) / m as f64, y];
            let d = (x1 - x0) / m as f64 * 0.4;
            let gold = [1.0, 0.82, 0.36, a];
            pa.disc(
                px(q, ppp),
                (d * 1.25 * ppp) as f32,
                (0.6 * ppp) as f32,
                gold,
            );
            pa.ring(
                px(q, ppp),
                (d * 0.6 * ppp) as f32,
                (0.8 * ppp) as f32,
                (0.5 * ppp) as f32,
                [DEEP[0], DEEP[1], DEEP[2], a],
            );
        }
    }
    for x in [x0, x1] {
        pa.disc(
            px([x, y], ppp),
            (thick * 0.75 * ppp) as f32,
            (0.8 * ppp) as f32,
            YELLOW,
        );
        pa.disc(
            px([x, y], ppp),
            (thick * 0.35 * ppp) as f32,
            (0.6 * ppp) as f32,
            DEEP,
        );
    }
}

/// A band of hooked scrolls (the Chu painters' cloud pattern) across the screen at `y`.
fn scrolls(pa: &mut Painter, f: &Frame, y: f64, size: f64, c: [f32; 4]) {
    let ppp = f.ppp;
    let w = f.rack.size[0];
    let n = (w / (size * 2.6)).max(1.0) as usize;
    for k in 0..n {
        let x = w * (k as f64 + 0.5) / n as f64;
        let flip = if k % 2 == 0 { 1.0 } else { -1.0 };
        let mut pts = [[0.0; 2]; 12];
        for (j, p) in pts.iter_mut().enumerate() {
            let a = j as f64 * 0.62;
            let r = size * (0.25 + 0.75 * j as f64 / 11.0);
            *p = [x + flip * r * a.cos(), y + r * a.sin() * flip * 0.8];
        }
        brush(pa, &pts, 0.4, 1.1, ppp, c);
        brush(
            pa,
            &[pts[11], [pts[11][0] + flip * size * 0.9, y + size * 0.6]],
            0.4,
            0.8,
            ppp,
            c,
        );
    }
}

/// The jiangu at the foot: a drum front-on, its head yellow-ringed, swelling on each beat.
fn drum(pa: &mut Painter, f: &Frame) {
    let ppp = f.ppp;
    let [w, h] = f.rack.size;
    let c = [w * 0.5, h - (h * 0.06).clamp(14.0, 60.0)];
    // it swells on every beat; through the answer's bar its head warms toward the yellow (the bar is yours)
    let r = (h * 0.032).clamp(8.0, 34.0) * (1.0 + 0.2 * f.drum as f64);
    let yours = if f.beat.0 == 1 { 0.4 } else { 0.0 };
    let head = [
        RED[0] + (YELLOW[0] - RED[0]) * yours,
        RED[1] + (YELLOW[1] - RED[1]) * yours,
        RED[2] + (YELLOW[2] - RED[2]) * yours,
        1.0,
    ];
    pa.disc(px(c, ppp), (r * ppp) as f32, (0.8 * ppp) as f32, head);
    pa.ring(
        px(c, ppp),
        (r * 0.82 * ppp) as f32,
        (1.3 * ppp) as f32,
        (0.6 * ppp) as f32,
        YELLOW,
    );
    pa.ring(
        px(c, ppp),
        (r * 0.45 * ppp) as f32,
        ((0.8 + 1.4 * f.drum as f64) * ppp) as f32,
        (0.6 * ppp) as f32,
        YELLOW,
    );
}

fn curl(pa: &mut Painter, f: &Frame, c: &Curl) {
    let age = (f.t - c.born).max(0.0);
    let life = 2.4;
    if age > life {
        return;
    }
    let u = age / life;
    let a = (1.0 - u).powf(1.5) as f32;
    let grow = 0.35 + 0.65 * (1.0 - (1.0 - u).powi(3));
    let col = if c.yellow { YELLOW } else { RED };
    let mut pts = [[0.0; 2]; 12];
    for (j, p) in pts.iter_mut().enumerate() {
        let s = j as f64 / 11.0;
        let along = s * c.size * 2.2 * grow;
        let turn = c.dir + s * s * 2.6;
        let r = c.size * 0.45 * s * grow;
        *p = [
            c.p[0] + along * c.dir.cos() + r * turn.cos(),
            c.p[1] + along * c.dir.sin() * 0.6 + r * turn.sin() - along * 0.35,
        ];
    }
    brush(
        pa,
        &pts,
        0.3,
        1.0 + 0.6 * (1.0 - u),
        f.ppp,
        [col[0], col[1], col[2], a],
    );
}

/// A point of the answer: a ring where the call struck; a wide gold ring, as wide as the bell, closing on
/// it as its beat comes; a gold boss once struck right; a dead spot (black, the bronze gone still) once
/// struck wrong or let pass. The bell itself glows and dulls with these (`bell_paint.rs`).
fn hint(pa: &mut Painter, f: &Frame, h: &Hint) {
    let ppp = f.ppp;
    let c = px(h.p, ppp);
    let gold = [1.0, 0.82, 0.36, 1.0];
    if h.wrong {
        pa.disc(c, (6.0 * ppp) as f32, (0.6 * ppp) as f32, BLACK);
        pa.ring(
            c,
            (6.5 * ppp) as f32,
            (1.4 * ppp) as f32,
            (0.6 * ppp) as f32,
            DEEP,
        );
        return;
    }
    if h.hit {
        pa.disc(c, (7.5 * ppp) as f32, (0.6 * ppp) as f32, gold);
        pa.disc(c, (3.0 * ppp) as f32, (0.5 * ppp) as f32, DEEP);
        return;
    }
    let a = h.strength;
    let faint = [gold[0], gold[1], gold[2], a];
    pa.ring(
        c,
        (5.0 * ppp) as f32,
        (1.8 * ppp) as f32,
        (0.6 * ppp) as f32,
        faint,
    );
    if h.closing >= 0.0 {
        let u = h.closing.clamp(0.0, 1.0) as f64;
        let r = 6.0 + (h.reach - 6.0).max(8.0) * u;
        let al = (1.0 - u as f32 * 0.35).min(1.0);
        let ring = [gold[0], gold[1], gold[2], al];
        pa.ring(
            c,
            (r * ppp) as f32,
            ((3.4 - 1.2 * u) * ppp) as f32,
            (0.6 * ppp) as f32,
            ring,
        );
    }
}

/// A finger's strike landing: short strokes thrown out of the point, gold for a note answered right,
/// red for a wrong one, pale gold in free play; a bright dot at the point while it lasts.
fn spark(pa: &mut Painter, f: &Frame, s: &Spark) {
    let age = (f.t - s.born).max(0.0);
    let life = if s.landing == Landing::Hit { 0.7 } else { 0.45 };
    if age > life {
        return;
    }
    let u = age / life;
    let a = (1.0 - u).powf(1.3) as f32;
    let (col, rays, reach) = match s.landing {
        Landing::Hit => ([1.0, 0.86, 0.42, a], 10, 22.0),
        Landing::Wrong => ([RED[0] * 1.5, RED[1] * 1.5, RED[2] * 1.5, a], 6, 10.0),
        Landing::Free => ([0.95, 0.74, 0.32, a], 8, 14.0),
    };
    let ppp = f.ppp;
    let out = 0.25 + 0.75 * (1.0 - (1.0 - u).powi(3));
    for k in 0..rays {
        let ang =
            std::f64::consts::TAU * (k as f64 + 0.5 * load(k as u32 + 7) as f64) / rays as f64;
        let (dx, dy) = (ang.cos(), ang.sin());
        let r0 = 4.0 + reach * 0.35 * out;
        let r1 = 4.0 + reach * out;
        brush(
            pa,
            &[
                [s.p[0] + dx * r0, s.p[1] + dy * r0],
                [s.p[0] + dx * r1, s.p[1] + dy * r1],
            ],
            0.4,
            1.0,
            ppp,
            col,
        );
    }
    pa.disc(
        px(s.p, ppp),
        ((3.0 * (1.0 - u) + 1.0) * ppp) as f32,
        (0.6 * ppp) as f32,
        col,
    );
}

fn mallet(pa: &mut Painter, f: &Frame, m: &Mallet) {
    let age = (f.t - m.born).max(0.0);
    if age > 0.32 {
        return;
    }
    // in to the point, a hold, away: drawn only while it's there
    let reach = if age < 0.06 {
        age / 0.06
    } else {
        1.0 - ((age - 0.06) / 0.26).powi(2)
    };
    let a = reach.clamp(0.0, 1.0);
    let s = if m.from_left { -1.0 } else { 1.0 };
    let len = if m.pole { 120.0 } else { 46.0 };
    let back = [m.p[0] + s * len * 0.55, m.p[1] + len * (0.9 - 0.25 * a)];
    let head = [m.p[0] + s * 4.0 * (1.0 - a), m.p[1] + 4.0 * (1.0 - a)];
    let col = [YELLOW[0], YELLOW[1], YELLOW[2], a as f32];
    brush(pa, &[back, head], 0.9, 1.4, f.ppp, col);
    // the T of the mallet's head
    let d = [-(head[1] - back[1]), head[0] - back[0]];
    let l = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1e-6);
    let k = if m.pole { 6.0 } else { 7.0 } / l;
    brush(
        pa,
        &[
            [head[0] - d[0] * k, head[1] - d[1] * k],
            [head[0] + d[0] * k, head[1] + d[1] * k],
        ],
        1.4,
        2.2,
        f.ppp,
        col,
    );
}

/// Everything, in the order the painter laid it.
pub fn paint(pa: &mut Painter, f: &Frame) {
    let [w, h] = f.rack.size;
    let thick = (h * 0.012).clamp(4.0, 12.0);
    let top = f.rack.beams[0] - thick * 2.6;
    scrolls(pa, f, top, (w * 0.035).clamp(6.0, 22.0), RED);
    // the posts at the rack's ends, to the floor
    for x in [w * 0.02, w * 0.98] {
        pa.line(
            px([x, f.rack.beams[0]], f.ppp),
            px([x, h - (h * 0.06).clamp(14.0, 60.0)], f.ppp),
            (thick * 0.35 * f.ppp) as f32,
            (0.8 * f.ppp) as f32,
            DEEP,
        );
    }
    for i in 0..COUNT {
        crate::bell_paint::bell(pa, f, i);
    }
    for (k, &y) in f.rack.beams.iter().enumerate() {
        beam(pa, f, y, thick, k == 0);
    }
    for h in f.hints {
        hint(pa, f, h);
    }
    drum(pa, f);
    // each beat the players nod, the heaviest on the downbeat
    let nod = if f.beat.0 < 2 {
        (-f.beat.2 * 7.0).exp() * if f.beat.1 == 0 { 1.0 } else { 0.45 }
    } else {
        0.0
    };
    for (k, (s, tip, lean)) in f.players.iter().enumerate() {
        crate::players::paint(pa, s, *tip, *lean, nod, f.ppp, k as u32);
    }
    for c in f.curls {
        curl(pa, f, c);
    }
    for m in f.mallets {
        mallet(pa, f, m);
    }
    for s in f.sparks {
        spark(pa, f, s);
    }
    scrolls(
        pa,
        f,
        h - (h * 0.015).clamp(4.0, 14.0),
        (w * 0.03).clamp(5.0, 18.0),
        DEEP,
    );
}
