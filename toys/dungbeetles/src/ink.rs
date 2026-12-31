//! The measurers' ink, drawn on the glass over the developed plate (`plate.rs`). The plates were measured
//! and marked by hand; here each player has an ink of their own (red for the near half, blue for the far:
//! ours) and everything that is theirs carries it: a ring round the ball their beetle is rolling (a ball
//! stolen changes ink), a spot on their beetle's back, the bearing their beetle's dance took, their score's
//! rings along their edge. A round won: the ring fills with a blot that swells and settles, the winner's
//! track is inked over from the pile to home, and their half is ruled round with a pen line; the match won,
//! a double rule, and their rings swell in turn while it stands.

use crate::beetle::{Doing, BODY};
use crate::game::{dir, Game, BALL_R};
use toy_kit::paint::Painter;
use toy_kit::rounds::tally;

/// The two inks: the near half's red, the far half's blue.
pub const INK: [[f32; 3]; 2] = [[0.80, 0.14, 0.08], [0.10, 0.30, 0.78]];

/// A round or match just won: whose, how long ago (seconds), and whether it was the match.
#[derive(Clone, Copy, Debug)]
pub struct Cheer {
    pub seat: usize,
    pub age: f64,
    pub big: bool,
}

/// The score as the ink shows it.
pub struct Score {
    /// the last round's winner, dancing on its ball
    pub dancer: Option<usize>,
    pub scores: [u32; 2],
    pub first_to: u32,
    pub cheer: Option<Cheer>,
}

fn ink(i: usize, a: f64) -> [f32; 4] {
    let c = INK[i.min(1)];
    [c[0], c[1], c[2], a.clamp(0.0, 1.0) as f32]
}

fn ease(x: f64) -> f64 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// Pixels from points.
struct Pen<'a> {
    p: &'a mut Painter,
    k: f32,
}

impl Pen<'_> {
    fn px(&self, q: [f64; 2]) -> [f32; 2] {
        [q[0] as f32 * self.k, q[1] as f32 * self.k]
    }
    fn line(&mut self, a: [f64; 2], b: [f64; 2], w: f64, c: [f32; 4]) {
        let (a, b) = (self.px(a), self.px(b));
        self.p.line(a, b, w as f32 * self.k, 0.8 * self.k, c);
    }
    fn disc(&mut self, at: [f64; 2], r: f64, c: [f32; 4]) {
        let at = self.px(at);
        self.p.disc(at, r as f32 * self.k, 0.8 * self.k, c);
    }
    fn ring(&mut self, at: [f64; 2], r: f64, w: f64, c: [f32; 4]) {
        let at = self.px(at);
        self.p
            .ring(at, r as f32 * self.k, w as f32 * self.k, 0.8 * self.k, c);
    }
    /// An arc about `at` of radius `r` from angle `a` through `sweep` (radians), in short strokes.
    fn arc(&mut self, at: [f64; 2], r: f64, a: f64, sweep: f64, w: f64, c: [f32; 4]) {
        let n = ((sweep.abs() / 0.22).ceil() as usize).clamp(1, 40);
        let pt = |t: f64| {
            let d = dir(a + sweep * t);
            [at[0] + d[0] * r, at[1] + d[1] * r]
        };
        for j in 0..n {
            let (p, q) = (pt(j as f64 / n as f64), pt((j + 1) as f64 / n as f64));
            self.line(p, q, w, c);
        }
    }
    /// An arrowhead at `tip` pointing along `a`.
    fn head(&mut self, tip: [f64; 2], a: f64, l: f64, w: f64, c: [f32; 4]) {
        for s in [-1.0, 1.0] {
            let d = dir(a + std::f64::consts::PI + s * 0.5);
            self.line(tip, [tip[0] + d[0] * l, tip[1] + d[1] * l], w, c);
        }
    }
}

/// All of the frame's ink.
pub fn draw(p: &mut Painter, k: f32, g: &Game, s: &Score) {
    let mut pen = Pen { p, k };
    if let Some(c) = s.cheer {
        half(&mut pen, g, c);
        if c.big {
            hatch(&mut pen, g, c);
        }
        track(&mut pen, g, c);
    }
    owners(&mut pen, g, s.dancer);
    marks(&mut pen, g, s);
}

/// Each player's things: the ring round the ball their beetle rolls, the spot on its back, its dance and
/// the bearing the dance took.
fn owners(pen: &mut Pen, g: &Game, dancer: Option<usize>) {
    let u = g.u;
    for (i, b) in g.beetles.iter().enumerate() {
        let dazed = matches!(b.doing, Doing::Stunned { .. });
        let a = if dazed { 0.55 } else { 0.95 };
        let jig = b.jig(u);
        let on = Some(i) == dancer;
        // its legs inked over, the whole length of each
        for [hip, knee, foot] in b.legs(u, jig, on) {
            pen.line(hip, knee, 0.75 * BODY * u, ink(i, a));
            pen.line(knee, foot, 0.6 * BODY * u, ink(i, a));
        }
        // a broad mark on its back (the elytra), ringed so it holds against the black
        let (c, f, _) = b.frame(jig, on);
        let back = [c[0] - f[0] * 2.6 * BODY * u, c[1] - f[1] * 2.6 * BODY * u];
        pen.disc(back, 3.6 * BODY * u, ink(i, a));
        pen.ring(
            back,
            3.6 * BODY * u,
            0.7 * u,
            [0.93, 0.92, 0.86, 0.8 * a as f32],
        );
        if let Doing::Dancing { .. } = b.doing {
            // turning on top of its ball: a turning arrow round it
            let r = BALL_R * u + 12.0 * u;
            let a = b.spin * 0.6;
            pen.arc(b.p, r, a, 4.0, 1.3 * u, ink(i, 0.85));
            let end = a + 4.0;
            let tip = [b.p[0] + end.cos() * r, b.p[1] + end.sin() * r];
            pen.head(
                tip,
                end + std::f64::consts::FRAC_PI_2,
                5.0 * u,
                1.3 * u,
                ink(i, 0.85),
            );
        }
        let br = g.bearings[i];
        if br.age < 1.6 {
            // the bearing it took, ruled out ahead of the ball and fading
            let a = (br.age / 0.12).min(1.0) * (1.0 - (br.age - 0.6).max(0.0));
            let d = dir(br.angle);
            let from = BALL_R * u + 8.0 * u;
            for j in 0..4 {
                let s0 = from + j as f64 * 11.0 * u;
                let s1 = s0 + 6.5 * u;
                let p0 = [br.p[0] + d[0] * s0, br.p[1] + d[1] * s0];
                let p1 = [br.p[0] + d[0] * s1, br.p[1] + d[1] * s1];
                pen.line(p0, p1, 1.2 * u, ink(i, a * 0.9));
            }
            let tip = from + 3.0 * 11.0 * u + 6.5 * u;
            let tip = [br.p[0] + d[0] * tip, br.p[1] + d[1] * tip];
            pen.head(tip, br.angle, 6.0 * u, 1.2 * u, ink(i, a * 0.9));
        }
    }
    for (k, ball) in g.balls.iter().enumerate() {
        let r = ball.r + 4.0 * u;
        match g.wrestle.filter(|w| w.ball == k) {
            Some(w) => {
                // fought over: the ring split between the two inks as the tug goes
                let a0 = crate::game::angle_to(ball.p, g.beetles[0].p);
                let share = ((1.0 + w.push) * 0.5).clamp(0.02, 0.98) * std::f64::consts::TAU;
                pen.arc(ball.p, r, a0 - share * 0.5, share, 1.7 * u, ink(0, 0.95));
                let rest = std::f64::consts::TAU - share;
                pen.arc(ball.p, r, a0 + share * 0.5, rest, 1.7 * u, ink(1, 0.95));
            }
            None => {
                if let Some(i) = ball.roller {
                    pen.ring(ball.p, r, 1.6 * u, ink(i, 0.9));
                }
            }
        }
    }
}

/// The score's rings along each player's edge: filled for each round won, the newest with a beat.
fn marks(pen: &mut Pen, g: &Game, s: &Score) {
    let u = g.u;
    for i in 0..2 {
        let marks = tally(g.seats.seat(i), s.scores[i], s.first_to, 36.0 * u, 34.0 * u);
        for (j, m) in marks.into_iter().enumerate() {
            pen.ring(m.at, 11.0 * u, 2.0 * u, ink(i, 0.9));
            let cheer = s.cheer.filter(|c| c.seat == i);
            // the newest won ring fills with a beat; in a match's win each ring then swells in turn, again
            // and again
            let newest = j + 1 == s.scores[i] as usize;
            let filling = cheer.filter(|_| newest).map(|c| c.age);
            let age = cheer.and_then(|c| {
                if c.big {
                    let a = (c.age - j as f64 * 0.18).max(0.0);
                    Some(if c.age > 1.0 { a % 1.8 } else { a })
                } else {
                    filling
                }
            });
            if m.won {
                let fill = filling.map_or(1.0, |a| ease(a / 0.3));
                let swell = age.map_or(0.0, |a| (std::f64::consts::PI * (a / 0.5).min(1.0)).sin());
                pen.disc(m.at, 8.5 * u * fill * (1.0 + 0.35 * swell), ink(i, 0.95));
            }
            if let Some(a) = age {
                let t = a / 0.9;
                if t < 1.0 {
                    pen.ring(
                        m.at,
                        11.0 * u * (1.0 + 2.2 * t),
                        1.6 * u,
                        ink(i, 0.8 * (1.0 - t)),
                    );
                }
            }
        }
    }
}

/// The winner's track inked over from the pile to home.
fn track(pen: &mut Pen, g: &Game, c: Cheer) {
    let u = g.u;
    let path = &g.paths[c.seat.min(1)];
    if path.len() < 2 {
        return;
    }
    let f = ease(c.age / 0.8);
    let upto = ((path.len() - 1) as f64 * f) as usize;
    for w in path.windows(2).take(upto) {
        if crate::game::dist(w[0], w[1]) < 40.0 * u {
            pen.line(w[0], w[1], 1.6 * u, ink(c.seat, 0.85));
        }
    }
}

/// A match's winner's half hatched over in their ink, a stroke at a time from their edge.
fn hatch(pen: &mut Pen, g: &Game, c: Cheer) {
    let u = g.u;
    let seat = g.seats.seat(c.seat.min(1));
    let [w, d] = seat.size();
    let m = 14.0 * u;
    let gap = 18.0 * u;
    let n = ((w + d) / gap).ceil() as usize;
    // the lines x = y + c across the rule's inside, from the edge's far corner on
    for j in 0..n.min(200) {
        let f = ease((c.age - 0.9 - j as f64 * 0.025) / 0.3);
        if f <= 0.0 {
            break;
        }
        let k = w - m - j as f64 * gap;
        let y0 = m.max(m - k);
        let y1 = (d - m).min(w - m - k);
        if y1 <= y0 {
            continue;
        }
        let a = seat.to_screen([y0 + k, y0]);
        let b = seat.to_screen([y0 + k + (y1 - y0) * f, y0 + (y1 - y0) * f]);
        pen.line(a, b, 0.9 * u, ink(c.seat, 0.22));
    }
}

/// The winner's half ruled round with a pen line from the middle of their edge both ways (a match's win:
/// a double rule).
fn half(pen: &mut Pen, g: &Game, c: Cheer) {
    let u = g.u;
    let seat = g.seats.seat(c.seat.min(1));
    let [w, d] = seat.size();
    let rules: &[f64] = if c.big { &[7.0, 14.0] } else { &[7.0] };
    for (j, m) in rules.iter().enumerate() {
        let m = m * u;
        let f = ease((c.age - 0.15 - j as f64 * 0.25) / 0.9);
        if f <= 0.0 {
            continue;
        }
        for side in [1.0, -1.0] {
            let x0 = w * 0.5;
            let xe = if side > 0.0 { w - m } else { m };
            let legs = [
                ([x0, m], [xe, m]),
                ([xe, m], [xe, d - m]),
                ([xe, d - m], [x0, d - m]),
            ];
            let total: f64 = legs.iter().map(|(a, b)| crate::game::dist(*a, *b)).sum();
            let mut left = total * f;
            for (a, b) in legs {
                let l = crate::game::dist(a, b);
                if left <= 0.0 || l <= 0.0 {
                    break;
                }
                let t = (left / l).min(1.0);
                let e = [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
                pen.line(
                    seat.to_screen(a),
                    seat.to_screen(e),
                    if c.big { 1.8 } else { 1.4 } * u,
                    ink(c.seat, 0.85),
                );
                left -= l;
            }
        }
    }
}
