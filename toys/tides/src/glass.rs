//! The glass under the camera, as Miailhe works (`sands.wgsl`, `camera.wgsl`): one plate that is never cleared.
//! Twelve times a second a few sweeps of the hand wipe the last drawing where they pass and lay the bay again
//! in their own strokes (the rest of the plate keeps the drawings before, fading slowly), and the walkers are
//! painted on in pastel where they now stand, so what moved leaves its smear; the camera then shoots the
//! plate lit from below, twenty-four frames a second.

use crate::bay::{Bay, NU, NV};
use crate::view::View;
use toy_kit::backdrop::{Backdrop, BackdropParams};
use toy_kit::field::Field;
use toy_kit::paint::Painter;
use toy_kit::{Ctx, Gpu};

/// A figure to paint: where it stands (km), what it is and how it is.
#[derive(Clone, Copy, Debug)]
pub struct Figure {
    pub at: [f32; 2],
    /// where it was a moment ago: the paint dragged behind it
    pub was: [f32; 2],
    pub guide: bool,
    /// its scarf's colour
    pub colour: [f32; 3],
    pub stride: f32,
    /// sunk into the sand (0 to 1), in water (m), stuck (arms up)
    pub sunk: f32,
    pub depth: f32,
    pub stuck: bool,
    pub alpha: f32,
    pub west: bool,
}

/// A moment marked on the sand (`game::Mark`), in its party's colour: `f` how far through its life (0 to 1).
#[derive(Clone, Copy, Debug)]
pub struct Dab {
    pub at: [f32; 2],
    pub colour: [f32; 3],
    pub kind: crate::game::Kind,
    pub f: f32,
}

/// What is painted over the bay in a drawing: the figures, the footprints (where, how fresh) and the marks.
pub struct OnTheSand {
    pub figures: Vec<Figure>,
    pub prints: Vec<([f32; 2], f32)>,
    pub dabs: Vec<Dab>,
}

/// The scene's numbers for one drawing.
pub struct Scene {
    pub drawing: f32,
    pub moon: f32,
    pub lights: f32,
    pub wipe: f32,
    pub sea: f32,
    pub motion: f32,
    /// Where a finger leads, while it does.
    pub aim: Option<[f32; 2]>,
    /// A finger holds the moon.
    pub moon_held: bool,
    /// the dusk (0 to 1)
    pub night: f32,
}

pub struct Glass {
    field: Field,
    camera: Backdrop,
    plate: wgpu::TextureView,
    painter: Painter,
    cells: Vec<[f32; 4]>,
    pub size: [u32; 2],
    /// the plate painted at least once (a first drawing wipes all of it)
    pub fresh: bool,
}

fn plate(gpu: &Gpu, size: [u32; 2]) -> wgpu::TextureView {
    gpu.texture(&wgpu::TextureDescriptor {
        label: Some("tides-plate"),
        size: wgpu::Extent3d {
            width: size[0].max(1),
            height: size[1].max(1),
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: gpu.format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
    })
    .create_view(&Default::default())
}

impl Glass {
    pub fn new(ctx: &Ctx) -> Glass {
        let size = [ctx.width.max(1), ctx.height.max(1)];
        let plate = plate(&ctx.gpu, size);
        Glass {
            field: Field::new(
                &ctx.gpu,
                "tides-sands",
                [NU as u32, NV as u32],
                include_str!("sands.wgsl"),
                Some(Gpu::over()),
            ),
            camera: Backdrop::textured(
                &ctx.gpu,
                "tides-camera",
                include_str!("camera.wgsl"),
                &plate,
            ),
            plate,
            painter: Painter::new(&ctx.gpu),
            cells: vec![[0.0; 4]; NU * NV],
            size,
            fresh: true,
        }
    }

    pub fn ready(&mut self) -> bool {
        self.field.ready() & self.camera.ready()
    }

    pub fn resize(&mut self, ctx: &Ctx) {
        self.size = [ctx.width.max(1), ctx.height.max(1)];
        self.plate = plate(&ctx.gpu, self.size);
        self.camera = Backdrop::textured(
            &ctx.gpu,
            "tides-camera",
            include_str!("camera.wgsl"),
            &self.plate,
        );
        self.fresh = true;
    }

    /// The bay into the field's cells.
    pub fn upload(&mut self, gpu: &Gpu, bay: &Bay) {
        for c in 0..NU * NV {
            let quick = if bay.on[2] { bay.quick[c] } else { 0.0 };
            let edge = if bay.wet[c] {
                1.0
            } else {
                bay.edge[c].min(0.99)
            };
            self.cells[c] = [bay.z[c].min(60.0), bay.surface(c), quick, edge];
        }
        self.field.upload(gpu, &self.cells);
    }

    /// One drawing onto the plate: the bay over the last, wiped in places, and the figures.
    pub fn paint(
        &mut self,
        gpu: &Gpu,
        enc: &mut wgpu::CommandEncoder,
        view: &View,
        s: &Scene,
        on: &OnTheSand,
    ) {
        let OnTheSand {
            figures,
            prints,
            dabs,
        } = on;
        let wipe = if self.fresh { 2.0 } else { s.wipe };
        self.fresh = false;
        let p = BackdropParams {
            time: s.drawing,
            scale: 1.0,
            center: [0.0, 0.0],
            p: [
                s.drawing % 997.0,
                view.ppp,
                s.moon,
                s.lights,
                wipe,
                s.sea,
                s.motion,
                s.night,
            ],
        };
        self.field
            .render(gpu, enc, &self.plate, self.size, &p, false);
        for (at, a) in prints.iter() {
            let (px, d) = view.px(*at);
            let r = view.figure(d) * 0.025;
            self.painter.disc(
                px,
                r.max(0.6 * view.ppp),
                r * 0.6,
                [0.3, 0.26, 0.24, 0.12 * a],
            );
        }
        // where a finger leads: a ring of chalk pressed on the sand round a dab, laid thick, so it shows in
        // the drawing the finger comes down in
        if let Some(at) = s.aim {
            let (px, k) = view.px(at);
            let r = view.figure(k) * 0.75;
            self.painter
                .ring(px, r, r * 0.2, r * 0.18, [1.0, 0.97, 0.88, 0.95]);
            self.painter
                .disc(px, r * 0.22, r * 0.12, [1.0, 0.97, 0.88, 0.85]);
        }
        // a finger on the moon: a ring of chalk round it while it is dragged through its month
        if s.moon_held {
            let (mc, mr) = view.moon();
            self.painter
                .ring(mc, mr * 1.55, mr * 0.16, mr * 0.2, [1.0, 0.97, 0.88, 0.9]);
        }
        for d in dabs.iter() {
            paint_dab(&mut self.painter, view, d);
        }
        for f in figures.iter() {
            if f.stuck {
                // a stuck walker calls: a ring of their party's colour pulsing on the sand round them
                let (px, k) = view.px(f.at);
                let r = view.figure(k);
                let beat = 0.5 + 0.5 * (s.drawing * 0.9).sin();
                let c = f.colour;
                self.painter.ring(
                    [px[0], px[1] - r * 0.1],
                    r * (0.55 + 0.25 * beat),
                    r * 0.09,
                    r * 0.12,
                    [c[0], c[1], c[2], f.alpha * (0.35 + 0.4 * beat)],
                );
            }
            paint_figure(&mut self.painter, view, f, s.drawing);
        }
        self.painter.render(gpu, enc, &self.plate, self.size, None);
    }

    /// The camera's frame: `[frame, drawing, pixels a point, motion]`.
    pub fn shoot(
        &mut self,
        gpu: &Gpu,
        enc: &mut wgpu::CommandEncoder,
        target: &wgpu::TextureView,
        [frame, drawing, ppp, motion]: [f32; 4],
    ) {
        let p = BackdropParams {
            time: frame,
            scale: 1.0,
            center: [0.0, 0.0],
            p: [
                frame % 1009.0,
                drawing % 997.0,
                ppp,
                motion,
                0.0,
                0.0,
                0.0,
                0.0,
            ],
        };
        self.camera.render(gpu, enc, target, self.size, &p);
    }
}

/// A moment marked on the sand, in pastel: a party come out at Genêts (rings opening), a friend's finger
/// leading (a dab of chalk in their colour), a walker pulled out (the sand thrown up round them), one across
/// (a ring at the Mount's foot), a party gone home (a ring closing where its guide stood).
fn paint_dab(p: &mut Painter, view: &View, d: &Dab) {
    use crate::game::Kind;
    let (px, k) = view.px(d.at);
    let r = view.figure(k);
    let f = d.f.clamp(0.0, 1.0);
    let fade = 1.0 - f;
    let [cr, cg, cb] = d.colour;
    let col = |a: f32| [cr, cg, cb, a];
    match d.kind {
        Kind::Came => {
            for i in 0..3 {
                let g = (f * 1.6 - i as f32 * 0.25).clamp(0.0, 1.0);
                if g > 0.0 && g < 1.0 {
                    p.ring(
                        px,
                        r * (0.4 + 2.6 * g),
                        r * 0.1,
                        r * 0.2,
                        col(0.7 * (1.0 - g)),
                    );
                }
            }
            p.disc(px, r * 0.5, r * 0.4, col(0.45 * fade));
        }
        Kind::Led => {
            let rr = r * (0.5 + 0.3 * f);
            p.ring(px, rr, rr * 0.16, rr * 0.25, col(0.8 * fade));
        }
        Kind::Freed => {
            p.ring(
                px,
                r * (0.3 + 1.2 * f),
                r * 0.14 * fade,
                r * 0.2,
                [0.62, 0.52, 0.42, 0.7 * fade],
            );
            p.ring(px, r * (0.2 + 0.8 * f), r * 0.1, r * 0.15, col(0.8 * fade));
        }
        Kind::Across => {
            p.ring(
                px,
                r * (0.4 + 1.4 * f),
                r * 0.1,
                r * 0.2,
                [1.0, 0.82, 0.45, 0.8 * fade],
            );
            p.disc(px, r * 0.35, r * 0.3, col(0.6 * fade));
        }
        Kind::Went => {
            let rr = r * (1.6 - 1.2 * f);
            p.ring(px, rr, r * 0.1, r * 0.2, col(0.6 * fade));
        }
    }
}

/// A walker in pastel: a dark coat, a head, the scarf in the party's colour, legs in stride; the guide taller
/// with a staff; someone stuck sunk to the knees with their arms up; a faint reflection on wet sand or water.
fn paint_figure(p: &mut Painter, view: &View, f: &Figure, n: f32) {
    let (base, d) = view.px(f.at);
    let s = view.figure(d) * if f.guide { 1.12 } else { 1.0 };
    let a = f.alpha.clamp(0.0, 1.0);
    if a <= 0.01 || s < 0.5 {
        return;
    }
    // drawn again by hand at each drawing: never in quite the same place
    let base = [
        base[0] + jig(n, f.at[0] * 97.0) * 0.035 * s,
        base[1] + jig(n, f.at[1] * 89.0) * 0.02 * s,
    ];
    let down = (f.sunk * 0.35 + (f.depth.min(0.9) / 1.7)) * s;
    smear(p, view, f, base, s, down, a);
    let foot = [base[0], base[1]];
    let y = |k: f32| base[1] - k * s + down;
    let coat = [0.24, 0.19, 0.17, a];
    let skin = [0.78, 0.6, 0.48, a];
    let w = s * 0.14;
    let swing = (f.stride).sin() * s * 0.13;
    let face = if f.west { 1.0 } else { -1.0 };
    // the reflection first, faint, upside down
    if f.depth > 0.03 || f.sunk > 0.0 {
        let r = [0.3, 0.3, 0.34, a * 0.22];
        p.line(
            [foot[0], foot[1] + 0.1 * s],
            [foot[0], foot[1] + 0.7 * s],
            w,
            w * 0.8,
            r,
        );
    }
    // legs (hidden by sand or water as they go in)
    let hip = y(0.45);
    if hip < foot[1] - 0.05 * s {
        p.line(
            [base[0], hip],
            [base[0] + swing, foot[1].min(hip + 0.45 * s)],
            w * 0.55,
            w * 0.4,
            coat,
        );
        p.line(
            [base[0], hip],
            [base[0] - swing, foot[1].min(hip + 0.45 * s)],
            w * 0.55,
            w * 0.4,
            coat,
        );
    }
    // body and head
    p.line(
        [base[0], y(0.42)],
        [base[0] + face * 0.03 * s, y(0.8)],
        w,
        w * 0.5,
        coat,
    );
    p.disc(
        [base[0] + face * 0.04 * s, y(0.92)],
        w * 0.85,
        w * 0.4,
        skin,
    );
    // the scarf (or a rucksack), the party's colour
    let c = f.colour;
    p.disc(
        [base[0] - face * 0.05 * s, y(0.74)],
        w * 0.95,
        w * 0.5,
        [c[0], c[1], c[2], a],
    );
    arms(p, f, base, s, down, coat);
    // the water's ring round the legs
    if f.depth > 0.08 {
        p.ring(
            [base[0], foot[1] - 0.05 * s],
            s * 0.18,
            w * 0.3,
            w * 0.4,
            [0.92, 0.92, 0.85, a * 0.5],
        );
    }
}

/// A small shake (-1 to 1) for drawing `n` of something at `k`.
fn jig(n: f32, k: f32) -> f32 {
    ((n * 12.9898 + k * 78.233).sin() * 43_758.547).fract() * 2.0 - 1.0
}

/// The pastel dragged behind a figure that moves, as the wipe drags the last drawing's: the coat's dark
/// rubbed along the way it came, a streak of the scarf's colour through it.
fn smear(p: &mut Painter, view: &View, f: &Figure, base: [f32; 2], s: f32, down: f32, a: f32) {
    let (from, _) = view.px(f.was);
    let drag = [base[0] - from[0], base[1] - from[1]];
    let len = drag[0].hypot(drag[1]);
    if len < 0.08 * s {
        return;
    }
    // no longer than a figure or two
    let k = (2.0 * s / len).min(1.0);
    let from = [base[0] - drag[0] * k, base[1] - drag[1] * k];
    let w = s * 0.14;
    let c = f.colour;
    p.line(
        [from[0], from[1] - 0.55 * s + down],
        [base[0], base[1] - 0.55 * s + down],
        w * 1.3,
        w * 1.4,
        [0.3, 0.24, 0.22, a * 0.14],
    );
    p.line(
        [from[0], from[1] - 0.74 * s + down],
        [base[0], base[1] - 0.74 * s + down],
        w * 0.45,
        w * 0.7,
        [c[0], c[1], c[2], a * 0.22],
    );
}

/// A stuck walker's arms up, or the guide's staff planted ahead.
fn arms(p: &mut Painter, f: &Figure, base: [f32; 2], s: f32, down: f32, coat: [f32; 4]) {
    let a = coat[3];
    let w = s * 0.14;
    let face = if f.west { 1.0 } else { -1.0 };
    let y = |k: f32| base[1] - k * s + down;
    let foot = base;
    if f.stuck {
        p.line(
            [base[0], y(0.76)],
            [base[0] - 0.22 * s, y(1.12)],
            w * 0.4,
            w * 0.3,
            coat,
        );
        p.line(
            [base[0], y(0.76)],
            [base[0] + 0.22 * s, y(1.12)],
            w * 0.4,
            w * 0.3,
            coat,
        );
    } else if f.guide {
        // the staff, planted ahead
        let tip = [base[0] + face * 0.28 * s, foot[1] + down * 0.5];
        let top = [base[0] + face * 0.12 * s, y(1.15)];
        p.line(top, tip, w * 0.25, w * 0.2, [0.4, 0.3, 0.2, a]);
        // a pennant at the staff's top in the party's colour, so whose guide it is reads across the bay
        let c = f.colour;
        let flap = (f.stride * 0.5).sin() * 0.04 * s;
        p.line(
            top,
            [top[0] - face * 0.3 * s, top[1] + 0.05 * s + flap],
            w * 0.5,
            w * 0.3,
            [c[0], c[1], c[2], a],
        );
        p.line(
            [base[0], y(0.72)],
            [base[0] + face * 0.14 * s, y(0.7)],
            w * 0.35,
            w * 0.3,
            coat,
        );
    }
}
