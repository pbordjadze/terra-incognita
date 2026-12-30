//! The cloth's marks of the game round the houses: each side's store (25 places, a seed printed in each
//! captured, the empty places a seed's outline, the 25th place the chief), framed when it wins, faded when
//! it loses; each side's seat, a figure on an Asante stool: leaning in, a hand out to the houses, when it is
//! that side's turn, sitting back when it waits, standing at a win; the toy's player crowned with mate
//! masie (wisdom), one to three, for its strength, a person's figure without; and at the end each side's
//! count printed big in its store, over its seeds faded back.

use crate::draw::{wet, Look, FRESH, OLD};
use crate::layout::Layout;
use crate::play::Table;
use crate::print::{hash, Cut, Press, Printer};
use crate::stamps;
use std::f64::consts::PI;

/// A store's empty place: a seed's outline.
const EMPTY: &[Cut] = &[
    Cut::Bar([-0.28, 0.0], [0.28, 0.0], 0.72),
    Cut::Hole([-0.26, 0.0], 0.56),
    Cut::Hole([0.0, 0.0], 0.56),
    Cut::Hole([0.26, 0.0], 0.56),
];

/// Both sides' stores and seats.
pub fn marks(p: &mut Printer, l: &Layout, tb: &Table, look: &Look, t: f64, cuts: &mut Vec<Cut>) {
    for side in 0..2u8 {
        store(p, l, tb, look, t, side);
        seat(p, l, tb, look, t, side, cuts);
    }
    counts(p, l, tb, look, cuts);
}

fn store(p: &mut Printer, l: &Layout, tb: &Table, look: &Look, t: f64, side: u8) {
    let s = &tb.shown;
    let u = l.u;
    let n = s.stores[side as usize] as usize;
    let landed = s.store_fresh[side as usize];
    let w = wet(t, landed);
    let turn = if side == 0 { 0.0 } else { PI };
    let mut dye = look.dye(side, 0.55, FRESH + 0.08);
    if let Some((w, since)) = look.end {
        // the game over, the store's seeds fade back under its count: the loser's furthest, as the
        // winner's is framed
        let to = if w == Some(side) { 0.3 } else { 0.2 };
        dye += (to - dye) * (since / 0.8).clamp(0.0, 1.0);
    }
    for i in 0..n.max(25) {
        let at = l.slot(side, i);
        let id = hash(i as u64 + 1000, side as u64);
        if i < n {
            let w = if i + 4 >= n { w } else { 0.0 };
            p.stamp(
                stamps::SEED,
                Press {
                    at,
                    size: 0.13 * u,
                    turn: turn + 0.4,
                    dye,
                    wet: w,
                    id,
                },
            );
        } else if i == 24 {
            p.stamp(
                stamps::ADINKRAHENE,
                Press {
                    at,
                    size: 0.14 * u,
                    turn,
                    dye: OLD,
                    wet: 0.0,
                    id,
                },
            );
        } else {
            // an empty place: a seed's outline, waiting to be filled
            p.stamp(
                EMPTY,
                Press {
                    at,
                    size: 0.13 * u,
                    turn: turn + 0.4,
                    dye: OLD * 0.8,
                    wet: 0.0,
                    id,
                },
            );
        }
    }
    // seeds landing: the thud of a stamp pressed down round them
    let since = t - landed;
    if (0.0..0.4).contains(&since) && n > 0 {
        let at = l.slot(side, n - 1);
        let k = since / 0.4;
        p.dry(
            stamps::ADINKRAHENE,
            at,
            (0.25 + 0.2 * k) * u,
            0.0,
            0.9 * (1.0 - k),
        );
    }
    if let Some((Some(w), since)) = look.end {
        if w == side {
            frame(p, l, side, since);
        }
    }
}

/// The winner's store framed: a double ruled frame printed round it, pull by pull.
fn frame(p: &mut Printer, l: &Layout, side: u8, since: f64) {
    let u = l.u;
    let (x0, x1) = (l.x0 + 1.0 * u + 0.08 * u, l.x0 + 5.0 * u - 0.08 * u);
    let (y0, y1) = (l.rule(1.0) - 0.06 * u, l.rule(3.0) + 0.06 * u);
    let sides = [
        ([x0, y0], [x1, y0]),
        ([x1, y0], [x1, y1]),
        ([x1, y1], [x0, y1]),
        ([x0, y1], [x0, y0]),
    ];
    for (k, (a, b)) in sides.iter().enumerate() {
        if since < 0.2 + 0.15 * k as f64 {
            break;
        }
        p.comb(
            l.turn(side, *a),
            l.turn(side, *b),
            2,
            0.06 * u,
            0.02 * u + 0.3,
            9.0 * u,
            FRESH,
            hash(k as u64, 0xF4A + side as u64),
        );
    }
}

/// A figure's pose, in the stamp's frame upside down (x across, y down from the head, a square's side 1).
/// The points: head,
/// shoulders (left, right), neck, hip, elbows and hands (left, right), knees (left, right), feet (left,
/// right), and the stool's offset in y.
#[derive(Clone, Copy, Debug)]
struct Pose([[f64; 2]; 14]);

/// Sitting back on the stool, the hands on the knees: waiting.
const SIT: Pose = Pose([
    [0.0, -0.5],
    [-0.22, -0.28],
    [0.22, -0.28],
    [0.0, -0.26],
    [0.0, 0.1],
    [-0.31, 0.04],
    [-0.22, 0.17],
    [0.31, 0.04],
    [0.22, 0.17],
    [-0.25, 0.18],
    [0.25, 0.18],
    [-0.29, 0.7],
    [0.29, 0.7],
    [0.0, 0.0],
]);

/// Sitting up, larger, one hand raised high with a seed in it: to move.
const RAISE: Pose = Pose([
    [0.0, -0.52],
    [-0.22, -0.3],
    [0.22, -0.3],
    [0.0, -0.28],
    [0.0, 0.1],
    [-0.31, 0.04],
    [-0.22, 0.17],
    [0.5, -0.42],
    [0.5, -0.8],
    [-0.25, 0.18],
    [0.25, 0.18],
    [-0.29, 0.7],
    [0.29, 0.7],
    [0.0, 0.0],
]);

/// Stood up off the stool, both hands up: the winner.
const STAND: Pose = Pose([
    [0.0, -0.64],
    [-0.22, -0.42],
    [0.22, -0.42],
    [0.0, -0.4],
    [0.0, 0.08],
    [-0.46, -0.56],
    [-0.5, -0.86],
    [0.46, -0.56],
    [0.5, -0.86],
    [-0.12, 0.1],
    [0.12, 0.1],
    [-0.18, 0.62],
    [0.18, 0.62],
    [0.0, 0.34],
]);

/// Sunk on the stool, the head down: the side that lost.
const SLUMP: Pose = Pose([
    [0.0, -0.3],
    [-0.2, -0.14],
    [0.2, -0.14],
    [0.0, -0.12],
    [0.0, 0.12],
    [-0.28, 0.1],
    [-0.14, 0.2],
    [0.28, 0.1],
    [0.14, 0.2],
    [-0.25, 0.2],
    [0.25, 0.2],
    [-0.29, 0.7],
    [0.29, 0.7],
    [0.0, 0.0],
]);

impl Pose {
    fn toward(self, to: Pose, k: f64) -> Pose {
        let mut out = self;
        for (o, b) in out.0.iter_mut().zip(to.0) {
            o[0] += (b[0] - o[0]) * k;
            o[1] += (b[1] - o[1]) * k;
        }
        out
    }

    fn mirrored(mut self) -> Pose {
        self.0.swap(1, 2);
        self.0.swap(5, 7);
        self.0.swap(6, 8);
        self.0.swap(9, 10);
        self.0.swap(11, 12);
        for q in self.0.iter_mut() {
            q[0] = -q[0];
        }
        self
    }

    fn head(&self) -> [f64; 2] {
        self.0[0]
    }
}

/// A figure in `pose` on its Asante stool, cut as one stamp.
fn figure(pose: &Pose, out: &mut Vec<Cut>) {
    let [head, sl, sr, neck, hip, el, hl, er, hr, kl, kr, fl, fr, st] = pose.0;
    let arm = |s: [f64; 2]| [s[0] * 1.2, s[1]];
    // the higher hand (the raised one) holds the seed
    let up = if hl[1] < hr[1] { hl } else { hr };
    out.extend_from_slice(&[
        // head and shoulders
        Cut::Disc(head, 0.16),
        Cut::Bar(sl, sr, 0.075),
        // the body, in its cloth worn over a shoulder
        Cut::Bar(neck, hip, 0.17),
        // arms
        Cut::Bar(arm(sl), el, 0.06),
        Cut::Bar(arm(sr), er, 0.06),
        Cut::Bar(el, hl, 0.055),
        Cut::Bar(er, hr, 0.055),
        Cut::Disc(hl, 0.06),
        Cut::Disc(hr, 0.06),
        // what the raised hand holds: a seed, once the hand is up
        Cut::Bar(
            [up[0] - 0.04, up[1] - 0.07],
            [up[0] + 0.04, up[1] - 0.07],
            0.1 * ((-0.4 - up[1]) / 0.4).clamp(0.0, 1.0),
        ),
        // lap
        Cut::Bar(kl, kr, 0.07),
        // legs down past the stool, the feet out
        Cut::Bar(kl, fl, 0.06),
        Cut::Bar(kr, fr, 0.06),
        Cut::Bar(fl, [fl[0] - 0.11, fl[1] + 0.02], 0.045),
        Cut::Bar(fr, [fr[0] + 0.11, fr[1] + 0.02], 0.045),
    ]);
    stool(out, st[1]);
}

/// An Asante stool: the curved seat, its middle post and two side posts, the base (offset `dy`).
fn stool(out: &mut Vec<Cut>, dy: f64) {
    let y = |v: f64| v + dy;
    out.extend_from_slice(&[
        Cut::Bar([-0.2, y(0.3)], [-0.1, y(0.34)], 0.035),
        Cut::Bar([-0.1, y(0.34)], [0.1, y(0.34)], 0.035),
        Cut::Bar([0.1, y(0.34)], [0.2, y(0.3)], 0.035),
        Cut::Bar([0.0, y(0.36)], [0.0, y(0.58)], 0.06),
        Cut::Bar([-0.14, y(0.38)], [-0.14, y(0.58)], 0.022),
        Cut::Bar([0.14, y(0.38)], [0.14, y(0.58)], 0.022),
        Cut::Bar([-0.2, y(0.61)], [0.2, y(0.61)], 0.04),
    ]);
}

/// How `side`'s figure sits now: its pose, its size (squares) and its dye. Waiting it sits back, small and
/// faded; to move it sits up, larger, freshly dipped, a hand raised with a seed in it; at the end the winner
/// stands, both hands up, and the other sinks.
fn bearing(look: &Look, side: u8) -> (Pose, f64, f64) {
    let lit = look.lit[side as usize & 1];
    let mut pose = SIT.toward(RAISE, lit);
    let mut size = 0.86 + 0.34 * lit;
    let mut dye = look.dye(side, 0.32, FRESH);
    if let Some((w, since)) = look.end {
        let k = (since / 0.5).clamp(0.0, 1.0);
        let k = k * k * (3.0 - 2.0 * k);
        let (to, sz, dy) = match w {
            Some(w) if w == side => (STAND, 1.15, FRESH),
            Some(_) => (SLUMP, 0.8, 0.24),
            None => (SIT, 0.95, 0.6),
        };
        pose = SIT.toward(to, k);
        size = 0.95 + (sz - 0.95) * k;
        dye = 0.6 + (dy - 0.6) * k;
    }
    (pose, size, dye)
}

/// A side's seat: the toy's player (its crown of mate masie, one to three, its strength), or a person.
#[allow(clippy::too_many_arguments)] // (a seat printed is all of these at once)
fn seat(
    p: &mut Printer,
    l: &Layout,
    tb: &Table,
    look: &Look,
    t: f64,
    side: u8,
    cuts: &mut Vec<Cut>,
) {
    let u = l.u;
    let mid = l.strength(side);
    // printed upright for whoever looks at it: each person their own figure, one person both (the toy's
    // across from them), and the toy playing itself both for the phone's own way up
    let to = match tb.human {
        [true, true] if !tb.alone() => side,
        [false, true] if !tb.alone() => 1,
        _ => 0,
    };
    let turn = if to == 0 { PI } else { 0.0 };
    let sgn = if to == 0 { -1.0 } else { 1.0 };
    let (mut pose, size, dye) = bearing(look, side);
    if sgn * (mid[0] - 0.5 * l.w) > 0.0 {
        // the raised hand toward the cloth's middle, never off the screen's edge
        pose = pose.mirrored();
    }
    cuts.clear();
    figure(&pose, cuts);
    p.stamp(
        cuts,
        Press {
            at: mid,
            size: size * u,
            turn,
            dye,
            wet: 0.0,
            id: 81 + side as u64,
        },
    );
    if !tb.toy_plays(side) {
        // a person sits here: no crown
        return;
    }
    // its crown over its head: a mate masie for each step of wisdom, an empty dent for each it hasn't
    let level = tb.wise[side as usize].min(2);
    let fresh = wet(t, tb.wise_at[side as usize]);
    let head = pose.head();
    cuts.clear();
    stamps::mate_masie(cuts);
    for k in 0..3usize {
        let o = [
            head[0] * size * u + (k as f64 - 1.0) * 0.26 * u,
            head[1] * size * u - 0.3 * u,
        ];
        let at = [mid[0] + sgn * o[0], mid[1] + sgn * o[1]];
        if k <= level {
            let w = if k == level { fresh } else { 0.0 };
            p.stamp(
                cuts,
                Press {
                    at,
                    size: 0.12 * u,
                    turn,
                    dye: dye.max(0.45),
                    wet: w,
                    id: hash(k as u64, 31 + side as u64),
                },
            );
        } else {
            p.dry(cuts, at, 0.12 * u, turn, 0.7);
        }
    }
}

/// At a game's end, each side's count printed big in its store, facing its player: the winner's large and
/// freshly dipped, filling the store's depth, the other's small and pale (a draw, both the same).
pub fn counts(p: &mut Printer, l: &Layout, tb: &Table, look: &Look, cuts: &mut Vec<Cut>) {
    let Some((w, since)) = look.end else {
        return;
    };
    let since = since - 0.35;
    if since < 0.0 {
        return;
    }
    let u = l.u;
    for side in 0..2u8 {
        let n = tb.shown.stores[side as usize];
        let (size, dye) = match w {
            Some(w) if w == side => (0.95, FRESH),
            Some(_) => (0.55, 0.4),
            None => (0.75, 0.6),
        };
        let digits: Vec<u8> = n.to_string().bytes().map(|b| b - b'0').collect();
        let pitch = 1.25 * size * u;
        let first = -0.5 * (digits.len() as f64 - 1.0) * pitch;
        let turn = if side == 0 { 0.0 } else { PI };
        for (i, &d) in digits.iter().enumerate() {
            let mid = l.store(0);
            let q = [mid[0] + first + i as f64 * pitch, mid[1]];
            cuts.clear();
            stamps::digit(d, cuts);
            p.stamp(
                cuts,
                Press {
                    at: l.turn(side, q),
                    size: size * u,
                    turn,
                    dye,
                    wet: wet(since, 0.0),
                    id: hash(i as u64, 0xC0 + side as u64),
                },
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_mover_s_figure_is_larger_darker_and_its_hand_up_and_the_winner_stands() {
        let look = |lit: [f64; 2], end| Look { lit, end };
        let (wait, ws, wd) = bearing(&look([1.0, 0.0], None), 1);
        let (go, gs, gd) = bearing(&look([1.0, 0.0], None), 0);
        assert!(gs > ws * 1.3 && gd > wd * 2.0);
        // the hand above the head, the waiting one's on its knee
        assert!(go.0[8][1] < go.head()[1] && wait.0[8][1] > 0.0);
        let won = look([1.0, 0.0], Some((Some(0), 2.0)));
        let (stand, ss, _) = bearing(&won, 0);
        let (_, ls, ld) = bearing(&won, 1);
        assert!(stand.head()[1] < SIT.head()[1] - 0.1 && ss > ls && ld < 0.3);
    }
}
