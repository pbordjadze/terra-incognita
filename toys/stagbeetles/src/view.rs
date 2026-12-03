//! The camera on its stand: a long lens looking along the branch from a little above (an orthographic
//! view, pitched down `ELEVATION`), and where the wood falls on the screen.

use crate::wood::top;

/// How far the camera looks down onto the branch (rad).
pub const ELEVATION: f64 = 0.33;
/// How much of the branch the screen's width holds, at least (cm).
const WIDTH_CM: f64 = 13.0;
/// ... and its height (cm), so a wide screen still holds the fight.
const HEIGHT_CM: f64 = 20.0;

#[derive(Clone, Copy, Debug)]
pub struct View {
    /// pixels a centimetre
    pub s: f64,
    /// where the wood's origin is on the screen (px)
    pub o: [f64; 2],
    pub ce: f64,
    pub se: f64,
    pub size: [f64; 2],
    pub ppp: f64,
}

impl View {
    pub fn new(w: f64, h: f64, ppp: f64) -> View {
        let (w, h) = (w.max(1.0), h.max(1.0));
        let s = (w / WIDTH_CM).min(h / HEIGHT_CM);
        let (se, ce) = ELEVATION.sin_cos();
        // the bark at the sap a little below the middle: the sky above for the flights, room below to fall
        let o = [w * 0.5, h * 0.62 + top(0.0) * ce * s];
        View {
            s,
            o,
            ce,
            se,
            size: [w, h],
            ppp,
        }
    }

    /// A point in the wood (cm) on the screen (px).
    pub fn px(&self, p: [f64; 3]) -> [f64; 2] {
        [
            self.o[0] + p[0] * self.s,
            self.o[1] - (p[2] * self.ce + p[1] * self.se) * self.s,
        ]
    }

    /// How far into the picture a point is (cm; more is farther).
    pub fn depth(&self, p: [f64; 3]) -> f64 {
        p[1] * self.ce - p[2] * self.se
    }

    /// The point in the wood at screen `px` that lies `y` cm across the branch.
    pub fn at(&self, px: [f64; 2], y: f64) -> [f64; 3] {
        let x = (px[0] - self.o[0]) / self.s;
        let up = (self.o[1] - px[1]) / self.s;
        [x, y, (up - y * self.se) / self.ce]
    }

    /// How far along the branch the screen's edges are (cm).
    pub fn half_width(&self) -> f64 {
        self.size[0] * 0.5 / self.s
    }
}
