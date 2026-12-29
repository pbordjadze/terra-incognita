//! The water: a stretch of the Test seen from the angler's bank, looking upstream (SOURCES.md, "The
//! place"). Metres on a plan: `x` across from the near bank's edge, `y` upstream from where the angler
//! stands, `z` up from the water. The stream runs down the picture toward the reader, fastest in the
//! middle and slow under the banks and behind the weed beds where the trout lie (`current`). The camera
//! stands behind and above the angler, looking up the river and down at it (`View`).

/// The river's width (m) at the angler, and the far bank's edge beyond it.
pub const WIDTH: f64 = 7.0;
/// Where the angler stands: on the near bank, a little back from the edge (m).
pub const ANGLER: [f64; 2] = [-0.75, 0.0];
/// The angler's casting hand (m, with its height).
pub const HAND: [f64; 3] = [-0.45, 0.25, 1.3];
/// The water under the banks and in the weeds' shelter, and the main current's extra in mid-stream (m/s).
pub const SLOW: f64 = 0.24;
pub const FAST: f64 = 0.62;
/// Where the main current runs (m across) and how wide it is.
pub const THREAD: f64 = 3.5;
pub const THREAD_W: f64 = 1.5;

/// The near bank's edge across (m) at `y` (m upstream): it wanders a little.
pub fn near_edge(y: f64) -> f64 {
    0.25 * (y * 0.23 + 0.4).sin() - 0.12 * (y * 0.61).sin()
}

/// The far bank's edge.
pub fn far_edge(y: f64) -> f64 {
    WIDTH + 0.45 * (y * 0.17 + 1.0).sin() + 0.2 * (y * 0.47).cos()
}

/// Whether a plan point is over the water.
pub fn wet(x: f64, y: f64) -> bool {
    x > near_edge(y) && x < far_edge(y)
}

/// The surface current downstream (m/s, toward the angler: −y) at a plan point; `thread` false is the
/// switch that makes the stream run the same everywhere.
pub fn current(x: f64, y: f64, thread: bool) -> f64 {
    if !wet(x, y) {
        return 0.0;
    }
    let edge = (x - near_edge(y)).min(far_edge(y) - x).max(0.0);
    let banks = (edge / 0.6).min(1.0);
    if !thread {
        return (SLOW + 0.5 * FAST) * banks.max(0.35);
    }
    let main = (-((x - THREAD - 0.25 * (y * 0.13).sin()) / THREAD_W).powi(2)).exp();
    (SLOW + FAST * main) * banks.max(0.35)
}

/// The picture: points from the top left. The plan is seen from behind and above at about 55 degrees
/// down, so a metre upstream is shorter on the glass than a metre across, and a thing in the air stands
/// up the picture from its shadow.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View {
    pub size: [f64; 2],
    /// Points a metre across, and where plan x = 0 and the angler's y = 0 are on screen.
    pub s: f64,
    pub x0: f64,
    pub y0: f64,
}

/// sin and cos of the camera's look down (55°).
const DOWN_Y: f64 = 0.82;
const DOWN_Z: f64 = 0.57;

impl View {
    pub fn new(size: [f64; 2]) -> View {
        let w = size[0].max(1.0);
        let h = size[1].max(1.0);
        // 13.5 m across (the near bank's meadow, the river, the far bank), and room up and down for a
        // cast of 16 m upstream and its back cast behind
        let s = (w / 13.5).min(h / 25.0).max(1e-3);
        View {
            size: [w, h],
            s,
            x0: w * 0.5 - s * 1.75,
            y0: h * 0.66,
        }
    }

    /// Where a plan point (m, with its height) is on the glass (points).
    pub fn at(&self, p: [f64; 3]) -> [f64; 2] {
        [
            self.x0 + self.s * p[0],
            self.y0 - self.s * (DOWN_Y * p[1] + DOWN_Z * p[2]),
        ]
    }

    /// The plan point on the water under a point of the glass.
    pub fn plan(&self, q: [f64; 2]) -> [f64; 2] {
        [
            (q[0] - self.x0) / self.s,
            (self.y0 - q[1]) / (self.s * DOWN_Y),
        ]
    }

    /// Points a metre upstream (on the water).
    pub fn sy(&self) -> f64 {
        self.s * DOWN_Y
    }
}

/// The weed beds (water crowfoot) the trout lie below: centre (m), half width across, half length.
pub const BEDS: [([f64; 2], f64, f64); 7] = [
    ([1.55, 6.9], 0.55, 1.5),
    ([4.15, 11.3], 0.6, 1.7),
    ([5.25, 15.6], 0.55, 1.8),
    ([2.4, 2.2], 0.45, 1.1),
    ([5.6, 4.8], 0.5, 1.4),
    ([2.2, 13.4], 0.5, 1.2),
    ([6.0, 20.5], 0.6, 1.9),
];

/// How much of a bed's shelter slows the current at a point behind it (0 none .. 1 its full lee).
pub fn lee(x: f64, y: f64) -> f64 {
    let mut l: f64 = 0.0;
    for (c, w, h) in BEDS {
        let dx = (x - c[0]) / (w * 1.2);
        let dy = (c[1] - h - y) / 2.2;
        if dy > -0.6 && dy < 1.0 {
            l = l.max((1.0 - dx * dx).max(0.0) * (1.0 - dy.abs().min(1.0)));
        }
    }
    l
}

/// The current with the weeds' lee taken off: what a fly, a dun or the line feels.
pub fn flow(x: f64, y: f64, thread: bool) -> f64 {
    current(x, y, thread) * (1.0 - 0.55 * lee(x, y))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_middle_runs_faster_than_the_edges_and_the_view_inverts() {
        let mid = flow(THREAD, 8.0, true);
        let edge = flow(0.4, 8.0, true);
        assert!(mid > edge * 1.8, "{mid} {edge}");
        assert_eq!(current(-2.0, 3.0, true), 0.0);
        let v = View::new([393.0, 852.0]);
        let q = v.at([2.0, 7.0, 0.0]);
        let p = v.plan(q);
        assert!((p[0] - 2.0).abs() < 1e-9 && (p[1] - 7.0).abs() < 1e-9);
        let zero = View::new([0.0, 0.0]);
        assert!(zero.s.is_finite() && zero.s > 0.0);
    }
}
