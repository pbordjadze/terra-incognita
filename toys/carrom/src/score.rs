//! A side's score on its label, set as a sign-writer set a price: the points in big lettered figures
//! (`letters.rs`) in vermilion with a key line and a blue drop shadow, underlined so they read the right way
//! up from across the table; their colour of carromman beside them and the queen when she is theirs; nine
//! slots for the nine of theirs, filled as each goes in; a ruler to the game's 25 with the 25 at its end. A
//! won board's points are counted into the figures one by one.

use crate::board::{self, Kind, COIN_R};
use crate::game::{Colour, Queen, GAME_POINTS};
use crate::label::{Moment, Panel, BLUE, LINE, PINK, RAY, YELLOW};
use crate::letters::{self, Face};
use crate::plate::{Ink, On, Plates};
use crate::table::Table;
use crate::view::View;

/// The side's score in its label.
pub fn draw(pl: &mut Plates, p: &Panel, t: &Table, team: usize, m: &Moment) {
    let h = p.h;
    let x0 = h * 1.04;
    // (the content's right end clear of the screen's corner buttons)
    let x1 = p.w - h * 0.12;
    let cw = (x1 - x0).max(h);
    let points = shown_points(t, team, m.t);
    let at = |x: f64, y: f64| p.at(x, y);
    // the figures, underlined
    let nh = h * 0.3;
    let s = points.min(99).to_string();
    let face = Face {
        fill: RAY,
        shadow: Some((BLUE, 0.9)),
        key: true,
        inline: true,
    };
    let base = h * 0.35;
    letters::set(pl, &at, [x0, base], nh, &s, face);
    let nw = letters::width(&s, nh);
    let ul = (h * 0.018).max(0.8);
    pl.line(
        at(x0 + nw * 0.05, base - h * 0.06),
        at(x0 + nw * 0.95, base - h * 0.06),
        ul * 1.6,
        On::All,
        LINE,
    );
    pl.line(
        at(x0 + nw * 0.05, base - h * 0.06),
        at(x0 + nw * 0.95, base - h * 0.06),
        ul * 0.8,
        On::All,
        RAY,
    );
    // the side's colour, and the queen when she is theirs
    let colour = t.colour(team);
    let cr = h * 0.1;
    let cy = base + nh * 0.5;
    let mut x = x0 + nw + cr * 1.6;
    let kind = if colour == Colour::White {
        board::WHITES.start
    } else {
        board::BLACKS.start
    };
    coin(pl, at(x, cy), cr, kind);
    match t.game.queen {
        Queen::Covered(q) if q == team => {
            x += cr * 2.5;
            coin(pl, at(x, cy), cr, board::QUEEN);
        }
        Queen::Pending(q) if q == team => {
            x += cr * 2.5;
            coin(pl, at(x, cy), cr * 0.9, board::QUEEN);
            pl.ring(at(x, cy), cr * 1.35, cr * 0.14, On::Key, Ink::k(0.9));
        }
        _ => {}
    }
    // the nine slots: one for each of theirs, filled as each goes in
    // (counted on the board itself: while a won board stands the laws already count the next one's)
    let range = if colour == Colour::White {
        board::WHITES
    } else {
        board::BLACKS
    };
    let in_ = 9 - range.filter(|&i| t.board.d[i].on).count().min(9);
    let gap = (cw / 9.0).min(h * 0.16);
    for k in 0..9 {
        let q = at(x0 + gap * (k as f64 + 0.5), h * 0.2);
        if k < in_ {
            coin(pl, q, gap * 0.4, kind);
        } else {
            pl.ring(q, gap * 0.3, (gap * 0.06).max(0.7), On::Key, LINE);
        }
    }
    ruler(pl, p, [x0, h * 0.07], cw, points);
}

/// The points standing on the side's figures: while a won board is being counted, the count so far.
pub fn shown_points(t: &Table, team: usize, _now: f64) -> u32 {
    let total = t.game.points[team];
    match t.board_won() {
        Some((w, pts, at)) if w == team => {
            let counted = counted(pts, t.time - at);
            total.saturating_sub(pts) + counted
        }
        _ => total,
    }
}

/// How many of a won board's points are counted in, `age` seconds after it was won.
pub fn counted(pts: u32, age: f64) -> u32 {
    let step = (2.2 / pts.max(1) as f64).min(0.28);
    (((age - 0.5) / step).floor().max(0.0) as u32).min(pts)
}

/// The ruler to the game's 25: a tick a point, a long one every five, the points filled in red, the 25 at its
/// end.
fn ruler(pl: &mut Plates, p: &Panel, at: [f64; 2], w: f64, points: u32) {
    let h = p.h;
    let small = h * 0.085;
    let lw = w - letters::width("25", small) - h * 0.04;
    let step = lw / GAME_POINTS as f64;
    let ln = (h * 0.011).max(0.6);
    let y = at[1];
    let filled = points.min(GAME_POINTS) as f64 * step;
    if filled > 0.0 {
        pl.line(
            p.at(at[0], y + h * 0.03),
            p.at(at[0] + filled, y + h * 0.03),
            h * 0.03,
            On::All,
            RAY,
        );
    }
    pl.line(p.at(at[0], y), p.at(at[0] + lw, y), ln, On::Key, LINE);
    for k in 0..=GAME_POINTS {
        let x = at[0] + k as f64 * step;
        let tall = if k % 5 == 0 { h * 0.075 } else { h * 0.035 };
        pl.line(p.at(x, y), p.at(x, y + tall), ln, On::Key, LINE);
    }
    let face = Face {
        fill: LINE,
        shadow: None,
        key: false,
        inline: false,
    };
    let pat = |x: f64, yy: f64| p.at(x, yy);
    letters::set(pl, &pat, [at[0] + lw + h * 0.03, y], small, "25", face);
}

/// A carromman (or the queen) of the label, drawn flat.
pub fn coin(pl: &mut Plates, q: [f64; 2], r: f64, i: usize) {
    let line = (r * 0.12).max(0.6);
    match board::kind(i) {
        Kind::White => {
            pl.disc(q, r, On::All, LINE);
            pl.disc(q, r - line, On::All, Ink::PAPER);
            pl.ring(q, r * 0.58, line * 0.7, On::Key, LINE);
        }
        Kind::Black => {
            pl.disc(q, r, On::All, Ink::new(0.0, 0.0, 1.0, 1.0, 0.0));
            pl.ring(q, r * 0.6, line * 0.7, On::All, BLUE);
        }
        Kind::Queen => {
            pl.disc(q, r, On::All, LINE);
            pl.disc(q, r - line, On::All, PINK);
            letters::star(pl, q, r * 0.6, 0.0, YELLOW);
        }
        Kind::Striker => {}
    }
}

/// The coin rings counting a won board's points on the board: the losing side's carrommen still on it, ringed
/// one by one as each point goes in.
pub fn count_rings(pl: &mut Plates, v: &View, t: &Table) {
    let Some((w, pts, at)) = t.board_won() else {
        return;
    };
    let n = counted(pts, t.time - at) as usize;
    let lose = t.colour(1 - w);
    let range = if lose == Colour::White {
        board::WHITES
    } else {
        board::BLACKS
    };
    let left: Vec<usize> = range.filter(|&i| t.board.d[i].on).collect();
    for &i in left.iter().take(n) {
        let q = v.pt(t.board.d[i].p);
        let r = v.len(COIN_R * 1.55);
        pl.ring(q, r, (r * 0.16).max(1.2), On::All, RAY);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_won_boards_points_count_in_one_by_one_within_the_board_standing() {
        for pts in 1..=12 {
            assert_eq!(counted(pts, 0.0), 0);
            let mut last = 0;
            let mut t = 0.0;
            while t < crate::table::BOARD_STANDS {
                let n = counted(pts, t);
                assert!(n == last || n == last + 1, "{pts} at {t}");
                last = n;
                t += 1.0 / 60.0;
            }
            assert_eq!(last, pts, "all {pts} counted before the next board");
        }
    }
}
