//! The Sea Organ (a working title): the Morske orgulje on Zadar's shore, Croatia (Nikola Bašić, 2005).
//! Under seven flights of marble steps going down into the sea lie 35 stopped flue pipes, five a flight,
//! each flight tuned to a chord (`organ.rs`); the swells coming in across the channel push the air in
//! their tubes up through the pipes, and the organ plays (`sea.rs`). It opens as a ferry's wake rolls
//! along the steps. A finger on the water raises a swell under the flight there and holds it up; dragged
//! along, it plays flight after flight; nearer the steps, harder.
//!
//! It is drawn as Zagreb Film made its cartoons in the years of *Surogat* (Dušan Vukotić, 1961, a man on
//! a beach blowing up the world): a background painted once in gouache, geometric and flat, and over it
//! the cels, flat opaque colour, in reduced animation: a new drawing only when something must move, held
//! three frames at least, the water drawn at a few set heights (`cels.rs`, `scene.wgsl`). The rostrum
//! camera shoots them on 35 mm colour (`camera.wgsl`). The sound is the organ itself, modelled, on the
//! print's optical track (`sound.rs`).

pub mod cels;
pub mod organ;
pub mod sea;
pub mod sound;

use cels::{Breath, Drawing, Gull, Note, GRID};
use organ::{PER, PIPES, SECTIONS};
use sea::Sea;
use std::sync::Arc;
use toy_kit::backdrop::{Backdrop, BackdropParams};
use toy_kit::field::Field;
use toy_kit::layer::Layer;
use toy_kit::paint::Painter;
use toy_kit::{info, Ctx, Phase, PointerEvent, Synth, Toy};

/// Where it is: the Sea Organ at the tip of Zadar's peninsula (lon, lat).
pub const PLACE: (f64, f64) = (15.2201, 44.1176);

/// The picture's heights, as fractions of the screen (the same as `scene.wgsl`'s).
pub const Y_TOWN: f64 = 0.30;
pub const Y_WATER: f64 = 0.55;
/// Drawings a second at most (on threes), and frames.
const DRAWINGS: f64 = 8.0;
const FRAMES: f64 = 24.0;

const SCENE: &str = include_str!("scene.wgsl");
const CAMERA: &str = include_str!("camera.wgsl");

pub struct SeaOrgan {
    sea: Sea,
    ears: Arc<sound::Ears>,
    notes: Vec<Note>,
    breath: Breath,
    gulls: Vec<Gull>,
    drawing: Drawing,
    /// the drawing now due, and the one on the cel layer
    due: i64,
    drawn: Option<i64>,
    /// a touch asks for a new drawing at once
    fresh: bool,
    field: Field,
    painter: Painter,
    sheet: Layer,
    camera: Backdrop,
    size: [u32; 2],
    ppp: f64,
    still: bool,
    t: f64,
    next_gull: f64,
    seed: u64,
}

impl SeaOrgan {
    fn rand(&mut self) -> f64 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 7;
        self.seed ^= self.seed << 17;
        (self.seed >> 11) as f64 / (1u64 << 53) as f64
    }

    /// A point (in points) as the sea's place: along the front, and out to sea.
    fn place(&self, e: &PointerEvent) -> (f64, f64) {
        let w = self.size[0] as f64 / self.ppp;
        let h = self.size[1] as f64 / self.ppp;
        let qx = (e.x / w.max(1.0)).clamp(0.0, 1.0);
        let qy = (e.y / h.max(1.0)).clamp(0.0, 1.0);
        let d = if qy <= Y_WATER {
            0.0
        } else {
            ((qy - Y_WATER) / (1.0 - Y_WATER)).powf(1.0 / 1.25)
        };
        (qx * SECTIONS as f64, d)
    }

    /// The point (in points) over the water at the front's `x` and `d` out.
    fn point(&self, x: f64, d: f64) -> [f64; 2] {
        let w = self.size[0] as f64 / self.ppp;
        let h = self.size[1] as f64 / self.ppp;
        let y = Y_WATER + (1.0 - Y_WATER) * d.powf(1.25);
        [x / SECTIONS as f64 * w, y * h]
    }

    /// The opening row in the top step's face, as a fraction of the screen's height.
    fn slot_y(&self) -> f64 {
        Y_TOWN + 0.01
    }

    fn tell_ears(&self) {
        for p in 0..PIPES {
            self.ears.wind[p].set(self.sea.wind[p] as f32);
        }
        for s in 0..SECTIONS {
            if self.sea.slaps[s] > 0.0 {
                self.ears.slap[s].add(self.sea.slaps[s] as f32);
            }
        }
        self.ears.sea.set(self.sea.stir() as f32);
        if self.sea.horn {
            self.ears.horn.add(1.0);
        }
    }

    fn run_gulls(&mut self, dt: f64) {
        for g in &mut self.gulls {
            g.x += g.vx * dt;
            g.flap += dt * 2.6;
            if g.x < -0.08 || g.x > 1.08 {
                g.vx = -g.vx;
            }
        }
        if self.t > self.next_gull {
            let i = (self.rand() * self.gulls.len() as f64) as usize % self.gulls.len().max(1);
            let pan = self.gulls.get(i).map_or(0.0, |g| g.x * 2.0 - 1.0);
            self.ears.gull_pan.set(pan as f32);
            let n = 1.0 + 2.0 * self.rand() as f32;
            self.ears.gull.add(n);
            self.next_gull = self.t + 9.0 + 14.0 * self.rand();
        }
    }

    /// Where the three listeners look: toward the loudest flight.
    fn looks(&self) -> [f32; 3] {
        let mut loud = (0, 0.0);
        for s in 0..SECTIONS {
            let w: f64 = (0..PER).map(|j| self.sea.wind[s * PER + j].max(0.0)).sum();
            if w > loud.1 {
                loud = (s, w);
            }
        }
        let at = [1.35, 3.6, 5.45];
        std::array::from_fn(|i| {
            if loud.1 < 0.4 {
                0.0
            } else {
                ((loud.0 as f64 + 0.5 - at[i]).clamp(-1.0, 1.0)) as f32
            }
        })
    }

    fn draw_sheet(&mut self, ctx: &mut Ctx) {
        let untuned = !self.sea.on[1];
        self.drawing.field(&self.sea, untuned);
        self.drawing.notes.clone_from(&self.notes);
        self.drawing.gulls.clone_from(&self.gulls);
        self.drawing.look = self.looks();
        self.field.upload(&ctx.gpu, &self.drawing.cells);
        let size = self.sheet.size;
        let params = BackdropParams {
            time: self.t as f32,
            scale: 1.0,
            center: [0.0, 0.0],
            p: [
                (self.due.rem_euclid(97)) as f32,
                f32::from(u8::from(self.still)),
                f32::from(u8::from(untuned)),
                size[0] as f32 / size[1].max(1) as f32,
                0.0,
                0.0,
                0.0,
                0.0,
            ],
        };
        self.drawing
            .paint(&mut self.painter, [size[0] as f64, size[1] as f64]);
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.field
            .render(&ctx.gpu, &mut enc, &self.sheet.view, size, &params, true);
        self.painter
            .render(&ctx.gpu, &mut enc, &self.sheet.view, size, None);
        ctx.gpu.queue.submit([enc.finish()]);
    }
}

fn gulls() -> Vec<Gull> {
    vec![
        Gull {
            x: 0.22,
            y: 0.09,
            vx: 0.018,
            flap: 0.0,
        },
        Gull {
            x: 0.58,
            y: 0.06,
            vx: -0.012,
            flap: 0.4,
        },
        Gull {
            x: 0.9,
            y: 0.12,
            vx: -0.02,
            flap: 0.7,
        },
    ]
}

impl Toy for SeaOrgan {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let size = [ctx.width.max(1), ctx.height.max(1)];
        let sheet = Layer::new(&ctx.gpu, size);
        let camera = Backdrop::textured(&ctx.gpu, "seaorgan camera", CAMERA, &sheet.view);
        let field = Field::new(&ctx.gpu, "seaorgan scene", GRID, SCENE, None);
        let mut sea = Sea::new();
        // a moment into the wake's arrival, so the first frame already has the water moving
        for _ in 0..30 {
            sea.run(0.01);
        }
        Ok(SeaOrgan {
            sea,
            ears: sound::Ears::new(),
            notes: Vec::with_capacity(cels::MAX_NOTES),
            breath: Breath::new(),
            gulls: gulls(),
            drawing: Drawing::new(),
            due: 0,
            drawn: None,
            fresh: true,
            field,
            painter: Painter::new(&ctx.gpu),
            sheet,
            camera,
            size,
            ppp: ctx.ppp.max(0.1),
            still: ctx.reduce_motion,
            t: 0.0,
            next_gull: 4.0,
            seed: 0x2ADA_2005,
        })
    }

    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.camera.ready() && self.field.ready()
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size = [ctx.width.max(1), ctx.height.max(1)];
        self.ppp = ctx.ppp.max(0.1);
        self.sheet = Layer::new(&ctx.gpu, self.size);
        self.camera = Backdrop::textured(&ctx.gpu, "seaorgan camera", CAMERA, &self.sheet.view);
        self.drawn = None;
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.still = ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        let (x, d) = self.place(&e);
        match e.phase {
            Phase::Down => {
                self.sea.press(e.id, x, d);
                // heard at once: the pipes under the finger take the wind its first push will give them
                let k = sea::strength(d);
                for p in 0..PIPES {
                    let near = (-((sea::pipe_x(p) - x) / 0.55).powi(2)).exp();
                    let w = (k * near) as f32;
                    if w > 0.1 && w > self.ears.wind[p].get() {
                        self.ears.wind[p].set(w);
                    }
                }
                self.fresh = true;
                ctx.haptic();
            }
            Phase::Move => {
                self.sea.drag(e.id, x, d);
            }
            Phase::Up | Phase::Cancel => {
                self.sea.lift(e.id);
                self.fresh = true;
            }
        }
    }

    fn update(&mut self, _ctx: &mut Ctx, t: f64, dt: f64) {
        let dt = if dt.is_finite() {
            dt.clamp(0.0, 0.1)
        } else {
            0.0
        };
        self.t = t;
        self.sea.run(dt);
        self.tell_ears();
        let slot = self.slot_y();
        self.breath.run(&mut self.notes, &self.sea, dt, slot);
        self.run_gulls(dt);
        let rate = if self.still { DRAWINGS / 2.0 } else { DRAWINGS };
        let d = if t.is_finite() {
            (t * rate).floor() as i64
        } else {
            0
        };
        if d != self.due || self.fresh {
            self.due = d;
            self.fresh = false;
            self.drawing.n += 1;
            self.drawn = None;
        }
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        if self.drawn.is_none() {
            self.draw_sheet(ctx);
            self.drawn = Some(self.drawing.n);
        }
        let frame = (self.t * FRAMES).floor();
        let k = if self.still { 0.0 } else { 1.0 };
        let mut r = (frame as i64).wrapping_mul(0x9E37_79B9) as u64 | 1;
        let mut next = || {
            r ^= r << 13;
            r ^= r >> 7;
            r ^= r << 17;
            ((r >> 11) as f64 / (1u64 << 53) as f64) * 2.0 - 1.0
        };
        let weave = [next() * 0.8 * self.ppp * k, next() * 0.6 * self.ppp * k];
        let flicker = 1.0 + 0.012 * next() * k;
        let params = BackdropParams {
            time: self.t as f32,
            scale: 1.0,
            center: [0.0, 0.0],
            p: [
                weave[0] as f32,
                weave[1] as f32,
                (frame % 10_000.0) as f32,
                flicker as f32,
                f32::from(u8::from(self.still)),
                0.0,
                0.0,
                0.0,
            ],
        };
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.camera
            .render(&ctx.gpu, &mut enc, target, [ctx.width, ctx.height], &params);
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(Box::new(sound::Voice::new(self.ears.clone())))
    }

    fn save(&self) -> Option<String> {
        let on: Vec<&str> = self
            .sea
            .on
            .iter()
            .map(|&o| if o { "1" } else { "0" })
            .collect();
        Some(on.join(" "))
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        let v: Vec<bool> = saved.split_whitespace().map(|s| s == "1").collect();
        if v.len() == 3 {
            for (o, n) in self.sea.on.iter_mut().zip(v) {
                *o = n;
            }
            self.ears.tuned.set(if self.sea.on[1] { 1.0 } else { 0.0 });
        }
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let mut out = Vec::new();
        for s in 0..SECTIONS {
            out.push((format!("flight{s}"), self.point(s as f64 + 0.5, 0.15)));
            out.push((format!("far{s}"), self.point(s as f64 + 0.5, 0.8)));
        }
        out
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let a = self.point(0.6, 0.2);
        let b = self.point(6.4, 0.2);
        Some(info::Demo::new(
            "The sea plays these steps. Touch the water; drag along.",
            vec![
                info::Stroke::tap(0.4, self.point(3.5, 0.15)),
                info::Stroke::drag(1.6, 3.2, a, b),
            ],
        ))
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "Under these marble steps in Zadar lie 35 organ pipes. Each swell that reaches them pushes the air in their tubes up through them.",
            "The seven flights have five pipes each, tuned to a chord: G, then C with an A, in turn. What can a wave play wrong? Nothing.",
            "The rules are above.",
            "Touch the water to raise a swell, and drag along the steps. Nearer the steps, harder.",
        ]))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "Surogat",
            maker: "Dušan Vukotić",
            place: "Zagreb",
            year: 1961,
        })
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        use info::Exhibit;
        vec![
            Exhibit::look(
                "Surogat (Ersatz)",
                "Dušan Vukotić, Zagreb Film, 1961",
                "A tourist on a beach blows up the world. Flat painted cels, few drawings, the first Oscar for a cartoon made outside America.",
            )
            .see("Read about it at Zagreb Film", "https://zagrebfilm.hr/filmovi/surogat/"),
            Exhibit::sound(
                "The tuning of the Sea Organ",
                "Ivan Stamać, Zagreb, 2005",
                "Seven flights, two chords in turn, stopped flue pipes for their round tone. Here each pipe is modelled, on a 1961 optical track.",
            )
            .see("Read the paper", "https://www.croatia.org/crown/articles/9359/1/Nikola-Basic-author-of-the-Zadar-Sea-Organ.html"),
            Exhibit::real(
                "Morske orgulje",
                "Nikola Bašić, Zadar, 2005",
                "Polyethylene tubes under the steps run down into the sea. Water rising in them pushes air up into the pipes.",
            )
            .see(
                "Read about it at Public Space",
                "https://www.publicspace.org/works/-/project/d078-morske-orgulje",
            ),
            Exhibit::place(
                "The Riva, Zadar, Croatia",
                "At the tip of the old town's peninsula, facing Ugljan",
                "It is free and never closes. Sit on the steps; a passing ferry's wake plays it loudest.",
            )
            .see("Read about it", "https://en.wikipedia.org/wiki/Sea_organ"),
        ]
    }

    fn switches(&self) -> Vec<toy_kit::switches::Switch> {
        toy_kit::switches::Switch::all(&sea::RULES, &self.sea.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(o) = self.sea.on.get_mut(i) {
            *o = on;
        }
        self.ears.tuned.set(if self.sea.on[1] { 1.0 } else { 0.0 });
        self.fresh = true;
    }
}

toy_kit::ios_shell!(SeaOrgan);
