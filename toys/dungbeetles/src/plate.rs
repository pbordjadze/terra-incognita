//! The plate, made as the Cape's astrographic plates were (SOURCES.md): a fresh glass plate each round,
//! the sky exposed on it in three graded exposures (`sky.wgsl`), the veld's grass and stones, and the long
//! exposure going on as the balls roll, so each one's path builds up on the emulsion as a trail. Over that,
//! each frame, the beetles, balls and pile as they are now and the ink marks of the score; then the whole
//! developed through the emulsion's curve, its grain and the réseau, and seen on a light box as a negative
//! (`develop.wgsl`).
//!
//! Three textures' worth of passes a frame: the plate (kept), copied to the frame's exposure, the frame's
//! shapes added, developed to the screen. Exposure goes in the channels: red the sky, green what the plate
//! keeps (trails, grass), blue what is drawn now.

use crate::beetle::{Ball, Beetle, Doing};
use crate::game::{dir, Game, BALL_R, HOME, PILE_R};
use toy_kit::backdrop::{Backdrop, BackdropParams};
use toy_kit::paint::Painter;
use toy_kit::rounds::tally;
use toy_kit::Ctx;

const COPY: &str = "fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> { return textureSampleLevel(tex, samp, px / u.size, 0.0); }";

/// The sky's scale: pixels a degree of the sky, for a 393-point-wide screen at one pixel a point.
const DEG: f64 = 24.0;
/// The north shift between the three exposures (points; the plates' 1 mm, drawn larger to be seen).
const NORTH: f64 = 2.6;
/// The réseau's squares (points; the plates' 5 mm).
const RESEAU: f64 = 78.0;
/// The beetles drawn this much larger than the units.
const BODY: f64 = 1.25;

/// What the frame draws, beyond the game: which seats' marks, the rounds each has, the first-to.
pub struct Score {
    pub scores: [u32; 2],
    pub first_to: u32,
}

pub struct Plate {
    /// the sky's exposure, made once for the screen (it is the same sky every round)
    sky_tex: wgpu::TextureView,
    sky_done: bool,
    plate: wgpu::TextureView,
    frame: wgpu::TextureView,
    sky: Backdrop,
    lay_sky: Backdrop,
    copy: Backdrop,
    develop: Backdrop,
    painter: Painter,
    pub size: [u32; 2],
    pub ppp: f64,
    /// A new plate is due (a round began, the screen changed).
    pub fresh: bool,
    pub seed: u32,
}

fn texture(ctx: &Ctx, label: &str) -> wgpu::TextureView {
    ctx.gpu
        .texture(&wgpu::TextureDescriptor {
            label: Some(label),
            size: wgpu::Extent3d {
                width: ctx.width.max(1),
                height: ctx.height.max(1),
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

/// A small hash, 0..1, for the veld's fixed things.
fn h(k: u32) -> f64 {
    let mut x = k.wrapping_mul(0x9E37_79B9) ^ 0x85EB_CA6B;
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    x = x.wrapping_mul(0x297A_2D39);
    x ^= x >> 15;
    x as f64 / u32::MAX as f64
}

impl Plate {
    pub fn new(ctx: &Ctx) -> Plate {
        let plate = texture(ctx, "dungbeetles-plate");
        let frame = texture(ctx, "dungbeetles-frame");
        let sky_tex = texture(ctx, "dungbeetles-sky");
        Plate {
            sky: Backdrop::new(&ctx.gpu, "dungbeetles-sky", include_str!("sky.wgsl")),
            lay_sky: Backdrop::textured(&ctx.gpu, "dungbeetles-lay-sky", COPY, &sky_tex),
            sky_tex,
            sky_done: false,
            copy: Backdrop::textured(&ctx.gpu, "dungbeetles-copy", COPY, &plate),
            develop: Backdrop::textured(
                &ctx.gpu,
                "dungbeetles-develop",
                include_str!("develop.wgsl"),
                &frame,
            ),
            plate,
            frame,
            painter: Painter::new(&ctx.gpu),
            size: [ctx.width.max(1), ctx.height.max(1)],
            ppp: ctx.ppp,
            fresh: true,
            seed: 1,
        }
    }

    pub fn ready(&mut self) -> bool {
        self.sky.ready() & self.lay_sky.ready() & self.copy.ready() & self.develop.ready()
    }

    pub fn resize(&mut self, ctx: &Ctx) {
        self.sky_tex = texture(ctx, "dungbeetles-sky");
        self.lay_sky = Backdrop::textured(&ctx.gpu, "dungbeetles-lay-sky", COPY, &self.sky_tex);
        self.sky_done = false;
        self.plate = texture(ctx, "dungbeetles-plate");
        self.frame = texture(ctx, "dungbeetles-frame");
        self.copy = Backdrop::textured(&ctx.gpu, "dungbeetles-copy", COPY, &self.plate);
        self.develop = Backdrop::textured(
            &ctx.gpu,
            "dungbeetles-develop",
            include_str!("develop.wgsl"),
            &self.frame,
        );
        self.size = [ctx.width.max(1), ctx.height.max(1)];
        self.ppp = ctx.ppp;
        self.fresh = true;
    }

    pub fn draw(
        &mut self,
        ctx: &Ctx,
        g: &Game,
        score: &Score,
        dancer: Option<usize>,
        target: &wgpu::TextureView,
    ) {
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        let k = self.ppp as f32;
        if !self.sky_done {
            self.sky_done = true;
            self.fresh = true;
            let params = BackdropParams {
                time: 0.0,
                scale: 1.0,
                center: [0.0, 0.0],
                p: [
                    g.band_angle() as f32,
                    (DEG * g.u) as f32 * k,
                    (NORTH * g.u) as f32 * k,
                    k,
                    7.0,
                    0.0,
                    0.0,
                    0.0,
                ],
            };
            self.sky
                .render(&ctx.gpu, &mut enc, &self.sky_tex, self.size, &params);
        }
        if self.fresh {
            self.fresh = false;
            let none = BackdropParams::default();
            self.lay_sky
                .render(&ctx.gpu, &mut enc, &self.plate, self.size, &none);
            self.veld(g);
        }
        for &(a, b, r) in &g.trails {
            let len = crate::game::dist(a, b);
            let s = (0.15 * len / (2.0 * r).max(1e-3)).min(0.5) as f32;
            self.painter.glow(
                px(a, k),
                px(b, k),
                r as f32 * k * 0.6,
                r as f32 * k * 0.9,
                [0.0, 1.0, 0.0, s],
            );
        }
        if !self.painter.is_empty() {
            self.painter
                .render(&ctx.gpu, &mut enc, &self.plate, self.size, None);
        }
        self.copy.render(
            &ctx.gpu,
            &mut enc,
            &self.frame,
            self.size,
            &BackdropParams::default(),
        );
        self.now(g, score, dancer);
        self.painter
            .render(&ctx.gpu, &mut enc, &self.frame, self.size, None);
        let c = &g.cloud;
        let params = BackdropParams {
            time: 0.0,
            scale: 1.0,
            center: [0.0, 0.0],
            p: [
                c.at[0] as f32 * k,
                c.at[1] as f32 * k,
                c.half[0] as f32 * k,
                c.half[1] as f32 * k,
                c.v[1].atan2(c.v[0]) as f32,
                k,
                (RESEAU * g.u) as f32 * k,
                if c.up { 1.0 } else { 0.0 },
            ],
        };
        self.develop
            .render(&ctx.gpu, &mut enc, target, self.size, &params);
        ctx.gpu.queue.submit([enc.finish()]);
    }

    /// The veld's fixed things on a fresh plate: grass along each player's edge, stones about.
    fn veld(&mut self, g: &Game) {
        let k = self.ppp as f32;
        let u = g.u;
        let s0 = self.seed.wrapping_mul(7919);
        for i in 0..2 {
            let seat = g.seats.seat(i);
            let w = seat.size()[0];
            for t in 0..34u32 {
                let n = s0 ^ (i as u32 * 1000 + t * 7);
                let x = h(n) * w;
                let y = h(n + 1).powf(1.6) * HOME * u * 0.95;
                let base = seat.to_screen([x, y]);
                // a tuft seen from above: blades leaning every way, each bending as it goes
                let lean = h(n + 30) * std::f64::consts::TAU;
                for blade in 0..4u32 {
                    let a = lean + (h(n + 2 + blade) - 0.5) * 2.0;
                    let bend = (h(n + 17 + blade) - 0.5) * 1.2;
                    let l = (3.0 + 7.0 * h(n + 9 + blade)) * u;
                    let mid = [base[0] + a.cos() * l * 0.5, base[1] + a.sin() * l * 0.5];
                    let tip = [
                        mid[0] + (a + bend).cos() * l * 0.5,
                        mid[1] + (a + bend).sin() * l * 0.5,
                    ];
                    let w = 0.4 * u as f32 * k;
                    self.painter
                        .glow(px(base, k), px(mid, k), w, k, [0.0, 1.0, 0.0, 0.08]);
                    self.painter
                        .glow(px(mid, k), px(tip, k), w * 0.7, k, [0.0, 1.0, 0.0, 0.06]);
                }
            }
        }
        for t in 0..46u32 {
            let n = s0 ^ (5000 + t * 3);
            let p = [h(n) * g.size[0], h(n + 1) * g.size[1]];
            let r = (0.8 + 2.2 * h(n + 2).powi(3)) * u;
            self.painter
                .glow(px(p, k), px(p, k), r as f32 * k, k, [0.0, 1.0, 0.0, 0.12]);
        }
    }

    /// What is drawn now: the pile, balls, beetles and the ink marks of the score.
    fn now(&mut self, g: &Game, score: &Score, dancer: Option<usize>) {
        let k = self.ppp as f32;
        let u = g.u;
        self.pile(g);
        for b in &g.balls {
            self.ball(b, u);
        }
        for (i, b) in g.beetles.iter().enumerate() {
            let jig = if b.doing == Doing::Wrestling {
                (b.gait * 3.1).sin() * 1.2 * u
            } else {
                0.0
            };
            self.beetle(b, u, jig, Some(i) == dancer);
        }
        for i in 0..2 {
            let marks = tally(
                g.seats.seat(i),
                score.scores[i],
                score.first_to,
                30.0 * u,
                24.0 * u,
            );
            for m in marks {
                let at = px(m.at, k);
                self.painter.glow_ring(
                    at,
                    7.5 * u as f32 * k,
                    1.1 * u as f32 * k,
                    0.8 * k,
                    [0.0, 0.0, 1.0, 0.8],
                );
                if m.won {
                    self.painter
                        .glow(at, at, 4.6 * u as f32 * k, k, [0.0, 0.0, 1.0, 0.5]);
                }
            }
        }
    }

    fn pile(&mut self, g: &Game) {
        let k = self.ppp as f32;
        let m = g.middle();
        let u = g.u;
        // a low mound of clods, thickest in the middle
        for t in 0..44u32 {
            let a = h(t * 13 + 1) * std::f64::consts::TAU;
            let r = h(t * 13 + 2).sqrt() * PILE_R * 0.9 * u;
            let p = [m[0] + a.cos() * r, m[1] + a.sin() * r];
            let rr = (2.5 + 5.0 * h(t * 13 + 3)) * u * (1.2 - r / (PILE_R * u) * 0.5);
            let ink = 0.035 + 0.06 * h(t * 13 + 4) as f32;
            self.painter.glow(
                px(p, k),
                px(p, k),
                rr as f32 * k,
                1.2 * k,
                [0.0, 0.0, 1.0, ink],
            );
        }
        // straw and husk in the dung
        for t in 0..30u32 {
            let a = h(t * 17 + 5) * std::f64::consts::TAU;
            let r = h(t * 17 + 6).sqrt() * PILE_R * 0.95 * u;
            let p = [m[0] + a.cos() * r, m[1] + a.sin() * r];
            let b = h(t * 17 + 7) * std::f64::consts::TAU;
            let l = (2.5 + 5.0 * h(t * 17 + 8)) * u;
            let q = [p[0] + b.cos() * l, p[1] + b.sin() * l];
            self.painter.glow(
                px(p, k),
                px(q, k),
                0.45 * u as f32 * k,
                0.6 * k,
                [0.0, 0.0, 1.0, 0.16],
            );
        }
    }

    fn ball(&mut self, b: &Ball, u: f64) {
        let k = self.ppp as f32;
        let c = px(b.p, k);
        self.painter
            .glow(c, c, b.r as f32 * k, 1.1 * k, [0.0, 0.0, 1.0, 0.1]);
        // its straw, turning over as it rolls
        let d = dir(b.way);
        let n = [-d[1], d[0]];
        for j in 0..7u32 {
            let phase = b.spin + h(j * 31 + 1) * std::f64::consts::TAU;
            if phase.cos() < 0.0 {
                continue;
            }
            let across = (h(j * 31 + 2) - 0.5) * 1.6 * b.r;
            let along = phase.sin() * (b.r * b.r - across * across).max(0.0).sqrt();
            let p = [
                b.p[0] + d[0] * along + n[0] * across,
                b.p[1] + d[1] * along + n[1] * across,
            ];
            let a = h(j * 31 + 3) * 3.0;
            let l = 1.6 * u;
            let q = [p[0] + a.cos() * l, p[1] + a.sin() * l];
            self.painter.glow(
                px(p, k),
                px(q, k),
                0.45 * u as f32 * k,
                0.6 * k,
                [0.0, 0.0, 1.0, 0.12],
            );
        }
        let _ = BALL_R;
    }

    fn beetle(&mut self, b: &Beetle, u: f64, jig: f64, dancing: bool) {
        let k = self.ppp as f32;
        // (drawn a little larger than life against its ball, to be read across a phone)
        let u = u * BODY;
        let on_top = matches!(b.doing, Doing::Dancing { .. }) || dancing;
        let face = if on_top { b.spin } else { b.facing };
        let a = dir(face);
        let n = [-a[1], a[0]];
        let c = [b.p[0] + n[0] * jig, b.p[1] + n[1] * jig];
        let at = |f: f64, s: f64| {
            [
                c[0] + a[0] * f * u + n[0] * s * u,
                c[1] + a[1] * f * u + n[1] * s * u,
            ]
        };
        let dazed = matches!(b.doing, Doing::Stunned { .. });
        let ink = if dazed { 0.45 } else { 0.8 };
        // legs: three a side, each a femur and a tibia, stepping in a tripod gait
        for side in [-1.0f64, 1.0] {
            for (j, (fx, reach)) in [(3.2, 1.0), (0.6, 0.0), (-1.8, -1.0)].iter().enumerate() {
                let step = (b.gait
                    + j as f64 * 2.1
                    + if side > 0.0 {
                        std::f64::consts::PI
                    } else {
                        0.0
                    })
                .sin();
                let hip = at(*fx, side * 2.6);
                let knee = at(fx + reach * 3.0 + step * 1.4, side * 6.6);
                let foot = at(fx + reach * 6.5 + step * 2.2, side * (8.5 - reach.abs()));
                self.painter.glow(
                    px(hip, k),
                    px(knee, k),
                    0.7 * u as f32 * k,
                    0.6 * k,
                    [0.0, 0.0, 1.0, ink],
                );
                self.painter.glow(
                    px(knee, k),
                    px(foot, k),
                    0.55 * u as f32 * k,
                    0.6 * k,
                    [0.0, 0.0, 1.0, ink],
                );
            }
        }
        // elytra, pronotum, and the head's toothed shovel
        self.painter.glow(
            px(at(-2.6, -1.4), k),
            px(at(-2.6, 1.4), k),
            4.6 * u as f32 * k,
            0.9 * k,
            [0.0, 0.0, 1.0, ink],
        );
        self.painter.glow(
            px(at(2.0, 0.0), k),
            px(at(2.0, 0.0), k),
            4.0 * u as f32 * k,
            0.9 * k,
            [0.0, 0.0, 1.0, ink],
        );
        self.painter.glow(
            px(at(5.4, 0.0), k),
            px(at(5.4, 0.0), k),
            2.8 * u as f32 * k,
            0.8 * k,
            [0.0, 0.0, 1.0, ink],
        );
        for t in [-1.5f64, -0.5, 0.5, 1.5] {
            let tooth = at(7.6 - t.abs() * 0.4, t * 1.3);
            self.painter.glow(
                px(tooth, k),
                px(tooth, k),
                0.7 * u as f32 * k,
                0.5 * k,
                [0.0, 0.0, 1.0, ink],
            );
        }
    }
}

fn px(p: [f64; 2], k: f32) -> [f32; 2] {
    [p[0] as f32 * k, p[1] as f32 * k]
}
