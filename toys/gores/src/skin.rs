//! The Earth's skin: twelve gores of paper, pasted on a ball or lying on the table, and how a finger stretches
//! them. Everything here is in the sphere's own units (its radius is 1) on the table, x to the east and y to
//! the north; `View` puts it on the screen.
//!
//! A sphere's surface can't lie flat without stretching (Gauss, 1827). Cut along twelve meridians, each strip
//! (a gore) flattens with little strain: a row at latitude φ keeps its true width, cos φ of the equator's,
//! so the gores taper to points at the poles, with gaps between them. Pulled until the gaps close, every row
//! is stretched sideways to the equator's width, by 1 / cos φ (`close`). Stretched up and down by as much at
//! every latitude, small shapes keep their true shape (`tall`): that is Mercator's projection of 1569, whose
//! rows lie at ln tan(π/4 + φ/2). Greenland, at 72° north, comes out some three times as wide and as tall as
//! it is: ten times its area.

use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI};

pub const GORES: usize = 12;
/// Quads across a gore, and from pole to pole.
pub const COLS: usize = 6;
pub const ROWS: usize = 72;
/// Mercator's map stops short of the poles, which lie at infinity: the sheet's rows stop here once tall.
pub const TOP: f32 = 80.0 * PI / 180.0;
/// A gore's width in longitude.
pub const GORE: f32 = 2.0 * PI / GORES as f32;

/// The gore a longitude (-π..π) lies in, and its central meridian.
pub fn gore_of(lon: f32) -> (usize, f32) {
    let k = (((lon + PI) / GORE).floor() as i32).clamp(0, GORES as i32 - 1) as usize;
    (k, centre(k))
}

pub fn centre(k: usize) -> f32 {
    -PI + (k as f32 + 0.5) * GORE
}

/// Where a row lies on Mercator's map (its "meridional part").
pub fn merc(lat: f32) -> f32 {
    (FRAC_PI_4 + 0.5 * lat.clamp(-TOP, TOP)).tan().ln()
}

/// The shape of the sheet: how far the gaps are closed (0 gores, 1 every row the equator's width), how far
/// the rows are stretched apart to keep shapes true (0 none, 1 Mercator's), and how far it is cut (1 twelve
/// gores, 0 one piece, cut only along the antimeridian: then the flat skin is one sinusoidal sheet).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shape {
    pub close: f32,
    pub tall: f32,
    pub cut: f32,
}

impl Shape {
    /// The point of the skin at (lon, lat) in gore `k`, on the table.
    pub fn flat(&self, lon: f32, lat: f32, k: usize) -> [f32; 2] {
        let c = centre(k) * self.cut;
        let w = (1.0 - self.close) * lat.cos() + self.close;
        let x = c + (lon - c) * w;
        let y = (1.0 - self.tall) * lat + self.tall * merc(lat);
        [x, y]
    }

    /// How much the paper at a latitude is stretched sideways and up and down (1: not at all).
    pub fn stretch(&self, lat: f32) -> [f32; 2] {
        let c = lat.cos().max(1e-3);
        let w = ((1.0 - self.close) * c + self.close) / c;
        let h = (1.0 - self.tall) + self.tall / c;
        [w, h]
    }

    /// The highest latitude the sheet shows: Mercator's map stops at `TOP`.
    pub fn top(&self) -> f32 {
        FRAC_PI_2 + (TOP - FRAC_PI_2) * self.tall.clamp(0.0, 1.0)
    }

    /// The latitude a hand holds the sheet's east edge at: well up its last gore while the gaps are open
    /// (one uncut piece narrows to a point at the pole), the top corner once they are closed.
    pub fn grip_lat(&self) -> f32 {
        let low = 55f32.to_radians();
        low + (self.top() - low) * self.close.clamp(0.0, 1.0)
    }

    /// The sheet's north-east corner, where a hand holds it.
    pub fn corner(&self) -> [f32; 2] {
        self.flat(PI, self.grip_lat(), GORES - 1)
    }
}

/// A finger pulling the paper itself: the point it took (lon, lat, gore) and how far it has drawn it
/// (table units). Let go, the wet paper eases back.
#[derive(Clone, Copy, Debug)]
pub struct Pull {
    pub id: u64,
    pub lon: f32,
    pub lat: f32,
    pub k: usize,
    pub d: [f32; 2],
    pub vel: [f32; 2],
    pub held: bool,
    /// A brass hand's pull (`id` its corner, `hand_id`), not a finger's on the paper.
    pub hand: bool,
    /// Where the finger took hold, relative to the point of the skin it took (table units).
    pub grab: [f32; 2],
}

/// How far a pull reaches across the paper (table units): a pull's weight falls as a bell of this width.
pub const REACH: f32 = 0.42;

impl Pull {
    /// What this pull moves a point of the skin by, the point at `p` on the table in gore `k` (a pull
    /// drags its own gore whole and the others as much as they are joined to it).
    pub fn moves(&self, p: [f32; 2], k: usize, from: [f32; 2], cut: f32) -> [f32; 2] {
        let dx = p[0] - from[0];
        let dy = p[1] - from[1];
        // the reach grows as the paper is drawn out, so a long pull draws a long tongue, as taffy does
        let len = self.d[0].hypot(self.d[1]);
        let reach = REACH * (1.0 + 0.35 * len);
        let mut w = (-(dx * dx + dy * dy) / (reach * reach)).exp();
        if k != self.k {
            w *= 1.0 - cut;
        }
        [self.d[0] * w, self.d[1] * w]
    }

    /// Eases back toward rest when let go: a damped spring, the paper's give.
    pub fn relax(&mut self, dt: f32) {
        if self.held {
            return;
        }
        let (k, c) = (60.0, 9.0);
        for i in 0..2 {
            let a = -k * self.d[i] - c * self.vel[i];
            self.vel[i] += a * dt;
            self.d[i] += self.vel[i] * dt;
        }
    }

    pub fn resting(&self) -> bool {
        !self.held && self.d[0].hypot(self.d[1]) < 1e-3 && self.vel[0].hypot(self.vel[1]) < 1e-2
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gores_keep_true_widths_and_mercator_keeps_shapes() {
        let gores = Shape {
            close: 0.0,
            tall: 0.0,
            cut: 1.0,
        };
        let s = gores.stretch(1.0);
        assert!((s[0] - 1.0).abs() < 1e-5 && (s[1] - 1.0).abs() < 1e-5);
        let m = Shape {
            close: 1.0,
            tall: 1.0,
            cut: 1.0,
        };
        for lat in [0.0f32, 0.5, 1.0, 1.35] {
            let s = m.stretch(lat);
            // conformal: as much up and down as sideways, and that 1/cos φ
            assert!((s[0] - s[1]).abs() < 1e-4, "{lat}: {s:?}");
            assert!((s[0] - 1.0 / lat.cos()).abs() < 1e-3);
            // and the row's place's slope says the same
            let h = 1e-3;
            let slope = (merc(lat + h) - merc(lat - h)) / (2.0 * h);
            assert!((slope - 1.0 / lat.cos()).abs() < 1e-2, "{lat}: {slope}");
        }
    }

    #[test]
    fn greenland_on_mercator_is_about_ten_times_too_big() {
        let m = Shape {
            close: 1.0,
            tall: 1.0,
            cut: 1.0,
        };
        let s = m.stretch(72f32.to_radians());
        assert!((9.0..12.0).contains(&(s[0] * s[1])), "{:?}", s);
    }

    #[test]
    fn closed_gores_meet_and_open_ones_do_not() {
        let open = Shape {
            close: 0.0,
            tall: 0.0,
            cut: 1.0,
        };
        let shut = Shape { close: 1.0, ..open };
        let lat = 1.0;
        let edge = -PI + GORE;
        let a = open.flat(edge, lat, 0)[0];
        let b = open.flat(edge, lat, 1)[0];
        assert!(b - a > 0.1);
        let a = shut.flat(edge, lat, 0)[0];
        let b = shut.flat(edge, lat, 1)[0];
        assert!((b - a).abs() < 1e-5);
        // one piece meets too, without closing
        let one = Shape { cut: 0.0, ..open };
        assert!((one.flat(edge, lat, 0)[0] - one.flat(edge, lat, 1)[0]).abs() < 1e-5);
    }

    #[test]
    fn a_let_go_pull_comes_back() {
        let mut p = Pull {
            id: 0,
            lon: 0.0,
            lat: 0.0,
            k: 6,
            d: [1.0, 0.5],
            vel: [0.0; 2],
            held: false,
            hand: false,
            grab: [0.0; 2],
        };
        for _ in 0..200 {
            p.relax(1.0 / 60.0);
        }
        assert!(p.resting(), "{p:?}");
    }
}
