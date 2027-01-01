//! The feast at each end of the table, facing its player, as on Pirosmani's tavern signs and feast tables
//! (a shoti loaf, a fish, a jug of wine and its cup, radishes and herbs, each a few strokes), and the toy's
//! three wine horns (kantsi) in the feast of the side it plays: as many filled as it plays hard.

use crate::art::{
    h, Canvas, BLACK, BROWN, DARKBROWN, GREEN, GREYWHITE, OCHRE, RED, ROSE, WHITE, WINE,
};
use crate::table::Table;

/// Where a still life lies: a fraction across the box and up or down the strip, as its player sees it.
#[derive(Clone, Copy)]
struct Lay {
    t: Table,
    side: u8,
    x0: f64,
    w: f64,
    y: f64,
    k: f64,
}

impl Lay {
    fn at(&self, fx: f64, dy: f64) -> [f64; 2] {
        self.t
            .facing(self.side, [self.x0 + self.w * fx, self.y + dy * self.k])
    }

    /// The same, moved `d` of the box's width across.
    fn shifted(&self, d: f64) -> Lay {
        Lay {
            x0: self.x0 + self.w * d,
            ..*self
        }
    }
}

fn lay(t: Table, side: u8) -> Option<Lay> {
    let (y, k) = t.feast();
    (k >= t.cw * 1.2).then_some(Lay {
        t,
        side,
        x0: t.frame[0],
        w: t.frame[2] - t.frame[0],
        y,
        k,
    })
}

/// Both feasts. They lie on the cloth, not in the box: they stay where they are while the box shuts.
pub fn paint_feast(cv: &mut Canvas) {
    let fold = std::mem::replace(&mut cv.fold, 0.0);
    for side in 0..2u8 {
        let Some(l) = lay(cv.t, side) else {
            break;
        };
        let s = 12_000 + side as u32 * 1000;
        loaf(cv, &l.shifted(-0.03), s);
        fish(cv, &l.shifted(-0.08), s + 10);
        jug(cv, &l.shifted(0.07), s + 30);
        greens(cv, &l.shifted(0.04), s + 50);
    }
    cv.fold = fold;
}

/// The toy's wine horns in `side`'s feast, `full` of the three filled (how hard it plays). A kantsi: a
/// curved horn, its point curling down to the cloth, its mouth up and bound in silver, the wine dark in it.
pub fn paint_horns(cv: &mut Canvas, side: u8, full: usize) {
    let Some(l) = lay(cv.t, side) else {
        return;
    };
    let fold = std::mem::replace(&mut cv.fold, 0.0);
    let k = l.k;
    let t = cv.t;
    for n in 0..3 {
        let c = t.cup(side, n);
        // (the horn's fraction across, from its mouth's place)
        let fx = (t.facing(side, c)[0] - l.x0) / l.w;
        let s = 7000 + side as u32 * 100 + n as u32 * 13;
        let lean = if n % 2 == 0 { 1.0 } else { -1.0 } * 0.004;
        let spine = [
            l.at(fx + 0.03 + lean, 0.34),
            l.at(fx + 0.022, 0.24),
            l.at(fx + 0.008, 0.1),
            l.at(fx + lean, -0.06),
            l.at(fx, -0.24),
        ];
        let widths = [0.016, 0.04, 0.066, 0.092, 0.11];
        for j in 0..4 {
            cv.stroke(
                spine[j],
                spine[j + 1],
                k * widths[j],
                k * widths[j + 1],
                BROWN,
                1.5,
                s + j as u32,
            );
        }
        // the light down its side
        cv.stroke(
            l.at(fx - 0.012, -0.2),
            l.at(fx + 0.0, 0.12),
            k * 0.022,
            k * 0.008,
            OCHRE,
            0.9,
            s + 5,
        );
        // its mouth: the wine standing in it to the brim, red where the lamp catches it and a drop run down
        // its side, or the dark of an empty one
        let full_one = n < full;
        let inside = if full_one { WINE } else { BLACK };
        cv.stroke(
            l.at(fx - 0.027, -0.255),
            l.at(fx + 0.027, -0.255),
            k * 0.06,
            k * 0.06,
            inside,
            1.6,
            s + 6,
        );
        if full_one {
            cv.dab(l.at(fx - 0.01, -0.266), k * 0.032, RED, 0.95, s + 7);
            cv.dab(l.at(fx - 0.016, -0.272), k * 0.012, ROSE, 0.9, s + 9);
            cv.stroke(
                l.at(fx + 0.026, -0.235),
                l.at(fx + 0.03, -0.12),
                k * 0.018,
                k * 0.008,
                WINE,
                0.8,
                s + 10,
            );
        }
        // the silver band round the mouth
        cv.stroke(
            l.at(fx - 0.034, -0.222),
            l.at(fx + 0.034, -0.222),
            k * 0.026,
            k * 0.024,
            WHITE,
            1.1,
            s + 8,
        );
    }
    cv.fold = fold;
}

/// The shoti: a long loaf pointed at both ends.
fn loaf(cv: &mut Canvas, l: &Lay, s: u32) {
    let k = l.k;
    let (a, m, b) = (l.at(0.08, 0.05), l.at(0.2, -0.05), l.at(0.32, 0.05));
    cv.stroke(m, a, k * 0.2, k * 0.03, OCHRE, 1.6, s);
    cv.stroke(m, b, k * 0.2, k * 0.03, OCHRE, 1.6, s + 1);
    cv.stroke(
        l.at(0.13, -0.06),
        l.at(0.27, -0.06),
        k * 0.05,
        k * 0.02,
        [0.93, 0.8, 0.52],
        1.0,
        s + 2,
    );
}

/// A fish: its body two tapering strokes from the belly, its tail, its eye.
fn fish(cv: &mut Canvas, l: &Lay, s: u32) {
    let k = l.k;
    let (head, belly, tail) = (l.at(0.37, 0.0), l.at(0.45, 0.02), l.at(0.54, -0.02));
    cv.stroke(belly, head, k * 0.16, k * 0.05, GREYWHITE, 1.5, s);
    cv.stroke(belly, tail, k * 0.16, k * 0.03, GREYWHITE, 1.5, s + 1);
    cv.stroke(
        l.at(0.41, 0.07),
        l.at(0.5, 0.06),
        k * 0.05,
        k * 0.02,
        ROSE,
        1.0,
        s + 2,
    );
    cv.stroke(
        tail,
        l.at(0.58, -0.14),
        k * 0.06,
        k * 0.02,
        GREYWHITE,
        1.0,
        s + 3,
    );
    cv.stroke(
        tail,
        l.at(0.58, 0.1),
        k * 0.06,
        k * 0.02,
        GREYWHITE,
        1.0,
        s + 4,
    );
    cv.dab(l.at(0.385, -0.03), k * 0.025, BLACK, 1.0, s + 5);
}

/// A clay jug of wine, its neck and the light on it, and a cup.
fn jug(cv: &mut Canvas, l: &Lay, s: u32) {
    let k = l.k;
    cv.dab(l.at(0.66, 0.1), k * 0.27, BROWN, 1.0, s);
    cv.dab(l.at(0.66, -0.04), k * 0.18, BROWN, 1.0, s + 9);
    cv.ring(
        l.at(0.715, -0.02),
        k * 0.1,
        k * 0.025,
        DARKBROWN,
        1.0,
        5,
        s + 11,
    );
    cv.stroke(
        l.at(0.66, -0.06),
        l.at(0.66, -0.3),
        k * 0.07,
        k * 0.06,
        BROWN,
        1.6,
        s + 1,
    );
    cv.stroke(
        l.at(0.645, -0.05),
        l.at(0.648, 0.18),
        k * 0.05,
        k * 0.02,
        OCHRE,
        0.9,
        s + 2,
    );
    cv.ring(
        l.at(0.66, -0.31),
        k * 0.07,
        k * 0.02,
        DARKBROWN,
        1.0,
        8,
        s + 3,
    );
    let cup = l.at(0.75, 0.12);
    cv.dab(cup, k * 0.1, WINE, 1.0, s + 4);
    cv.ring(cup, k * 0.11, k * 0.02, WHITE, 1.0, 10, s + 5);
}

/// Radishes with their leaves, and a bunch of herbs.
fn greens(cv: &mut Canvas, l: &Lay, s: u32) {
    let k = l.k;
    for (j, fx) in [0.82, 0.86].iter().enumerate() {
        let r = l.at(*fx, 0.12);
        let q = s + j as u32 * 5;
        cv.dab(r, k * 0.07, RED, 1.0, q);
        cv.stroke(
            r,
            l.at(*fx + 0.005, 0.24),
            k * 0.02,
            k * 0.005,
            WHITE,
            0.9,
            q + 1,
        );
        for (n, dx) in [-0.02, 0.0, 0.02].iter().enumerate() {
            cv.stroke(
                r,
                l.at(*fx + dx, -0.2),
                k * 0.025,
                k * 0.01,
                GREEN,
                0.9,
                q + 2 + n as u32,
            );
        }
    }
    for q in 0..5u32 {
        let base = l.at(0.92, 0.18);
        let tip = l.at(0.9 + q as f64 * 0.012, -0.22 + h(s + 20 + q) * 0.1);
        let c = if q % 2 == 0 {
            GREEN
        } else {
            [0.32, 0.45, 0.22]
        };
        cv.stroke(base, tip, k * 0.03, k * 0.008, c, 0.8, s + 20 + q);
    }
}
