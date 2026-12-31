//! The tracing sheet: everything that moves, drawn again in pencil for every picture. The marks and pebbles
//! on the board, the two little scratched players at their edges (Notturno's scribbled figures that come
//! alive), the score along each edge as Roman tallies, the points a person may play, and the line that
//! settles a game.

use crate::contest::{Contest, REACH};
use crate::figure::figure;
use crate::pencil::{Pencil, Rng};
use crate::rules::{Board, Move, MIDDLE};
use crate::scene::Layout;
use toy_kit::rounds::Stage;

/// What the picture needs beyond the contest: the touch in progress and when things happened.
#[derive(Clone, Debug, Default)]
pub struct Marks {
    /// When each point last got its mark or pebble (for drawing it in).
    pub laid: [f64; 9],
    /// A pebble a person has taken up: from which point, and where the finger has it now (pixels).
    pub held: Option<(u8, [f64; 2])>,
    /// When the game on the board ended, and its line.
    pub ended: Option<(f64, Option<[u8; 3]>, Option<usize>)>,
    /// When a person last sat down in each seat.
    pub sat: [f64; 2],
    /// When the board was last cleared.
    pub wiped: f64,
    /// When each seat last won a round.
    pub scored: [f64; 2],
    /// The rounds the little players have won of each other while no one sits (the match counts only
    /// once someone does), so the tallies are cut from the first second.
    pub demo_score: [u32; 2],
    /// The last mark or pebble a little player put down: its seat, the point and when.
    pub by_toy: Option<(usize, u8, f64)>,
}

/// A frame for drawing a little player: its feet, its height and the way it faces.
#[derive(Clone, Copy)]
pub(crate) struct Body {
    pub o: [f64; 2],
    pub tall: f64,
    pub angle: f64,
}

impl Body {
    /// A point of the body (x right, y up from the feet, in heights) on the screen.
    pub fn at(&self, q: [f64; 2]) -> [f64; 2] {
        let (s, c) = self.angle.sin_cos();
        let (x, y) = (q[0] * self.tall, -q[1] * self.tall);
        [self.o[0] + c * x - s * y, self.o[1] + s * x + c * y]
    }
    /// A screen point in the body's frame (heights).
    pub fn local(&self, p: [f64; 2]) -> [f64; 2] {
        let (s, c) = self.angle.sin_cos();
        let (x, y) = (p[0] - self.o[0], p[1] - self.o[1]);
        [(c * x + s * y) / self.tall, -(-s * x + c * y) / self.tall]
    }
}

/// What a little player is doing.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Pose {
    /// Waiting its turn, or watching the game; `lively` its turn now.
    Rest { lively: bool },
    /// Reaching to a point on the board (a screen point), `u` of the way there.
    Reach { to: [f64; 2], u: f64, carry: bool },
    /// Arms up, bouncing.
    Cheer,
    /// Head down.
    Slump,
    /// Pointing to the board: it's the person's turn.
    Point,
    /// Hand to its chin, choosing.
    Think,
}

pub fn draw(p: &mut Pencil, c: &Contest, l: &Layout, mk: &Marks, t: f64) {
    pieces(p, c, l, mk, t);
    hints(p, c, l, mk, t);
    if let Some((at, Some(line), _)) = mk.ended {
        win_line(p, l, line, t - at);
    }
    for seat in 0..2 {
        player(p, c, l, mk, seat, t);
    }
}

/// The seat whose mark or pebble side `side` is.
fn owner(c: &Contest, side: u8) -> usize {
    c.seat_of(side)
}

fn pieces(p: &mut Pencil, c: &Contest, l: &Layout, mk: &Marks, t: f64) {
    let g = &c.game;
    // a pebble on its way in a little player's hand is drawn in the hand, not on the board
    let carried = c.reach.and_then(|r| match r.mv {
        Move::Slide(a, _) if t >= r.from => Some(a),
        _ => None,
    });
    for (i, &side) in g.cells.iter().enumerate() {
        if side == 0 || carried == Some(i as u8) || mk.held.is_some_and(|h| h.0 == i as u8) {
            continue;
        }
        let seat = owner(c, side);
        let u = ((t - mk.laid[i]) / 0.3).clamp(0.0, 1.0);
        let at = l.pts[i];
        if g.variant.moving {
            pebble(p, l, at, seat, 1.0);
        } else {
            mark(p, l, at, seat, u, i);
        }
    }
    if let Some((from, at)) = mk.held {
        if let Some(&side) = g.cells.get(from as usize).filter(|&&s| s != 0) {
            pebble(p, l, at, owner(c, side), 1.15);
        }
    }
    // the pebbles still to lay, beside their players
    if g.variant.moving {
        for seat in 0..2 {
            let side = c.side_of(seat);
            let left = 3usize.saturating_sub(g.count(side));
            let left = left
                - usize::from(c.reach.is_some_and(|r| {
                    r.seat == seat && matches!(r.mv, Move::Place(_)) && t >= r.from
                }));
            let (o, tall, angle) = l.player(seat, 0.0);
            let b = Body { o, tall, angle };
            for k in 0..left {
                let q = b.at([-0.32 + 0.32 * k as f64, 1.32]);
                pebble(p, l, q, seat, 0.8);
            }
        }
    }
}

/// A seeded wobble for point `i`: the same each drawing, so a mark keeps its shape while its line boils.
fn quirk(i: usize, k: u64) -> f64 {
    let mut r = Rng::new(i as u64 * 7919 + k * 104_729 + 17);
    r.signed()
}

/// A mark pressed into the step with a soft pencil: the bottom seat's cross, two strokes each with a
/// flick where the hand lifts; the top seat's ring, one lopsided loop begun at the top and closed past its
/// start. Drawn in over `u` of its making.
fn mark(p: &mut Pencil, l: &Layout, at: [f64; 2], seat: usize, u: f64, i: usize) {
    let r = l.span
        * if l.variant.board == Board::Wheel {
            0.09
        } else {
            0.105
        };
    p.frost(at, at, r * 1.5, i as u64);
    let (keep, keep_hand) = (p.wobble, p.hand);
    p.wobble = 1.6;
    p.hand = 1.0;
    let q = |k: u64| quirk(i, k);
    // on the wheel a cross at a diagonal rim point would lie along its spoke and the rim, reading as a
    // stray stroke: there it is drawn turned a little off both, so it stays a cross of its own
    let turn: f64 = if l.variant.board == Board::Wheel {
        let a = (at[1] - l.centre[1]).atan2(at[0] - l.centre[0]);
        let off = (a / std::f64::consts::FRAC_PI_2).rem_euclid(1.0);
        let diagonal =
            (at[0] - l.centre[0]).hypot(at[1] - l.centre[1]) > r && (off - 0.5).abs() < 0.2;
        if diagonal {
            0.42
        } else {
            0.0
        }
    } else {
        0.0
    };
    let (ts, tc) = turn.sin_cos();
    let spin = |v: [f64; 2]| {
        let d = [v[0] - at[0], v[1] - at[1]];
        [at[0] + d[0] * tc - d[1] * ts, at[1] + d[0] * ts + d[1] * tc]
    };
    if seat == 0 {
        for s in 0..2 {
            let uu = ((u - 0.5 * s as f64) * 2.0).clamp(0.0, 1.0);
            if uu <= 0.0 {
                continue;
            }
            let sx = if s == 0 { 1.0 } else { -1.0 };
            let a = [
                at[0] - sx * r * (1.0 + 0.1 * q(1 + s)),
                at[1] - r * (0.95 + 0.1 * q(3 + s)),
            ];
            let b = [
                at[0] + sx * r * (1.0 + 0.12 * q(5 + s)),
                at[1] + r * (1.0 + 0.1 * q(7 + s)),
            ];
            let bow = r * 0.09 * q(9 + s);
            let n = 7;
            let mut pts: Vec<[f64; 2]> = (0..=n)
                .map(|k| {
                    let v = k as f64 / n as f64;
                    let o = bow * (std::f64::consts::PI * v).sin();
                    [
                        a[0] + (b[0] - a[0]) * v + o,
                        a[1] + (b[1] - a[1]) * v - o * sx,
                    ]
                })
                .collect();
            // the flick as the pencil leaves the stone
            pts.push([b[0] - sx * r * 0.16, b[1] + r * 0.04]);
            let pts: Vec<[f64; 2]> = pts.into_iter().map(spin).collect();
            let keep_n = ((pts.len() as f64) * uu).ceil() as usize;
            p.layered(&pts[..keep_n.clamp(2, pts.len())], 2.9, 0.95);
        }
    } else {
        let start = -std::f64::consts::FRAC_PI_2 - 0.4 + 0.3 * q(1);
        let rr = [r * (1.02 + 0.06 * q(2)), r * (0.92 + 0.06 * q(3))];
        let n = 30;
        let lean = 0.15 * q(4);
        let pts: Vec<[f64; 2]> = (0..=n)
            .map(|k| {
                let v = k as f64 / n as f64;
                // anticlockwise, as most hands go round, and a little inward by the time it closes
                let a = start - v * std::f64::consts::TAU * 1.12;
                let shrink = 1.0 - 0.07 * v;
                let (x, y) = (rr[0] * shrink * a.cos(), rr[1] * shrink * a.sin());
                [at[0] + x + lean * y, at[1] + y]
            })
            .collect();
        let keep_n = ((pts.len() as f64) * u).ceil() as usize;
        p.layered(&pts[..keep_n.clamp(2, pts.len())], 2.7, 0.95);
    }
    p.wobble = keep;
    p.hand = keep_hand;
}

/// A pebble on the step, with its shadow: the bottom seat's a round black stone, shaded all over but for
/// its shine; the top seat's a round pebble of white marble, lightly greyed, veined, its shine lifted out.
pub fn pebble(p: &mut Pencil, l: &Layout, at: [f64; 2], seat: usize, scale: f64) {
    let r = l.span * 0.07 * scale;
    p.frost(at, at, r * 1.7, seat as u64 + 11);
    // the shadow, down and right of it
    p.hatch(
        [at[0] - r, at[1] - r * 0.6],
        [at[0] + r * 1.6, at[1] + r * 1.5],
        0.9,
        2.0,
        0.7,
        &|q| {
            let d = [
                (q[0] - at[0] - r * 0.35) / r,
                (q[1] - at[1] - r * 0.4) / (r * 0.85),
            ];
            d[0] * d[0] + d[1] * d[1] < 1.0
        },
        &|_| 0.4,
    );
    let keep = p.hand;
    p.hand = 0.5;
    if seat == 0 {
        let rr = [r * 1.06, r * 0.92];
        let ring = p.ring_pts(at, rr, 0.08);
        p.path(&ring, 1.8, 0.95);
        let inside = |q: [f64; 2]| {
            let d = [(q[0] - at[0]) / rr[0], (q[1] - at[1]) / rr[1]];
            d[0] * d[0] + d[1] * d[1] < 0.95
        };
        let shade = |q: [f64; 2]| {
            let spot =
                ((q[0] - at[0] + r * 0.38).hypot(q[1] - at[1] + r * 0.34) / (r * 0.75)).min(1.0);
            0.95 * spot * spot
        };
        p.hatch(
            [at[0] - r * 1.1, at[1] - r],
            [at[0] + r * 1.1, at[1] + r],
            -0.7,
            1.1,
            0.9,
            &inside,
            &shade,
        );
        p.hatch(
            [at[0] - r * 1.1, at[1] - r],
            [at[0] + r * 1.1, at[1] + r],
            0.7,
            1.4,
            0.8,
            &inside,
            &shade,
        );
    } else {
        // a round pebble of white marble: outlined as the dark one, filled with a light grey laid in and
        // rubbed, a grey vein across it, its shadow side a little darker and its shine lifted out
        let rr = [r * 1.04, r * 0.94];
        let ring = p.ring_pts(at, rr, 0.08);
        p.path(&ring, 1.7, 0.9);
        let inside = |q: [f64; 2]| {
            let d = [(q[0] - at[0]) / rr[0], (q[1] - at[1]) / rr[1]];
            d[0] * d[0] + d[1] * d[1] < 0.95
        };
        let shade = |q: [f64; 2]| {
            let spot =
                ((q[0] - at[0] + r * 0.38).hypot(q[1] - at[1] + r * 0.34) / (r * 1.1)).min(1.0);
            0.08 + 0.24 * spot * spot
        };
        p.hatch(
            [at[0] - r * 1.1, at[1] - r],
            [at[0] + r * 1.1, at[1] + r],
            -0.7,
            1.5,
            0.8,
            &inside,
            &shade,
        );
        // (the rubbing and the eraser are sized in points; the pebble in pixels)
        let pt = 1.0 / p.ppp.max(0.5);
        p.rub(at, r * 1.6 * pt, 0.12);
        // the vein, wandering across the stone
        let vein: Vec<[f64; 2]> = (0..=6)
            .map(|k| {
                let v = k as f64 / 6.0;
                [
                    at[0] - r * 0.75 + r * 1.5 * v,
                    at[1] + r * (0.45 - 0.8 * v + 0.12 * (v * 9.0).sin()),
                ]
            })
            .collect();
        p.path(&vein, 0.7, 0.5);
        p.lift(
            [at[0] - r * 0.5, at[1] - r * 0.45],
            [at[0] - r * 0.25, at[1] - r * 0.55],
            r * 0.36 * pt,
            0.9,
        );
    }
    p.hand = keep;
}

/// The points a person may play now, faintly ringed, gently breathing.
fn hints(p: &mut Pencil, c: &Contest, l: &Layout, mk: &Marks, t: f64) {
    if !c.persons_turn() {
        return;
    }
    let g = &c.game;
    let breathe = 0.8 + 0.2 * (t * 3.0).sin();
    let r = l.span * 0.035;
    if g.placing() {
        for m in g.moves() {
            if let Move::Place(i) = m {
                p.circle(l.pts[i as usize], r * breathe, 1.2, 0.55);
            }
        }
        return;
    }
    match mk.held {
        Some((from, _)) => {
            for to in g.slides_from(from) {
                p.circle(l.pts[to as usize], r * 1.2 * breathe, 1.0, 0.5);
                p.dab(l.pts[to as usize], 1.5, 0.4);
            }
        }
        None => {
            // the pebbles that can move: a ring round each
            for i in 0..9u8 {
                if g.cells[i as usize] == g.to_move && !g.slides_from(i).is_empty() {
                    p.circle(l.pts[i as usize], l.span * 0.095 * breathe, 1.2, 0.55);
                }
            }
        }
    }
}

/// The scratch through three in a row, cut in quickly along the board's own line: straight across the
/// square or through the wheel's middle, round the rim for three side by side on it.
fn win_line(p: &mut Pencil, l: &Layout, line: [u8; 3], age: f64) {
    let u = (age / 0.35).clamp(0.0, 1.0);
    let keep = p.hand;
    p.hand = 1.0;
    if l.variant.board == Board::Wheel && !line.contains(&MIDDLE) {
        let c = l.centre;
        let ang = |i: u8| {
            let q = l.pts[i as usize];
            (q[1] - c[1]).atan2(q[0] - c[0])
        };
        let wrap = |a: f64| {
            (a + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU) - std::f64::consts::PI
        };
        let a0 = ang(line[0]);
        let step = wrap(ang(line[1]) - a0);
        let (from, sweep) = (a0 - step * 0.3, step * 2.6 * u);
        let n = 24;
        for (k, rad) in [(0, 1.0), (1, 1.035)] {
            let rad = l.span * crate::scene::WHEEL * rad;
            let pts: Vec<[f64; 2]> = (0..=n)
                .map(|j| {
                    let a = from + sweep * j as f64 / n as f64;
                    [c[0] + rad * a.cos(), c[1] + rad * a.sin()]
                })
                .collect();
            p.path(
                &pts,
                if k == 0 { 3.6 } else { 1.2 },
                if k == 0 { 0.95 } else { 0.5 },
            );
        }
    } else {
        let a = l.pts[line[0] as usize];
        let b = l.pts[line[2] as usize];
        let d = [b[0] - a[0], b[1] - a[1]];
        let ext = 0.3;
        let s = [a[0] - d[0] * ext, a[1] - d[1] * ext];
        let e = [
            s[0] + d[0] * (1.0 + 2.0 * ext) * u,
            s[1] + d[1] * (1.0 + 2.0 * ext) * u,
        ];
        p.layered(&[s, e], 3.0, 0.95);
        let n = [-d[1] * 0.012, d[0] * 0.012];
        p.path(
            &[[s[0] + n[0], s[1] + n[1]], [e[0] + n[0], e[1] + n[1]]],
            1.2,
            0.5,
        );
    }
    p.hand = keep;
}

/// The rounds each player has won, cut beside it on the step as Roman tallies, I, II, III: the newest
/// cut in deep and large as the round is won, settling to its size; the rounds still to win a faint pip.
fn score(p: &mut Pencil, c: &Contest, b: &Body, mk: &Marks, seat: usize, t: f64) {
    let first = c.m.rules().first_to as usize;
    let won = if matches!(c.m.stage(), Stage::Ready) {
        mk.demo_score[seat]
    } else {
        c.m.scores().get(seat).copied().unwrap_or(0)
    } as usize;
    let won_at = mk.scored[seat];
    let keep = p.hand;
    p.hand = 1.0;
    for k in 0..first {
        let x = -0.42 - 0.085 * k as f64;
        if k < won {
            let newest = k + 1 == won;
            let age = if newest { t - won_at } else { 9.0 };
            let grow = (age / 0.45).clamp(0.0, 1.0);
            let big =
                1.0 + 0.5 * (1.0 - ((age - 0.45) / 0.9).clamp(0.0, 1.0)) * f64::from(age >= 0.0);
            let top = 0.05 + 0.24 * big * grow;
            // cut bold: the graphite rubbed into the cut's floor, the hard line pressed over it twice
            let (lo, hi) = (b.at([x, 0.04]), b.at([x + 0.012, top]));
            p.rub_line(lo, hi, 7.0 * big.min(1.2), 0.45);
            p.layered(&[lo, hi], 5.6 * big.min(1.2), 1.0);
            p.path(
                &[b.at([x + 0.022, 0.05]), b.at([x + 0.032, top - 0.01])],
                1.6,
                0.55,
            );
        } else {
            p.dab(b.at([x, 0.1]), 2.2, 0.55);
        }
    }
    p.hand = keep;
}

/// A little player's hand making the mark it has just put down (it stays to draw it, then goes back).
fn making(c: &Contest, l: &Layout, mk: &Marks, seat: usize, t: f64) -> Option<Pose> {
    let (s, i, at) = mk.by_toy.filter(|b| b.0 == seat && t - b.2 < 0.65)?;
    let age = t - at;
    let q = l.pts[i as usize];
    let r = l.span * 0.105;
    let k = (age / 0.3).clamp(0.0, 1.0);
    let off = if c.game.variant.moving {
        [0.0, 0.0]
    } else if s == 0 {
        // the cross: one stroke, then the other
        let v = if k < 0.5 {
            k * 4.0 - 1.0
        } else {
            (k - 0.5) * 4.0 - 1.0
        };
        if k < 0.5 {
            [v * r, v * r]
        } else {
            [-v * r, v * r]
        }
    } else {
        let a = k * std::f64::consts::TAU;
        [r * a.cos(), r * a.sin()]
    };
    let u = if age < 0.35 {
        1.0
    } else {
        1.0 - (age - 0.35) / 0.3
    };
    Some(Pose::Reach {
        to: [q[0] + off[0], q[1] + off[1]],
        u: u.clamp(0.0, 1.0),
        carry: false,
    })
}

/// What seat `seat`'s little player does now.
fn pose(c: &Contest, l: &Layout, mk: &Marks, seat: usize, t: f64) -> Pose {
    if let Some((at, _, to)) = mk.ended {
        if t - at < 2.4 || matches!(c.m.stage(), Stage::Won { .. }) {
            return match to {
                Some(w) if w == seat => Pose::Cheer,
                Some(_) => Pose::Slump,
                None => Pose::Rest { lively: false },
            };
        }
    }
    if let Some(p) = making(c, l, mk, seat, t) {
        return p;
    }
    if let Some(r) = c.reach.filter(|r| r.seat == seat && t >= r.from) {
        let u = ((t - r.from) / REACH).clamp(0.0, 1.0);
        let (to, carry) = match r.mv {
            Move::Place(i) => (l.pts[i as usize], c.game.variant.moving),
            Move::Slide(a, b) => {
                // reach to the pebble, then carry it to its new point
                if u < 0.5 {
                    (l.pts[a as usize], false)
                } else {
                    let k = (u - 0.5) * 2.0;
                    let (pa, pb) = (l.pts[a as usize], l.pts[b as usize]);
                    (
                        [pa[0] + (pb[0] - pa[0]) * k, pa[1] + (pb[1] - pa[1]) * k],
                        true,
                    )
                }
            }
        };
        let reach_u = if matches!(r.mv, Move::Slide(..)) {
            (u * 2.0).min(1.0)
        } else {
            u
        };
        return Pose::Reach {
            to,
            u: reach_u,
            carry,
        };
    }
    if c.humans[seat] && c.persons_turn() && c.seat_to_move() == seat {
        return Pose::Point;
    }
    let lively = c.game.end.is_none() && c.seat_to_move() == seat;
    if lively && !c.humans[seat] {
        return Pose::Think;
    }
    Pose::Rest { lively }
}

fn player(p: &mut Pencil, c: &Contest, l: &Layout, mk: &Marks, seat: usize, t: f64) {
    // a person's player steps aside to watch
    let aside = if c.humans[seat] {
        ((t - mk.sat[seat]) / 0.6).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let (o, tall, angle) = l.player(seat, aside);
    let b = Body { o, tall, angle };
    let pose = pose(c, l, mk, seat, t);
    p.frost(
        b.at([0.0, 0.12]),
        b.at([0.0, 0.92]),
        tall * 0.3,
        seat as u64 + 3,
    );
    // its shadow on the step, rubbed in under its feet
    p.rub_line(
        b.at([-0.14, 0.0]),
        b.at([0.18, -0.02]),
        tall / p.ppp * 0.07,
        0.3,
    );
    p.frost(
        b.at([-0.42, 0.14]),
        b.at([-0.6, 0.14]),
        tall * 0.17,
        seat as u64 + 5,
    );
    let keep = (p.touch, p.hand);
    p.hand = 1.0;
    score(p, c, &b, mk, seat, t);
    p.touch = match pose {
        Pose::Rest { lively: false } => 0.7,
        _ => 0.95,
    };
    figure(
        p,
        l,
        &b,
        pose,
        t + seat as f64 * 0.7,
        c.game.variant.moving,
        seat,
    );
    (p.touch, p.hand) = keep;
}
