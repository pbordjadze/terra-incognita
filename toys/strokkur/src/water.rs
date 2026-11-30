//! The pool and the fountain, as cut pieces. The pool is stacked blue-green cellophane, more sheets toward the
//! pipe: each sheet lets less red through, so the deep middle goes the deep blue that deep water goes, for the
//! same reason (water swallows red light; stacked sheets swallow it as metres of water do). The bulge is blue
//! cellophane domes, re-cut bigger each frame, paraffin taking their place as it turns white; the fountain is
//! paraffin paper cut anew every frame (Ōfuji's spout in Kujira was replaced so, a cut a frame), and its water
//! falls back as clumps of paraffin. Soap is a flake of pale yellow; on the water it spreads as suds.

use crate::cut::{ell, outline, puff, Cuts, Mat, Rng};
use crate::geyser::{Event, Geyser, Rules, Stage};
use crate::scene::Camera;
use crate::steam::Steam;

/// The pool's radius at its brim (m): Strokkur's pool is 7 to 8 m across.
pub const POOL_R: f32 = 3.75;
const BLUE: [f32; 3] = [0.66, 0.9, 0.95];
const CLEAR: [f32; 3] = [0.95, 0.95, 0.94];

pub struct Drop {
    p: [f32; 3],
    v: [f32; 3],
    s: f32,
    seed: u32,
}

struct Ring {
    o: [f32; 2],
    r: f32,
    speed: f32,
    age: f32,
    life: f32,
}

/// A flake of soap in the air: from the finger (px) to where it lands on the water (m), over `dur` s.
pub struct Flake {
    from: [f32; 2],
    to: [f32; 2],
    t: f32,
    dur: f32,
}

struct Sud {
    o: [f32; 2],
    r: f32,
    age: f32,
    seed: u32,
}

pub struct Water {
    pub drops: Vec<Drop>,
    rings: Vec<Ring>,
    flakes: Vec<Flake>,
    suds: Vec<Sud>,
    /// the fountain's top now (m) and how much of it there is (0..1)
    pub top: f32,
    pub jet: f32,
    /// a flake landed this step (where, m)
    pub landed: Vec<[f32; 2]>,
    rng: Rng,
}

impl Default for Water {
    fn default() -> Self {
        Self::new()
    }
}

impl Water {
    pub fn new() -> Water {
        Water {
            drops: Vec::new(),
            rings: Vec::new(),
            flakes: Vec::new(),
            suds: Vec::new(),
            top: 0.0,
            jet: 0.0,
            landed: Vec::new(),
            rng: Rng::new(77),
        }
    }

    pub fn throw(&mut self, from: [f32; 2]) {
        let to = [self.rng.s() * 1.6, self.rng.s() * 1.2 - 0.4];
        self.flakes.push(Flake {
            from,
            to,
            t: 0.0,
            dur: 0.42,
        });
    }

    fn ring(&mut self, o: [f32; 2], speed: f32, life: f32) {
        if self.rings.len() < 24 {
            self.rings.push(Ring {
                o,
                r: 0.4,
                speed,
                age: 0.0,
                life,
            });
        }
    }

    pub fn event(&mut self, e: Event, steam: &mut Steam) {
        match e {
            Event::Collapse { strength, .. } => {
                self.ring([0.0, 0.0], 1.6 + strength as f32, 2.2);
                // a breath of steam off the heave, carried off downwind
                steam.puff_at([1.2, 0.5, 0.3], 0.5 + strength as f32 * 0.4, 0.9);
            }
            Event::Knock => self.ring([0.0, 0.0], 0.9, 0.9),
            Event::Boil { strength } => {
                let o = [self.rng.s() * 1.2, self.rng.s() * 0.9];
                self.ring(o, 0.8 + strength as f32, 1.2);
                if self.rng.f() < 0.5 {
                    steam.puff_at([o[0], 0.3, o[1]], 0.4 + 0.5 * strength as f32, 0.8);
                }
            }
            Event::Burst { height } => {
                // the dome's skin thrown out in a crown
                for _ in 0..26 {
                    let a = self.rng.f() * std::f32::consts::TAU;
                    let sp = self.rng.range(2.0, 6.0);
                    let up = self.rng.range(3.0, 7.0) * (height as f32 / 20.0).sqrt();
                    let s = self.rng.range(0.3, 0.7);
                    self.drop([0.0, 0.3, 0.0], [a.cos() * sp, up, a.sin() * sp], s);
                }
                self.ring([0.0, 0.0], 3.0, 2.0);
            }
            Event::Drain => self.ring([0.0, 0.0], 2.2, 1.6),
            _ => {}
        }
    }

    fn drop(&mut self, p: [f32; 3], v: [f32; 3], s: f32) {
        if self.drops.len() < 420 {
            let seed = (self.rng.f() * 1e6) as u32;
            self.drops.push(Drop { p, v, s, seed });
        }
    }

    /// The fountain: water thrown up from the pipe, the fastest at its core. How strong it is now (0..1).
    fn spray(&mut self, g: &Geyser, wind: f32, dt: f32) -> f32 {
        match g.stage {
            Stage::Jet { t, dur, v0 } => {
                let k = (t / dur) as f32;
                let rate = 60.0 * (1.0 - k * 0.6);
                let n = (rate * dt + self.rng.f()) as usize;
                for _ in 0..n {
                    let core = self.rng.f();
                    let v = v0 as f32 * (0.45 + 0.6 * core.sqrt()) * (1.0 - 0.25 * k);
                    let a = self.rng.f() * std::f32::consts::TAU;
                    let spread = self.rng.range(0.02, 0.09) * v;
                    let vel = [a.cos() * spread + wind * 0.15, v, a.sin() * spread];
                    let p = [
                        a.cos() * 0.5 * self.rng.f(),
                        0.2,
                        a.sin() * 0.5 * self.rng.f(),
                    ];
                    let s = self.rng.range(0.3, 0.8);
                    self.drop(p, vel, s);
                }
                1.0
            }
            _ => (self.jet - dt * 1.5).max(0.0),
        }
    }

    pub fn update(&mut self, g: &Geyser, wind: f32, dt: f32, steam: &mut Steam) {
        self.landed.clear();
        self.jet = self.spray(g, wind, dt);
        let mut top: f32 = 0.0;
        let mut i = 0;
        while i < self.drops.len() {
            let d = &mut self.drops[i];
            // gravity, the air's drag, and the wind
            let sp = (d.v[0] * d.v[0] + d.v[1] * d.v[1] + d.v[2] * d.v[2]).sqrt();
            let drag = 0.012 * sp;
            d.v[0] += ((wind - d.v[0]) * drag * 0.6) * dt;
            d.v[1] += (-9.81 - d.v[1] * drag) * dt;
            d.v[2] += (-d.v[2] * drag) * dt;
            let was_rising = d.v[1] > 0.0;
            for k in 0..3 {
                d.p[k] += d.v[k] * dt;
            }
            if d.v[1] > 0.0 {
                top = top.max(d.p[1]);
            }
            let apex = was_rising && d.v[1] <= 0.0;
            let (p, s) = (d.p, d.s);
            if d.p[1] < 0.0 {
                let r = (d.p[0] * d.p[0] + d.p[2] * d.p[2]).sqrt();
                self.drops.swap_remove(i);
                if r < 9.0 && self.rng.f() < 0.12 {
                    self.ring([p[0], p[2]], 1.2, 0.9);
                }
                continue;
            }
            // at the top of its flight some of the water goes to steam and drifts
            if apex && p[1] > 6.0 && self.rng.f() < 0.45 {
                // the finest of the spray flashes to steam at the top of its flight and is gone
                self.drops.swap_remove(i);
                if self.rng.f() < 0.08 {
                    steam.puff_thin([p[0] + 1.5, p[1], p[2]], 1.4 + s * 1.2, 1.6, 0.55);
                }
                continue;
            }
            i += 1;
        }
        self.top = if self.jet > 0.0 { top } else { 0.0 };
        for r in &mut self.rings {
            r.age += dt;
            r.r += r.speed * dt * (1.0 - r.age / r.life).max(0.2);
        }
        self.rings.retain(|r| r.age < r.life);
        let mut k = 0;
        while k < self.flakes.len() {
            self.flakes[k].t += dt;
            if self.flakes[k].t >= self.flakes[k].dur {
                let to = self.flakes.swap_remove(k).to;
                self.landed.push(to);
                self.ring(to, 1.4, 1.2);
                for _ in 0..7 {
                    let seed = (self.rng.f() * 1e6) as u32;
                    let o = [to[0] + self.rng.s() * 0.6, to[1] + self.rng.s() * 0.4];
                    self.suds.push(Sud {
                        o,
                        r: 0.15,
                        age: 0.0,
                        seed,
                    });
                }
                continue;
            }
            k += 1;
        }
        for s in &mut self.suds {
            s.age += dt;
            s.r += dt * 0.12 * (1.0 + g.soap as f32);
            // suds drift away from the pipe's churning middle
            let d = (s.o[0] * s.o[0] + s.o[1] * s.o[1]).sqrt().max(0.3);
            s.o[0] += s.o[0] / d * dt * 0.15;
            s.o[1] += s.o[1] / d * dt * 0.15;
        }
        self.suds
            .retain(|s| s.age < 9.0 && s.o[0].hypot(s.o[1]) < POOL_R);
        if self.suds.len() > 60 {
            let n = self.suds.len() - 60;
            self.suds.drain(..n);
        }
    }

    /// The pool, the heave, the rings, the suds, the bulge.
    pub fn draw_pool(&self, c: &mut Cuts, cam: &Camera, g: &Geyser, frame: u32) {
        let blue = if g.rules.blue { BLUE } else { CLEAR };
        let centre = cam.at([0.0, 0.0, 0.0]);
        let mut rng = Rng::new(5);
        // the sinter basin, wet and grey where the water has drained from it
        let basin = ground_ellipse(cam, [0.0, 0.0], POOL_R, 30, &mut rng);
        c.fan(centre, &basin, &Mat::cello([0.78, 0.8, 0.8]), 70.0, 0.0);
        // (drained, the water stands down in the basin: its sheets shrink toward the pipe, the wet sinter bare)
        let k = 1.0 + g.level.min(0.0) as f32 * 0.42;
        // sheets of blue, each smaller, toward the pipe
        for j in 0..5 {
            let r = POOL_R * k * (0.97 - 0.135 * j as f32);
            let o = [0.0, 0.15 * j as f32];
            let rim = ground_ellipse(cam, o, r, 28, &mut rng);
            c.fan(
                cam.at([o[0], 0.0, o[1]]),
                &rim,
                &Mat::cello(blue),
                71.0 + j as f32,
                0.0,
            );
        }
        // the pipe's mouth, 2 m across, darker still, and its sintered rim
        let rim = ground_ellipse(cam, [0.0, 0.2], 1.0, 18, &mut rng);
        c.fan(cam.at([0.0, 0.0, 0.2]), &rim, &Mat::cello(blue), 80.0, 0.0);
        c.fan(cam.at([0.0, 0.0, 0.2]), &rim, &Mat::cello(blue), 81.0, 0.0);
        let lip = ground_ring(cam, [0.0, 0.2], 1.45, 22, 0.12);
        c.ribbon(
            &lip.0,
            &lip.1,
            &Mat::wax([0.95, 0.95, 0.92]).paler(0.3),
            82.0,
        );
        for r in &self.rings {
            let fade = 1.0 - r.age / r.life;
            let (line, half) = ground_ring(cam, r.o, r.r, 24, 0.07 * fade + 0.02);
            c.ribbon(
                &line,
                &half,
                &Mat::wax([0.97, 0.98, 0.98]).paler(1.0 - fade),
                83.0 + r.r,
            );
        }
        for s in &self.suds {
            let p = cam.at([s.o[0], 0.0, s.o[1]]);
            let px = cam.scale(s.o[1]) * s.r;
            let mut r2 = Rng::new(s.seed);
            let rim = outline(p, 9, 0.0, &mut r2, 1.0, |a| {
                puff(px, px * 0.35, 3.0, 1.0, a)
            });
            let fade = (s.age / 9.0).min(1.0);
            c.fan(
                p,
                &rim,
                &Mat::cello([1.0, 0.9, 0.62]).paler(fade),
                89.0,
                0.0,
            );
            c.fan(
                p,
                &rim,
                &Mat::wax([1.0, 0.99, 0.95]).paler(fade * 0.8),
                90.0 + s.seed as f32 % 7.0,
                0.0,
            );
        }
        self.heave(c, cam, g, frame);
    }

    fn heave(&self, c: &mut Cuts, cam: &Camera, g: &Geyser, frame: u32) {
        let (bh, white) = g.bulge_now();
        // (drawn 3.6 times as high as measured, so a phone's glass shows it as plainly as the eye at the rope)
        let h = (g.heave as f32).max(0.0) + bh as f32 * 3.6;
        if h < 0.03 {
            return;
        }
        let s = cam.scale(0.2);
        let base = cam.at([0.0, 0.0, 0.2]);
        let mut rng = Rng::new(frame.wrapping_mul(31) + 9);
        let wide = if bh > 0.0 { 1.9 } else { 1.1 };
        // the dome: sheets of blue laid one over another from its foot, each lower than the last, so it is
        // deepest at its foot and palest at its crown; re-cut each frame as it grows. Paraffin over it as it
        // whitens, thicker as steam reaches its skin
        let outline_at = |rng: &mut Rng, rx: f32, ry: f32| {
            outline(base, 18, 0.0, rng, 0.5, |a| {
                let y = a.sin();
                [
                    rx * a.cos(),
                    if y < 0.0 {
                        y * ry.max(rx * 0.1)
                    } else {
                        y * rx * 0.12
                    },
                ]
            })
        };
        for j in 0..3 {
            let k = j as f32;
            let rim = outline_at(
                &mut rng,
                wide * s * (1.0 - 0.06 * k * k),
                h * s * (1.0 - 0.12 * k * k),
            );
            // (the pool's own blue lifted, its edges soft where it rises out of the surface)
            c.fan(base, &rim, &Mat::cello(BLUE).soft(5.0), 100.0 + k, 0.0);
        }
        // lit from beneath through the water, it glows: a sheet of turquoise-tinted paraffin inside its skin
        let glow = outline_at(&mut rng, wide * s * 0.82, h * s * 0.86);
        c.fan(
            base,
            &glow,
            &Mat::wax([0.72, 0.95, 0.97]).paler(0.35).soft(6.0),
            103.0,
            0.0,
        );
        if white > 0.0 {
            let rim = outline_at(&mut rng, wide * s * 1.02, h * s * 1.02);
            c.fan(
                base,
                &rim,
                &Mat::wax([0.98, 0.99, 1.0]).paler(1.0 - white as f32),
                104.0,
                0.0,
            );
        }
        // the lamp's light caught along its shoulder: a crescent of paraffin
        let line: Vec<[f32; 2]> = (0..6)
            .map(|k| {
                let a = 1.75 + 0.2 * k as f32;
                [
                    base[0] + a.cos() * wide * s * 0.72,
                    base[1] - a.sin() * h * s * 0.78,
                ]
            })
            .collect();
        let half: Vec<[f32; 2]> = (0..6)
            .map(|k| {
                let w = (1.0 - ((k as f32 - 2.5) / 3.0).powi(2)) * h * s * 0.16;
                [w, w]
            })
            .collect();
        c.ribbon(&line, &half, &Mat::wax([1.0, 1.0, 1.0]), 105.0);
    }

    /// The fountain's column, its falling water and the flakes of soap in the air.
    pub fn draw_jet(&self, c: &mut Cuts, cam: &Camera, wind: f32, frame: u32, rules: Rules) {
        let condense = rules.condense;
        // (water that swallowed no red light would be clear: the column's body and core uncoloured)
        let blue = if rules.blue { BLUE } else { CLEAR };
        let (body, deep) = if rules.blue {
            ([0.76, 0.93, 0.98], [0.7, 0.88, 1.0])
        } else {
            ([0.96, 0.96, 0.95], [0.93, 0.93, 0.92])
        };
        let mut rng = Rng::new(frame.wrapping_mul(7919) + 3);
        if self.jet > 0.0 && self.top > 0.5 {
            let n = 14;
            let top = self.top;
            let line: Vec<[f32; 2]> = (0..=n)
                .map(|k| {
                    let y = top * k as f32 / n as f32;
                    let lean = wind * 0.012 * y * y / top.max(1.0);
                    cam.at([lean, y, 0.0])
                })
                .collect();
            let s = cam.scale(0.0);
            // (it widens with height, not with its share of the column, so a low one is no mushroom)
            let width = |u: f32, r: &mut Rng| {
                (0.7 + 2.4 * (u * top / 30.0).min(1.0).powf(1.3)) * s * (1.0 + 0.28 * r.s())
            };
            let half: Vec<[f32; 2]> = (0..=n)
                .map(|k| {
                    let u = k as f32 / n as f32;
                    // the crown: the water breaks and falls away round the top
                    let taper = match n - k {
                        0 => 0.2,
                        1 => 0.65,
                        _ => 1.0,
                    };
                    [width(u, &mut rng) * taper, width(u, &mut rng) * taper]
                })
                .collect();
            // the water first: a body of pale blue cellophane, a deeper core, the lamp through both; the side
            // away from the low sun a sheet of violet, a streak of paraffin where the light catches the near
            // side, and a thin paraffin only at the crown, where the water breaks into spray
            c.ribbon(&line, &half, &Mat::cello(body), 110.0);
            let core: Vec<[f32; 2]> = half.iter().map(|h| [h[0] * 0.45, h[1] * 0.45]).collect();
            c.ribbon(&line, &core, &Mat::cello(deep), 111.0);
            let shade: Vec<[f32; 2]> = half.iter().map(|h| [-h[0] * 0.2, h[1] * 0.9]).collect();
            c.ribbon(&line, &shade, &Mat::cello([0.9, 0.86, 1.0]), 112.0);
            let glint: Vec<[f32; 2]> = half.iter().map(|h| [h[0] * 0.75, -h[1] * 0.5]).collect();
            c.ribbon(&line, &glint, &Mat::wax([1.0, 1.0, 1.0]).paler(0.35), 113.0);
            let from = n - 3;
            let veil = if condense { 0.6 } else { 0.85 };
            c.ribbon(
                &line[from..],
                &half[from..],
                &Mat::wax([0.99, 0.99, 1.0]).paler(veil),
                114.0 + frame as f32 % 13.0,
            );
        }
        for d in &self.drops {
            let p = cam.at(d.p);
            let s = cam.scale(d.p[2]);
            let r = d.s * s * 0.5;
            if r < 0.6 {
                continue;
            }
            let mut r2 = Rng::new(d.seed ^ frame);
            let ang = d.v[1].atan2(d.v[0]);
            let stretch = 1.0 + (d.v.iter().map(|v| v * v).sum::<f32>().sqrt() * 0.07).min(2.2);
            // each drop its own cut: a sliver, a tear or a chip, by its seed
            let sides = 4 + (d.seed % 5) as usize;
            let (rx, ry) = (
                r * stretch * (0.7 + 0.1 * (d.seed % 7) as f32),
                r * (0.5 + 0.08 * (d.seed % 6) as f32),
            );
            let rim = outline(p, sides, -ang, &mut r2, 1.0, |a| ell(rx, ry, a));
            // a drop, thickening as it spreads into spray in cold air
            // (a chip of paraffin tinted the palest cyan: cellophane drops by the hundred, stacked, would
            // darken the column to slate; paraffin passes the lamp's light and glows)
            let spray = ((d.s - 0.9) / 1.2).clamp(0.0, 1.0);
            // falling back it gathers into water again: a chip of the pool's blue
            let m = if d.v[1] < 0.0 && d.p[1] < 12.0 {
                Mat::cello(blue).paler(0.25)
            } else {
                Mat::wax([1.0, 1.0, 1.0]).paler(0.5 - 0.3 * spray)
            };
            c.fan(p, &rim, &m, 120.0 + (d.seed % 11) as f32, 0.0);
        }
        for f in &self.flakes {
            let u = (f.t / f.dur).min(1.0);
            let land = cam.at([f.to[0], 0.0, f.to[1]]);
            let x = f.from[0] + (land[0] - f.from[0]) * u;
            let arc = -cam.size[1] * 0.12 * 4.0 * u * (1.0 - u);
            let y = f.from[1] + (land[1] - f.from[1]) * u + arc;
            let r = cam.size[0] * (0.05 - 0.02 * u);
            let mut r2 = Rng::new(17);
            let rim = outline([x, y], 6, u * 9.0, &mut r2, 1.0, |a| ell(r, r * 0.7, a));
            // a chip of amber cellophane, doubled in its middle (paraffin over it would wash its colour out)
            c.fan([x, y], &rim, &Mat::cello([1.0, 0.74, 0.3]), 130.0, u * 9.0);
            let inner: Vec<[f32; 2]> = rim
                .iter()
                .map(|p| [x + (p[0] - x) * 0.55, y + (p[1] - y) * 0.55])
                .collect();
            c.fan(
                [x, y],
                &inner,
                &Mat::cello([1.0, 0.8, 0.45]),
                131.0,
                u * 9.0,
            );
        }
    }
}

/// An ellipse on the ground round `o` (m), as seen.
fn ground_ellipse(cam: &Camera, o: [f32; 2], r: f32, n: usize, rng: &mut Rng) -> Vec<[f32; 2]> {
    (0..n)
        .map(|k| {
            let a = (k as f32 + rng.s() * 0.25) / n as f32 * std::f32::consts::TAU;
            cam.at([o[0] + r * a.cos(), 0.0, o[1] + r * a.sin()])
        })
        .collect()
}

/// A ring on the ground round `o`, radius `r` (m), `w` m wide: as a closed ribbon.
fn ground_ring(
    cam: &Camera,
    o: [f32; 2],
    r: f32,
    n: usize,
    w: f32,
) -> (Vec<[f32; 2]>, Vec<[f32; 2]>) {
    let mut line = Vec::with_capacity(n + 2);
    let mut half = Vec::with_capacity(n + 2);
    for k in 0..=n + 1 {
        let a = k as f32 / n as f32 * std::f32::consts::TAU;
        let z = o[1] + r * a.sin();
        line.push(cam.at([o[0] + r * a.cos(), 0.0, z]));
        let px = (w * cam.scale(z) * 0.5).max(0.6);
        half.push([px, px]);
    }
    (line, half)
}
