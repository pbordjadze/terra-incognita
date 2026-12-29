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
pub const SLOW: f64 = 0.3;
pub const FAST: f64 = 0.62;
/// Where the main current runs (m across) and how wide it is.
pub const THREAD: f64 = 3.5;
pub const THREAD_W: f64 = 1.5;

/// How far the river has bent away to the right below the angler (m): behind the angler is meadow.
pub fn bend(y: f64) -> f64 {
    let k = ((-1.5 - y) / 5.5).clamp(0.0, 1.0);
    11.0 * k * k * (3.0 - 2.0 * k)
}

/// The near bank's edge across (m) at `y` (m upstream): it wanders a little.
pub fn near_edge(y: f64) -> f64 {
    0.25 * (y * 0.23 + 0.4).sin() - 0.12 * (y * 0.61).sin() + bend(y)
}

/// The far bank's edge.
pub fn far_edge(y: f64) -> f64 {
    WIDTH + 0.45 * (y * 0.17 + 1.0).sin() + 0.2 * (y * 0.47).cos() + bend(y) * 1.3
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
    let main =
        (-((x - THREAD - 0.25 * (y * 0.13).sin() - bend(y) * 1.15) / THREAD_W).powi(2)).exp();
    (SLOW + FAST * main) * banks.max(0.35)
}

/// The picture: points from the top left. The water is seen from behind and above the angler, looking up
/// the stream at about 55 degrees down, in a gentle perspective: a metre upstream is shorter on the glass
/// than a metre across, the stream narrows as it goes away, and a thing in the air stands up the picture
/// from its shadow.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View {
    pub size: [f64; 2],
    /// Points a metre across at the angler; where plan x = `MID` is across the glass; where the angler's
    /// y = 0 is down it; and where the water's lines meet, far above the top (points).
    pub s: f64,
    pub cx: f64,
    pub y0: f64,
    pub horizon: f64,
}

/// sin and cos of the camera's look down (55°), and how far off the perspective's vanishing is (m).
const DOWN_Y: f64 = 0.82;
const DOWN_Z: f64 = 0.57;
pub const DEPTH: f64 = 40.0;
/// The plan's middle across (m): the picture is centred on it.
pub const MID: f64 = 1.75;

impl View {
    pub fn new(size: [f64; 2]) -> View {
        let w = size[0].max(1.0);
        let h = size[1].max(1.0);
        // 10 m across at the angler (the near bank, most of the river), and room up and down for a cast
        // of 16 m upstream and its back cast behind
        let s = (w / 10.0).min(h / 20.0).max(1e-3);
        let y0 = h * 0.72;
        View {
            size: [w, h],
            s,
            cx: w * 0.5,
            y0,
            horizon: y0 - DEPTH * s * DOWN_Y,
        }
    }

    /// How much smaller things are `y` m upstream than at the angler.
    pub fn shrink(&self, y: f64) -> f64 {
        DEPTH / (DEPTH + y.max(-0.7 * DEPTH))
    }

    /// Where a plan point (m, with its height) is on the glass (points).
    pub fn at(&self, p: [f64; 3]) -> [f64; 2] {
        let f = self.shrink(p[1]);
        [
            self.cx + self.s * f * (p[0] - MID),
            self.horizon + (self.y0 - self.horizon) * f - self.s * f * DOWN_Z * p[2],
        ]
    }

    /// The plan point on the water under a point of the glass.
    pub fn plan(&self, q: [f64; 2]) -> [f64; 2] {
        let f = ((q[1] - self.horizon) / (self.y0 - self.horizon)).max(1e-6);
        [
            MID + (q[0] - self.cx) / (self.s * f),
            DEPTH * (1.0 / f - 1.0),
        ]
    }

    /// Points a metre across, `y` m upstream.
    pub fn s_at(&self, y: f64) -> f64 {
        self.s * self.shrink(y)
    }
}

/// The weed beds (water crowfoot) the trout lie below: centre (m), half width across, half length.
pub const BEDS: [([f64; 2], f64, f64); 7] = [
    ([0.95, 8.0], 0.5, 1.5),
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
