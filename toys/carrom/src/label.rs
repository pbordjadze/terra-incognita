//! Each player's label: the band of the sheet between their edge and the board, printed as a matchbox or
//! firework label is, the right way up for them. An ornate border (a blue band strung with paper beads, a
//! black rule, a rosette struck at each corner); across its top a vermilion ribbon lettered with the board's
//! made-up brand, QUEEN BRAND, in block capitals with a key line and a drop shadow (`letters.rs`); in a
//! beaded roundel, the player: the toy's own (an old club player in a turban, `figure.rs`, his strength the
//! stars on the ribbon under him) or a person's open hand once someone sits there, YOU on the ribbon under it; beside it their side's
//! score (`score.rs`).
//!
//! Whose turn reads from both ends of the table, as a thing on the table: the mover's label lifts off the
//! sheet (its shadow under it), the label's sunburst radiates from the mover's roundel, the mover's figure
//! reaches out to flick, and the waiting side's label is printed quiet, its warm inks off, in black and blue
//! alone. A won game raises the winner's arms with a garland and sets off printed fireworks round them, the
//! other side's head bowed. Nothing flashes: every change is a shape moving or an ink easing in.

use crate::board;
use crate::figure::{self, quiet, Pose};
use crate::letters::{self, Face};
use crate::plate::{Ink, On, Plates};
use crate::table::{Phase, Table, Who};
use crate::view::{View, FRAME};
use std::f64::consts::{PI, TAU};
use toy_kit::seats::Seat;

pub const RAY: Ink = Ink::new(0.0, 1.0, 0.0, 0.0, 0.0);
pub const BLUE: Ink = Ink::new(0.0, 0.0, 1.0, 0.0, 0.0);
pub const YELLOW: Ink = Ink::new(1.0, 0.0, 0.0, 0.0, 0.0);
pub const PINK: Ink = Ink::new(0.0, 0.0, 0.0, 0.0, 1.0);
pub const LINE: Ink = Ink::k(1.0);
const PALM: Ink = Ink::new(0.0, 0.0, 0.0, 0.0, 0.0).buff(1.0);

/// The board's brand, lettered on every label.
pub const BRAND: &str = "QUEEN BRAND";
/// The word on a person's ribbon.
const YOU: &str = "YOU";

/// A seat's label: its cartouche on the sheet, in the seat's own frame (points: x across from the player's
/// left, y from their edge toward the board).
#[derive(Clone, Copy, Debug)]
pub struct Panel {
    pub seat: Seat,
    /// The cartouche's left and bottom (the player's), its width and height.
    pub x0: f64,
    pub y0: f64,
    pub w: f64,
    pub h: f64,
}

impl Panel {
    /// Seat `i`'s cartouche: across the middle of its band, clear of the screen's corners (the back and info
    /// buttons) and of the notch.
    pub fn of(v: &View, i: usize) -> Panel {
        let seat = *v.seats.seat(i);
        let across = seat.size()[0];
        let mid = seat.to_local(v.pt([0.0, 0.0]));
        let depth = (mid[1] - v.len(board::HALF + FRAME + 0.016)).max(24.0);
        // (a deep band is a phone's, its edge with a notch, a home bar or a corner's buttons; a shallow one is the
        // side of an iPad's table, with none)
        let y0 = if depth > 150.0 {
            (depth * 0.3).clamp(6.0, 70.0)
        } else {
            depth * 0.08
        };
        let h = (depth - y0 - (depth * 0.05).clamp(4.0, 14.0)).max(16.0);
        let w = (across * 0.84).min(h * 2.9).max(h * 1.2).min(across);
        Panel {
            seat,
            x0: (across - w) * 0.5,
            y0,
            w,
            h,
        }
    }

    /// The same label lifted `k` (0..1) off the sheet: a few points toward the board and the player's left.
    fn lifted(&self, k: f64) -> Panel {
        let d = (self.h * 0.03).clamp(2.0, 5.0) * k;
        Panel {
            x0: self.x0 - d * 0.6,
            y0: self.y0 + d,
            ..*self
        }
    }

    /// A point in the cartouche (points from its left and bottom, as its player sees it) on the screen.
    pub fn at(&self, x: f64, y: f64) -> [f64; 2] {
        self.seat.to_screen([self.x0 + x, self.y0 + y])
    }

    /// A box from the player's view (centre and half extents in the cartouche) on the screen.
    fn rect(&self, pl: &mut Plates, c: (f64, f64), half: [f64; 2], round: f64, on: On, ink: Ink) {
        let half = match self.seat.edge {
            toy_kit::seats::Edge::Left | toy_kit::seats::Edge::Right => [half[1], half[0]],
            _ => half,
        };
        pl.rect(self.at(c.0, c.1), half, round, 0.0, on, ink);
    }

    /// The cartouche's turn on the screen.
    fn angle(&self) -> f64 {
        self.seat.angle()
    }

    /// The roundel's centre (in the cartouche) and radius.
    pub fn medallion(&self) -> ([f64; 2], f64) {
        let r = self.h * 0.4;
        ([self.h * 0.5, self.h * 0.47], r)
    }

    /// Where the strength stars are on the screen (the middle one), and how far apart.
    pub fn stars(&self) -> ([f64; 2], f64) {
        let (m, r) = self.medallion();
        (self.at(m[0], m[1] - r * 0.9), r * 0.36)
    }

    /// The ribbon's middle line (height in the cartouche), its left and right ends, and its depth.
    fn ribbon(&self) -> (f64, f64, f64, f64) {
        let h = self.h;
        (h * 0.86, h * 0.98, self.w - h * 0.1, h * 0.25)
    }
}

/// What a panel shows besides the table: the clock, and the game's winner standing, if any.
pub struct Moment {
    pub t: f64,
    pub winner: Option<usize>,
}

/// How far seat `i`'s label is lifted (0..1): the mover's eases up as the turn arrives, the last mover's down.
pub fn lift(t: &Table, i: usize, m: &Moment) -> f64 {
    // a won board's or game's winner stands lifted while it is counted
    let stood = m.winner.or(match t.phase {
        Phase::BoardOver { .. } | Phase::Over => t.board_won().map(|w| w.0),
        _ => None,
    });
    if let Some(w) = stood {
        return f64::from(u8::from(t.game.team(i) == w));
    }
    if t.phase == Phase::Over {
        return 0.0;
    }
    let k = ((t.time - t.turn_at) / 0.35).clamp(0.0, 1.0);
    let k = k * k * (3.0 - 2.0 * k);
    if t.game.turn == i {
        k
    } else if t.turn_from == i {
        1.0 - k
    } else {
        0.0
    }
}

/// The sunburst behind the mover's roundel, turning slowly, grown out from it as the turn arrives.
pub fn burst(pl: &mut Plates, v: &View, t: &Table, m: &Moment) {
    for i in 0..t.seats() {
        let k = lift(t, i, m);
        if k < 0.02 {
            continue;
        }
        let p = Panel::of(v, i).lifted(k);
        let (c, r) = p.medallion();
        let c = p.at(c[0], c[1]);
        let reach = (p.w * 0.95).max(r * 4.0) * (0.35 + 0.65 * k);
        let n = 28;
        let spin = m.t * 0.06;
        for j in 0..n {
            let a = spin + j as f64 * TAU / n as f64;
            let tip = [c[0] + a.cos() * reach, c[1] + a.sin() * reach];
            let half = reach * (PI / n as f64 * 0.5).tan();
            pl.tri(c, tip, half, On::Colour, RAY);
        }
        if m.winner == Some(t.game.team(i)) {
            fireworks(pl, &p, m.t);
        }
    }
}

/// A won game's fireworks: shells bursting round the winner's cartouche (behind it, so they open in the
/// band's margins), one after another, each a ring of printed rays thrown out and drawn thin as it fades.
fn fireworks(pl: &mut Plates, p: &Panel, t: f64) {
    let (w, h) = (p.w, p.h);
    let at = [
        (0.0, 0.0),
        (w * 0.5, -h * 0.15),
        (w, 0.0),
        (-h * 0.1, h * 0.6),
        (w + h * 0.1, h * 0.6),
        (w * 0.25, -h * 0.1),
        (w * 0.75, -h * 0.1),
    ];
    let inks = [PINK, BLUE, RAY, PINK, BLUE, RAY, BLUE];
    let period = 1.9;
    for (k, &(x, y)) in at.iter().enumerate() {
        let age = (t + k as f64 * 0.61).rem_euclid(period) / period;
        let c = p.at(x, y);
        let grow = 1.0 - (1.0 - age).powi(3);
        let reach = h * 0.62 * grow;
        let thin = (1.0 - age) * h * 0.035 + 0.6;
        for j in 0..14 {
            let a = j as f64 * TAU / 14.0 + k as f64;
            let from = [c[0] + a.cos() * reach * 0.35, c[1] + a.sin() * reach * 0.35];
            let to = [c[0] + a.cos() * reach, c[1] + a.sin() * reach];
            pl.line(from, to, thin, On::All, inks[k]);
            pl.disc(to, thin * 1.6, On::All, inks[(k + 1) % inks.len()]);
        }
    }
}

pub fn draw(pl: &mut Plates, v: &View, t: &Table, m: &Moment) {
    for i in 0..t.seats() {
        let k = lift(t, i, m);
        let flat = Panel::of(v, i);
        // the lifted label's shadow on the sheet, where it lay
        if k > 0.02 {
            let d = (flat.h * 0.03).clamp(2.0, 5.0) * k;
            let s = Panel {
                x0: flat.x0 + d * 0.5,
                y0: flat.y0 - d * 0.9,
                ..flat
            };
            s.rect(
                pl,
                (s.w * 0.5, s.h * 0.5),
                [s.w * 0.5, s.h * 0.5],
                s.h * 0.05,
                On::All,
                LINE,
            );
        }
        let p = flat.lifted(k);
        // (at a game's end the winner's label printed full, the other's quiet)
        let hush = match m.winner {
            Some(w) if t.game.team(i) == w => 0.0,
            Some(_) => 1.0,
            None => (1.0 - k) as f32,
        };
        border(pl, &p, hush);
        ribbon(pl, &p, hush);
        medallion(pl, &p, t, i, m, hush);
        crate::score::draw(pl, &p, t, t.game.team(i), m);
    }
}

/// The border: a blue band strung with paper beads, a black rule, the label's paper; a rosette at each corner.
fn border(pl: &mut Plates, p: &Panel, hush: f32) {
    let (w, h) = (p.w, p.h);
    let rule = (h * 0.035).max(1.2);
    let c = (w * 0.5, h * 0.5);
    p.rect(pl, c, [w * 0.5, h * 0.5], rule * 2.0, On::All, LINE);
    p.rect(
        pl,
        c,
        [w * 0.5 - rule * 0.5, h * 0.5 - rule * 0.5],
        rule * 1.6,
        On::All,
        BLUE,
    );
    p.rect(
        pl,
        c,
        [w * 0.5 - rule * 2.3, h * 0.5 - rule * 2.3],
        rule,
        On::All,
        LINE,
    );
    p.rect(
        pl,
        c,
        [w * 0.5 - rule * 2.8, h * 0.5 - rule * 2.8],
        rule * 0.6,
        On::All,
        Ink::PAPER,
    );
    // the beads along the blue band
    let inset = rule * 1.4;
    let step = rule * 2.6;
    let along = |len: f64| ((len - inset * 4.0) / step).floor().max(0.0) as usize;
    for (x0, y0, dx, dy, len) in [
        (inset * 2.0, inset, 1.0, 0.0, w),
        (inset * 2.0, h - inset, 1.0, 0.0, w),
        (inset, inset * 2.0, 0.0, 1.0, h),
        (w - inset, inset * 2.0, 0.0, 1.0, h),
    ] {
        for k in 0..=along(len) {
            let q = p.at(x0 + dx * k as f64 * step, y0 + dy * k as f64 * step);
            pl.disc(q, rule * 0.42, On::All, Ink::PAPER);
        }
    }
    for (x, y) in [(0.0, 0.0), (w, 0.0), (0.0, h), (w, h)] {
        rosette(pl, p.at(x, y), rule * 3.2, hush);
    }
}

/// A printed rosette: eight vermilion petals in a key line round a yellow heart.
fn rosette(pl: &mut Plates, q: [f64; 2], r: f64, hush: f32) {
    let petal = |pl: &mut Plates, grow: f64, ink: Ink| {
        for k in 0..8 {
            let a = k as f64 * TAU / 8.0;
            let tip = [q[0] + a.cos() * r, q[1] + a.sin() * r];
            pl.cone(q, tip, r * 0.3 + grow, r * 0.12 + grow, On::All, ink);
        }
    };
    let ln = (r * 0.09).max(0.7);
    let key = |pl: &mut Plates| {
        for k in 0..8 {
            let a = k as f64 * TAU / 8.0;
            let tip = [q[0] + a.cos() * r, q[1] + a.sin() * r];
            pl.cone(q, tip, r * 0.3 + ln, r * 0.12 + ln, On::Key, LINE);
        }
    };
    key(pl);
    petal(pl, 0.0, quiet(RAY, hush));
    pl.disc(q, r * 0.34 + ln, On::Key, LINE);
    pl.disc(q, r * 0.34, On::All, quiet(YELLOW, hush));
}

/// The ribbon across the label's top: vermilion, its ends folded under in blue and cut as swallowtails, the
/// brand lettered on it.
fn ribbon(pl: &mut Plates, p: &Panel, hush: f32) {
    let (y, x0, x1, d) = p.ribbon();
    let ln = (d * 0.05).max(0.8);
    let at = |x: f64, yy: f64| p.at(x, yy);
    // the folded ends, behind, a little lower
    for (e, s) in [(x0, -1.0), (x1, 1.0)] {
        let c = e + s * d * 0.25;
        p.rect(
            pl,
            (c, y - d * 0.22),
            [d * 0.42 + ln, d * 0.36 + ln],
            0.0,
            On::All,
            LINE,
        );
        p.rect(
            pl,
            (c, y - d * 0.22),
            [d * 0.42, d * 0.36],
            0.0,
            On::All,
            quiet(BLUE, hush * 0.5),
        );
        // the swallowtail's notch
        pl.tri(
            at(c + s * d * 0.05, y - d * 0.22),
            at(c + s * d * 0.46, y - d * 0.22),
            d * 0.37,
            On::All,
            Ink::PAPER,
        );
    }
    // the ribbon's face
    let mid = ((x0 + x1) * 0.5, y);
    let half = [(x1 - x0) * 0.5, d * 0.5];
    p.rect(pl, mid, [half[0] + ln, half[1] + ln], 0.0, On::All, LINE);
    p.rect(pl, mid, half, 0.0, On::All, quiet(RAY, hush));
    let rule = (d * 0.04).max(0.6);
    for s in [-1.0, 1.0] {
        let yy = y + s * d * 0.36;
        pl.line(
            at(x0 + d * 0.1, yy),
            at(x1 - d * 0.1, yy),
            rule,
            On::All,
            quiet(YELLOW, hush),
        );
    }
    // the brand, as big as the ribbon holds
    let room = (x1 - x0) - d * 0.9;
    let th = (d * 0.5).min(room / letters::width(BRAND, 1.0));
    let tw = letters::width(BRAND, th);
    let face = Face {
        fill: quiet(YELLOW, hush),
        shadow: Some((Ink::k(1.0), 0.7)),
        key: true,
        inline: false,
    };
    letters::set(pl, &at, [mid.0 - tw * 0.5, y - th * 0.5], th, BRAND, face);
}

/// The player's roundel: the toy's old club player and the ribbon of his strength, or a person's hand and YOU.
fn medallion(pl: &mut Plates, p: &Panel, t: &Table, i: usize, m: &Moment, hush: f32) {
    let (c, r) = p.medallion();
    let q = p.at(c[0], c[1]);
    let line = (r * 0.05).max(1.0);
    pl.disc(q, r + line, On::Key, LINE);
    pl.disc(q, r, On::All, quiet(YELLOW, hush));
    pl.disc(q, r * 0.86 + line, On::Key, LINE);
    pl.disc(q, r * 0.86, On::All, BLUE);
    // the beads round its yellow rim
    for k in 0..20 {
        let a = k as f64 * TAU / 20.0;
        let b = [q[0] + a.cos() * r * 0.93, q[1] + a.sin() * r * 0.93];
        pl.disc(b, r * 0.035, On::All, quiet(RAY, hush));
    }
    let team = t.game.team(i);
    // (a won board is cheered too, while its points are counted in)
    let board =
        matches!(t.phase, Phase::BoardOver { .. }) && t.board_won().is_some_and(|w| w.0 == team);
    let won = m.winner == Some(team) || board;
    let lost = m.winner.is_some_and(|w| w != team);
    let mover = t.game.turn == i && matches!(t.phase, Phase::Aim | Phase::Roll);
    let rr = r * 0.86;
    let at = |x: f64, y: f64| p.at(c[0] + x * rr, c[1] + y * rr);
    if t.who[i] == Who::Toy {
        let pose = if won {
            Pose::Cheer
        } else if lost {
            Pose::Bowed
        } else if mover {
            Pose::Reach
        } else {
            Pose::Rest
        };
        figure::draw(pl, &at, rr, (q, rr), pose, hush);
        strength(pl, p, t.strength, hush);
    } else {
        let lift = if mover || won { 0.1 } else { 0.0 };
        hand(pl, &at, rr, [0.0, -0.1 + lift], 0.8, hush);
        you(pl, p, hush);
        if won {
            figure::garland(pl, &at, rr, -0.7, 0.5, 0.0);
        }
    }
}

/// The toy's strength: one, two or three stars lit on a blue ribbon across the foot of his roundel.
fn strength(pl: &mut Plates, p: &Panel, n: usize, hush: f32) {
    let (c, gap) = p.stars();
    let (m, r) = p.medallion();
    let y = m[1] - r * 0.9;
    let d = gap * 0.95;
    p.rect(
        pl,
        (m[0], y),
        [gap * 1.75 + 1.2, d * 0.5 + 1.2],
        d * 0.2,
        On::All,
        LINE,
    );
    p.rect(
        pl,
        (m[0], y),
        [gap * 1.75, d * 0.5],
        d * 0.18,
        On::All,
        BLUE,
    );
    let _ = c;
    for k in 0..3 {
        let at = p.at(m[0] + (k as f64 - 1.0) * gap, y);
        let lit = k <= n;
        letters::star(pl, at, gap * 0.52, p.angle(), LINE);
        let ink = if lit {
            quiet(YELLOW, hush * 0.6)
        } else {
            Ink::PAPER
        };
        letters::star(pl, at, gap * 0.4, p.angle(), ink);
    }
}

/// A person's seat: YOU lettered on the blue ribbon where the toy's stars would be, the right way up for them.
fn you(pl: &mut Plates, p: &Panel, hush: f32) {
    let (_, gap) = p.stars();
    let (m, r) = p.medallion();
    let y = m[1] - r * 0.9;
    let d = gap * 0.95;
    p.rect(
        pl,
        (m[0], y),
        [gap * 1.75 + 1.2, d * 0.5 + 1.2],
        d * 0.2,
        On::All,
        LINE,
    );
    p.rect(
        pl,
        (m[0], y),
        [gap * 1.75, d * 0.5],
        d * 0.18,
        On::All,
        BLUE,
    );
    let th = d * 0.62;
    let tw = letters::width(YOU, th);
    let face = Face {
        fill: quiet(YELLOW, hush * 0.6),
        shadow: None,
        key: true,
        inline: false,
    };
    let at = |x: f64, yy: f64| p.at(x, yy);
    letters::set(pl, &at, [m[0] - tw * 0.5, y - th * 0.5], th, YOU, face);
}

/// A person's open hand, fingers toward the board, printed in buff in a key line.
fn hand(
    pl: &mut Plates,
    at: &dyn Fn(f64, f64) -> [f64; 2],
    r: f64,
    c: [f64; 2],
    s: f64,
    hush: f32,
) {
    let q = |x: f64, y: f64| at(c[0] + x * s, c[1] + y * s);
    let ln = (r * 0.045).max(0.8);
    let fingers = [
        ((-0.42, -0.05), (-0.74, 0.36), 0.12, 0.09),
        ((-0.24, 0.18), (-0.3, 0.84), 0.13, 0.1),
        ((-0.02, 0.22), (0.0, 0.96), 0.14, 0.1),
        ((0.2, 0.2), (0.28, 0.86), 0.13, 0.1),
        ((0.36, 0.1), (0.54, 0.64), 0.11, 0.08),
    ];
    let palm = |pl: &mut Plates, grow: f64, on: On, ink: Ink| {
        pl.cone(
            q(0.0, -0.5),
            q(0.0, -0.05),
            r * s * 0.3 + grow,
            r * s * 0.4 + grow,
            on,
            ink,
        );
        for (a, b, wa, wb) in fingers {
            pl.cone(
                q(a.0, a.1),
                q(b.0, b.1),
                r * s * wa + grow,
                r * s * wb + grow,
                on,
                ink,
            );
        }
    };
    palm(pl, ln, On::Key, LINE);
    palm(pl, 0.0, On::All, quiet(PALM, hush * 0.5));
    // the palm's creases, and the cuff of a sleeve
    pl.cone(
        q(-0.3, -0.12),
        q(0.12, -0.3),
        ln * 0.5,
        ln * 0.2,
        On::Key,
        LINE,
    );
    pl.cone(
        q(-0.2, 0.04),
        q(0.3, -0.06),
        ln * 0.4,
        ln * 0.2,
        On::Key,
        LINE,
    );
    pl.line(
        q(-0.34, -0.62),
        q(0.34, -0.62),
        r * s * 0.07 + ln,
        On::All,
        LINE,
    );
    pl.line(
        q(-0.34, -0.62),
        q(0.34, -0.62),
        r * s * 0.07,
        On::All,
        quiet(RAY, hush),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_seats_cartouche_is_on_the_screen_and_off_the_board() {
        for (n, size) in [
            (2, [390.0, 844.0]),
            (2, [844.0, 390.0]),
            (2, [320.0, 568.0]),
            (4, [1024.0, 1366.0]),
            (4, [1366.0, 1024.0]),
        ] {
            let v = View::new(n, size);
            for i in 0..n {
                let p = Panel::of(&v, i);
                for (x, y) in [(0.0, 0.0), (p.w, 0.0), (0.0, p.h), (p.w, p.h)] {
                    let q = p.at(x, y);
                    assert!(
                        (-0.5..=size[0] + 0.5).contains(&q[0])
                            && (-0.5..=size[1] + 0.5).contains(&q[1]),
                        "{n} seats {size:?}: seat {i}'s corner {q:?} off the screen"
                    );
                    let b = v.board(q);
                    assert!(
                        b[0].abs().max(b[1].abs()) > board::HALF + FRAME - 1e-6,
                        "{n} seats {size:?}: seat {i}'s cartouche on the board"
                    );
                }
                assert_eq!(
                    v.seats.at(p.stars().0),
                    Some(i),
                    "the stars in their own seat"
                );
            }
        }
    }

    #[test]
    fn the_brand_fits_its_ribbon_on_every_screen() {
        for (n, size) in [
            (2, [390.0, 844.0]),
            (2, [320.0, 568.0]),
            (4, [1024.0, 1366.0]),
        ] {
            let v = View::new(n, size);
            for i in 0..n {
                let p = Panel::of(&v, i);
                let (_, x0, x1, d) = p.ribbon();
                let th = (d * 0.5).min(((x1 - x0) - d * 0.9) / letters::width(BRAND, 1.0));
                assert!(
                    th > 6.0,
                    "{n} {size:?} seat {i}: the brand {th:.1} points tall"
                );
            }
        }
    }

    #[test]
    fn the_movers_label_lifts_and_the_last_movers_settles() {
        let mut t = Table::new(2, Default::default(), true, 1);
        let m = Moment {
            t: 0.0,
            winner: None,
        };
        t.time = 10.0;
        t.turn_at = 10.0 - 1.0;
        t.turn_from = 1;
        assert_eq!(lift(&t, t.game.turn, &m), 1.0);
        assert_eq!(lift(&t, 1, &m), 0.0);
        t.turn_at = 10.0;
        assert_eq!(lift(&t, 1, &m), 1.0);
    }
}
