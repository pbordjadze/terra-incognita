//! Where the ledge lies on the screen. The ledge runs between the two seats (`toy_kit::seats`): up the
//! screen on a phone held upright, across it on its side. A point of the world is `(s, x, z)` in metres:
//! `s` along the ledge from seat 0's end toward seat 1's, `x` across it (seat 0's right), `z` up. The camera
//! looks straight down from high over the ledge, so a thing's height shows only a little in its size and
//! much in its shadow: the sun is low in the west of an October afternoon and lays every shadow across
//! the rock, toward +x, as long as `SHADOW` times the thing is tall.

/// A shadow's length for each metre of height (the sun about 36° up: higher than November's, so the profile stays on the rock).
pub const SHADOW: f64 = 1.35;
/// The ledge's length on the screen's long side (m, edge to edge).
pub const LONG: f64 = 11.0;

#[derive(Clone, Copy, Debug)]
pub struct View {
    /// The screen's middle (px).
    pub c: [f64; 2],
    /// Screen directions (unit, px space, y down) of +s and +x.
    pub along: [f64; 2],
    pub across: [f64; 2],
    /// Pixels a metre.
    pub k: f64,
    /// Pixels a point.
    pub ppp: f64,
    /// The screen (px).
    pub size: [f64; 2],
}

impl View {
    /// The view of a screen `size` pixels, its seat 0 facing up the screen by `up` (its edge's
    /// `Edge::up`).
    pub fn new(size: [f64; 2], ppp: f64, up: [f64; 2]) -> View {
        let long = if up[0].abs() > 0.5 { size[0] } else { size[1] };
        let along = up;
        // seat 0's right hand: its up turned a quarter clockwise on the screen
        let across = [-up[1], up[0]];
        View {
            c: [size[0] * 0.5, size[1] * 0.5],
            along,
            across,
            k: (long / LONG).max(1e-3),
            ppp,
            size,
        }
    }

    /// The width of the world across the ledge on this screen (m).
    pub fn wide(&self) -> f64 {
        let short = if self.along[0].abs() > 0.5 {
            self.size[1]
        } else {
            self.size[0]
        };
        short / self.k
    }

    /// A point on the ground (`z` = 0) on the screen (px).
    pub fn px(&self, s: f64, x: f64) -> [f64; 2] {
        [
            self.c[0] + (self.along[0] * s + self.across[0] * x) * self.k,
            self.c[1] + (self.along[1] * s + self.across[1] * x) * self.k,
        ]
    }

    /// A point `z` metres up, as the camera high above sees it: a touch nearer, so a touch bigger.
    pub fn up(&self, s: f64, x: f64, z: f64) -> [f64; 2] {
        let near = 1.0 + z * 0.06;
        self.px(s * near, x * near)
    }

    /// Where a point `z` metres up throws its shadow on the ground.
    pub fn shadow(&self, s: f64, x: f64, z: f64) -> [f64; 2] {
        self.px(s, x + z * SHADOW)
    }

    /// A screen point (px) on the ground (s, x).
    pub fn ground(&self, p: [f64; 2]) -> [f64; 2] {
        let q = [(p[0] - self.c[0]) / self.k, (p[1] - self.c[1]) / self.k];
        [
            q[0] * self.along[0] + q[1] * self.along[1],
            q[0] * self.across[0] + q[1] * self.across[1],
        ]
    }

    /// A length in metres on the screen (px).
    pub fn len(&self, m: f64) -> f64 {
        m * self.k
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn upright_seat_zero_looks_up_the_screen() {
        let v = View::new([1000.0, 2000.0], 2.0, [0.0, -1.0]);
        let p = v.px(1.0, 0.0);
        assert!(p[1] < 1000.0, "+s is up the screen");
        let q = v.px(0.0, 1.0);
        assert!(q[0] > 500.0, "+x is seat 0's right");
        let g = v.ground(v.px(2.0, -1.5));
        assert!((g[0] - 2.0).abs() < 1e-9 && (g[1] + 1.5).abs() < 1e-9);
    }
}
