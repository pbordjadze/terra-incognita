//! The cels of a moment: the puff where a line parts, the neighbours' kites going up over the roof that
//! won the match, and the marks that tie a thumb to its kite (the ring under a held thumb, and the
//! breathing ring that asks a half no one holds to be held). Inked and painted like every other cel.

use crate::cel::{patang, Drawing, Puff, KITE, MANJA, MARK, PAPER};
use crate::pen::{local, rgb, Pen, Rng};
use crate::sky::World;

const CREAM: [f32; 4] = rgb(248, 242, 226);
const GLINT: [f32; 4] = rgb(255, 252, 236);

/// Where a half's thumb rests to fly its kite at home (seat-local shares of across and of the depth).
pub const REST: [f64; 2] = [0.5, 0.16];

/// The puff where a line parted: a cartoon's puff of cream smoke that swells, breaks into smaller puffs
/// and is gone, a star of the glass's glints, and the cut kite's paper torn off in bits that fall.
pub fn puff(p: &mut Pen, u: &Puff) {
    let age = u.age;
    if age > 1.6 {
        return;
    }
    let c = u.at;
    // the glints: a star of short strokes, only in the first moment
    if age < 0.3 {
        let reach = 14.0 + age * 160.0;
        for k in 0..10 {
            let a = k as f64 * std::f64::consts::TAU / 10.0 + 0.3;
            let (r0, r1) = (reach * 0.55, reach);
            p.line_c(
                [c[0] + a.cos() * r0, c[1] + a.sin() * r0],
                [c[0] + a.cos() * r1, c[1] + a.sin() * r1],
                1.6,
                GLINT,
            );
        }
    }
    // the smoke: six lobes round a middle one, swelling, then breaking up smaller as they drift; painted
    // as one shape, so the ink runs only round its outside
    if age < 1.1 {
        let grow = (age / 0.3).min(1.0);
        let grow = 1.0 - (1.0 - grow) * (1.0 - grow);
        let fade = ((age - 0.35) / 0.75).clamp(0.0, 1.0);
        let mut lobes = [([0.0; 2], 0.0); 7];
        for (k, l) in lobes.iter_mut().enumerate().take(6) {
            let a = k as f64 * std::f64::consts::TAU / 6.0 + 0.5;
            let out = 10.0 + 22.0 * grow + 34.0 * fade;
            let r = (14.0 + 10.0 * grow) * (1.0 - fade) * if k % 2 == 0 { 1.0 } else { 0.8 };
            *l = ([c[0] + a.cos() * out, c[1] + a.sin() * out], r);
        }
        lobes[6] = (c, 22.0 * grow * (1.0 - fade));
        smoke(p, &lobes);
    }
    // the torn paper: bits of the cut kite's colour thrown out, turning, falling toward its own roof
    let toward = if u.seat == 0 { -1.0 } else { 1.0 };
    let mut rng = Rng::new(17 + u.seat as u64);
    for _ in 0..9 {
        let a = rng.uniform() * std::f64::consts::TAU;
        let v = 50.0 + rng.uniform() * 60.0;
        let spin = rng.signed() * 9.0;
        let s = 4.0 + rng.uniform() * 4.0;
        let at = [
            c[0] + a.cos() * v * age.min(0.8),
            c[1] + a.sin() * v * age.min(0.8) + toward * 30.0 * age * age,
        ];
        let h = spin * age + a;
        let up = [h.sin(), h.cos()];
        let right = [up[1], -up[0]];
        let q = |x: f64, y: f64| local(at, right, up, x * s, y * s);
        p.shape(
            &[q(0.0, 1.0), q(0.9, -0.6), q(-0.8, -0.5)],
            PAPER[u.seat],
            0.8,
        );
    }
}

/// Discs of smoke painted as one shape: cream inside, the ink only on each disc's edge where no other
/// disc covers it.
fn smoke(p: &mut Pen, lobes: &[([f64; 2], f64)]) {
    for &(at, r) in lobes {
        if r > 0.8 {
            p.disc(at, r, CREAM, 0.0);
        }
    }
    let inside = |q: [f64; 2], me: usize| {
        lobes
            .iter()
            .enumerate()
            .any(|(j, &(o, r))| j != me && r > 0.8 && (q[0] - o[0]).hypot(q[1] - o[1]) < r - 0.5)
    };
    for (i, &(at, r)) in lobes.iter().enumerate() {
        if r <= 0.8 {
            continue;
        }
        let n = 20;
        for k in 0..n {
            let a0 = k as f64 / n as f64 * std::f64::consts::TAU;
            let a1 = (k + 1) as f64 / n as f64 * std::f64::consts::TAU;
            let e0 = [at[0] + a0.cos() * r, at[1] + a0.sin() * r];
            let e1 = [at[0] + a1.cos() * r, at[1] + a1.sin() * r];
            if !inside(e0, i) && !inside(e1, i) {
                p.line(e0, e1, 1.3);
            }
        }
    }
}

/// The match won: the winner's neighbours put up kites of the winner's colour all along their side of
/// the city, swaying up into the sky over the winning roof.
pub fn party(p: &mut Pen, w: &World, seat: usize, age: f64) {
    let mut rng = Rng::new(41);
    for k in 0..14 {
        let x = 0.08 + 0.84 * (k as f64 + 0.5 * rng.uniform()) / 14.0;
        let delay = rng.uniform() * 0.9;
        let rise = ((age - delay) / 1.6).clamp(0.0, 1.0);
        if rise <= 0.0 {
            continue;
        }
        let rise = 1.0 - (1.0 - rise) * (1.0 - rise);
        let top = 0.26 + 0.2 * rng.uniform();
        let y = 0.19 + (top - 0.19) * rise;
        let sway = 0.45 * (age * (1.4 + rng.uniform()) + k as f64).sin();
        let at = w.of_seat(
            seat,
            [w.across * x + 10.0 * sway, w.deep * y + 3.0 * sway.cos()],
        );
        let root = w.of_seat(seat, [w.across * (x + 0.05), w.deep * 0.16]);
        p.line_c(root, at, 0.6, [0.28, 0.16, 0.16, 0.6]);
        let nose = if seat == 0 { 0.0 } else { std::f64::consts::PI } + sway;
        let s = 14.0 + 6.0 * rng.uniform();
        let (paper, mark) = if k % 3 == 1 {
            (MARK[seat], PAPER[seat])
        } else {
            (PAPER[seat], MARK[seat])
        };
        patang(p, at, nose, s, paper, mark, 0.8);
    }
}

/// A ring of the player's colour round `c`: dashed when it asks to be held, whole under a thumb.
fn ring(p: &mut Pen, c: [f64; 2], r: f64, col: [f32; 4], dashed: bool, turn: f64) {
    let n = 24;
    for k in 0..n {
        if dashed && k % 2 == 1 {
            continue;
        }
        let a0 = turn + k as f64 / n as f64 * std::f64::consts::TAU;
        let a1 = turn + (k + 1) as f64 / n as f64 * std::f64::consts::TAU;
        p.line_c(
            [c[0] + a0.cos() * r, c[1] + a0.sin() * r],
            [c[0] + a1.cos() * r, c[1] + a1.sin() * r],
            2.6,
            col,
        );
    }
}

/// A dotted thread from `a` (leaving a ring of `r`) to the kite at `b`, in the player's manja.
fn thread(p: &mut Pen, a: [f64; 2], b: [f64; 2], r: f64, col: [f32; 4]) {
    let d = [b[0] - a[0], b[1] - a[1]];
    let len = d[0].hypot(d[1]);
    let stop = KITE * 0.55;
    if len < r + stop + 4.0 {
        return;
    }
    let u = [d[0] / len, d[1] / len];
    let mut s = r + 4.0;
    while s + 4.0 < len - stop {
        p.line_c(
            [a[0] + u[0] * s, a[1] + u[1] * s],
            [a[0] + u[0] * (s + 4.0), a[1] + u[1] * (s + 4.0)],
            1.3,
            col,
        );
        s += 10.0;
    }
}

/// Ties each thumb to its kite: a ring under a held thumb and a dotted thread from it to the kite; on a
/// half no one holds, a dashed ring breathing where a thumb would rest, threaded to the kite the same.
pub fn ties(p: &mut Pen, w: &World, d: &Drawing) {
    for i in 0..2 {
        let kite = d.kites[i].p;
        let mut thin = MANJA[i];
        thin[3] = 0.75;
        if let Some(g) = d.grips[i] {
            ring(p, g, 30.0, PAPER[i], false, 0.0);
            if !d.kites[i].free {
                thread(p, g, kite, 30.0, thin);
            }
        } else if d.cue[i] > 0.01 {
            let rest = w.of_seat(i, [w.across * REST[0], w.deep * REST[1]]);
            let r = (28.0 + 3.0 * (d.t * 2.4).sin()) * d.cue[i];
            ring(p, rest, r, PAPER[i], true, d.t * 0.4);
            if d.cue[i] > 0.9 && !d.kites[i].free {
                thread(p, rest, kite, r, thin);
            }
        }
    }
}
