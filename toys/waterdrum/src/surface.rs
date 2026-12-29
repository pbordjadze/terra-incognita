//! The water's sheet, the first exposure: the pool drawn in wax crayon for the ink to be washed over. The
//! sunlight's net on the sand below (caustics) in pale crayon, the shallows coloured in turquoise, and what
//! the strokes leave: the dark pocket of air a moment under the hands, the crown of spray, the rings
//! running out and crossing, the drops coming down with their own small rings, a hand's wake, and the
//! flowers that float in to a played woman's hands on her pulses.

use crate::band::{Band, Beat, BeatState};
use crate::crayon::{Crayon, Rgb, Rng};
use crate::pool::{Pool, Splash, RING_SPEED};
use crate::song::Kind;
use std::f64::consts::TAU;

pub const WHITE: Rgb = [0.97, 0.96, 0.9];
pub const PALE: Rgb = [0.98, 0.93, 0.62];
pub const TURQUOISE: Rgb = [0.32, 0.86, 0.78];
pub const DEEP: Rgb = [0.05, 0.07, 0.18];
pub const PETAL: Rgb = [0.99, 0.97, 0.88];
pub const HEART: Rgb = [1.0, 0.8, 0.2];
pub const RED: Rgb = [0.92, 0.16, 0.2];

fn hash(i: i64, j: i64, k: u64) -> f64 {
    let mut r =
        Rng::new((i as u64).wrapping_mul(73_856_093) ^ (j as u64).wrapping_mul(19_349_663) ^ k);
    r.unit()
}

/// The sunlight on the sand: a net of bright cells, drifting slowly as the surface moves, brightest in the
/// shallows.
fn caustics(c: &mut Crayon, size: [f64; 2], t: f64) {
    let cell = 36.0;
    let mid = [size[0] * 0.5, size[1] * 0.5];
    let reach = size[0].min(size[1]) * 0.75;
    let nx = (size[0] / cell).ceil() as i64 + 1;
    let ny = (size[1] / cell).ceil() as i64 + 1;
    for j in -1..ny {
        for i in -1..nx {
            let h = hash(i, j, 1);
            let cx = (i as f64 + 0.5 + 0.4 * (hash(i, j, 2) - 0.5)) * cell
                + 5.0 * (t * 0.23 + h * 9.0).sin();
            let cy = (j as f64 + 0.5 + 0.4 * (hash(i, j, 3) - 0.5)) * cell
                + 4.0 * (t * 0.19 + h * 7.0).cos();
            let d = ((cx - mid[0]).hypot(cy - mid[1]) / reach).min(1.4);
            let press = 0.5 - 0.3 * d;
            if press <= 0.05 {
                continue;
            }
            let r = cell * (0.38 + 0.08 * h);
            let ph = t * (0.6 + 0.3 * h) + h * TAU;
            let mut pts = [[0.0; 2]; 13];
            for (k, p) in pts.iter_mut().enumerate() {
                let a = k as f64 / 12.0 * TAU + h;
                let rr = r * (1.0 + 0.16 * (3.0 * a + ph).sin() + 0.08 * (5.0 * a - ph).cos());
                *p = [cx + rr * a.cos(), cy + rr * a.sin()];
            }
            c.path(&pts, 1.4, PALE, press);
        }
    }
}

/// The shallows: turquoise crayon coloured in over the sand, lighter toward the middle where the women
/// stand round it, its edge ragged where the sand drops away.
fn shallows(c: &mut Crayon, size: [f64; 2]) {
    let mid = [size[0] * 0.5, size[1] * 0.5];
    let r = size[0].min(size[1]) * 0.42 + size[0].max(size[1]) * 0.1;
    let ax = [size[0] * 0.5 / r.max(1.0), size[1] * 0.5 / r.max(1.0)];
    for k in 0..9 {
        let a = k as f64 / 9.0 * TAU + 0.4;
        let off = 0.45 * r;
        let at = [
            mid[0] + off * a.cos() * ax[0].min(1.2),
            mid[1] + off * a.sin() * ax[1].min(1.6),
        ];
        c.fill(
            at,
            r * (0.5 + 0.1 * hash(k, 0, 9)),
            TURQUOISE,
            0.22,
            a * 2.0,
        );
    }
    c.fill(mid, r * 0.75, TURQUOISE, 0.28, -0.5);
    c.fill(mid, r * 0.45, TURQUOISE, 0.24, 0.7);
}

/// One stroke's marks on the water at `t`.
fn splash(c: &mut Crayon, s: &Splash, t: f64) {
    let age = s.age(t);
    if age < 0.0 {
        return;
    }
    let a = s.at;
    let air = if s.air { 1.0 } else { 0.35 };
    let size = match s.kind {
        Kind::Plunge => 1.25,
        Kind::Slap => 1.0,
        Kind::Cup => 0.85,
        Kind::Scoop => 1.1,
    } * if s.big { 1.5 } else { 1.0 };
    // the pocket of air under the hands: dark, a moment, deepest for the plunge
    let pocket = match s.kind {
        Kind::Plunge => 0.22,
        Kind::Cup => 0.12,
        _ => 0.07,
    };
    if age < pocket {
        let k = 1.0 - age / pocket;
        c.fill(a, 14.0 * size * air * (0.6 + 0.4 * k), DEEP, 0.95 * k, 0.3);
    }
    // the foam the stroke leaves, going grey and breaking up
    if age > 0.03 && age < 0.9 {
        let k = 1.0 - age / 0.9;
        c.fill(
            a,
            (9.0 + 14.0 * age) * size,
            WHITE,
            0.55 * k * k * air.max(0.5),
            s.t0,
        );
    }
    crown(c, s, age, size, air);
    rings(c, s, age, size);
    drops(c, s, age, size);
}

/// The crown: spray thrown out round the hands.
fn crown(c: &mut Crayon, s: &Splash, age: f64, size: f64, air: f64) {
    let a = s.at;
    if age < 0.16 {
        let k = age / 0.16;
        let n = (10.0 * size * air) as usize + 4;
        for i in 0..n {
            let ang = i as f64 / n as f64 * TAU + s.t0 * 3.1;
            let r0 = 11.0 * size;
            let r1 = r0 + 26.0 * size * k * air;
            let d = [ang.cos(), ang.sin()];
            c.line(
                [a[0] + d[0] * r0, a[1] + d[1] * r0],
                [a[0] + d[0] * r1, a[1] + d[1] * r1],
                2.8,
                WHITE,
                1.0 - k * 0.4,
            );
        }
    }
}

/// The rings: two or three running out, fading.
fn rings(c: &mut Crayon, s: &Splash, age: f64, size: f64) {
    let a = s.at;
    let rings = if s.big { 3 } else { 2 };
    for k in 0..rings {
        let ra = age - k as f64 * 0.18;
        if ra <= 0.0 {
            continue;
        }
        let r = 14.0 * size + ra * RING_SPEED * (1.0 + 0.2 * k as f64);
        let fade = (1.0 - ra / (s.life() - 0.2)).max(0.0).sqrt();
        c.ring(
            a,
            r,
            2.6,
            WHITE,
            0.85 * fade * s.vel.min(1.0),
            0.18 + 0.5 * (1.0 - fade),
        );
        if k == 0 {
            c.ring(a, r - 3.0, 1.2, TURQUOISE, 0.6 * fade, 0.4);
        }
    }
}

/// The drops: thrown up and outward, landing with small rings of their own.
fn drops(c: &mut Crayon, s: &Splash, age: f64, size: f64) {
    let a = s.at;
    let drops = match s.kind {
        Kind::Plunge => 3,
        Kind::Slap => 10,
        Kind::Cup => 5,
        Kind::Scoop => {
            if s.big {
                30
            } else {
                18
            }
        }
    };
    let mut r = Rng::new((s.t0 * 1000.0) as u64 ^ s.seat as u64);
    for _ in 0..drops {
        // mostly toward the middle, away from her
        let spread = if s.kind == Kind::Scoop { 0.9 } else { 2.6 };
        let base = s.up[1].atan2(s.up[0]);
        let ang = base + r.signed() * spread;
        let far = (18.0 + 60.0 * r.unit()) * size;
        let flight = 0.14 + 0.3 * r.unit() * if s.kind == Kind::Scoop { 1.5 } else { 1.0 };
        let d = [ang.cos(), ang.sin()];
        if age < flight {
            let u = age / flight;
            let p = [a[0] + d[0] * far * u, a[1] + d[1] * far * u];
            // higher in the air is nearer the eye: a bigger drop
            let lift = (u * (1.0 - u) * 4.0).max(0.0);
            c.line(p, p, 2.2 + 3.0 * lift, WHITE, 1.0);
        } else if age < flight + 0.6 {
            let ra = age - flight;
            let p = [a[0] + d[0] * far, a[1] + d[1] * far];
            c.ring(p, 1.5 + ra * 18.0, 1.0, WHITE, 0.7 * (1.0 - ra / 0.6), 0.3);
        }
    }
}

/// What the cues and the tally show, taken from the band as a drawing is made (so the sheet can be drawn
/// later from it, exactly as it was).
#[derive(Default)]
pub struct Cues {
    pub pulse: f64,
    pub piece: bool,
    pub on: [bool; 4],
    pub beats: [Vec<Beat>; 4],
    pub held: u32,
}

impl Cues {
    pub fn take(&mut self, band: &Band) {
        self.held = band.game.held().0;
        self.on = band.joined;
        match band.piece() {
            Some(p) => {
                self.piece = true;
                self.pulse = p.clock.pulse;
                for (mine, theirs) in self.beats.iter_mut().zip(&p.beats) {
                    mine.clone_from(theirs);
                }
            }
            None => self.piece = false,
        }
    }
}

/// The flowers floating in to a played woman's hands, one ring of petals for each of her pulses,
/// closing on her hands as the pulse comes; struck, they leap away; missed, they sink.
fn cues(c: &mut Crayon, pool: &Pool, cues: &Cues, t: f64) {
    if !cues.piece {
        return;
    }
    let lead = 2.0 * cues.pulse;
    for s in 0..4 {
        if !cues.on[s] {
            continue;
        }
        let spot = pool.spot(s);
        for b in &cues.beats[s] {
            let ahead = b.t - t;
            let (r, press, lift) = match b.state {
                BeatState::Waiting if ahead > 0.0 && ahead < lead => {
                    (12.0 + 40.0 * ahead / lead, 0.95, 0.0)
                }
                BeatState::Waiting if ahead <= 0.0 => (12.0, 0.95, 0.0),
                BeatState::Hit if -ahead < 0.35 => {
                    let k = (-ahead).max(0.0) / 0.35;
                    (9.0 + 40.0 * k, 0.95 * (1.0 - k), k)
                }
                BeatState::Missed if -ahead < 0.6 => {
                    let k = (-ahead / 0.6).clamp(0.0, 1.0);
                    (9.0 - 4.0 * k, 0.8 * (1.0 - k), -k)
                }
                _ => continue,
            };
            if press <= 0.01 {
                continue;
            }
            let turn = b.t * 1.3;
            for k in 0..5 {
                let ang = turn + k as f64 / 5.0 * TAU;
                let d = [ang.cos(), ang.sin()];
                let q = [spot[0] + d[0] * r, spot[1] + d[1] * r];
                let len = 7.0 * (1.0 + 0.6 * lift.max(0.0));
                let tip = [q[0] + d[0] * len, q[1] + d[1] * len];
                // a missed flower goes under: the ink takes it
                let col = if lift < 0.0 { TURQUOISE } else { PETAL };
                c.line(q, tip, 5.5, col, press);
            }
        }
    }
}

/// The pieces held in a row: a red hibiscus for each, floating in the middle.
fn held(c: &mut Crayon, size: [f64; 2], n: u32, t: f64) {
    let mid = [size[0] * 0.5, size[1] * 0.5];
    for i in 0..n.min(6) {
        let ang = i as f64 / n.max(1) as f64 * TAU + t * 0.1;
        let off = if n == 1 { 0.0 } else { 22.0 };
        let at = [mid[0] + off * ang.cos(), mid[1] + off * ang.sin()];
        for k in 0..5 {
            let a = k as f64 / 5.0 * TAU + i as f64;
            let d = [a.cos(), a.sin()];
            c.fill([at[0] + d[0] * 6.0, at[1] + d[1] * 6.0], 5.5, RED, 0.95, a);
        }
        c.line(at, at, 3.5, HEART, 1.0);
    }
}

/// A hand's wake: two lines spreading behind it.
fn wake(c: &mut Crayon, pool: &Pool, t: f64) {
    for w in pool.wake.windows(2) {
        let (a, b) = (w[0], w[1]);
        if (b.t - a.t).abs() > 0.2 {
            continue;
        }
        let age = t - b.t;
        let fade = (1.0 - age / 1.6).max(0.0);
        let d = [b.at[0] - a.at[0], b.at[1] - a.at[1]];
        let len = d[0].hypot(d[1]).max(1e-6);
        let n = [-d[1] / len, d[0] / len];
        let spread = 4.0 + age * 22.0;
        for side in [-1.0, 1.0] {
            let o = [n[0] * spread * side, n[1] * spread * side];
            c.line(
                [a.at[0] + o[0], a.at[1] + o[1]],
                [b.at[0] + o[0], b.at[1] + o[1]],
                1.8,
                WHITE,
                0.8 * fade,
            );
        }
    }
}

/// The whole water sheet for the drawing at `t`.
pub fn draw(c: &mut Crayon, pool: &Pool, cues: &Cues, t: f64, shadows: &[([f64; 2], f64)]) {
    let size = pool.size;
    shallows(c, size);
    caustics(c, size, t);
    // the women's bodies below the water: a dark shape round each, and the ring the water makes at her waist
    for s in 0..4 {
        let (at, _) = pool.woman(s);
        c.fill(at, 26.0, DEEP, 0.5, 0.2 + s as f64);
        c.ring(
            at,
            44.0 + 2.0 * (t * 2.0 + s as f64).sin(),
            1.4,
            WHITE,
            0.35,
            0.5,
        );
    }
    // the hands' shadows on the water (the sun high and a little behind the bottom woman's left)
    for &(p, z) in shadows {
        if z > -0.1 {
            let off = 4.0 + 12.0 * z.max(0.0);
            c.fill([p[0] + off * 0.6, p[1] + off * 0.8], 4.5, DEEP, 0.55, 0.0);
        }
    }
    wake(c, pool, t);
    for s in &pool.splashes {
        splash(c, s, t);
    }
    self::cues(c, pool, cues, t);
    held(c, size, cues.held, t);
}
