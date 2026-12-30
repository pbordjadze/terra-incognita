//! The label's artwork, drawn as its separations (`plate.rs`): the sunburst ground of a firework label, the
//! board in its wooden frame with the ICF's markings, the carrommen, the queen and the striker, and each
//! player's margin (their score as beads, what they have pocketed, the toy's strength). Every mark says
//! which inks it carries; the press (`print.wgsl`) prints them.

use crate::board::{
    self, Kind, BASE_CIRCLE_R, BASE_GAP, BASE_IN, BASE_LEN, BASE_RED_R, CENTRE_R, COIN_R, HALF,
    OUTER_R, POCKETS, POCKET_R, STRIKER_R, STRIKER_U_MAX, STRIKER_V,
};
use crate::plate::{Ink, On, Plates};
use crate::table::Table;
use crate::view::{View, FRAME};
use std::f64::consts::{PI, TAU};

/// The inks of each thing: solids, flat spot inks as the labels were printed, and no screen on the board
/// (plywood under powder reads clean).
const GROUND: Ink = Ink::new(1.0, 0.0, 0.0, 0.0, 0.0);
const BORDER: Ink = Ink::new(0.0, 0.0, 1.0, 0.0, 0.0);
/// The frame: vermilion over buff, a lacquered red-brown.
const WOOD: Ink = Ink::new(0.0, 1.0, 0.0, 0.0, 0.0).buff(1.0);
const SURFACE: Ink = Ink::new(0.0, 0.0, 0.0, 0.0, 0.0).buff(1.0);
const POCKET: Ink = Ink::new(0.0, 0.0, 1.0, 1.0, 0.0);
const WHITE: Ink = Ink::PAPER;
const BLACK: Ink = Ink::new(0.0, 0.0, 1.0, 1.0, 0.0);
/// The queen: rani pink with a yellow star, nothing like the base lines' vermilion circles.
const QUEEN: Ink = Ink::new(0.0, 0.0, 0.0, 0.0, 1.0);
const STRIKER: Ink = Ink::new(1.0, 0.0, 0.0, 0.0, 0.0);
const RED: Ink = Ink::new(0.0, 1.0, 0.0, 0.0, 0.0);
const LINE: Ink = Ink::k(1.0);
const PINK: Ink = QUEEN;
/// How far (m) the striker's ghost is drawn back behind it at full power.
const PULL: f64 = 0.1;

/// What the picture needs besides the table: the clock, the sheet.
pub struct Scene<'a> {
    pub table: &'a Table,
    pub view: &'a View,
    pub t: f64,
    /// The game's winning team standing (the match over), for the margin's rosette.
    pub winner: Option<usize>,
}

pub fn draw(pl: &mut Plates, sc: &Scene) {
    let m = crate::label::Moment {
        t: sc.t,
        winner: sc.winner,
    };
    ground(pl, sc.view);
    crate::label::burst(pl, sc.view, sc.table, &m);
    frame(pl, sc.view);
    surface(pl, sc.view, sc.table);
    crate::label::draw(pl, sc.view, sc.table, &m);
    pockets(pl, sc);
    coins(pl, sc);
    crate::score::count_rings(pl, sc.view, sc.table);
    if sc.table.phase == crate::table::Phase::Aim {
        striker(pl, sc.view, sc.table.striker_at(), 1.0);
        aim(pl, sc);
    } else if sc.table.board.d[board::STRIKER].on {
        striker(pl, sc.view, sc.table.board.d[board::STRIKER].p, 1.0);
    }
}

/// The label's ground: solid chrome yellow, a vermilion rule round the sheet's edge (the sunburst is the
/// mover's: `label::burst`).
fn ground(pl: &mut Plates, v: &View) {
    let [w, h] = v.size;
    let c = [w * 0.5, h * 0.5];
    pl.rect(c, [w * 0.5 + 4.0, h * 0.5 + 4.0], 0.0, 0.0, On::All, GROUND);
}

/// The square at `half` (m) round the board's centre on the screen: its centre, half side and turn.
fn square(v: &View, half: f64) -> ([f64; 2], [f64; 2]) {
    (v.pt([0.0, 0.0]), [v.len(half), v.len(half)])
}

/// The wooden frame, mitred at the corners, in a blue label border.
fn frame(pl: &mut Plates, v: &View) {
    let (c, b) = square(v, HALF + FRAME + 0.014);
    pl.rect(c, b, v.len(0.006), 0.0, On::All, BORDER);
    pl.rect(
        c,
        [b[0] - v.len(0.006), b[1] - v.len(0.006)],
        0.0,
        0.0,
        On::Key,
        Ink::k(1.0),
    );
    let (c, b) = square(v, HALF + FRAME);
    pl.rect(c, b, v.len(0.004), 0.0, On::All, WOOD);
    // the grain along each side, and the mitres
    let o = HALF + FRAME;
    for side in 0..4 {
        for g in 0..5 {
            let d = HALF + FRAME * (0.18 + 0.16 * g as f64);
            let wob = 0.004 * ((g * 7 + side * 3) % 5) as f64;
            let a = crate::shot::turn(side, [-o + 0.03 + wob, -d]);
            let b = crate::shot::turn(side, [o - 0.05 - wob, -d]);
            pl.line(v.pt(a), v.pt(b), v.len(0.0008), On::Key, LINE);
        }
        let corner = crate::shot::turn(side, [o, o]);
        let inner = crate::shot::turn(side, [HALF, HALF]);
        pl.line(v.pt(corner), v.pt(inner), v.len(0.0012), On::Key, LINE);
    }
}

/// The playing surface and the ICF's markings: base lines and circles, arrows, the centre and outer circle.
fn surface(pl: &mut Plates, v: &View, t: &Table) {
    let (c, b) = square(v, HALF);
    pl.rect(c, b, 0.0, 0.0, On::All, SURFACE);
    let thin = v.len(0.0009).max(0.5);
    // the cushions' edge
    let e = v.len(HALF);
    for k in 0..4 {
        let a = crate::shot::turn(k, [-HALF, -HALF]);
        let bb = crate::shot::turn(k, [HALF, -HALF]);
        pl.line(v.pt(a), v.pt(bb), thin * 1.6, On::Key, LINE);
    }
    let _ = e;
    let turn_seat = t.game.turn;
    for side in 0..4 {
        // whose base lines these are (in singles the side ones are no one's)
        let seat = (0..t.seats()).find(|&i| t.turns(i) == side);
        let lit = seat == Some(turn_seat) && t.phase == crate::table::Phase::Aim;
        let lo = -HALF + BASE_IN;
        let hi = lo + BASE_GAP;
        let half = BASE_LEN * 0.5 - BASE_CIRCLE_R;
        for y in [lo, hi] {
            let a = crate::shot::turn(side, [-half, y]);
            let b = crate::shot::turn(side, [half, y]);
            if lit {
                pl.line(v.pt(a), v.pt(b), thin * 1.3, On::All, RED);
            } else {
                pl.line(v.pt(a), v.pt(b), thin, On::Key, LINE);
            }
        }
        for u in [-STRIKER_U_MAX, STRIKER_U_MAX] {
            let p = v.pt(crate::shot::turn(side, [u, STRIKER_V]));
            pl.disc(p, v.len(BASE_RED_R), On::Colour, RED);
            pl.ring(p, v.len(BASE_CIRCLE_R), thin * 1.2, On::Key, LINE);
        }
        // the arrow from the pocket toward the middle, its head at the pocket end
        let corner = crate::shot::turn(side, [-POCKETS[2][0], POCKETS[2][1]]);
        let dir = [
            -corner[0].signum() * std::f64::consts::FRAC_1_SQRT_2,
            -corner[1].signum() * std::f64::consts::FRAC_1_SQRT_2,
        ];
        let from = [
            corner[0] + dir[0] * (POCKET_R + 0.05),
            corner[1] + dir[1] * (POCKET_R + 0.05),
        ];
        let to = [from[0] + dir[0] * 0.2, from[1] + dir[1] * 0.2];
        pl.line(v.pt(from), v.pt(to), thin, On::Key, LINE);
        let head = [from[0] - dir[0] * 0.012, from[1] - dir[1] * 0.012];
        pl.tri(v.pt(head), v.pt(from), v.len(0.006), On::Key, LINE);
        let tail = [to[0] + dir[0] * 0.006, to[1] + dir[1] * 0.006];
        pl.ring(v.pt(tail), v.len(0.006), thin, On::Key, LINE);
    }
    // the middle: a star of eight points in red, the outer circle and the centre circle
    let m = v.pt([0.0, 0.0]);
    for k in 0..8 {
        let a = k as f64 * TAU / 8.0 + PI / 8.0;
        let tip = [a.cos() * (OUTER_R - 0.006), a.sin() * (OUTER_R - 0.006)];
        let base = [a.cos() * (CENTRE_R + 0.004), a.sin() * (CENTRE_R + 0.004)];
        pl.tri(v.pt(tip), v.pt(base), v.len(0.008), On::Colour, RED);
    }
    pl.ring(m, v.len(OUTER_R), thin * 1.3, On::Key, LINE);
    pl.ring(m, v.len(OUTER_R - 0.004), thin, On::Key, LINE);
    // the centre circle as a ring only: a red disc there read as a second queen
    pl.ring(m, v.len(CENTRE_R), thin * 1.2, On::Key, LINE);
    pl.ring(m, v.len(CENTRE_R * 0.55), thin, On::Key, LINE);
}

/// The pockets, and a carromman falling into one's net.
fn pockets(pl: &mut Plates, sc: &Scene) {
    let v = sc.view;
    for p in POCKETS {
        pl.disc(v.pt(p), v.len(POCKET_R), On::All, POCKET);
        pl.ring(v.pt(p), v.len(POCKET_R), v.len(0.0016), On::Key, LINE);
    }
    for i in 0..board::N {
        let age = sc.t - sc.table.fell_at[i];
        if !(0.0..0.7).contains(&age) || sc.table.board.d[i].on {
            continue;
        }
        burst(pl, v, sc.table.board.d[i].p, age / 0.7, i == board::QUEEN);
        if age > 0.35 {
            continue;
        }
        let k = 1.0 - age / 0.35;
        let p = sc.table.board.d[i].p;
        coin(pl, v, i, p, k * k * 0.8 + 0.2 * k, false);
    }
}

/// A pocket's printed burst as a carromman goes in: rays out from the pocket over the frame, growing then
/// drawn in again (a shape that moves, never a flash), pink and vermilion for the queen.
fn burst(pl: &mut Plates, v: &View, p: [f64; 2], k: f64, queen: bool) {
    let q = v.pt(p);
    let grow = (k * 3.0).min(1.0) * (1.0 - k).sqrt();
    let reach = v.len(0.085 + if queen { 0.05 } else { 0.0 }) * grow;
    if reach < 1.0 {
        return;
    }
    let n = 12;
    for j in 0..n {
        let a = j as f64 * TAU / n as f64 + 0.13;
        let long = if j % 2 == 0 { 1.0 } else { 0.62 };
        let tip = [q[0] + a.cos() * reach * long, q[1] + a.sin() * reach * long];
        let ink = match (queen, j % 2) {
            (true, 0) => Ink::new(0.0, 0.0, 0.0, 0.0, 1.0),
            (_, 0) => RED,
            _ => Ink::new(1.0, 0.0, 0.0, 0.0, 0.0),
        };
        pl.tri(tip, q, reach * 0.11, On::All, ink);
    }
    pl.ring(
        q,
        v.len(POCKET_R) + reach * 0.2,
        v.len(0.002),
        On::Key,
        LINE,
    );
}

fn coins(pl: &mut Plates, sc: &Scene) {
    let v = sc.view;
    for i in 1..board::N {
        let d = &sc.table.board.d[i];
        if !d.on {
            continue;
        }
        // brought back out: set down from a little above
        let age = sc.t - sc.table.back_at[i];
        let lift = if (0.0..0.3).contains(&age) {
            1.0 + 0.35 * (1.0 - age / 0.3)
        } else {
            1.0
        };
        coin(pl, v, i, d.p, lift, false);
    }
}

/// A carromman (or the queen) at `p`, `scale` its size.
pub fn coin(pl: &mut Plates, v: &View, i: usize, p: [f64; 2], scale: f64, small: bool) {
    let q = v.pt(p);
    let r = v.len(COIN_R) * scale * if small { 0.85 } else { 1.0 };
    let line = (r * 0.11).max(0.6);
    match board::kind(i) {
        Kind::White => {
            pl.disc(q, r, On::All, WHITE);
            pl.ring(q, r - line * 0.5, line, On::Key, LINE);
            pl.ring(q, r * 0.6, line * 0.6, On::Key, LINE);
        }
        Kind::Black => {
            pl.disc(q, r, On::All, BLACK);
            pl.ring(
                q,
                r * 0.62,
                line * 0.8,
                On::All,
                Ink::new(0.0, 0.0, 1.0, 0.0, 0.0),
            );
        }
        Kind::Queen => {
            pl.disc(q, r, On::All, QUEEN);
            pl.ring(q, r - line * 0.5, line, On::Key, LINE);
            crate::letters::star(pl, q, r * 0.66, 0.0, Ink::new(1.0, 0.0, 0.0, 0.0, 0.0));
        }
        Kind::Striker => {}
    }
}

/// The striker: a pale disc with a red star and a double ring.
pub fn striker(pl: &mut Plates, v: &View, p: [f64; 2], scale: f64) {
    let q = v.pt(p);
    let r = v.len(STRIKER_R) * scale;
    let line = (r * 0.08).max(0.6);
    pl.disc(q, r, On::All, STRIKER);
    pl.ring(q, r - line * 0.5, line, On::Key, LINE);
    pl.ring(q, r * 0.78, line * 0.7, On::Key, LINE);
    pl.disc(q, r * 0.5, On::All, BORDER);
    pl.ring(q, r * 0.5, line * 0.7, On::Key, LINE);
}

/// The aim: dots from the striker along the shot to what it will meet first, and the pull back to the
/// striker's ghost drawn back on a pink band, as far as the shot is strong.
fn aim(pl: &mut Plates, sc: &Scene) {
    let t = sc.table;
    let Some((angle, power)) = t.aim else {
        return;
    };
    let v = sc.view;
    let turns = t.turns(t.game.turn);
    let s = t.striker_at();
    let (sn, cs) = crate::trig::sin_cos(angle);
    let d = crate::shot::turn(turns, [sn, cs]);
    let reach = first_contact(t, s, d).min(1.2);
    let step = 0.018;
    let n = (reach / step) as usize;
    for k in 1..=n {
        let p = [s[0] + d[0] * step * k as f64, s[1] + d[1] * step * k as f64];
        pl.disc(v.pt(p), v.len(0.0024).max(1.0), On::Key, LINE);
    }
    // the striker drawn back as a catapult's sling is: a pale ghost of it behind, as far as the shot is
    // strong, on a tapering band (the length is the power, whatever the finger's reach)
    let q = v.pt(s);
    let b = [s[0] - d[0] * PULL * power, s[1] - d[1] * PULL * power];
    let back = v.pt(b);
    let r = v.len(STRIKER_R);
    let ln = (r * 0.08).max(0.6);
    pl.cone(q, back, r * 0.34 + ln, r * 0.16 + ln, On::Key, LINE);
    pl.cone(q, back, r * 0.34, r * 0.16, On::All, PINK);
    pl.ring(back, r - ln * 0.5, ln, On::Key, LINE);
    pl.ring(back, r * 0.5, ln * 0.7, On::Key, LINE);
}

/// How far (m) the striker goes from `s` along unit `d` before it meets a carromman or a cushion.
fn first_contact(t: &Table, s: [f64; 2], d: [f64; 2]) -> f64 {
    let mut best = f64::MAX;
    for i in 1..board::N {
        let c = &t.board.d[i];
        if !c.on {
            continue;
        }
        let rel = [c.p[0] - s[0], c.p[1] - s[1]];
        let along = rel[0] * d[0] + rel[1] * d[1];
        if along <= 0.0 {
            continue;
        }
        let perp2 = rel[0] * rel[0] + rel[1] * rel[1] - along * along;
        let rr = (c.r + STRIKER_R).powi(2);
        if perp2 < rr {
            best = best.min(along - (rr - perp2).sqrt());
        }
    }
    let lim = HALF - STRIKER_R;
    for ax in 0..2 {
        if d[ax] > 1e-9 {
            best = best.min((lim - s[ax]) / d[ax]);
        } else if d[ax] < -1e-9 {
            best = best.min((-lim - s[ax]) / d[ax]);
        }
    }
    best.max(0.0)
}
