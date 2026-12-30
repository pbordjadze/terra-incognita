//! The film strip, painted a frame at a time as Brakhage painted his (SOURCES.md, "The look"): the strip
//! prepared with chemicals so that the India ink dries in blooms with a brush smeared through them
//! (`strip.wgsl`, laid afresh every drawing, now and then a flashing frame); the ink wiped off with a finger wet with alcohol wherever the
//! fire and the sulfur are, and translucent dye laid into the wipe (blue for the fire, red, amber and lemon
//! for the sulfur as it cools); ink smeared over the rock with a fingertip, its ridges in the smear;
//! alcohol flicked from a toothbrush, each drop lifting a pale circle with a dark rim; and the brightest
//! things and the print's long scratches cut through to the clear base. Then each painted image is printed for two or three frames
//! and projected (`projector.wgsl`).
//!
//! What is kept is the strip's optical density, the paint's absorbance of red, green and blue light, a
//! sixth of `DMAX` a unit: layers of dye add their densities (light through them multiplies), and the
//! projector lets `exp(-density)` of its lamp through.

use crate::crater::{self, Crater, Region, NX, NY};
use toy_kit::backdrop::{Backdrop, BackdropParams};
use toy_kit::field::Field;
use toy_kit::paint::Painter;
use toy_kit::Ctx;

/// The densest the strip is kept (absorbance, natural log).
pub const DMAX: f32 = 6.0;

/// The dyes, as densities to red, green and blue.
const BLUE: [f32; 3] = [3.0, 1.45, 0.2];
const BLUE_CORE: [f32; 3] = [1.0, 0.42, 0.04];
const VIOLET: [f32; 3] = [1.7, 3.0, 0.35];
const BLOOD: [f32; 3] = [0.75, 3.4, 3.0];
const BROWN: [f32; 3] = [0.55, 2.3, 3.2];
const AMBER: [f32; 3] = [0.12, 0.95, 2.9];
const LEMON: [f32; 3] = [0.1, 0.28, 2.5];
const INK: [f32; 3] = [0.3, 0.3, 0.26];

fn dens(d: [f32; 3], a: f32) -> [f32; 4] {
    [d[0] / DMAX, d[1] / DMAX, d[2] / DMAX, a]
}

fn mix3(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    let t = t.clamp(0.0, 1.0);
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

/// The dye for molten sulfur at `t` °C: blood red above 200, red-brown through its thick range, amber as
/// it thins again, toward lemon as it sets.
pub fn sulfur_dye(t: f32) -> [f32; 3] {
    if t > 200.0 {
        BLOOD
    } else if t > 160.0 {
        mix3(BROWN, BLOOD, (t - 160.0) / 40.0)
    } else {
        mix3(AMBER, BROWN, (t - 130.0) / 30.0)
    }
}

/// A small fixed hash (the same drawing paints the same strokes, so a resize redraws it the same).
fn h(a: u32, b: u32) -> f32 {
    let mut x = a.wrapping_mul(0x9E37_79B9) ^ b.wrapping_mul(0x7F4A_7C15) ^ 0x2545_F491;
    x ^= x >> 16;
    x = x.wrapping_mul(0x85EB_CA6B);
    x ^= x >> 13;
    x = x.wrapping_mul(0xC2B2_AE35);
    x ^= x >> 16;
    (x & 0xFF_FFFF) as f32 / 16_777_215.0
}

/// The strip is painted at half the screen's pixels (the paint is soft; the projector's lens spreads it):
/// a quarter of the work.
fn half(ctx: &Ctx) -> [u32; 2] {
    [ctx.width.max(2).div_ceil(2), ctx.height.max(2).div_ceil(2)]
}

fn texture(ctx: &Ctx, label: &str) -> wgpu::TextureView {
    let [w, h] = half(ctx);
    ctx.gpu
        .texture(&wgpu::TextureDescriptor {
            label: Some(label),
            size: wgpu::Extent3d {
                width: w,
                height: h,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: ctx.gpu.format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        })
        .create_view(&Default::default())
}

pub struct Strip {
    field: Field,
    painter: Painter,
    /// two strips: the one projected, and the next drawing being painted on the other
    density: [wgpu::TextureView; 2],
    projector: [Backdrop; 2],
    /// the strip while its paint is wet, and the drying that takes it to the back strip
    wet: wgpu::TextureView,
    dry: Backdrop,
    front: usize,
    cells: Vec<[f32; 4]>,
    /// this drawing's blue: mixed afresh for every frame painted, a little cobalt, cyan or ultramarine
    blue: [f32; 3],
    /// the strip's pixels and its pixels a point (half the screen's), and the screen's
    size: [u32; 2],
    ppp: f32,
    screen: [u32; 2],
    screen_ppp: f32,
    /// Reduce Motion: no flashing frames
    pub calm: bool,
}

impl Strip {
    pub fn new(ctx: &Ctx) -> Strip {
        let field = Field::new(
            &ctx.gpu,
            "ijen-strip",
            [NX as u32, NY as u32],
            include_str!("strip.wgsl"),
            None,
        );
        let density = [
            texture(ctx, "ijen-density-a"),
            texture(ctx, "ijen-density-b"),
        ];
        let projector = [0, 1].map(|i| {
            Backdrop::textured(
                &ctx.gpu,
                "ijen-projector",
                include_str!("projector.wgsl"),
                &density[i],
            )
        });
        let wet = texture(ctx, "ijen-wet");
        let dry = Backdrop::textured(&ctx.gpu, "ijen-dry", include_str!("dry.wgsl"), &wet);
        Strip {
            field,
            painter: Painter::new(&ctx.gpu),
            density,
            projector,
            wet,
            dry,
            front: 0,
            cells: vec![[0.0; 4]; NX * NY],
            blue: BLUE,
            size: half(ctx),
            ppp: ctx.ppp as f32 * 0.5,
            screen: [ctx.width.max(1), ctx.height.max(1)],
            screen_ppp: ctx.ppp as f32,
            calm: ctx.reduce_motion,
        }
    }

    pub fn ready(&mut self) -> bool {
        let [a, b] = &mut self.projector;
        self.field.ready() & a.ready() & b.ready() & self.dry.ready()
    }

    pub fn resize(&mut self, ctx: &Ctx) {
        self.size = half(ctx);
        self.ppp = ctx.ppp as f32 * 0.5;
        self.screen = [ctx.width.max(1), ctx.height.max(1)];
        self.screen_ppp = ctx.ppp as f32;
        self.density = [
            texture(ctx, "ijen-density-a"),
            texture(ctx, "ijen-density-b"),
        ];
        self.wet = texture(ctx, "ijen-wet");
        self.dry = Backdrop::textured(&ctx.gpu, "ijen-dry", include_str!("dry.wgsl"), &self.wet);
        let density = &self.density;
        self.projector = [0, 1].map(|i| {
            Backdrop::textured(
                &ctx.gpu,
                "ijen-projector",
                include_str!("projector.wgsl"),
                &density[i],
            )
        });
    }

    /// A cell (fractional cells) on the picture, px.
    fn px(&self, x: f32, y: f32) -> [f32; 2] {
        [
            x / NX as f32 * self.size[0] as f32,
            y / NY as f32 * self.size[1] as f32,
        ]
    }

    /// The first half of painting drawing `d` on the back strip: the ink laid and dried (`strip.wgsl`).
    /// The second (`finish`) comes on the next frame, so no one frame does all of it.
    pub fn ground(
        &mut self,
        ctx: &Ctx,
        enc: &mut wgpu::CommandEncoder,
        c: &Crater,
        d: i64,
        wind: f32,
    ) {
        for (k, cell) in self.cells.iter_mut().enumerate() {
            *cell = [
                c.crust[k],
                c.plume[k],
                c.light[k],
                1.0 - (c.crust_age[k] / 40.0).min(1.0),
            ];
        }
        self.field.upload(&ctx.gpu, &self.cells);
        let dd = (d.rem_euclid(9973)) as f32;
        // about one drawing in eighteen flashes, as a hand-painted reel does
        let seed = d.rem_euclid(1 << 30) as u32;
        let flash = if !self.calm && h(seed, 31) < 0.055 {
            1.0 + (h(seed, 32) * 3.0).floor().min(2.0)
        } else {
            0.0
        };
        let params = BackdropParams {
            time: 0.0,
            scale: 1.0,
            center: [0.0, 0.0],
            p: [dd, self.ppp, wind, flash, 0.0, 0.0, 0.0, 0.0],
        };
        self.field
            .render(&ctx.gpu, enc, &self.wet, self.size, &params, true);
    }

    /// The second half: wiped, dyed, smeared, spotted and scratched; then it is the one projected.
    pub fn finish(&mut self, ctx: &Ctx, enc: &mut wgpu::CommandEncoder, c: &Crater, d: i64) {
        let seed = d.rem_euclid(1 << 30) as u32;
        let (a, b) = (h(seed, 11) - 0.5, h(seed, 12) - 0.5);
        self.blue = [
            BLUE[0] + a * 0.8,
            BLUE[1] + b * 0.9,
            BLUE[2] + (a - b) * 0.15,
        ];
        self.wipe_sulfur(c, seed);
        self.wipe_fire(c, seed);
        self.chips(c);
        self.bleed(c, seed);
        self.lake(c, seed);
        self.smears(c, seed);
        self.drops(seed);
        self.painter
            .render(&ctx.gpu, enc, &self.wet, self.size, None);
        let params = BackdropParams {
            time: 0.0,
            scale: 1.0,
            center: [0.0, 0.0],
            p: [
                d.rem_euclid(9973) as f32,
                self.ppp,
                0.0,
                0.0,
                0.0,
                0.0,
                0.0,
                0.0,
            ],
        };
        let back = &self.density[1 - self.front];
        self.dry.render(&ctx.gpu, enc, back, self.size, &params);
        // scratched after it has dried
        self.scratches(seed, d);
        let back = &self.density[1 - self.front];
        self.painter.render(&ctx.gpu, enc, back, self.size, None);
        self.front = 1 - self.front;
    }

    /// The molten sulfur: a finger wiped down the strip along each run, the dye of its heat laid in.
    fn wipe_sulfur(&mut self, c: &Crater, seed: u32) {
        let cw = self.size[0] as f32 / NX as f32;
        for j in 0..NY {
            for i in 0..NX {
                let k = crater::idx(i, j);
                let l = c.liquid[k];
                if l < 0.03 {
                    continue;
                }
                let t = c.temp[k];
                let hot = c.on[0] && t > crater::BURNS;
                let (jx, jy) = (h(seed, k as u32) - 0.5, h(seed ^ 0x55, k as u32) - 0.5);
                // the finger's stroke from this cell toward where its sulfur runs
                let (ti, tj) = match c.down[k] {
                    u16::MAX => (i as f32, j as f32 + 0.6),
                    n => ((n as usize % NX) as f32, (n as usize / NX) as f32),
                };
                let a = self.px(i as f32 + 0.5 + jx * 0.35, j as f32 + 0.5 + jy * 0.35);
                let b = self.px(ti + 0.5 + jy * 0.25, tj + 0.5 + jx * 0.25);
                let r = cw * (0.3 + 0.5 * l.sqrt().min(1.4));
                let dye = if hot {
                    // burning: the blue lies over the red
                    mix3(sulfur_dye(t), self.blue, 0.5)
                } else {
                    sulfur_dye(t)
                };
                self.painter
                    .line(a, b, r, r * 0.35, dens(dye, (0.6 + l).min(0.95)));
                // its likeness in the lake below, if near
                let hh = self.size[1] as f32;
                let sh = crater::shore(a[0] / self.size[0] as f32) * hh;
                let dy = sh - a[1];
                if dy > 0.0 && dy < hh * 0.1 {
                    let m = [a[0], sh + dy * 0.9];
                    let fade = 1.0 - dy / (hh * 0.1);
                    self.painter.line(
                        m,
                        [m[0], m[1] + r],
                        r * 0.9,
                        r,
                        dens(mix3(dye, [3.0, 1.6, 1.4], 0.45), 0.45 * fade),
                    );
                }
            }
        }
    }

    /// The fire: each tongue a stroke wiped up the strip, the blue dye laid in, paler at its root.
    fn wipe_fire(&mut self, c: &Crater, seed: u32) {
        let cw = self.size[0] as f32 / NX as f32;
        if c.on[0] {
            self.vent_flames(c, seed);
        }
        for (n, l) in c.licks.iter().enumerate() {
            let f = (l.age / l.life).clamp(0.0, 1.0);
            let j = h(seed, n as u32 + 7) - 0.5;
            // a tongue: three strokes from its root to its tip, narrowing, wavering side to side
            let head = self.px(l.x + j * 0.4, l.y);
            let tail = self.px(l.x - l.vx * 0.16, l.y - l.vy * 0.16);
            let r = cw * l.size * 0.26 * (1.0 - f * 0.6);
            let dye = mix3(
                BLUE_CORE,
                self.blue,
                (f * 1.8 + 0.4 * (1.0 - l.jet)).min(1.0),
            );
            let tip = mix3(self.blue, VIOLET, f);
            let phase = n as f32 * 1.7 + l.age * 9.0;
            // translucent: the night shows through a tongue, more toward its tip
            let mut p = tail;
            for s3 in 1..=3 {
                let q = s3 as f32 / 3.0;
                let sway = (phase + q * 2.5).sin() * r * 1.6 * q;
                let next = [
                    tail[0] + (head[0] - tail[0]) * q + sway,
                    tail[1] + (head[1] - tail[1]) * q,
                ];
                let rr = r * (1.15 - 0.45 * q);
                let col = mix3(dye, tip, q * q);
                let a = (0.5 - 0.2 * q) * (1.0 - 0.6 * f);
                if s3 == 3 && h(seed, n as u32 + 900) < 0.45 {
                    // the tip splits in two
                    let fork = r * 1.3;
                    for side in [-1.0f32, 1.0] {
                        let q2 = [next[0] + side * fork, next[1] + fork * 0.4];
                        self.painter.line(p, q2, rr * 0.7, rr * 0.3, dens(col, a));
                    }
                } else {
                    self.painter.line(p, next, rr, rr * 0.3, dens(col, a));
                }
                p = next;
            }
        }
    }

    /// The lake: each vent's fire laid on it as dashes broken by the ripples, the dashes shorter and
    /// fainter further out; and the ripples' glints where the fire lights the water.
    fn lake(&mut self, c: &Crater, seed: u32) {
        let (w, hh) = (self.size[0] as f32, self.size[1] as f32);
        let cw = w / NX as f32;
        let k = self.ppp;
        if c.on[0] {
            for (n, v) in c.vents.iter().enumerate() {
                let s = v.strength().min(2.5);
                if s < 0.2 {
                    continue;
                }
                let x0 = (v.x + c.wind * 0.15) * cw;
                let sh = crater::shore(x0 / w) * hh;
                for m in 0..11u32 {
                    let r = h(seed, n as u32 * 31 + m);
                    if r < 0.28 {
                        continue;
                    }
                    let fm = m as f32 / 11.0;
                    let y = sh + hh * (0.006 + 0.016 * m as f32 * (1.0 + 0.12 * m as f32));
                    if y > hh {
                        break;
                    }
                    let half = cw * (0.5 + 0.9 * s) * (1.0 - 0.6 * fm) * (0.5 + r);
                    let x = x0 + (h(seed ^ 0x77, n as u32 * 31 + m) - 0.5) * cw * 1.6;
                    let col = mix3(BLUE_CORE, self.blue, 0.45 + 0.5 * fm);
                    let t = (1.4 + 1.4 * r) * k;
                    self.painter.line(
                        [x - half, y],
                        [x + half, y],
                        t,
                        t,
                        dens(col, 0.92 * (1.0 - 0.7 * fm)),
                    );
                }
            }
        }
        self.red_streaks(c, seed);
        for m in 0..26u32 {
            let u = h(seed, m + 1500);
            let sh = crater::shore(u);
            let v = sh + (1.0 - sh) * h(seed, m + 1501).powi(2);
            let half = (3.0 + 12.0 * h(seed, m + 1502)) * k;
            let p = [u * w, v * hh];
            self.painter.line(
                [p[0] - half, p[1]],
                [p[0] + half, p[1]],
                0.5 * k,
                0.5 * k,
                dens([2.4, 0.8, 0.75], 0.5),
            );
        }
    }

    /// Each vent's flame where it leaves the rock: narrow and brightest at its root, two to four tongues
    /// painted up from it afresh every drawing, each its own length (so the flame flickers from image to
    /// image), streaming with the wind toward their tips, fading as they rise.
    fn vent_flames(&mut self, c: &Crater, seed: u32) {
        let cw = self.size[0] as f32 / NX as f32;
        for (n, v) in c.vents.iter().enumerate() {
            let s = v.strength().min(3.0);
            let root = self.px(v.x, v.y - 0.2);
            // a finger's new vent bursts open: a flash and a ring thrown out from it
            if v.new && v.age < 0.6 {
                let g = 1.0 - v.age / 0.6;
                let rad = cw * (1.5 + 7.0 * (1.0 - g));
                self.painter
                    .disc(root, rad * 0.7, cw, dens([0.6, 0.35, 0.1], 0.9 * g));
                self.painter
                    .glow_ring(root, rad, cw * 0.6, cw * 0.6, dens([0.2, 0.12, 0.02], g));
            }
            if s < 0.15 {
                continue;
            }
            let tongues = 2 + (h(seed, n as u32 * 7 + 3000) * 2.99) as u32;
            for t in 0..tongues {
                let r0 = h(seed, n as u32 * 7 + t + 3001);
                let r1 = h(seed ^ 0x3c, n as u32 * 7 + t + 3001);
                let len = cw * (3.5 + 4.5 * s) * (0.45 + 0.8 * r0);
                let spread = (r1 - 0.5) * 0.7;
                let wind = c.wind * 0.05;
                let base = [root[0] + (r1 - 0.5) * cw * 1.2, root[1]];
                let w0 = cw * (0.32 + 0.22 * s.min(2.0)) * (0.7 + 0.5 * r1);
                let mut p = base;
                for k in 1..=4 {
                    let q = k as f32 / 4.0;
                    let bend = (spread + wind * q) * len * q;
                    let sway = ((n as f32 + t as f32 * 2.1) * 1.3 + q * 4.0 + r0 * 6.0).sin()
                        * cw
                        * 0.35
                        * q;
                    let next = [base[0] + bend + sway, base[1] - len * q];
                    let rr = w0 * (1.0 - 0.75 * q);
                    let col = mix3(
                        BLUE_CORE,
                        mix3(self.blue, VIOLET, q * q),
                        (q * 1.6).min(1.0),
                    );
                    let a = 0.95 - 0.6 * q;
                    self.painter.line(p, next, rr, rr * 0.25, dens(col, a));
                    p = next;
                }
            }
        }
    }

    /// The red of the flows near the shore laid on the lake, broken by the ripples as the fire is.
    fn red_streaks(&mut self, c: &Crater, seed: u32) {
        let (w, hh) = (self.size[0] as f32, self.size[1] as f32);
        let cw = w / NX as f32;
        let k = self.ppp;
        for i in 0..NX {
            let u = (i as f32 + 0.5) / NX as f32;
            let row = (crater::shore(u) * NY as f32) as usize;
            let hot = (row.saturating_sub(8)..row.min(NY))
                .map(|j| crater::idx(i, j))
                .filter(|&q| c.liquid[q] > 0.05)
                .map(|q| c.temp[q])
                .fold(0.0f32, f32::max);
            if hot < crater::SETS {
                continue;
            }
            let sh = crater::shore(u) * hh;
            for m in 0..6u32 {
                let r = h(seed, i as u32 * 13 + m + 2000);
                if r < 0.3 {
                    continue;
                }
                let fm = m as f32 / 6.0;
                let y = sh + hh * (0.005 + 0.014 * m as f32 * (1.0 + 0.15 * m as f32));
                let half = cw * (0.6 + 0.6 * r) * (1.0 - 0.5 * fm);
                let x = u * w + (h(seed ^ 0x99, i as u32 * 13 + m) - 0.5) * cw;
                let t = (1.2 + 1.2 * r) * k;
                self.painter.line(
                    [x - half, y],
                    [x + half, y],
                    t,
                    t,
                    dens(sulfur_dye(hot), 0.85 * (1.0 - 0.7 * fm)),
                );
            }
        }
    }

    fn chips(&mut self, c: &Crater) {
        let cw = self.size[0] as f32 / NX as f32;
        for ch in &c.chips {
            let p = self.px(ch.x, ch.y);
            self.painter
                .disc(p, cw * ch.size * 0.8, 1.5, dens(LEMON, 0.95));
        }
    }

    /// Ink smeared over the rock and the crater's wall with a fingertip, downhill, three ridges to a
    /// smear.
    fn smears(&mut self, c: &Crater, seed: u32) {
        let k = self.ppp;
        let (w, hh) = (self.size[0] as f32, self.size[1] as f32);
        for n in 0..34u32 {
            let u = h(seed, n * 3 + 100);
            let v = 0.12 + 0.7 * h(seed, n * 3 + 101);
            if crater::region(u, v) != Region::Rock {
                continue;
            }
            let len = (20.0 + 50.0 * h(seed, n * 3 + 102)) * k;
            let ang = std::f32::consts::FRAC_PI_2 + (h(seed, n + 900) - 0.5) * 0.9;
            let dir = [ang.cos(), ang.sin()];
            let nrm = [-dir[1], dir[0]];
            let a = [u * w, v * hh];
            let lit = {
                let (i, j) = ((u * NX as f32) as usize, (v * NY as f32) as usize);
                c.light[crater::idx(i.min(NX - 1), j.min(NY - 1))]
            };
            let ink = mix3(INK, [0.12, 0.1, 0.02], lit.min(1.0));
            // the fingertip's pad, wide and faint, and its ridges in it
            let q = [a[0] + dir[0] * len, a[1] + dir[1] * len];
            self.painter.glow(a, q, 5.0 * k, 5.0 * k, dens(ink, 0.35));
            for r in 0..3 {
                let o = (r as f32 - 1.0) * 2.6 * k;
                let p = [a[0] + nrm[0] * o, a[1] + nrm[1] * o];
                let q = [p[0] + dir[0] * len * 0.9, p[1] + dir[1] * len * 0.9];
                self.painter.glow(p, q, 0.4 * k, 1.0 * k, dens(ink, 0.45));
            }
        }
    }

    /// Alcohol flicked from a toothbrush: each drop lifts the ink to a pale circle and leaves it at the rim.
    fn drops(&mut self, seed: u32) {
        let k = self.ppp;
        let (w, hh) = (self.size[0] as f32, self.size[1] as f32);
        for n in 0..5u32 {
            let u = h(seed, n + 300);
            let v = h(seed, n + 301) * 0.75;
            let r = (5.0 + 16.0 * h(seed, n + 302)) * k;
            let p = [u * w, v * hh];
            self.painter
                .disc(p, r, 2.0 * k, dens([1.9, 1.85, 1.4], 0.3));
            self.painter
                .glow_ring(p, r, 1.0 * k, 1.0 * k, dens([0.25, 0.25, 0.2], 1.0));
        }
    }

    /// Scratched through to the clear base: the stars, each one there or not and larger or smaller from
    /// drawing to drawing; and the emulsion's scratches, running the length of the strip, staying for a
    /// few seconds where they are and flickering in and out.
    fn scratches(&mut self, seed: u32, d: i64) {
        let k = self.ppp;
        let (w, hh) = (self.size[0] as f32, self.size[1] as f32);
        for n in 0..40u32 {
            if h(seed, n + 600) < 0.4 {
                continue;
            }
            let u = h(7, n);
            let v = h(8, n) * crater::rim(u) * 0.95;
            let j = [
                (h(seed, n + 500) - 0.5) * 1.5 * k,
                (h(seed, n + 501) - 0.5) * 1.5 * k,
            ];
            let r = (0.4 + 0.9 * h(9, n) * (0.5 + h(seed, n + 700))) * k;
            self.painter.disc(
                [u * w + j[0], v * hh + j[1]],
                r,
                0.6 * k,
                dens([0.5, 0.45, 0.35], 0.3 + 0.65 * h(seed, n + 800)),
            );
        }
        // the scratches: where they are changes every six seconds or so
        let era = (d.div_euclid(60)).rem_euclid(1 << 20) as u32;
        for n in 0..3u32 {
            if h(era, n + 40) < 0.35 || h(seed, n + 50) < 0.3 {
                continue;
            }
            let x = h(era, n + 41) * w + (h(seed, n + 52) - 0.5) * 2.0 * k;
            let lean = (h(era, n + 42) - 0.5) * 14.0 * k;
            let mid = [x + lean * 0.5 + (h(seed, n + 53) - 0.5) * 3.0 * k, hh * 0.5];
            let wide = (0.3 + 0.6 * h(era, n + 43)) * k;
            let a = 0.45 + 0.4 * h(seed, n + 54);
            self.painter
                .line([x, 0.0], mid, wide, 0.4 * k, dens([0.5, 0.5, 0.45], a));
            self.painter.line(
                mid,
                [x + lean, hh],
                wide,
                0.4 * k,
                dens([0.5, 0.5, 0.45], a),
            );
        }
    }

    /// Where the sulfur has run into the acid lake: its yellow bleeding into the turquoise, and the
    /// steam lifting the ink off above the shore.
    fn bleed(&mut self, c: &Crater, seed: u32) {
        let cw = self.size[0] as f32 / NX as f32;
        let hh = self.size[1] as f32;
        for (i, &b) in c.bleed.iter().enumerate() {
            if b < 0.02 {
                continue;
            }
            let a = (b * 1.5).min(1.0);
            let x = (i as f32 + 0.5) * cw;
            let sh = crater::shore(x / self.size[0] as f32) * hh;
            let j = h(seed, i as u32 + 1200) - 0.5;
            let p = [x + j * cw, sh + cw * 0.6];
            let q = [x + j * cw * 2.0, sh + cw * (2.0 + 3.0 * a)];
            // a milky yellow clouding the turquoise
            self.painter.line(
                p,
                q,
                cw * (0.6 + 0.8 * a),
                cw,
                dens([1.4, 1.0, 1.9], 0.35 * a),
            );
            let s = [x - j * cw, sh - cw * (1.0 + 2.5 * a)];
            self.painter.disc(
                s,
                cw * (0.8 + 1.4 * a),
                cw * 1.2,
                dens([1.0, 1.0, 0.95], 0.35 * a),
            );
        }
    }

    /// Projects the strip: frame `f` (24 a second) of drawing `d`.
    pub fn project(
        &mut self,
        ctx: &Ctx,
        enc: &mut wgpu::CommandEncoder,
        target: &wgpu::TextureView,
        f: i64,
        d: i64,
        motion: bool,
    ) {
        let m = if motion { 1.0 } else { 0.0 };
        let params = BackdropParams {
            time: 0.0,
            scale: 1.0,
            center: [0.0, 0.0],
            p: [
                f.rem_euclid(1009) as f32 * m,
                d.rem_euclid(997) as f32,
                self.screen_ppp,
                m,
                0.0,
                0.0,
                0.0,
                0.0,
            ],
        };
        self.projector[self.front].render(&ctx.gpu, enc, target, self.screen, &params);
    }
}
