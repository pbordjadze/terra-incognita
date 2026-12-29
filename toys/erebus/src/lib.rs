//! Erebus (a working title): the fumarole fields high on Mount Erebus, Ross Island, Antarctica, under the
//! low midnight sun. The volcano's warm gas melts caves in the ice, and where it leaves through the snow
//! its steam freezes at once into hollow towers that grow a layer at a time until they fall (`sim.rs`).
//! Behind them the summit's lava lake breathes its plume and now and then bursts (`plume.rs`). A finger
//! held on the snow warms it: a vent opens there, or the nearest grows stronger, and a tower rises over
//! it. A tap on the sky bursts a bubble in the lake; a drag across it is the wind.
//!
//! It is shot as Bob Stenhouse shot *The Frog, the Dog and the Devil* (National Film Unit, Wellington,
//! 1986): each frame many exposures on one 35 mm frame, each piece of artwork its own pass through a
//! matte (`brush.rs`, `scenery.rs`, `figures.rs`), the passes' light summing on the negative, which is then
//! developed and printed (`camera.rs`, `develop.wgsl`). The sound is a Fairlight CMI's (`sound.rs`).

pub mod brush;
pub mod camera;
pub mod figures;
pub mod plume;
pub mod rng;
pub mod scenery;
pub mod sim;
pub mod sound;
mod words;

use brush::{Brush, Sheet};
use camera::{Camera, Print};
use rng::Rng;
use sim::{Event, World};
use toy_kit::{Ctx, Phase, PointerEvent, Synth, Toy};

/// Where it is: the summit of Mount Erebus (lon, lat).
pub const PLACE: (f64, f64) = (167.1533, -77.5297);

/// Drawings a second (each shot for two frames of 24), and frames.
const DRAWINGS: f64 = 12.0;
const FRAMES: f64 = 24.0;

/// A finger: where it came down and what it does.
struct Hold {
    id: u64,
    from: [f64; 2],
    at: f64,
    /// the vent it warms (on the snow, by its seed), or none (on the sky)
    vent: Option<u32>,
    moved: bool,
    last: [f64; 2],
    last_t: f64,
}

pub struct Erebus {
    world: World,
    camera: Camera,
    sound: sound::Sound,
    holds: Vec<Hold>,
    drawing: i64,
    drawn: Option<i64>,
    t: f64,
    size: [u32; 2],
    ppp: f64,
    still: bool,
}

impl Erebus {
    fn sheet(&self) -> Sheet {
        let (w, h) = (self.size[0] as f64, self.size[1] as f64);
        let s = (w / 16.0).min(h / 36.0);
        Sheet {
            s,
            origin: [w * 0.5, h * 0.64],
            size: [w, h],
            ppp: self.ppp,
        }
    }

    fn world_of(&self, e: &PointerEvent) -> [f64; 2] {
        self.sheet().world([e.x * self.ppp, e.y * self.ppp])
    }

    /// A world point in points (for the plans and the demo).
    fn pt(&self, p: [f64; 2]) -> [f64; 2] {
        let q = self.sheet().px(p);
        [q[0] / self.ppp, q[1] / self.ppp]
    }

    /// Composes one drawing: every pass exposed in turn onto the frame's negative.
    fn compose(&mut self, ctx: &mut Ctx, d: i64) {
        let sheet = self.sheet();
        let still = self.still;
        let t = self.t;
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.camera.begin();
        type Pass = fn(&mut Brush, &World, f64);
        let passes: [Pass; 10] = [
            |b, _, _| scenery::sky(b),
            |b, _, _| scenery::sun(b),
            |b, w, _| scenery::summit(b, &w.plume),
            |b, w, _| scenery::plume(b, &w.plume),
            |b, _, _| scenery::plateau(b),
            scenery::section,
            figures::caves,
            |b, w, _| figures::steam(b, w),
            |b, w, _| {
                figures::towers(b, w);
                figures::pieces(b, w);
            },
            |b, w, _| figures::diffusion(b, w),
        ];
        for (k, pass) in passes.iter().enumerate() {
            let shift = (d as u64).wrapping_mul(97).wrapping_add(k as u64 * 7919);
            let mut b = Brush::new(
                &mut self.camera.painter,
                sheet,
                shift,
                1000 + k as u64,
                still,
            );
            pass(&mut b, &self.world, t);
            self.camera.expose(&ctx.gpu, &mut enc);
        }
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn sounds(&mut self) {
        use sound::Hit;
        let span = sim::SPAN;
        for e in &self.world.events {
            match *e {
                Event::Layer { height, x, .. } => self.sound.hit(Hit::Ice {
                    step: (height / 0.66) as i32,
                    vel: 0.8,
                    pan: (x / span) as f32,
                }),
                // the snap as it breaks, then the boom and the cracking as it hits the snow
                Event::Fell { x, .. } => self.sound.hit(Hit::Crack {
                    vel: 0.7,
                    pan: (x / span) as f32,
                }),
                Event::Crash { height, x } => {
                    self.sound.hit(Hit::Crack {
                        vel: 1.0,
                        pan: (x / span) as f32,
                    });
                    self.sound.hit(Hit::Boom {
                        pitch: 1.6,
                        vel: (0.3 + height as f32 / 20.0).min(0.8),
                        pan: (x / span) as f32,
                    });
                }
                Event::Opened { x } => self.sound.hit(Hit::Ice {
                    step: 0,
                    vel: 0.6,
                    pan: (x / span) as f32,
                }),
                Event::Burst { size } => self.sound.hit(Hit::Boom {
                    pitch: (0.75 - 0.3 * size) as f32,
                    vel: (0.6 + 0.4 * size) as f32,
                    pan: 0.25,
                }),
            }
        }
        let gas: f64 = self.world.vents.iter().map(|v| v.flux).sum();
        self.sound.gas.set(gas as f32);
        self.sound.wind.set(self.world.wind as f32);
    }

    fn down(&mut self, ctx: &mut Ctx, e: &PointerEvent, w: [f64; 2]) {
        if self.holds.len() >= 10 || self.holds.iter().any(|h| h.id == e.id) {
            return;
        }
        let vent = (w[1] < scenery::HORIZON).then(|| {
            ctx.haptic();
            let i = self.world.warm(w[0]);
            self.world.vents[i].seed
        });
        self.holds.push(Hold {
            id: e.id,
            from: w,
            at: e.t,
            vent,
            moved: false,
            last: w,
            last_t: e.t,
        });
    }

    fn moved(&mut self, e: &PointerEvent, w: [f64; 2]) {
        let Some(h) = self.holds.iter_mut().find(|h| h.id == e.id) else {
            return;
        };
        if (w[0] - h.from[0]).abs() + (w[1] - h.from[1]).abs() > 0.4 {
            h.moved = true;
        }
        if h.vent.is_none() && h.moved {
            // the sky dragged: the wind follows the finger's speed across
            let dt = (e.t - h.last_t).max(1.0 / 120.0);
            let v = (w[0] - h.last[0]) / dt;
            if v.is_finite() {
                self.world.blow(v * 0.25);
            }
        }
        h.last = w;
        h.last_t = e.t;
    }

    fn up(&mut self, ctx: &mut Ctx, e: &PointerEvent) {
        let Some(k) = self.holds.iter().position(|h| h.id == e.id) else {
            return;
        };
        let h = self.holds.remove(k);
        match h.vent {
            Some(seed) => {
                if let Some(i) = self.world.find(seed) {
                    self.world.release(i);
                }
            }
            None if !h.moved && e.phase == Phase::Up && e.t - h.at < 0.6 => {
                let size = 0.5 + 0.5 * self.world.rng.unit();
                self.world.plume.burst(size, &mut self.world.rng);
                self.world.events.push(Event::Burst { size });
                ctx.haptic();
            }
            None => {}
        }
    }
}

impl Toy for Erebus {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let size = [ctx.width.max(1), ctx.height.max(1)];
        Ok(Erebus {
            world: World::new(7),
            camera: Camera::new(&ctx.gpu, size),
            sound: sound::Sound::default(),
            holds: Vec::with_capacity(10),
            drawing: 0,
            drawn: None,
            t: 0.0,
            size,
            ppp: ctx.ppp,
            still: ctx.reduce_motion,
        })
    }

    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.camera.ready()
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size = [ctx.width.max(1), ctx.height.max(1)];
        self.ppp = ctx.ppp;
        self.camera.resize(&ctx.gpu, self.size);
        self.drawn = None;
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.still = ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        let w = self.world_of(&e);
        if !(w[0].is_finite() && w[1].is_finite()) {
            return;
        }
        match e.phase {
            Phase::Down => self.down(ctx, &e, w),
            Phase::Move => self.moved(&e, w),
            Phase::Up | Phase::Cancel => self.up(ctx, &e),
        }
    }

    fn update(&mut self, _ctx: &mut Ctx, t: f64, dt: f64) {
        self.t = t;
        // a held finger keeps its vent pushed
        for h in &self.holds {
            if let Some(i) = h.vent.and_then(|s| self.world.find(s)) {
                self.world.vents[i].push = 1.0;
            }
        }
        self.world.step(dt);
        self.sounds();
        self.world.events.clear();
        let rate = if self.still { DRAWINGS / 2.0 } else { DRAWINGS };
        self.drawing = (t * rate).floor() as i64;
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        if self.drawn != Some(self.drawing) {
            let d = self.drawing;
            self.compose(ctx, d);
            self.drawn = Some(d);
        }
        let frame = (self.t * FRAMES).floor();
        let mut r = Rng::new(frame as u64 ^ 0xE4EB);
        let k = if self.still { 0.0 } else { 1.0 };
        let p = Print {
            size: [self.size[0] as f32, self.size[1] as f32],
            frame: (frame % 10_000.0) as f32,
            seed: (self.drawing.rem_euclid(997)) as f32 * 0.37,
            weave: [
                (r.signed() * 0.6 * self.ppp * k) as f32,
                (r.signed() * 0.8 * self.ppp * k) as f32,
            ],
            flicker: (1.0 + 0.03 * r.signed() * k) as f32,
            ppp: self.ppp as f32,
            still: if self.still { 1.0 } else { 0.0 },
            _pad: [0.0; 3],
        };
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.camera.print(&ctx.gpu, &mut enc, target, &p);
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn save(&self) -> Option<String> {
        Some(words::save(&self.world))
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        words::restore(&mut self.world, saved);
        self.holds.clear();
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        vec![
            ("snow".into(), self.pt(words::DEMO_AT)),
            (
                "summit".into(),
                self.pt([plume::CRATER[0], plume::CRATER[1] + 1.5]),
            ),
            ("sky-left".into(), self.pt([-5.0, 13.0])),
            ("sky-right".into(), self.pt([5.0, 13.0])),
        ]
    }

    fn demo(&self, _ctx: &Ctx) -> Option<toy_kit::info::Demo> {
        Some(words::demo(self.pt(words::DEMO_AT)))
    }

    fn rules(&self) -> Option<toy_kit::info::Rules> {
        Some(toy_kit::info::Rules::lines(&[
            "High on Mount Erebus, in Antarctica, the volcano's warm gas melts caves in the ice under the snow.",
            "What builds towers of ice on a volcano? Its steam, freezing as it meets the air, layer on layer, most 6 to 10 m tall, until they fall. Here months pass in seconds.",
            "The rules are above.",
            "Hold the snow to open a vent. Tap the sky and the lava lake bursts. Drag across it for wind.",
        ]))
    }

    fn style(&self) -> Option<toy_kit::info::Style> {
        Some(words::style())
    }

    fn museum(&self) -> Vec<toy_kit::info::Exhibit> {
        words::museum()
    }

    fn switches(&self) -> Vec<toy_kit::switches::Switch> {
        toy_kit::switches::Switch::all(&sim::RULES, &self.world.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(o) = self.world.on.get_mut(i) {
            *o = on;
        }
    }
}

toy_kit::ios_shell!(Erebus);
