//! Lençóis (a working title): one hollow between the white dunes of the Lençóis Maranhenses, Brazil, cut
//! through so you see its rain lagoon from the side, the sand it lies in and the clay under the sand. The
//! rains fill it and raise the water in the sand (`sim.rs`); water fleas hatch from resting eggs that waited
//! in the dry sand, bear young while the water lasts and lay eggs again as it falls; at the height of the
//! rains the river joins the lagoon and a shoal of small fish swims in; a traíra wakes from the mud
//! (`life.rs`). A year passes in eighty seconds. A finger held in the sky gathers a cloud that rains where
//! it is; a tap on the water startles what swims there.
//!
//! It is drawn as Anélio Latini Filho made Brazil's first animated feature, *Sinfonia Amazônica* (Rio de
//! Janeiro, 1947–53), almost alone in his family's house: drawings made in colour, a painted background
//! under inked and painted cels (`background.rs`, `cels.rs`, `brush.rs`), shot on black-and-white 35 mm
//! (`camera.wgsl`), the action timed to the music's beats, which he counted off records on a gramophone:
//! the eggs hatch on the beat. The sound is that music, a choro band on a worn 78 (`score.rs`, `sound.rs`).

pub mod background;
pub mod brush;
pub mod cels;
pub mod field;
pub mod life;
pub mod score;
pub mod sim;
pub mod soil;
pub mod sound;
pub mod stage;

use brush::Brush;
use life::Lagoon;
use sim::Weather;
use stage::{ground, Stage};
use toy_kit::backdrop::{Backdrop, BackdropParams};
use toy_kit::layer::Layer;
use toy_kit::paint::Painter;
use toy_kit::{info, Ctx, Phase, PointerEvent, Synth, Toy};

/// Where it is: the lagoons by Lagoa Azul and Lagoa Bonita, in the Lençóis Maranhenses National Park,
/// Maranhão, Brazil (lon, lat).
pub const PLACE: (f64, f64) = (-43.08, -2.50);

/// Drawings a second (on twos: each photographed for two frames of 24).
const DRAWINGS: f64 = 12.0;
const FRAMES: f64 = 24.0;

const CAMERA: &str = include_str!("camera.wgsl");

/// What a finger is doing.
#[derive(Clone, Copy, Debug)]
enum Hold {
    /// holding a cloud in the sky
    Cloud(u64),
    /// down on the water or the sand: a tap if it lifts soon
    Tap { id: u64, at: [f64; 2], t: f64 },
}

pub struct Lencois {
    weather: Weather,
    lagoon: Lagoon,
    score: score::Score,
    sound: sound::Sound,
    painter: Painter,
    /// the painted background, and how many of its parts are laid
    bg: Layer,
    bg_parts: usize,
    /// the dune field behind as this screen shows it (its rows and its pools' troughs)
    field: field::Field,
    sheet: Layer,
    camera: Backdrop,
    drawn: Option<i64>,
    drawing: i64,
    holds: Vec<Hold>,
    t: f64,
    size: [u32; 2],
    ppp: f64,
    still: bool,
}

impl Lencois {
    fn stage(&self) -> Stage {
        Stage::fit(self.size, self.ppp)
    }

    fn world_of(&self, e: &PointerEvent) -> [f64; 2] {
        self.stage().world([e.x * self.ppp, e.y * self.ppp])
    }

    fn pt(&self, w: [f64; 2]) -> [f64; 2] {
        let p = self.stage().px(w);
        [p[0] / self.ppp, p[1] / self.ppp]
    }

    /// Whether a finger at `w` is in the sky (gathers a cloud) rather than on the land or the water.
    fn in_sky(&self, w: [f64; 2]) -> bool {
        w[1] > ground(w[0]).max(self.weather.water_at(w[0])) + 0.8 && w[1] > 6.0
    }

    /// Lays the background parts not yet painted.
    fn paint_background(&mut self, ctx: &mut Ctx) {
        while self.bg_parts < background::PARTS {
            let st = self.stage();
            let mut b = Brush::new(&mut self.painter, st, 0xB4C6 + self.bg_parts as u64);
            background::paint(&mut b, self.bg_parts);
            let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
            let clear = (self.bg_parts == 0).then_some([0.9, 0.92, 0.94, 1.0]);
            self.painter
                .render(&ctx.gpu, &mut enc, &self.bg.view, self.bg.size, clear);
            ctx.gpu.queue.submit([enc.finish()]);
            self.bg_parts += 1;
        }
    }

    /// Draws drawing number `d`: the background, and the cels over it.
    fn draw_sheet(&mut self, ctx: &mut Ctx, d: i64) {
        self.paint_background(ctx);
        let st = self.stage();
        let seed = if self.still { 11 } else { d as u64 };
        let mut b = Brush::new(&mut self.painter, st, seed);
        let drawing = cels::Drawing {
            w: &self.weather,
            f: &self.field,
            l: &self.lagoon,
            t: d as f64 / DRAWINGS,
        };
        cels::draw(&mut b, &drawing);
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.bg.composite(&mut enc, &self.sheet.view);
        self.painter
            .render(&ctx.gpu, &mut enc, &self.sheet.view, self.sheet.size, None);
        ctx.gpu.queue.submit([enc.finish()]);
    }
}

impl Toy for Lencois {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let size = [ctx.width.max(1), ctx.height.max(1)];
        let sheet = Layer::new(&ctx.gpu, size);
        let bg = Layer::new(&ctx.gpu, size);
        let camera = Backdrop::textured(&ctx.gpu, "lencois camera", CAMERA, &sheet.view);
        let weather = Weather::new(1);
        let lagoon = Lagoon::new(2, &weather);
        Ok(Lencois {
            weather,
            lagoon,
            score: score::Score::default(),
            sound: sound::Sound::default(),
            painter: Painter::new(&ctx.gpu),
            bg,
            bg_parts: 0,
            field: field::Field::new(&Stage::fit(size, ctx.ppp)),
            sheet,
            camera,
            drawn: None,
            drawing: 0,
            holds: Vec::new(),
            t: 0.0,
            size,
            ppp: ctx.ppp,
            still: ctx.reduce_motion,
        })
    }

    // the camera's pipeline is made on a thread of its own; the background is painted by the GPU on the
    // first drawing (its shapes are few: a frame's work on a phone)
    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.camera.ready()
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size = [ctx.width.max(1), ctx.height.max(1)];
        self.ppp = ctx.ppp;
        self.sheet = Layer::new(&ctx.gpu, self.size);
        self.bg = Layer::new(&ctx.gpu, self.size);
        self.bg_parts = 0;
        self.field = field::Field::new(&self.stage());
        self.camera = Backdrop::textured(&ctx.gpu, "lencois camera", CAMERA, &self.sheet.view);
        self.drawn = None;
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.still = ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        let w = self.world_of(&e);
        match e.phase {
            Phase::Down => {
                if self.holds.len() >= 4 {
                    return;
                }
                if self.in_sky(w) {
                    self.weather.hold(e.id, w);
                    self.holds.push(Hold::Cloud(e.id));
                } else {
                    self.holds.push(Hold::Tap {
                        id: e.id,
                        at: w,
                        t: e.t,
                    });
                }
            }
            Phase::Move => {
                if self
                    .holds
                    .iter()
                    .any(|h| matches!(h, Hold::Cloud(i) if *i == e.id))
                {
                    self.weather.drag(e.id, w);
                }
            }
            Phase::Up | Phase::Cancel => {
                let Some(i) = self.holds.iter().position(|h| match h {
                    Hold::Cloud(i) => *i == e.id,
                    Hold::Tap { id, .. } => *id == e.id,
                }) else {
                    return;
                };
                match self.holds.swap_remove(i) {
                    Hold::Cloud(id) => self.weather.release(id),
                    Hold::Tap { at, t, .. } => {
                        if e.phase == Phase::Up && e.t - t < 0.6 {
                            self.tap(ctx, at);
                        }
                    }
                }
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
        self.weather.run(dt);
        let beat = self.score.tick(dt);
        self.lagoon.run(dt, &self.weather, beat);
        self.score
            .play(&self.sound, &self.weather, &mut self.lagoon);
        self.weather.events.clear();
        let rate = if self.still { DRAWINGS / 2.0 } else { DRAWINGS };
        let d = (t * rate).floor() as i64;
        if d != self.drawing || self.drawn.is_none() {
            self.drawing = d;
        }
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        if self.drawn != Some(self.drawing) {
            let d = self.drawing;
            self.draw_sheet(ctx, d);
            self.drawn = Some(d);
        }
        let e = (self.t * FRAMES).floor();
        let k = if self.still { 0.0 } else { 1.0 };
        let mut f = sim::Rng::new(e as u64 ^ 0xF11C);
        let flicker = 1.0 + 0.04 * f.signed() * k;
        let params = BackdropParams {
            time: self.t as f32,
            scale: 1.0,
            center: [0.0, 0.0],
            p: [
                0.0,
                0.0,
                0.0,
                (e % 100_000.0) as f32,
                (self.drawing.rem_euclid(997)) as f32,
                flicker as f32,
                self.ppp as f32,
                if self.still { 1.0 } else { 0.0 },
            ],
        };
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.camera
            .render(&ctx.gpu, &mut enc, target, [ctx.width, ctx.height], &params);
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn save(&self) -> Option<String> {
        Some(self.weather.save())
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        let v: Vec<f64> = saved
            .split_whitespace()
            .filter_map(|s| s.parse().ok())
            .collect();
        self.weather.restore(&v);
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let lvl = self.weather.level.max(0.6);
        vec![
            ("sky".to_string(), self.pt([0.2, 14.4])),
            ("sky-right".to_string(), self.pt([2.6, 14.8])),
            ("water".to_string(), self.pt([0.6, (lvl * 0.5).max(0.4)])),
            (
                "water-left".to_string(),
                self.pt([-1.4, (lvl * 0.6).max(1.0)]),
            ),
        ]
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let a = self.pt([-0.6, 14.4]);
        let c = self.pt([1.6, 14.6]);
        Some(info::Demo::new(
            "A dune lagoon. Hold the sky to rain.",
            vec![info::Stroke::drag(0.4, 3.2, a, c)],
        ))
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "The rains fill the hollows between the dunes of the Lençóis Maranhenses. Clay under the sand holds the water.",
            "What lives in a lagoon that is dry half the year? Eggs in the sand, waiting for water, for years if they must.",
            "A traíra sleeps out the dry months buried in the mud and wakes when the water comes back. At the height of the rains, the river brings small fish in.",
            "Hold the sky to rain. Tap the water. The rules are above.",
        ]))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "Sinfonia Amazônica",
            maker: "Anélio Latini Filho",
            place: "Rio de Janeiro",
            year: 1953,
        })
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        museum()
    }

    fn switches(&self) -> Vec<toy_kit::switches::Switch> {
        toy_kit::switches::Switch::all(&sim::RULES, &self.weather.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(o) = self.weather.on.get_mut(i) {
            *o = on;
        }
    }
}

impl Lencois {
    /// A tap on the water: a ring, and what swims near it startles; on the sand, a splash.
    fn tap(&mut self, ctx: &mut Ctx, at: [f64; 2]) {
        let wet = self.weather.in_water(at) || at[1] < self.weather.water_at(at[0]) + 0.4;
        if wet {
            let y = self.weather.water_at(at[0]);
            self.weather.ripples.push(sim::Ripple {
                x: at[0],
                y,
                age: 0.0,
                big: 1.6,
                on_water: true,
            });
            self.lagoon.startle(at);
            self.score.tapped(&self.sound, at[0], true);
            ctx.haptic();
        } else if at[1] < ground(at[0]) + 0.6 {
            self.score.tapped(&self.sound, at[0], false);
        }
    }
}

/// The wall labels.
pub fn museum() -> Vec<info::Exhibit> {
    use toy_kit::info::Exhibit;
    vec![
        Exhibit::look(
            "Sinfonia Amazônica",
            "Anélio Latini Filho, Rio de Janeiro, 1953",
            "Brazil's first animated feature, drawn almost alone in his family's house over nearly six years. The drawings were in colour; the film is black and white.",
        ).at(-43.17, -22.91)
        .see("Read about it", "https://en.wikipedia.org/wiki/Amazon_Symphony"),
        Exhibit::sound(
            "Jabuti",
            "Elio Latini; Altamiro Carrilho, flute; Rio de Janeiro, 1953",
            "The film's own choro, in two-four: flute, cavaquinho, guitar, tambourine. Latini timed his drawings to music on a gramophone. Here the band plays what happens.",
        ).at(-43.17, -22.91)
        .see(
            "Read Guerrini's paper",
            "https://scholarworks.iu.edu/dspace/items/0f123c9e-ba57-4132-97db-648ce6b20f05",
        ),
        Exhibit::real(
            "Cladocera of the Lençóis Maranhenses",
            "Kay Van Damme and Henri Dumont, 2010",
            "Mud they gathered from the dune pools still hatched water fleas when it was wetted twelve years later.",
        ).here()
        .see(
            "Read the paper",
            "https://www.scielo.br/j/bjb/a/H5cVJBCB9tcxksJ5kZX6whm/?lang=en",
        ),
        Exhibit::place(
            "Lençóis Maranhenses, Brazil",
            "A national park of white dunes and rain lagoons in Maranhão",
            "The lagoons are fullest around July. By December most are dry.",
        )
        .see(
            "Read about it",
            "https://en.wikipedia.org/wiki/Len%C3%A7%C3%B3is_Maranhenses_National_Park",
        ),
    ]
}

toy_kit::ios_shell!(Lencois);
