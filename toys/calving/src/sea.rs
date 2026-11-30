//! The fjord's water in section: the surface's height along the fjord (a wave line: a ridge of water runs
//! both ways from where a berg rolls, at a speed the toy picks, rocking everything it passes, reflected by the
//! glacier's face and let out past the sill), and the murk under it: the churn a roll leaves in the water
//! (Burton et al. 2012: most of a capsize's energy goes into the water as turbulence, little into the wave),
//! the meltwater plume rising up the face, settling out slowly.

/// The wave line: cells of `DX` metres from `X0` (beyond the plate on both sides).
pub const X0: f32 = -400.0;
pub const DX: f32 = 6.0;
pub const N: usize = 300;
/// How fast a wave runs along the fjord (m/s of the toy's time) and how fast it dies.
const C: f32 = 330.0;
const DAMP: f32 = 0.22;
/// How much of the water a berg shoves aside goes into the wave (the rest is churn: Burton et al. 2012).
const GAIN: f32 = 0.12;
/// The murk's grid: columns as the wave's, rows `MZ` metres deep from the surface.
pub const MW: usize = 120;
pub const MH: usize = 64;
pub const MX0: f32 = -60.0;
pub const MCELL: f32 = 11.0;
pub const MZ: f32 = 13.0;

pub struct Sea {
    pub h: Vec<f32>,
    pub v: Vec<f32>,
    /// where the glacier's face stands (x, m): the wave reflects from it
    pub wall: f32,
    /// churn (0..) and rising meltwater (0..), row-major from the surface down
    pub murk: Vec<f32>,
    pub plume: Vec<f32>,
    /// the wave's energy (for the organ's swell)
    pub energy: f32,
}

impl Default for Sea {
    fn default() -> Self {
        Sea::new()
    }
}

impl Sea {
    pub fn new() -> Sea {
        Sea {
            h: vec![0.0; N],
            v: vec![0.0; N],
            wall: 1e9,
            murk: vec![0.0; MW * MH],
            plume: vec![0.0; MW * MH],
            energy: 0.0,
        }
    }

    fn cell(x: f32) -> f32 {
        (x - X0) / DX
    }

    /// The surface's height at `x` (m above still water).
    pub fn height(&self, x: f32) -> f32 {
        let c = Sea::cell(x).clamp(0.0, (N - 1) as f32 - 0.001);
        let i = c as usize;
        let f = c - i as f32;
        self.h[i] * (1.0 - f) + self.h[(i + 1).min(N - 1)] * f
    }

    pub fn slope(&self, x: f32) -> f32 {
        (self.height(x + DX) - self.height(x - DX)) / (2.0 * DX)
    }

    /// Water pushed aside by `area` m² going under between `a` and `b`: it rises just outside them.
    pub fn displace(&mut self, a: f32, b: f32, area: f32) {
        if !area.is_finite() {
            return;
        }
        let spread = 90.0;
        let per = GAIN * area * 0.5 / spread;
        self.add(a - spread, a, per);
        self.add(b, b + spread, per);
    }

    /// A side pushing `q` m² of water outward at `x` this step.
    pub fn push(&mut self, x: f32, q: f32) {
        if !q.is_finite() {
            return;
        }
        let spread = 90.0;
        let half = spread * 0.5;
        self.add(x - half, x + half, GAIN * q / spread);
    }

    fn add(&mut self, a: f32, b: f32, dh: f32) {
        let i0 = Sea::cell(a).floor().max(0.0) as usize;
        let i1 = (Sea::cell(b).ceil().max(0.0) as usize).min(N - 1);
        for i in i0..=i1 {
            if X0 + i as f32 * DX <= self.wall {
                self.h[i] = (self.h[i] + dh).clamp(-60.0, 60.0);
            }
        }
    }

    /// A drop: a ring of water from a finger or a falling block, `amp` metres at `x`.
    pub fn drop(&mut self, x: f32, amp: f32) {
        let c = Sea::cell(x);
        for i in 0..N {
            let d = (i as f32 - c) * DX / 18.0;
            if d.abs() < 4.0 && X0 + i as f32 * DX <= self.wall {
                self.v[i] -= amp * (-d * d).exp() * 6.0;
            }
        }
    }

    /// One step of `dt`: the wave line, then the murk.
    pub fn step(&mut self, dt: f32) {
        let k = C * C / (DX * DX);
        let iw = (Sea::cell(self.wall).floor().max(1.0) as usize).min(N - 1);
        let mut e = 0.0;
        for i in 0..N {
            let l = if i == 0 { self.h[0] } else { self.h[i - 1] };
            // the face is a wall: past it the water mirrors
            let r = if i + 1 >= iw || i + 1 >= N {
                self.h[i]
            } else {
                self.h[i + 1]
            };
            let lap = l - 2.0 * self.h[i] + r;
            // let out at the left (past the sill into Disko Bay): a sponge
            let sponge = if i < 40 { (40 - i) as f32 * 0.25 } else { 0.0 };
            self.v[i] += (k * lap - (DAMP + sponge) * self.v[i]) * dt;
        }
        for i in 0..N {
            if i >= iw {
                self.h[i] = 0.0;
                self.v[i] = 0.0;
                continue;
            }
            self.h[i] = (self.h[i] + self.v[i] * dt).clamp(-40.0, 40.0);
            // and settles back toward still water slowly (the mean level)
            self.h[i] *= 1.0 - 0.05 * dt;
            e += self.h[i] * self.h[i];
        }
        // a little smoothing, so a shove makes a swell and not a spike
        let mut prev = self.h[0];
        for i in 1..N - 1 {
            let here = self.h[i];
            self.h[i] += 0.03 * (prev - 2.0 * here + self.h[i + 1]);
            prev = here;
        }
        self.energy = (e / N as f32).sqrt();
    }

    /// The murk: churn stirred in where something rolls or falls, settling and spreading; the plume rising
    /// up the face from the bed (the meltwater that undercuts it).
    pub fn murk_step(&mut self, dt: f32, plume_on: bool, bed_at_face: f32) {
        let decay = 1.0 - 0.12 * dt;
        let mut next = self.murk.clone();
        for r in 1..MH - 1 {
            for c in 1..MW - 1 {
                let i = r * MW + c;
                let m = self.murk[i];
                let avg =
                    (self.murk[i - 1] + self.murk[i + 1] + self.murk[i - MW] + self.murk[i + MW])
                        * 0.25;
                next[i] = (m + (avg - m) * (2.4 * dt).min(1.0)) * decay;
            }
        }
        self.murk = next;
        // the plume: fresh water from under the glacier, rising along the face
        let pc = ((self.wall - MX0) / MCELL).floor() as i32 - 1;
        let decay_p = 1.0 - 0.6 * dt;
        for v in self.plume.iter_mut() {
            *v *= decay_p;
        }
        if plume_on && pc > 2 && (pc as usize) < MW {
            let bottom = ((-bed_at_face) / MZ).min((MH - 1) as f32) as usize;
            for r in 0..=bottom {
                for dc in 0..3usize {
                    let c = pc as usize - dc;
                    let i = r * MW + c;
                    let w = 1.0 - dc as f32 * 0.35;
                    self.plume[i] = (self.plume[i] + dt * 1.6 * w).min(1.0);
                }
            }
        }
        // churn has nowhere to be past the face
        if pc >= 0 {
            for r in 0..MH {
                for c in (pc.max(0) as usize + 1).min(MW)..MW {
                    self.murk[r * MW + c] = 0.0;
                }
            }
        }
    }

    /// Stirs churn into the water at a point (x, depth below the surface, both m).
    pub fn stir(&mut self, x: f32, depth: f32, amount: f32, radius: f32) {
        if !amount.is_finite() {
            return;
        }
        let c0 = (x - MX0) / MCELL;
        let r0 = depth / MZ;
        let rc = radius / MCELL;
        let rr = radius / MZ;
        let (cl, ch) = (
            (c0 - rc).floor().max(0.0) as usize,
            ((c0 + rc).ceil().max(0.0) as usize).min(MW - 1),
        );
        let (rl, rh) = (
            (r0 - rr).floor().max(0.0) as usize,
            ((r0 + rr).ceil().max(0.0) as usize).min(MH - 1),
        );
        for r in rl..=rh {
            for c in cl..=ch {
                let dx = (c as f32 + 0.5 - c0) / rc.max(0.5);
                let dz = (r as f32 + 0.5 - r0) / rr.max(0.5);
                let d2 = dx * dx + dz * dz;
                if d2 < 1.0 {
                    let i = r * MW + c;
                    self.murk[i] = (self.murk[i] + amount * (1.0 - d2)).min(1.5);
                }
            }
        }
    }

    /// For the tests: still water.
    pub fn calm(&mut self) {
        self.h.iter_mut().for_each(|h| *h = 0.0);
        self.v.iter_mut().for_each(|v| *v = 0.0);
    }

    /// Nothing has blown up (the chaos check's invariant).
    pub fn finite(&self) -> bool {
        self.h.iter().chain(self.v.iter()).all(|x| x.is_finite())
    }
}
