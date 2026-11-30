//! The torosy: a pressure ridge across the view, slabs of the sheet broken and stood on edge where warm days
//! pushed the ice together along an old crack. When the sun warms the sheet it swells, and with nowhere to
//! go it shoves at the ridge: a stretch of slabs heaves up in jolts, each jolt a bang in the ice, and the
//! plate catches the slabs' edges at each pose, a fan of rising lines.

use crate::lake::{h, Rng, View};
use crate::shot::Shot;
use crate::sound::{Hit, Kind};

pub struct Slab {
    /// the foot's middle on the ice (x, z), its width along the ridge and height (m)
    pub at: [f32; 2],
    pub w: f32,
    pub hgt: f32,
    /// its lean off upright, toward the camera when positive (radians), and how far it has been lifted (m)
    pub lean: f32,
    pub lift: f32,
    /// where a heave is taking it: the lift and lean it is shoved toward
    goal: Option<(f32, f32)>,
}

pub struct Ridge {
    pub slabs: Vec<Slab>,
    /// the ridge's run (unit x, z)
    pub u: [f32; 2],
    /// the next jolt (s from now) while a heave is on
    jolt: f32,
    rng: Rng,
}

impl Ridge {
    pub fn new(seed: u32) -> Ridge {
        let mut r = Rng(seed | 1);
        let a = [-14.0f32, 44.0];
        let b = [16.0f32, 24.0];
        let len = ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2)).sqrt();
        let u = [(b[0] - a[0]) / len, (b[1] - a[1]) / len];
        let mut slabs = Vec::new();
        let mut s = 0.0;
        while s < len {
            let w = r.range(0.6, 1.9);
            let off = r.range(-0.6, 0.6);
            slabs.push(Slab {
                at: [a[0] + u[0] * s - u[1] * off, a[1] + u[1] * s + u[0] * off],
                w,
                hgt: r.range(0.35, 1.5) * (0.5 + 0.5 * ((s / len) * 3.1).sin().abs()),
                lean: r.range(-1.2, 1.2),
                lift: 0.0,
                goal: None,
            });
            s += w * r.range(0.45, 0.8);
        }
        Ridge {
            slabs,
            u,
            jolt: 0.0,
            rng: r,
        }
    }

    pub fn heaving(&self) -> bool {
        self.slabs.iter().any(|s| s.goal.is_some())
    }

    /// The warm sheet shoves: a stretch of the ridge starts to heave.
    pub fn shove(&mut self) {
        let n = self.slabs.len();
        if n == 0 || self.heaving() {
            return;
        }
        let k = (4.0 + 6.0 * self.rng.f()) as usize;
        let i0 = ((n.saturating_sub(k)) as f32 * self.rng.f()) as usize;
        for i in i0..(i0 + k).min(n) {
            let s = &mut self.slabs[i];
            let up = (self.rng.range(0.25, 0.7))
                .min(2.4 - s.hgt - s.lift)
                .max(0.0);
            let tilt = s.lean + self.rng.range(-0.35, 0.35);
            s.goal = Some((s.lift + up, tilt.clamp(-1.1, 1.1)));
        }
        self.jolt = 0.0;
    }

    pub fn step(&mut self, dt: f32, hits: &mut Vec<Hit>) {
        if !self.heaving() {
            return;
        }
        self.jolt -= dt;
        if self.jolt > 0.0 {
            return;
        }
        // a jolt: every heaving slab goes part of the way at once, with a bang
        self.jolt = self.rng.range(0.25, 0.8);
        let mut at = None;
        for s in self.slabs.iter_mut() {
            if let Some((lift, lean)) = s.goal {
                let k = self.rng.range(0.25, 0.55);
                s.lift += (lift - s.lift) * k;
                s.lean += (lean - s.lean) * k;
                at.get_or_insert(s.at);
                if (lift - s.lift).abs() < 0.03 {
                    s.lift = lift;
                    s.lean = lean;
                    s.goal = None;
                }
            }
        }
        if let Some(p) = at {
            hits.push(Hit::at(
                [p[0], 0.0, p[1]],
                0.55 + 0.3 * self.rng.f(),
                Kind::Push,
            ));
        }
    }

    /// Each slab a broken shard of the sheet stood on edge: its broken edges catch the sun (the clear ice
    /// between them hardly does), a few streaks of light down its face, the far ones fainter.
    pub fn expose(&self, s: &mut Shot, v: &View) {
        for (i, sl) in self.slabs.iter().enumerate() {
            if let Some(pr) = self.shard(sl, i as u32, v) {
                let z = pr[0].1;
                let lum = (0.012 * (1.0 - z / 140.0)).max(0.004) * (0.7 + 0.6 * h(i as u32 * 13));
                let wdt = (0.5 * v.ppp * (30.0 / z)).clamp(0.4 * v.ppp, 1.3 * v.ppp);
                for k in 1..5 {
                    s.line(pr[k].0, pr[(k + 1) % 5].0, wdt, 0.6 * v.ppp, lum);
                }
                // the face: the clear ice catches only a glint, along the longest broken edge
                let mid = lerp(pr[2].0, pr[4].0, 0.5);
                s.line(
                    lerp(pr[0].0, pr[1].0, 0.5),
                    mid,
                    wdt * 3.0,
                    2.0 * v.ppp,
                    lum * 0.15,
                );
            }
        }
    }

    /// A slab's five corners on the screen: its foot (two), a shoulder, its broken peak, a shoulder.
    fn shard(&self, sl: &Slab, i: u32, v: &View) -> Option<Vec<([f32; 2], f32)>> {
        // each slab turned a little off the ridge's run
        let yaw = (h(i * 7 + 1) - 0.5) * 0.9;
        let (cy, sy) = (yaw.cos(), yaw.sin());
        let u = [
            self.u[0] * cy - self.u[1] * sy,
            self.u[0] * sy + self.u[1] * cy,
        ];
        let (c, sn) = (sl.lean.cos(), sl.lean.sin());
        let nrm = [-u[1], u[0]];
        let up = [-nrm[0] * sn, c, -nrm[1] * sn];
        let corner = |a: f32, b: f32| {
            [
                sl.at[0] + u[0] * a * sl.w * 0.5 + up[0] * b,
                sl.lift * 0.6 + up[1] * b - 0.3,
                sl.at[1] + u[1] * a * sl.w * 0.5 + up[2] * b,
            ]
        };
        let j = |k: u32| h(i * 31 + k);
        let pts = [
            corner(-1.0, 0.0),
            corner(1.0, 0.0),
            corner(1.0 - 0.4 * j(1), sl.hgt * (0.35 + 0.4 * j(2))),
            corner(0.8 * j(3) - 0.4, sl.hgt),
            corner(-1.0 + 0.4 * j(4), sl.hgt * (0.3 + 0.4 * j(5))),
        ];
        let pr: Vec<_> = pts.iter().filter_map(|p| v.project(*p)).collect();
        (pr.len() == 5).then_some(pr)
    }
}

fn lerp(a: [f32; 2], b: [f32; 2], f: f32) -> [f32; 2] {
    [a[0] + (b[0] - a[0]) * f, a[1] + (b[1] - a[1]) * f]
}
