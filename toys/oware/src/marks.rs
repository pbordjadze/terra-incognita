//! The cloth's marks of the game round the houses: each side's store (25 places, a seed printed in each
//! captured, the 25th place the chief), framed when it wins; and each side's seat: the toy's player printed
//! in it when the toy plays that side, a figure seated on an Asante stool with a crown of mate masie
//! (wisdom), one to three, for its strength; a person's seat, the stool alone.

use crate::draw::{wet, Look, FRESH, OLD};
use crate::layout::Layout;
use crate::play::Table;
use crate::print::{hash, Cut, Press, Printer};
use crate::stamps;
use std::f64::consts::PI;

/// Both sides' stores and seats.
pub fn marks(p: &mut Printer, l: &Layout, tb: &Table, look: &Look, t: f64, cuts: &mut Vec<Cut>) {
    for side in 0..2u8 {
        store(p, l, tb, look, t, side);
        seat(p, l, tb, look, t, side, cuts);
    }
}

fn store(p: &mut Printer, l: &Layout, tb: &Table, look: &Look, t: f64, side: u8) {
    let s = &tb.shown;
    let u = l.u;
    let n = s.stores[side as usize] as usize;
    let landed = s.store_fresh[side as usize];
    let w = wet(t, landed);
    let turn = if side == 0 { 0.0 } else { PI };
    let dye = look.dye(side, 0.55, FRESH + 0.08);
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
            p.stamp(
                &[Cut::Disc([0.0, 0.0], 1.0)],
                Press {
                    at,
                    size: 0.03 * u,
                    turn,
                    dye: OLD,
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

/// A figure seated on a stool, in the seat's frame (x across, y toward the board, a square's side 1):
/// the head toward the player's edge, so the player across the cloth sees it sitting up facing them.
fn figure(out: &mut Vec<Cut>) {
    out.extend_from_slice(&[
        // head and shoulders
        Cut::Disc([0.0, -0.5], 0.16),
        Cut::Bar([-0.22, -0.28], [0.22, -0.28], 0.075),
        // the body, in its cloth worn over a shoulder
        Cut::Bar([0.0, -0.26], [0.0, 0.1], 0.17),
        // arms, the hands on the knees
        Cut::Bar([-0.27, -0.27], [-0.31, 0.04], 0.06),
        Cut::Bar([0.27, -0.27], [0.31, 0.04], 0.06),
        Cut::Bar([-0.31, 0.04], [-0.22, 0.17], 0.055),
        Cut::Bar([0.31, 0.04], [0.22, 0.17], 0.055),
        // lap
        Cut::Bar([-0.25, 0.18], [0.25, 0.18], 0.07),
        // legs down past the stool, the feet out
        Cut::Bar([-0.25, 0.2], [-0.29, 0.7], 0.06),
        Cut::Bar([0.25, 0.2], [0.29, 0.7], 0.06),
        Cut::Bar([-0.29, 0.72], [-0.4, 0.74], 0.045),
        Cut::Bar([0.29, 0.72], [0.4, 0.74], 0.045),
    ]);
    stool(out, 0.0);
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

/// A side's seat.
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
    let turn = if side == 0 { 0.0 } else { PI };
    let sgn = if side == 0 { 1.0 } else { -1.0 };
    cuts.clear();
    if !tb.toy_plays(side) {
        // a person sits here: their stool, the seat taken
        stool(cuts, -0.45);
        let press = Press {
            at: mid,
            size: 1.6 * u,
            turn,
            dye: look.dye(side, 0.25, 0.5),
            wet: 0.0,
            id: 91 + side as u64,
        };
        p.stamp(cuts, press);
        return;
    }
    figure(cuts);
    p.stamp(
        cuts,
        Press {
            at: [mid[0], mid[1] + sgn * 0.06 * u],
            size: u,
            turn,
            dye: look.dye(side, 0.5, FRESH),
            wet: 0.0,
            id: 81 + side as u64,
        },
    );
    // its crown: a mate masie for each step of wisdom, an empty dent for each it hasn't
    let level = tb.wise[side as usize].min(2);
    let fresh = wet(t, tb.wise_at[side as usize]);
    cuts.clear();
    stamps::mate_masie(cuts);
    for k in 0..3usize {
        let o = [(k as f64 - 1.0) * 0.32 * u, -0.8 * u];
        let at = [mid[0] + sgn * o[0], mid[1] + sgn * o[1]];
        if k <= level {
            let w = if k == level { fresh } else { 0.0 };
            p.stamp(
                cuts,
                Press {
                    at,
                    size: 0.15 * u,
                    turn,
                    dye: FRESH,
                    wet: w,
                    id: hash(k as u64, 31 + side as u64),
                },
            );
        } else {
            p.dry(cuts, at, 0.15 * u, turn, 0.7);
        }
    }
}
