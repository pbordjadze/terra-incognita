//! Making the picture, the long way round: the light is laid down first (the exposure), then filmed.
//!
//! 1. The light thrown on the night (`scene.wgsl`): the far crystals' glow integrated along each ray, the sea as
//!    a mirror plate, the haze round each lamp; one pixel a point, in a layer.
//! 2. The near things, at the screen's full resolution, added on top: the boats' rows of lamps, the crystals
//!    that flash (`air.rs`), the far shore's few lights.
//! 3. The camera and the lab (`film.wgsl`, `lab.rs`): that colour exposure seen by black-and-white stock, developed and
//!    printed, with its grain, its weave in the gate and its flicker.
//!
//! As a film camera does, it takes 24 pictures a second and holds each: steps 1 and 2 run only when the frame
//! changes, step 3 every time the screen asks.

use crate::air::Glint;
use crate::fleet::{Boat, MAX_BOATS};
use crate::lab::Lab;
use crate::machine::Machine;
use crate::optics::{Camera, H_EYE, Y_LAMP};
use toy_kit::backdrop::BackdropParams;
use toy_kit::field::Field;
use toy_kit::layer::Layer;
use toy_kit::paint::Painter;
use toy_kit::Ctx;

/// Frames a second.
pub const FPS: f64 = 24.0;
/// The exposure layers hold light divided by this (`scene.wgsl`, `film.wgsl`).
const ESCALE: f32 = 4.0;
/// A boat's row of lamps: how many, and its length (m); and the hull's length (m).
const ROW: usize = 9;
const ROW_M: f32 = 24.0;
const HULL_M: f32 = 32.0;
/// A lamp's direct light on the film, for a lamp of strength 1 at 1 km.
const LAMP_K: f32 = 600.0;
/// How many of the brightest flashes are drawn as stars.
const STARS: usize = 7;
/// How much the drum's beat flares every pillar.
const BEAT: f32 = 0.9;
/// A flash's light on the film.
const GLINT_K: f32 = 260.0;
/// The lights of the far shore (Ōma and Sai on Shimokita, 25 to 35 km off): azimuths and strengths.
const SHORE: [(f32, f32); 12] = [
    (-0.158, 0.5),
    (-0.149, 0.3),
    (-0.131, 0.6),
    (-0.112, 0.25),
    (-0.094, 0.4),
    (-0.061, 0.2),
    (-0.047, 0.35),
    (-0.012, 0.25),
    (0.018, 0.15),
    (0.071, 0.3),
    (0.102, 0.2),
    (0.143, 0.4),
];

/// What the picture needs from the scene this frame.
pub struct Shot<'a> {
    pub cam: &'a Camera,
    pub boats: &'a [Boat],
    pub glints: &'a [Glint],
    pub stats: crate::air::Stats,
    pub sea_sigma: f32,
    pub wind: f32,
    pub t: f32,
    pub machine: &'a Machine,
}

pub struct Pictures {
    glow: Field,
    lamps: Vec<[f32; 4]>,
    light: Layer,
    near: Layer,
    painter: Painter,
    lab: Lab,
    size: [u32; 2],
    /// the frame now held, if any
    pub frame: Option<i64>,
}

impl Pictures {
    pub fn new(ctx: &Ctx) -> Pictures {
        let size = [ctx.width.max(1), ctx.height.max(1)];
        let pts = ctx.points();
        let small = [
            (pts[0].round() as u32).max(1),
            (pts[1].round() as u32).max(1),
        ];
        let glow = Field::new(
            &ctx.gpu,
            "pillars-light",
            [3, MAX_BOATS as u32],
            include_str!("scene.wgsl"),
            None,
        );
        let light = Layer::new(&ctx.gpu, small);
        let near = Layer::new(&ctx.gpu, size);
        let lab = Lab::new(&ctx.gpu, &light.view, &near.view);
        Pictures {
            glow,
            lamps: vec![[0.0; 4]; 3 * MAX_BOATS],
            light,
            near,
            painter: Painter::new(&ctx.gpu),
            lab,
            size,
            frame: None,
        }
    }

    /// Whether the screen's size is still this one's.
    pub fn fits(&self, ctx: &Ctx) -> bool {
        self.size == [ctx.width.max(1), ctx.height.max(1)]
    }

    /// Lays down a new frame's exposure.
    pub fn expose(&mut self, ctx: &Ctx, shot: &Shot) {
        self.table(shot.boats, shot.machine);
        self.glow.upload(&ctx.gpu, &self.lamps);
        let cam = shot.cam;
        let k = self.light.size[0] as f32 / cam.w.max(1.0);
        let params = BackdropParams {
            time: shot.t,
            scale: cam.f * k,
            center: [cam.cx * k, cam.yh * k],
            p: [
                shot.stats.sigma,
                shot.stats.lean[0],
                shot.stats.lean[1],
                shot.stats.plates,
                shot.stats.fill,
                shot.sea_sigma,
                shot.wind,
                MAX_BOATS as f32,
            ],
        };
        let ppp = ctx.ppp as f32;
        self.near_light(shot, ppp);
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.glow.render(
            &ctx.gpu,
            &mut enc,
            &self.light.view,
            self.light.size,
            &params,
            true,
        );
        self.painter.render(
            &ctx.gpu,
            &mut enc,
            &self.near.view,
            self.size,
            Some([0.0, 0.0, 0.0, 0.0]),
        );
        ctx.gpu.queue.submit([enc.finish()]);
    }

    /// The lamp table, a row a boat (`scene.wgsl`): where, how strong, its colour, and the parts turning in
    /// front of it (`machine.rs`).
    fn table(&mut self, boats: &[Boat], machine: &Machine) {
        for j in 0..MAX_BOATS {
            let (t0, t1) = match boats.get(j) {
                Some(b) => {
                    let c = b.lamp.rgb();
                    (
                        [
                            b.a,
                            b.d * 0.001,
                            b.strength() * (1.0 + BEAT * machine.beat()),
                            0.5 * ROW_M * b.heading.cos().abs().max(0.25) / b.d,
                        ],
                        [c[0], c[1], c[2], 0.0],
                    )
                }
                None => ([0.0, 1.0, 0.0, 0.0], [0.0; 4]),
            };
            let t2 = boats.get(j).map_or([0.0; 4], |b| machine.parts(b.id));
            self.lamps[j * 3] = t0;
            self.lamps[j * 3 + 1] = t1;
            self.lamps[j * 3 + 2] = t2;
        }
    }

    /// One boat: its hull, wheelhouse, masts and lamp wire black against the light behind (painted over, so
    /// they hide the far light, `film.wgsl`), then its bulbs and its lit deck as light. It rides the swell.
    fn boat(&mut self, cam: &Camera, b: &Boat, t: f32, ppp: f32) {
        let c = b.lamp.rgb();
        let rk = b.d * 0.001;
        let v = LAMP_K * b.strength() / (rk * rk) / ESCALE / ROW as f32;
        let along = b.heading.cos().abs().max(0.25) / b.d;
        let ph = b.id as f32 * 1.7;
        let bob = 0.45 * (t * 1.3 + ph).sin();
        let roll = 0.05 * (t * 0.9 + ph).sin();
        // a point on the boat, `x` metres from amidships toward the bow and `y` above the sea
        let at = |x: f32, y: f32| {
            let p = cam.point([b.a + x * along, (y + bob + x * roll - H_EYE) / b.d]);
            [p[0] * ppp, p[1] * ppp]
        };
        let m = cam.f * ppp / b.d;
        let black = [0.0, 0.0, 0.0, 1.0];
        let soft = 0.8;
        // the hull, its bow standing higher, and the wheelhouse aft
        self.painter.line(
            at(-HULL_M * 0.5, 1.2),
            at(HULL_M * 0.45, 1.2),
            1.2 * m,
            soft,
            black,
        );
        self.painter.line(
            at(HULL_M * 0.3, 1.8),
            at(HULL_M * 0.5, 2.2),
            1.0 * m,
            soft,
            black,
        );
        self.painter.line(
            at(-HULL_M * 0.3, 3.0),
            at(-HULL_M * 0.16, 3.0),
            1.6 * m,
            soft,
            black,
        );
        // the masts fore and aft, and the wire between them the lamps hang from
        let mast = 0.18 * m;
        let (fore, aft) = (ROW_M * 0.5 + 1.0, -ROW_M * 0.5 - 1.0);
        self.painter
            .line(at(fore, 1.5), at(fore, Y_LAMP + 4.0), mast, soft, black);
        self.painter
            .line(at(aft, 1.5), at(aft, Y_LAMP + 4.0), mast, soft, black);
        self.painter.line(
            at(aft, Y_LAMP + 1.2),
            at(fore, Y_LAMP + 1.2),
            mast * 0.6,
            soft,
            black,
        );
        for i in 0..ROW {
            let u = i as f32 / (ROW - 1) as f32 * 2.0 - 1.0;
            // the row sags a little between its masts
            let q = at(u * ROW_M * 0.5, Y_LAMP - 0.6 * (1.0 - u * u));
            self.painter.glow(
                q,
                q,
                (0.35 * m).clamp(0.4 * ppp, 3.0 * ppp),
                0.9,
                [c[0], c[1], c[2], v.min(4.0)],
            );
        }
        // the deck under the lamps, lit: a bright edge along the bulwark
        let w = [c[0], c[1], c[2], (v * 0.25).min(0.5)];
        self.painter.glow(
            at(-ROW_M * 0.5, 2.3),
            at(ROW_M * 0.5, 2.3),
            0.3 * m,
            0.4 * m + ppp,
            w,
        );
    }

    /// The boats' lamps, the flashes and the far shore, painted as light at full resolution.
    fn near_light(&mut self, shot: &Shot, ppp: f32) {
        let cam = shot.cam;
        let px = |p: [f32; 2]| [p[0] * ppp, p[1] * ppp];
        for b in shot.boats.iter().filter(|b| b.level > 0.01) {
            self.boat(cam, b, shot.t, ppp);
        }
        for g in shot.glints {
            let q = px(g.at);
            let v = (g.bright * GLINT_K / ESCALE).min(3.0);
            let c = [g.rgb[0], g.rgb[1], g.rgb[2], v];
            self.painter.glow(q, q, (g.r * ppp - 0.8).max(0.0), 0.8, c);
        }
        // the few brightest, single mirrors catching a lamp full on, flash as hard stars (the lens's cross on a
        // polished point)
        let mut best: Vec<&Glint> = shot
            .glints
            .iter()
            .filter(|g| g.bright.is_finite())
            .collect();
        best.sort_by(|a, b| b.bright.total_cmp(&a.bright));
        for g in best.into_iter().take(STARS) {
            let q = px(g.at);
            let v = (g.bright * GLINT_K / ESCALE).min(3.0);
            let l = (1.5 + 4.0 * v.sqrt()) * ppp;
            let s = [g.rgb[0], g.rgb[1], g.rgb[2], (v * 0.4).min(1.0)];
            self.painter
                .glow([q[0] - l, q[1]], [q[0] + l, q[1]], 0.2 * ppp, 0.4 * ppp, s);
            self.painter
                .glow([q[0], q[1] - l], [q[0], q[1] + l], 0.2 * ppp, 0.4 * ppp, s);
        }
        for &(a, s) in &SHORE {
            let q = px(cam.point([a, -0.0029]));
            self.painter
                .glow(q, q, 0.0, 0.7, [1.0, 0.8, 0.5, s * 0.05 / ESCALE]);
        }
    }

    /// Projects the frame held onto `target` (a few frames as the negative after a gust).
    pub fn project(&mut self, ctx: &Ctx, target: &wgpu::TextureView, negative: bool) {
        let k = self.frame.unwrap_or(0).rem_euclid(4096) as f32;
        let p = [
            k,
            if ctx.reduce_motion { 1.0 } else { 0.0 },
            0.0,
            ctx.ppp as f32,
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
            if negative { 1.0 } else { 0.0 },
            0.0,
        ];
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.lab
            .render(&ctx.gpu, &mut enc, target, [ctx.width, ctx.height], p);
        ctx.gpu.queue.submit([enc.finish()]);
    }
}
