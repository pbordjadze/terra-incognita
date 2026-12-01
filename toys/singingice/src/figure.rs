//! You on the ice, as Marey dressed his walkers for geometric chronophotography: a suit of black velvet with
//! bright stripes down the near arm and leg and a bright spot at each joint, so the plate keeps only a
//! system of lines, and a walk becomes a fan of them. Where a finger rests you stand; dragged, you walk
//! after it; standing still you load the ice, and if the cold has drawn it tight enough it lets go under you.

use crate::lake::View;
use crate::shot::Shot;

/// Walking speed (m/s) and stride length (m).
const WALK: f32 = 1.5;
const STRIDE: f32 = 1.4;

pub struct Figure {
    /// where you stand (x, z) and the way you face (radians, 0 = +x)
    pub at: [f32; 2],
    pub face: f32,
    /// where you are going (x, z)
    pub to: [f32; 2],
    /// the stride's phase (radians) and how much of a step is in the legs (0 standing, 1 walking)
    phase: f32,
    stepping: f32,
    /// how long you have stood still (s)
    pub still: f32,
    pub here: bool,
    t: f32,
}

impl Figure {
    pub fn new() -> Figure {
        Figure {
            at: [0.0, 12.0],
            face: 0.0,
            to: [0.0, 12.0],
            phase: 0.0,
            stepping: 0.0,
            still: 0.0,
            here: false,
            t: 0.0,
        }
    }

    /// Put down at (x, z).
    pub fn stand(&mut self, at: [f32; 2]) {
        if !self.here {
            self.at = at;
            self.face = if at[0] > 0.0 {
                std::f32::consts::PI
            } else {
                0.0
            };
        }
        self.to = at;
        self.here = true;
        self.still = 0.0;
    }

    pub fn step(&mut self, dt: f32) {
        self.t += dt;
        if !self.here {
            return;
        }
        let d = [self.to[0] - self.at[0], self.to[1] - self.at[1]];
        let dist = (d[0] * d[0] + d[1] * d[1]).sqrt();
        if dist > 0.15 {
            let go = (WALK * dt).min(dist);
            self.at[0] += d[0] / dist * go;
            self.at[1] += d[1] / dist * go;
            let want = d[1].atan2(d[0]);
            let mut turn = want - self.face;
            while turn > std::f32::consts::PI {
                turn -= std::f32::consts::TAU;
            }
            while turn < -std::f32::consts::PI {
                turn += std::f32::consts::TAU;
            }
            self.face += turn * (dt * 6.0).min(1.0);
            self.phase += go / STRIDE * std::f32::consts::TAU;
            self.stepping = (self.stepping + dt * 4.0).min(1.0);
            self.still = 0.0;
        } else {
            self.stepping = (self.stepping - dt * 3.0).max(0.0);
            self.still += dt;
        }
    }

    /// The joints of the near side (head, shoulder, elbow, wrist, hip, knee, ankle, toe), on the ice's axes.
    fn joints(&self) -> [[f32; 3]; 8] {
        let f = [self.face.cos(), self.face.sin()];
        // the near side is the one toward the camera
        let side = if f[0] >= 0.0 { -1.0 } else { 1.0 };
        let sd = [-f[1] * side, f[0] * side];
        let s = self.stepping;
        let ph = self.phase;
        let sway = 0.01 * (self.t * 1.3).sin() * (1.0 - s);
        let bob = 0.03 * s * (2.0 * ph).cos();
        let p = |fw: f32, up: f32, out: f32| {
            [
                self.at[0] + f[0] * (fw + sway) + sd[0] * out,
                up + bob,
                self.at[1] + f[1] * (fw + sway) + sd[1] * out,
            ]
        };
        let thigh = 0.45 * s * ph.sin();
        let knee_bend = s * (0.12 + 0.55 * (ph - 0.9).sin().max(0.0));
        let hip = p(0.0, 0.93, 0.12);
        let knee = p(0.46 * thigh.sin(), 0.93 - 0.46 * thigh.cos(), 0.12);
        let shin = thigh - knee_bend;
        let ankle = [
            knee[0] + f[0] * 0.45 * shin.sin(),
            knee[1] - 0.45 * shin.cos(),
            knee[2] + f[1] * 0.45 * shin.sin(),
        ];
        let toe = [
            ankle[0] + f[0] * 0.17,
            (ankle[1] - 0.05).max(0.01),
            ankle[2] + f[1] * 0.17,
        ];
        let arm = -0.35 * s * ph.sin();
        let shoulder = p(0.02, 1.43, 0.17);
        let elbow = p(0.02 + 0.3 * arm.sin(), 1.43 - 0.3 * arm.cos(), 0.19);
        let fore = arm + 0.25 + 0.2 * s;
        let wrist = [
            elbow[0] + f[0] * 0.27 * fore.sin(),
            elbow[1] - 0.27 * fore.cos(),
            elbow[2] + f[1] * 0.27 * fore.sin(),
        ];
        let head = p(0.04, 1.66, 0.05);
        [head, shoulder, elbow, wrist, hip, knee, ankle, toe]
    }

    /// This exposure: the stripes and spots of the suit.
    pub fn expose(&self, s: &mut Shot, v: &View) {
        if !self.here {
            return;
        }
        let j = self.joints();
        let pr: Vec<_> = j.iter().map(|p| v.project(*p)).collect();
        let Some((_, z)) = pr[4] else {
            return;
        };
        let wdt = v.px(0.022, z).max(0.6 * v.ppp);
        let lum = 0.7;
        for (a, b) in [(1, 2), (2, 3), (4, 5), (5, 6), (6, 7), (1, 4)] {
            if let (Some((pa, _)), Some((pb, _))) = (pr[a], pr[b]) {
                let l = if (a, b) == (1, 4) { lum * 0.35 } else { lum };
                s.line(pa, pb, wdt, 0.6 * v.ppp, l);
            }
        }
        for (k, q) in pr.iter().enumerate() {
            if let Some((c, _)) = q {
                let r = if k == 0 {
                    v.px(0.06, z)
                } else {
                    v.px(0.035, z)
                };
                s.disc(*c, r.max(0.9 * v.ppp), 0.6 * v.ppp, 0.85);
            }
        }
    }
}

impl Default for Figure {
    fn default() -> Self {
        Figure::new()
    }
}
