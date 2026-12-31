//! The Home of the Blizzard (a working title): Cape Denison, Commonwealth Bay, East Antarctica, where
//! Mawson's expedition wintered in 1912 and 1913 and measured the strongest steady wind known at sea level.
//! Air chilled on the ice sheet is heavier than the air around it and pours down the slope to the sea, a
//! katabatic wind, squeezed onto the cape by the bay's ice (`wind.rs`); it lifts the snow into drift
//! (`drift.rs`); two men hauling a sledge lean into it to stand (`men.rs`). It blows steadily, and now
//! and then stops dead and starts again. A finger is a dam: hold, and the cold air piles up behind it while
//! the slope below goes still; let go, and it pours down.
//!
//! It is drawn as Harry Julius made his *Cartoons of the Moment* for the Australasian Gazette newsreel
//! (Sydney, 1915–16), Australia's first cinema cartoons: the setting in chalk on a blackboard (`chalk.rs`,
//! `scene.rs`), drawn once; jointed figures cut from card moved over it between exposures (`cards.rs`,
//! `men.rs`, `sea.rs`); and the drift in cotton wool, as he did smoke. The rostrum camera shoots it a frame
//! at a time and the print is projected at silent speed (`camera.wgsl`). The sound is the picture house's
//! (`sound.rs`).

pub mod cards;
pub mod chalk;
pub mod drift;
pub mod men;
pub mod scene;
pub mod sea;
pub mod sound;
pub mod wind;

use chalk::{Board, Chalk};
use toy_kit::backdrop::{Backdrop, BackdropParams};
use toy_kit::layer::Layer;
use toy_kit::paint::Painter;
use toy_kit::{info, Ctx, Phase, PointerEvent, Synth, Toy};

/// Where it is: Mawson's Huts, Cape Denison (lon, lat).
pub const PLACE: (f64, f64) = (142.6589, -67.0086);

/// Exposures a second: silent speed, every one moved.
const EXPOSURES: f64 = 16.0;

const CAMERA: &str = include_str!("camera.wgsl");

/// A finger on the board: its id and when it came down.
struct Hold {
    id: u64,
    at: f64,
}

/// The steps of a 30th of a second run before it opens (`warm`).
const WARM_STEPS: usize = 120;

pub struct Denison {
    /// how many of the opening's `WARM_STEPS` have run
    warmed: usize,
    wind: wind::Wind,
    drift: drift::Drift,
    men: men::Men,
    sea: sea::Sea,
    sound: sound::Sound,
    painter: Painter,
    /// the chalk drawing (drawn once a size) and the exposure on the rostrum
    chalk: Layer,
    frame: Layer,
    camera: Backdrop,
    chalked: bool,
    exposure: i64,
    shot: Option<i64>,
    hold: Option<Hold>,
    t: f64,
    size: [u32; 2],
    ppp: f64,
    still: bool,
}

impl Denison {
    fn board(&self) -> Board {
        Board::new(self.size, self.ppp)
    }

    fn world_of(&self, e: &PointerEvent) -> [f64; 2] {
        self.board().world([e.x * self.ppp, e.y * self.ppp])
    }

    /// A world point in points (for the plans and the demo).
    fn pt(&self, p: [f64; 2]) -> [f64; 2] {
        let q = self.board().px(p);
        [q[0] / self.ppp, q[1] / self.ppp]
    }

    fn wind_on_mast(&self) -> f64 {
        drift::wind_at(&self.wind, scene::MAST_TOP)
    }

    /// Lays one exposure: the chalk, then the cards, then the cotton.
    fn expose(&mut self, ctx: &mut Ctx) {
        let board = self.board();
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        if !self.chalked {
            let mut c = Chalk::new(&mut self.painter, board, 1912);
            scene::draw_board(&mut c);
            self.painter.render(
                &ctx.gpu,
                &mut enc,
                &self.chalk.view,
                self.size,
                Some([0.0; 4]),
            );
            self.chalked = true;
        }
        self.frame.clear(&mut enc);
        self.chalk.composite(&mut enc, &self.frame.view);
        {
            let wind = &self.wind;
            let u = |p: [f64; 2]| drift::wind_at(wind, p);
            let mut c = Chalk::new(&mut self.painter, board, self.exposure as u64);
            self.sea.draw_bay(&mut c, u);
        }
        {
            let mut cards = cards::Cards {
                painter: &mut self.painter,
                board,
            };
            self.sea.draw_cups(&mut cards);
            self.men.draw(&mut cards);
        }
        self.drift.draw(&mut self.painter, &board);
        self.painter
            .render(&ctx.gpu, &mut enc, &self.frame.view, self.size, None);
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn step(&mut self, dt: f64) {
        self.wind.run(dt);
        for e in self.wind.events.drain(..) {
            self.sound.hit(match e {
                wind::Event::Calm => sound::Hit::Calm,
                wind::Event::Return => sound::Hit::Return,
                wind::Event::Surge(k) => sound::Hit::Surge(k as f32),
            });
        }
        let half = self.board().half();
        self.drift.run(&self.wind, half, dt);
        let wind = &self.wind;
        self.men.run(|p| drift::wind_at(wind, p), dt);
        for e in self.men.events.drain(..) {
            self.sound.hit(match e {
                men::Event::Fell(at) => {
                    self.drift.puff(at);
                    sound::Hit::Fell((at[0] / 5.0).clamp(-1.0, 1.0) as f32)
                }
                men::Event::Blown => sound::Hit::Blown,
            });
        }
        self.sea
            .run(|p| drift::wind_at(wind, p), self.wind_on_mast(), dt);
        self.sound
            .set(self.wind_on_mast(), self.wind.dam.map(|d| d.held));
    }
}

impl Toy for Denison {
    // it opens in full blow: the drift already running down the slope, four seconds run a second at a time
    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        if self.warmed < WARM_STEPS {
            for _ in 0..30.min(WARM_STEPS - self.warmed) {
                self.step(1.0 / 30.0);
            }
            self.warmed += 30.min(WARM_STEPS - self.warmed);
            if self.warmed == WARM_STEPS {
                self.wind.events.clear();
                self.men.events.clear();
                // (what the warm-up sent the hall is not heard)
                self.sound.hush();
            }
        }
        self.camera.ready() && self.warmed == WARM_STEPS
    }

    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let size = [ctx.width.max(1), ctx.height.max(1)];
        let chalk = Layer::new(&ctx.gpu, size);
        let frame = Layer::new(&ctx.gpu, size);
        let camera = Backdrop::textured(&ctx.gpu, "denison camera", CAMERA, &frame.view);
        let d = Denison {
            wind: wind::Wind::new(),
            drift: drift::Drift::default(),
            men: men::Men::default(),
            sea: sea::Sea::default(),
            sound: sound::Sound::default(),
            painter: Painter::new(&ctx.gpu),
            chalk,
            frame,
            camera,
            chalked: false,
            exposure: 0,
            shot: None,
            hold: None,
            t: 0.0,
            size,
            ppp: ctx.ppp,
            still: ctx.reduce_motion,
            warmed: 0,
        };
        Ok(d)
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size = [ctx.width.max(1), ctx.height.max(1)];
        self.ppp = ctx.ppp;
        self.chalk = Layer::new(&ctx.gpu, self.size);
        self.frame = Layer::new(&ctx.gpu, self.size);
        self.camera = Backdrop::textured(&ctx.gpu, "denison camera", CAMERA, &self.frame.view);
        self.chalked = false;
        self.shot = None;
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.still = ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        let w = self.world_of(&e);
        let s = scene::along(w);
        match e.phase {
            Phase::Down => {
                if self.hold.is_none() {
                    self.hold = Some(Hold { id: e.id, at: e.t });
                    self.wind.hold(s, scene::across(w));
                    ctx.haptic();
                }
            }
            Phase::Move => {
                if self.hold.as_ref().is_some_and(|h| h.id == e.id) {
                    self.wind.move_dam(s, scene::across(w));
                }
            }
            Phase::Up | Phase::Cancel => {
                if self.hold.as_ref().is_some_and(|h| h.id == e.id) {
                    let held = e.t - self.hold.as_ref().map_or(e.t, |h| h.at);
                    self.hold = None;
                    self.wind.release();
                    if held > 0.4 {
                        ctx.haptic();
                    } else {
                        self.drift.gust(w);
                    }
                }
            }
        }
    }

    fn update(&mut self, _ctx: &mut Ctx, t: f64, dt: f64) {
        self.t = t;
        let dt = if dt.is_finite() {
            dt.clamp(0.0, 0.1)
        } else {
            0.0
        };
        self.step(dt);
        let rate = if self.still {
            EXPOSURES / 2.0
        } else {
            EXPOSURES
        };
        self.exposure = (t * rate).floor() as i64;
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        if self.shot != Some(self.exposure) {
            self.expose(ctx);
            self.shot = Some(self.exposure);
        }
        let e = self.exposure.rem_euclid(100_000) as f32;
        let k = if self.still { 0.0 } else { 1.0 };
        // a hand-cranked camera: each exposure a little over or under, and a slow pumping
        let h = ((e * 12.9898).sin() * 43758.547).fract();
        let flicker = 1.0 + k * (0.05 * (h - 0.5) + 0.02 * (self.t as f32 * 1.3).sin());
        let params = BackdropParams {
            time: self.t as f32,
            scale: 1.0,
            center: [0.0, 0.0],
            p: [
                0.0,
                0.0,
                0.0,
                e,
                0.0,
                flicker,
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
        Some(self.wind.save())
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        self.wind.restore(saved.trim());
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        vec![
            ("plateau".into(), self.pt([-2.6, 4.2])),
            ("slope".into(), self.pt([-1.0, 1.6])),
            ("hut".into(), self.pt([0.6, -2.4])),
            ("men".into(), self.pt(self.men.m[1].feet())),
            ("bay".into(), self.pt([0.5, -7.0])),
        ]
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let at = self.pt([-2.6, 4.2]);
        Some(info::Demo::new(
            "Wind pours off the ice. Hold, then let go.",
            vec![info::Stroke::hold(0.5, 2.2, at)],
        ))
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "Air chilled on the ice sheet is heavier than the air around it, so it slides downhill.",
            "At Cape Denison it blows down to the sea, day after day.",
            "Hold to dam it. Let go and it pours down. The rules are above.",
        ]))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "Cartoons of the Moment",
            maker: "Harry Julius",
            place: "Sydney",
            year: 1915,
        })
    }

    fn museum(&self) -> Vec<toy_kit::info::Exhibit> {
        museum()
    }

    fn switches(&self) -> Vec<toy_kit::switches::Switch> {
        toy_kit::switches::Switch::all(&wind::RULES, &self.wind.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(o) = self.wind.on.get_mut(i) {
            *o = on;
        }
    }
}

toy_kit::ios_shell!(Denison);

/// The museum card's labels (`Toy::museum`), for Terra's wings too.
pub fn museum() -> Vec<toy_kit::info::Exhibit> {
    use info::Exhibit;
    vec![
        Exhibit::look(
            "Cartoons of the Moment",
            "Harry Julius, Australasian Gazette, Sydney, 1915–16",
            "Australia's first cinema cartoons: chalk on a blackboard and figures cut from card, shot a frame at a time; cotton wool for smoke.",
        ).at(151.21, -33.87)
        .see(
            "Read about it at ACMI",
            "https://www.acmi.net.au/works/118318--collected-cartoons-of-the-moment-by-harry-julius-nfsa-compilation/",
        ),
        Exhibit::sound(
            "A wind machine",
            "Theatre effects, England, about 1900",
            "A slatted wooden drum turned by hand against stretched canvas. Turn it faster and the wind rises.",
        ).at(-0.13, 51.51)
        .see(
            "See one at the V&A",
            "https://collections.vam.ac.uk/item/O74193/sound-machine",
        ),
        Exhibit::real(
            "The katabatic winds of Cape Denison and Port Martin",
            "Thomas R. Parish, Polar Record, 1981",
            "Mawson's records read again: a mean of 19.3 metres a second, beyond any surface wind measured before.",
        ).here()
        .see(
            "Read the paper",
            "https://www.cambridge.org/core/journals/polar-record/article/katabatic-winds-of-cape-denison-and-port-martin/C1555111AB29A7987ED757DBC1DEC78A",
        ),
        Exhibit::place(
            "Mawson's Huts, Cape Denison",
            "Commonwealth Bay, East Antarctica",
            "The expedition's huts still stand in the cape's westernmost valley, by Boat Harbour, in a wind always from the south.",
        )
        .see(
            "Read about the cape",
            "https://mawsonshuts.antarctica.gov.au/national-heritage/the-physical-remains/cape-denison-landscape/",
        ),
    ]
}
