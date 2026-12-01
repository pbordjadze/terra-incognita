//! A crack running across the lake: the cold has drawn the sheet tight, and where it gives the break runs
//! both ways from its start for kilometres, wandering a little, now and then forking. Each stretch that
//! opens is a knock in the ice, so the running crack sounds as a stream of knocks from farther and farther
//! away (`sound`); on the plate its newly opened stretch is the bright one (the fresh break is white with
//! shattered crystal), and the whole line goes on burning in at every exposure after.

use crate::lake::{h, Rng, View};
use crate::shot::Shot;
use crate::sound::{Hit, Kind};

/// A crack runs in jumps, stick and slip: each jump is one knock, this far apart along it (m, least and
/// most; drawn).
const JUMP_M: [f32; 2] = [220.0, 520.0];

struct Tip {
    pts: Vec<[f32; 2]>,
    /// when each point opened (s)
    when: Vec<f64>,
    dir: f32,
    left: f32,
    to_knock: f32,
    forks: u32,
}

pub struct Crack {
    tips: Vec<Tip>,
    speed: f32,
    rng: Rng,
    pub loud: f32,
}

impl Crack {
    /// A crack starting at (x, z) on the ice, running along `dir` (radians, 0 = +x) and back the other way,
    /// `len` m each way, at `speed` m/s.
    pub fn new(
        at: [f32; 2],
        dir: f32,
        len: f32,
        speed: f32,
        loud: f32,
        seed: u32,
        t: f64,
    ) -> Crack {
        let tip = |d: f32| Tip {
            pts: vec![at],
            when: vec![t],
            dir: d,
            left: len,
            to_knock: 0.0,
            forks: 0,
        };
        Crack {
            tips: vec![tip(dir), tip(dir + std::f32::consts::PI)],
            speed,
            rng: Rng(seed | 1),
            loud,
        }
    }

    /// The star a point load breaks first: `n` short radial cracks out from under it, each `len` m.
    pub fn star(at: [f32; 2], n: usize, len: f32, loud: f32, seed: u32, t: f64) -> Crack {
        let mut rng = Rng(seed | 1);
        let turn = rng.range(0.0, std::f32::consts::TAU);
        let tips = (0..n)
            .map(|i| Tip {
                pts: vec![at],
                when: vec![t],
                dir: turn + i as f32 / n as f32 * std::f32::consts::TAU + rng.range(-0.3, 0.3),
                left: len * rng.range(0.5, 1.2),
                to_knock: JUMP_M[0],
                forks: 2,
            })
            .collect();
        Crack {
            tips,
            speed: 45.0,
            rng,
            loud,
        }
    }

    pub fn running(&self) -> bool {
        self.tips.iter().any(|t| t.left > 0.0)
    }

    pub fn step(&mut self, dt: f32, t: f64, hits: &mut Vec<Hit>) {
        let mut born = Vec::new();
        for tip in self.tips.iter_mut() {
            if tip.left <= 0.0 {
                continue;
            }
            let mut go = (self.speed * dt).min(tip.left);
            tip.left -= go;
            // in steps of a few metres, wandering
            while go > 0.0 {
                let step = go.min(3.0);
                go -= step;
                tip.dir += self.rng.range(-0.18, 0.18);
                let p = *tip.pts.last().unwrap_or(&[0.0, 0.0]);
                let q = [p[0] + step * tip.dir.cos(), p[1] + step * tip.dir.sin()];
                tip.pts.push(q);
                tip.when.push(t);
                tip.to_knock -= step;
                if tip.to_knock <= 0.0 {
                    tip.to_knock += self.rng.range(JUMP_M[0], JUMP_M[1]);
                    let amp = self.loud * self.rng.range(0.25, 0.5);
                    hits.push(Hit::at([q[0], 0.0, q[1]], amp, Kind::Crack));
                }
                if tip.forks < 2 && tip.pts.len() > 8 && self.rng.f() < 0.006 {
                    tip.forks += 1;
                    let side = if self.rng.f() < 0.5 { -1.0 } else { 1.0 };
                    born.push(Tip {
                        pts: vec![q],
                        when: vec![t],
                        dir: tip.dir + side * self.rng.range(0.4, 0.9),
                        left: tip.left * self.rng.range(0.1, 0.35),
                        to_knock: JUMP_M[0],
                        forks: 2,
                    });
                }
                // keep the lines bounded: a crack far off the plate no longer needs its points
                if tip.pts.len() > 1400 {
                    tip.left = 0.0;
                    break;
                }
            }
        }
        self.tips.extend(born);
    }

    /// This exposure: what opened since the last exposure (at `last`), bright.
    pub fn expose(&self, s: &mut Shot, v: &View, last: f64) {
        self.draw(s, v, |when| if when > last { 0.85 } else { 0.0 }, true);
    }

    /// The stretches already open, faint, for the exposures waiting (`since`: each exposure's time and
    /// weight, oldest first, `prev` the one before the first): a stretch is in every exposure after the
    /// one that saw it open, so it is laid down once with those exposures' summed weight.
    pub fn expose_open(&self, s: &mut Shot, v: &View, since: &[(f64, f32)], prev: f64) {
        self.draw(
            s,
            v,
            |when| {
                let mut w = 0.0;
                let mut before = prev;
                for &(t, wt) in since {
                    if when <= before {
                        w += wt;
                    }
                    before = t;
                }
                0.07 * w
            },
            false,
        );
    }

    fn draw(&self, s: &mut Shot, v: &View, lum_of: impl Fn(f64) -> f32, fresh_only: bool) {
        for (k, tip) in self.tips.iter().enumerate() {
            for i in 1..tip.pts.len() {
                let base = lum_of(tip.when[i]);
                if base <= 0.0 {
                    continue;
                }
                let (p, q) = (tip.pts[i - 1], tip.pts[i]);
                let (Some((a, za)), Some((b, _))) =
                    (v.project_in(p[0], p[1], 0.0), v.project_in(q[0], q[1], 0.0))
                else {
                    continue;
                };
                if !s.on_screen(a, v, 20.0) && !s.on_screen(b, v, 20.0) {
                    continue;
                }
                let near = (14.0 / za).clamp(0.3, 2.2);
                let wob = 0.85 + 0.3 * h(k as u32 * 977 + i as u32);
                let lum = base * wob;
                s.line(a, b, 0.55 * v.ppp * near, 0.6 * v.ppp, lum);
                // the break's face, down through the clear ice: lines half way and at the foot
                {
                    let (dd, k) = (0.9, 0.12);
                    if let (Some((a2, _)), Some((b2, _))) =
                        (v.project_in(p[0], p[1], dd), v.project_in(q[0], q[1], dd))
                    {
                        s.line(a2, b2, 0.4 * v.ppp * near, 0.9 * v.ppp, lum * k);
                    }
                }
                if fresh_only && i + 1 == tip.pts.len() && tip.left > 0.0 {
                    s.halo(b, 10.0 * v.ppp * near, 0.9);
                }
            }
        }
    }
}
