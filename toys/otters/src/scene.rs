//! What one drawing's cels hold, from the water's moving marks up to the score: streaks running with the
//! current, eelgrass leaning in it, the two channel buoys leaning too (a buoy in a tidal channel leans
//! downstream, and stands up at slack water: the round's clock), each otter's shadow and ripple, the
//! count-in's rings between the two heads, the empty halves of a shell just eaten sinking, each player's
//! score as three big clam shells beside their own otter in their own colour, the otters, and a paw
//! reaching across.

use crate::cel::{ellipse, Cels, Rgb, INK};
use crate::cue;
use crate::game::{Doing, Game};
use crate::otter::{self, Mood, Pen, COATS};
use std::f32::consts::TAU;
use toy_kit::rounds::{Match, Outcome, Stage};

/// Each player's colour: the near one's the print's red-orange, the far one's its cream (the print's
/// blue-green dye sank into the water's blue, and a won shell read as an empty one). Their stones are
/// washed with it and their score is painted in it.
pub const MARKS: [Rgb; 2] = [[0.93, 0.42, 0.18], [0.99, 0.9, 0.6]];
use toy_kit::seats::Seats;

/// Where things fall, in points.
#[derive(Clone, Copy, Debug)]
pub struct Layout {
    pub w: f64,
    pub h: f64,
    pub ppp: f32,
    /// The banks' width.
    pub bank: f64,
    /// Points an otter unit.
    pub k: f64,
    /// The channel runs down the screen.
    pub down: bool,
}

impl Layout {
    pub fn of(seats: &Seats, w: f64, h: f64, ppp: f64) -> Layout {
        let short = w.min(h).max(1.0);
        let bank = 0.085 * short;
        let [a, d] = seats.seat(0).size();
        let k = (d * 0.78 / 3.0).min((a - 2.0 * bank) / 2.3).max(1.0);
        Layout {
            w,
            h,
            ppp: ppp as f32,
            bank,
            k,
            down: h >= w,
        }
    }

    pub fn pen(&self, seats: &Seats, i: usize) -> Pen {
        let seat = *seats.seat(i);
        let [a, d] = seat.size();
        Pen {
            seat,
            origin: [a * 0.5, d * 0.955 - 3.0 * self.k],
            k: self.k,
            ppp: self.ppp,
            sx: 1.0,
        }
    }

    /// A point given along the channel (0..1, toward the second seat's end) and across it (0..1), in
    /// pixels.
    fn chan(&self, along: f64, across: f64) -> [f32; 2] {
        let p = if self.down {
            [across * self.w, (1.0 - along) * self.h]
        } else {
            // on its side the first seat is on the right
            [(1.0 - along) * self.w, across * self.h]
        };
        [p[0] as f32 * self.ppp, p[1] as f32 * self.ppp]
    }

    /// The channel's way toward the second seat, as a screen direction.
    fn up(&self) -> [f32; 2] {
        if self.down {
            [0.0, -1.0]
        } else {
            [-1.0, 0.0]
        }
    }

    fn length(&self) -> f64 {
        if self.down {
            self.h
        } else {
            self.w
        }
    }

    fn width(&self) -> f64 {
        if self.down {
            self.w
        } else {
            self.h
        }
    }

    /// The two buoys' places, in pixels: on the middle line, toward either bank.
    pub fn buoys(&self) -> [[f32; 2]; 2] {
        [self.chan(0.5, 0.2), self.chan(0.5, 0.8)]
    }
}

/// A tiny deterministic noise: the same marks in the same places.
pub fn hash(a: f32, b: f32) -> f32 {
    let x = (a * 127.1 + b * 311.7).sin() * 43_758.547;
    x - x.floor()
}

/// One drawing's inputs.
pub struct Shot<'a> {
    pub game: &'a Game,
    pub seats: &'a Seats,
    pub at: Layout,
    pub m: &'a Match,
    /// Each half played by a finger this match, has reached across this match, seconds since touched.
    pub played: [bool; 2],
    pub reached: [bool; 2],
    pub quiet: [f64; 2],
    /// The drawing's time (seconds, stepped as the drawings are).
    pub t: f32,
    /// Seconds since the last count-in beat (the buoys' bells).
    pub bell: f32,
}

impl Shot<'_> {
    pub fn lay(&self, c: &mut Cels) {
        c.clear();
        c.ink_pt = (1.7 * self.at.k / 110.0).clamp(1.1, 2.6) as f32;
        self.streaks(c);
        self.eelgrass(c);
        let pens = [self.at.pen(self.seats, 0), self.at.pen(self.seats, 1)];
        for i in 0..2 {
            otter::wake(c, pens[i], &self.game.otters[i], self.t + 0.37 * i as f32);
        }
        self.buoys(c);
        self.count_in(c, &pens);
        for i in 0..2 {
            sinking(c, pens[i], self.game.otters[i].dropped as f32, i);
        }
        let (joy, glum) = self.moods();
        let champ = matches!(self.m.stage(), Stage::Won { .. });
        for i in 0..2 {
            if joy[i] && champ {
                self.rays(c, pens[i]);
            }
        }
        self.tally(c, &pens);
        for i in 0..2 {
            let mood = Mood {
                t: self.t + if joy[i] { 0.0 } else { 1.3 * i as f32 },
                joy: joy[i],
                glum: glum[i],
                stone: self.game.on[crate::game::STONE],
                champ,
                mark: MARKS[i],
            };
            otter::draw(c, pens[i], &self.game.otters[i], &COATS[i], mood);
        }
        for i in 0..2 {
            self.reach(c, &pens, i);
        }
        self.gloves(c, &pens);
    }

    /// The white glove on each half that needs showing what to do (`cue.rs`): knocking before the match,
    /// through the count-in, on a half no one has played yet and on a player's half gone quiet; and in a
    /// match's first two rounds, until a player has reached across once, sweeping toward the other's shell
    /// while it is open.
    fn gloves(&self, c: &mut Cels, pens: &[Pen; 2]) {
        let stage = self.m.stage();
        for i in 0..2 {
            let o = &self.game.otters[i];
            let other = &self.game.otters[1 - i];
            let up = matches!(o.doing, Doing::Pounding | Doing::Eating { .. });
            let knock = up
                && match stage {
                    Stage::Ready | Stage::Countdown { .. } => true,
                    Stage::Playing { for_s } if !self.played[i] => for_s < 5.0 || for_s % 8.0 < 2.0,
                    Stage::Playing { .. } => {
                        self.quiet[i] > 3.0 && matches!(o.doing, Doing::Pounding)
                    }
                    _ => false,
                };
            let steal = matches!(stage, Stage::Playing { .. })
                && self.played[i]
                && !self.reached[i]
                && self.m.round() <= 2
                && self.game.on[crate::game::STEAL]
                && other.takeable()
                && o.reach.is_none()
                && up;
            // the glove's beat a little apart in the two halves
            let t = self.t + 0.25 * i as f32;
            if steal {
                cue::reach(c, pens[i], pens[1 - i], t);
            } else if knock {
                cue::knock(c, pens[i], t);
            }
        }
    }

    /// The count-in between the two heads, where they meet: as many rings on the water as beats to come,
    /// the newest swelling out on its bell; and at the go, a splash out to both banks, drawn on the go's own
    /// drawing, before either otter has moved.
    fn count_in(&self, c: &mut Cels, pens: &[Pen; 2]) {
        let a = pens[0].p(0.0, 3.05);
        let b = pens[1].p(0.0, 3.05);
        let mid = [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5];
        let k = pens[0].px(1.0);
        let swell = (1.0 - self.bell / 0.4).max(0.0);
        match self.m.stage() {
            Stage::Countdown { left } => {
                let n = left.ceil().clamp(0.0, 5.0) as usize;
                for j in 0..n {
                    let grow = if j + 1 == n { 0.12 * swell } else { 0.0 };
                    let rr = k * (0.72 + 0.3 * j as f32 + grow);
                    let ring = ellipse(mid, [rr, rr], 36, 0.0);
                    c.line(&ring, true, 4.4, INK, 0.85);
                    c.line(&ring, true, 2.6, [0.97, 0.94, 0.85], 1.0);
                }
            }
            Stage::Playing { for_s } if for_s < 0.6 => {
                let v = (for_s / 0.6) as f32;
                let up = self.at.up();
                let side = [-up[1], up[0]];
                // the splash runs out sideways, toward the banks, clear of the two otters
                for s in [-1.0f32, 1.0] {
                    for j in 0..7 {
                        let ang = (j as f32 / 6.0 - 0.5) * 1.4;
                        let (sn, co) = ang.sin_cos();
                        let d = [side[0] * s * co + up[0] * sn, side[1] * s * co + up[1] * sn];
                        let r0 = k * (0.55 + 0.6 * v);
                        let r1 = r0 + k * 0.35 * (1.0 - v * 0.5);
                        let p0 = [mid[0] + d[0] * r0, mid[1] + d[1] * r0];
                        let p1 = [mid[0] + d[0] * r1, mid[1] + d[1] * r1];
                        c.line(&[p0, p1], false, 4.0, INK, 0.8 * (1.0 - v));
                        c.line(&[p0, p1], false, 2.4, [0.97, 0.94, 0.85], 1.0 - v);
                    }
                }
            }
            _ => {}
        }
    }

    /// Round the match's winner, the period's glory: rays out from behind it into the water, turning slowly
    /// (no flash: they hold their paint, only turn). Each ray stops short of the score's column, the bank and
    /// the screen's edge, and the middle where the other otter lies, so the burst stays in the winner's own
    /// open water and the shells over it read.
    fn rays(&self, c: &mut Cels, pen: Pen) {
        let spin = self.t * 0.35;
        let room = room(pen, self.at);
        // the open water's edges, in the otter's units
        let right = room - 0.1;
        let left = score_x(room) + 0.45;
        let (low, high) = (-0.05, 3.15);
        let at0 = [0.0f32, 1.75];
        for j in 0..20 {
            let a = spin + TAU * j as f32 / 20.0;
            let (x, y) = (a.cos(), a.sin());
            let mut r1 = 2.2f32;
            if x > 1e-3 {
                r1 = r1.min((right - at0[0]) / x);
            } else if x < -1e-3 {
                r1 = r1.min((left - at0[0]) / x);
            }
            if y > 1e-3 {
                r1 = r1.min((high - at0[1]) / y);
            } else if y < -1e-3 {
                r1 = r1.min((low - at0[1]) / y);
            }
            let r0 = 0.62;
            if r1 - r0 < 0.3 {
                continue;
            }
            // a long wedge, wide at its root, as a cartoon's burst of glory is cut
            let w = 0.1 * r1.min(1.4);
            let p = |r: f32, w: f32| pen.p(at0[0] + x * r - y * w, at0[1] + y * r + x * w);
            let wedge = [p(r0, -w), p(r1, -0.03), p(r1, 0.03), p(r0, w)];
            c.shape(&wedge, [0.98, 0.9, 0.62]);
        }
    }

    /// Who is pleased and who isn't: the round's winner claps, the loser hangs its head; at the match's
    /// end, the same, longer.
    fn moods(&self) -> ([bool; 2], [bool; 2]) {
        let of = |o: Outcome| match o {
            Outcome::Seat(i) if i < 2 => ([i == 0, i == 1], [i == 1, i == 0]),
            _ => ([false; 2], [false; 2]),
        };
        match self.m.stage() {
            Stage::Point { outcome, .. } | Stage::Won { outcome, .. } => of(outcome),
            _ => ([false; 2], [false; 2]),
        }
    }

    fn streaks(&self, c: &mut Cels) {
        let flow = self.game.flow();
        let len = self.at.length().max(1.0);
        let px = self.at.ppp;
        let up = self.at.up();
        let bank = self.at.bank / self.at.width().max(1.0);
        // the drift in points so far: the current's speed times the time, kept small
        let drift = (self.game.tide as f32 * 34.0 * flow) as f64;
        for k in 0..22 {
            let kf = k as f32;
            let across = bank + 0.04 + (1.0 - 2.0 * bank - 0.08) * hash(kf, 1.0) as f64;
            let along = (hash(kf, 2.0) as f64 + (drift + self.t as f64 * 8.0 * flow as f64) / len)
                .rem_euclid(1.0);
            let p = self.at.chan(along, across);
            let l = (22.0 + 26.0 * hash(kf, 3.0)) * px * (0.4 + 0.6 * flow.abs());
            // a painted water line: a long shallow wave, as cartoon water's highlights are
            let side = [-up[1], up[0]];
            let amp = 2.0 * px;
            let wave: [[f32; 2]; 9] = std::array::from_fn(|i| {
                let u = i as f32 / 8.0 - 0.5;
                let w = amp * (u * 4.0 * std::f32::consts::PI).sin();
                [
                    p[0] + up[0] * l * u + side[0] * w,
                    p[1] + up[1] * l * u + side[1] * w,
                ]
            });
            c.line(&wave, false, 1.6, [0.88, 0.92, 0.96], 0.6);
        }
    }

    fn eelgrass(&self, c: &mut Cels) {
        let flow = self.game.flow();
        let up = self.at.up();
        let side = [-up[1], up[0]];
        let px = self.at.ppp;
        let bank = self.at.bank / self.at.width().max(1.0);
        for k in 0..14 {
            let kf = k as f32 + 40.0;
            let across = if k % 2 == 0 {
                bank + 0.03 + 0.09 * hash(kf, 1.0) as f64
            } else {
                1.0 - bank - 0.03 - 0.09 * hash(kf, 1.0) as f64
            };
            let root = self.at.chan(hash(kf, 2.0) as f64, across);
            let l = (26.0 + 22.0 * hash(kf, 3.0)) * px;
            let sway = (self.t * 1.7 + kf).sin() * 0.25;
            let mut pts = [[0.0f32; 2]; 5];
            for (i, q) in pts.iter_mut().enumerate() {
                let u = i as f32 / 4.0;
                let lean = flow * u * u * 0.9;
                let wig = sway * u;
                *q = [
                    root[0] + (up[0] * lean + side[0] * (wig + 0.25 * u)) * l,
                    root[1] + (up[1] * lean + side[1] * (wig + 0.25 * u)) * l,
                ];
            }
            c.line(&pts, false, 3.4, INK, 0.8);
            c.line(&pts, false, 2.0, [0.35, 0.5, 0.4], 1.0);
        }
    }

    fn buoys(&self, c: &mut Cels) {
        let flow = self.game.flow();
        let up = self.at.up();
        let px = self.at.ppp;
        let r = (15.0 * self.at.k / 110.0).clamp(9.0, 22.0) as f32 * px;
        let bob = if self.bell < 0.35 {
            1.0 - self.bell / 0.35
        } else {
            0.0
        };
        for (j, p) in self.at.buoys().into_iter().enumerate() {
            let col: Rgb = if j == 0 {
                [0.86, 0.26, 0.14]
            } else {
                [0.3, 0.55, 0.45]
            };
            // the wake downstream
            if flow.abs() > 0.15 {
                let back = [-up[0] * flow.signum(), -up[1] * flow.signum()];
                let side = [-up[1], up[0]];
                for s in [-1.0f32, 1.0] {
                    let a = [p[0] + side[0] * s * r, p[1] + side[1] * s * r];
                    let l = r * (1.5 + 2.5 * flow.abs());
                    let b = [
                        a[0] + back[0] * l + side[0] * s * l * 0.35,
                        a[1] + back[1] * l + side[1] * s * l * 0.35,
                    ];
                    c.line(&[a, b], false, 1.4, [0.85, 0.9, 0.95], 0.6);
                }
            }
            let base = ellipse(p, [r * 1.15, r * 1.15], 18, 0.0);
            c.paint(&base, [0.08, 0.18, 0.38], 0.4);
            // leaning downstream: the top stands off the waterline
            let lean = flow * r * 1.1;
            let top = [p[0] - up[0] * lean, p[1] - up[1] * lean];
            let s = 1.0 + 0.25 * bob;
            let body = ellipse(top, [r * s, r * s], 18, 0.0);
            c.shape(&body, col);
            let cap = ellipse(top, [r * 0.45 * s, r * 0.45 * s], 12, 0.0);
            c.shape(
                &cap,
                if j == 0 {
                    [0.95, 0.85, 0.7]
                } else {
                    [0.15, 0.25, 0.15]
                },
            );
        }
    }

    /// A paw reaching across from otter `i` to the other's chest (and back), with what it took.
    fn reach(&self, c: &mut Cels, pens: &[Pen; 2], i: usize) {
        let o = &self.game.otters[i];
        let Some(r) = o.reach else {
            return;
        };
        let out = r.out();
        let from = pens[i].p(0.38, 2.2);
        let to = pens[1 - i].p(0.0, 2.2);
        let side = pens[i].p(1.0, 2.6);
        let ease = out * out * (3.0 - 2.0 * out);
        let end = [
            from[0] + (to[0] - from[0]) * ease,
            from[1] + (to[1] - from[1]) * ease,
        ];
        // the hose bows out to the side, as a long rubber arm would
        let bow = [
            (from[0] + end[0]) * 0.5 + (side[0] - from[0]) * 0.6 * ease,
            (from[1] + end[1]) * 0.5 + (side[1] - from[1]) * 0.6 * ease,
        ];
        let mut pts = [[0.0f32; 2]; 9];
        for (k, q) in pts.iter_mut().enumerate() {
            let u = k as f32 / 8.0;
            let a = (1.0 - u) * (1.0 - u);
            let b = 2.0 * u * (1.0 - u);
            let d = u * u;
            *q = [
                a * from[0] + b * bow[0] + d * end[0],
                a * from[1] + b * bow[1] + d * end[1],
            ];
        }
        let w = pens[i].px(0.15) / self.at.ppp;
        c.line(&pts, false, w + 2.0 * c.ink_pt, INK, 1.0);
        c.line(&pts, false, w, COATS[i].fur, 1.0);
        let pr = pens[i].px(0.1);
        if r.got.is_some() {
            for s in [-1.0f32, 1.0] {
                let v = ellipse([end[0] + s * pr * 1.1, end[1]], [pr * 1.3, pr], 14, s * 0.4);
                c.shape(&v, [0.9, 0.84, 0.68]);
                let m = ellipse(
                    [end[0] + s * pr * 1.1, end[1]],
                    [pr * 0.8, pr * 0.6],
                    10,
                    s * 0.4,
                );
                c.shape(&m, [0.95, 0.62, 0.38]);
            }
        }
        let paw = ellipse(end, [pr, pr * 0.9], 12, 0.0);
        c.shape(&paw, [0.22, 0.14, 0.10]);
    }

    /// Each player's score: three big clam shells in a column on the water at their otter's side (its
    /// left, clear of the reaching arm), nearest the player first, painted in the player's colour once won;
    /// the newest pops in with a bounce on the result's beat.
    fn tally(&self, c: &mut Cels, pens: &[Pen; 2]) {
        let first = self.m.rules().first_to.clamp(1, 5);
        // a fresh point: how long since (the newest mark's pop)
        let since = match self.m.stage() {
            Stage::Point { left, .. } => Some((self.m.rules().point_pause - left) as f32),
            Stage::Won { for_s, .. } => Some(for_s as f32),
            _ => None,
        };
        let (joy, _) = self.moods();
        for (i, pen) in pens.iter().enumerate() {
            let score = self.m.scores().get(i).copied().unwrap_or(0);
            let x = score_x(room(*pen, self.at));
            let turn = pen.seat.angle() as f32;
            for k in 0..first {
                let y = 0.55 + 0.68 * k as f32;
                let won = k < score;
                let mut r = pen.px(0.27);
                if won && k + 1 == score && joy[i] {
                    if let Some(s) = since {
                        // the pop: big at once, settling in a few bounces
                        r *= 1.0 + 0.55 * (-3.0 * s).exp() * (9.0 * s).cos().abs();
                    }
                }
                scallop(c, pen.p(x, y), r, turn, MARKS[i], won);
            }
        }
    }
}

/// The open water either side of an otter, from its middle to the bank (otter units).
fn room(pen: Pen, at: Layout) -> f32 {
    let [a, _] = pen.seat.size();
    ((a * 0.5 - at.bank) / pen.k) as f32
}

/// Where the score's column of shells stands, beside the otter on its left (otter units).
fn score_x(room: f32) -> f32 {
    -(room - 0.32).clamp(0.75, 1.02)
}

/// The empty halves of the shell just eaten, dropped beside the otter, sinking and gone in a moment (they
/// are litter, not a score).
fn sinking(c: &mut Cels, pen: Pen, since: f32, i: usize) {
    if since > 1.6 {
        return;
    }
    let u = since / 1.6;
    let x = if i == 0 { 0.82 } else { 0.85 } + 0.1 * u;
    let y = 1.0 - 0.25 * u;
    let r = pen.px(0.17 * (1.0 - 0.4 * u));
    for s in [-1.0f32, 1.0] {
        let q = pen.p(x + s * 0.11, y);
        let v = ellipse(q, [r, r * 0.7], 14, s * 0.5);
        c.paint(&v, [0.95, 0.9, 0.8], 0.75 * (1.0 - u));
    }
}

/// A clam shell (a fan of ribs from its hinge), upright for its player (`turn`, clockwise), painted if won.
fn scallop(c: &mut Cels, p: [f32; 2], r: f32, turn: f32, col: Rgb, won: bool) {
    let (s, co) = turn.sin_cos();
    let rot = |x: f32, y: f32| [p[0] + co * x - s * y, p[1] + s * x + co * y];
    let mut out = Vec::with_capacity(16);
    // the hinge below, the fan above (screen y up is -y before turning)
    out.push(rot(-0.25 * r, 0.55 * r));
    out.push(rot(0.25 * r, 0.55 * r));
    for k in 0..=12 {
        let a = std::f32::consts::PI * (0.05 + 0.9 * k as f32 / 12.0);
        let rr = r * (1.0 + if k % 2 == 0 { 0.0 } else { 0.06 });
        out.push(rot(rr * a.cos(), -rr * a.sin() + 0.1 * r));
    }
    // bold against the water: a heavy ink edge round every shell, won or not, as a title card's lettering
    // is outlined to stand off a painted background
    let heavy = c.ink_pt * 3.4;
    if won {
        c.line(&out, true, heavy, INK, 1.0);
        c.paint(&out, col, 1.0);
        for k in 1..6 {
            let a = std::f32::consts::PI * (0.1 + 0.8 * k as f32 / 6.0);
            let a0 = rot(0.0, 0.45 * r);
            let b = rot(0.9 * r * a.cos(), -0.9 * r * a.sin() + 0.1 * r);
            c.ink(&[a0, b], false, 1.6);
        }
        // the light on its top edge
        let rim: Vec<[f32; 2]> = (0..=8)
            .map(|k| {
                let a = std::f32::consts::PI * (0.25 + 0.5 * k as f32 / 8.0);
                rot(0.8 * r * a.cos(), -0.8 * r * a.sin() + 0.1 * r)
            })
            .collect();
        c.line(&rim, false, c.ink_pt * 1.2, [1.0, 0.97, 0.88], 0.9);
    } else {
        // a shell still to win: its place cut in the water, dark, ringed in the player's own colour
        c.line(&out, true, heavy, INK, 0.85);
        c.paint(&out, [0.05, 0.12, 0.28], 0.3);
        let w = c.ink_pt * 1.6;
        let ring = [
            col[0] + (1.0 - col[0]) * 0.3,
            col[1] + (1.0 - col[1]) * 0.3,
            col[2] + (1.0 - col[2]) * 0.3,
        ];
        c.line(&out, true, w, ring, 1.0);
    }
}
