//! A sockeye in spawning colour, pressed as a fish: the body bent along the arc it flies (or thrashing in
//! a bear's jaws), the scarlet flank with the spawning male's darker humped back, a pale belly on the
//! inside of the bend, the olive head with its gill line, dark eye and pale hooked jaw, and a forked tail
//! beating. Every press follows the spine, so the fish turns along its path.

use crate::canvas::{Canvas, Dab};

const SCARLET: [f32; 3] = [0.80, 0.12, 0.09];
const CRIMSON: [f32; 3] = [0.52, 0.07, 0.07];
const BELLY: [f32; 3] = [0.88, 0.66, 0.58];
const OLIVE: [f32; 3] = [0.24, 0.33, 0.14];
const GILL: [f32; 3] = [0.13, 0.17, 0.08];
const JAW: [f32; 3] = [0.88, 0.84, 0.72];
const EYE: [f32; 3] = [0.03, 0.03, 0.02];
/// The river a fish under the surface is seen through.
const RIVER: [f32; 3] = [0.07, 0.24, 0.24];

/// How a fish lies: where its middle is, the way its head points, how its spine bends (radians over a
/// body length, + toward its belly side), its tail's beat, its length and how much of it shows.
pub struct Pose {
    pub at: [f32; 2],
    pub heading: f32,
    pub bend: f32,
    pub beat: f32,
    pub len: f32,
    pub fade: f32,
    /// +1 when the belly is on the heading's right hand (+ across), -1 on its left
    pub belly: f32,
    /// how deep under the water it is seen (0 in the air; toward 1 the river's own colour)
    pub murk: f32,
}

struct Spine {
    at: [f32; 2],
    along: [f32; 2],
    across: [f32; 2],
    half: f32,
    bend: f32,
    beat: f32,
}

impl Spine {
    /// The point `t` of the way from the middle (-1 the tail's root, +1 the snout), `off` body-lengths
    /// to the belly side; and the spine's direction there.
    fn point(&self, t: f32, off: f32) -> ([f32; 2], f32) {
        let s = t * self.half;
        // the bend is an arc; the tail's beat swings only the rear half
        let tail = (-t).max(0.0);
        let side = self.bend * s * s / (2.0 * self.half) + self.beat * self.half * tail * tail;
        let slope = self.bend * t - self.beat * 2.0 * tail;
        let off = off * self.half * 2.0;
        let p = [
            self.at[0] + self.along[0] * s + self.across[0] * (side + off),
            self.at[1] + self.along[1] * s + self.across[1] * (side + off),
        ];
        (p, slope.atan())
    }
}

/// Presses one sockeye.
pub fn sockeye(c: &mut Canvas, p: &Pose, seed: f32) {
    if p.len < 2.0 || p.fade <= 0.02 {
        return;
    }
    let (sn, cs) = p.heading.sin_cos();
    let b = p.belly.signum();
    let spine = Spine {
        at: p.at,
        along: [cs, sn],
        // the belly side, whichever hand it is on
        across: [-sn * b, cs * b],
        half: p.len * 0.5,
        bend: p.bend * b,
        beat: p.beat * b,
    };
    let len = p.len;
    let cover = p.fade.clamp(0.0, 1.0);
    let murk = p.murk.clamp(0.0, 1.0);
    let mut put = |t: f32, off: f32, r: [f32; 2], turn: f32, col: [f32; 3], k: f32| {
        let (at, a) = spine.point(t, off);
        let col = [
            col[0] + (RIVER[0] - col[0]) * murk,
            col[1] + (RIVER[1] - col[1]) * murk,
            col[2] + (RIVER[2] - col[2]) * murk,
        ];
        c.dab(
            &Dab::new(at, r, p.heading + (a + turn) * b, col)
                .cover(cover)
                .thick(1.5)
                .seed(seed + k),
        );
    };
    // the forked tail: two lobes swept back from the root, the beat carrying them
    for (lobe, k) in [(0.55f32, 0.0), (-0.55, 1.0)] {
        put(
            -1.08,
            lobe * 0.07,
            [len * 0.11, len * 0.035],
            lobe,
            CRIMSON,
            k,
        );
    }
    // the narrow wrist, then the body thickening to the shoulders
    for (t, w, col) in [
        (-0.80, 0.06, CRIMSON),
        (-0.50, 0.11, SCARLET),
        (-0.15, 0.16, SCARLET),
        (0.20, 0.17, SCARLET),
    ] {
        put(t, 0.0, [len * 0.21, len * w], 0.0, col, 2.0 + t);
    }
    // the fins: the anal fin under, the dorsal on the spawning male's humped back
    put(-0.45, 0.12, [len * 0.08, len * 0.035], 0.6, CRIMSON, 11.0);
    put(-0.05, -0.18, [len * 0.09, len * 0.05], -0.5, CRIMSON, 5.0);
    // the pale belly on the inside of the bend, the humped back dark along the outside
    put(-0.05, 0.075, [len * 0.27, len * 0.05], 0.0, BELLY, 3.0);
    put(0.05, -0.1, [len * 0.3, len * 0.055], 0.0, CRIMSON, 4.0);
    // the head, big and olive: behind it the gill line, the snout reaching on, the hooked pale jaw
    // under it, the eye ringed pale
    put(0.6, 0.0, [len * 0.19, len * 0.145], 0.0, OLIVE, 6.0);
    put(0.88, 0.01, [len * 0.12, len * 0.09], 0.0, OLIVE, 7.0);
    put(0.42, 0.0, [len * 0.015 + 0.6, len * 0.14], 0.0, GILL, 8.0);
    put(0.9, 0.08, [len * 0.12, len * 0.04], 0.45, JAW, 9.0);
    let ring = len * 0.04 + 0.5;
    put(0.72, -0.05, [ring, ring], 0.0, JAW, 10.0);
    put(0.72, -0.05, [ring * 0.6, ring * 0.6], 0.0, EYE, 10.5);
}
