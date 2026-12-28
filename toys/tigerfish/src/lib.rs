//! Tigerfish (a working title): Schroda Dam in Mapungubwe National Park, Limpopo, where African tigerfish
//! leap out of the lake and take barn swallows skimming it to drink (O'Brien et al., 2014, the first time a
//! freshwater fish was filmed doing it). You are the fish. A tap is where you mean to meet a swallow: the fish
//! leaves its lie on the arc that tops out there, so the bird has to be led (`game.rs`). Before a touch the
//! fish hunts by itself; the first touch starts a round, which lasts until the sun is on the hills, its
//! catches tallied in ink in the sky's corner and the best ever in pencil under them; then the iris closes on
//! the fish and opens on a new sheet.
//!
//! It is drawn as South Africa's first cartoon, *The Artist's Dream* (African Film Productions,
//! Johannesburg, 1916), was made, as far as the period's practice says: drawings in pen and India ink on
//! paper, a whole new drawing for every frame, every line traced again by hand (`pen.rs`, `scene.rs`),
//! sixteen a second, photographed on a hand-cranked camera and printed on stock dyed amber
//! (`print.wgsl`). The sound is a concertina in the bioscope, playing a vastrap the hunt drives
//! (`sound.rs`).

pub mod game;
pub mod pen;
pub mod rng;
pub mod scene;
pub mod sound;

use game::{Event, Fish, Hunt, ROUND};
use pen::{Pen, Sheet};
use rng::Rng;
use scene::{Bird, Pose};
use sound::{Hit, Sound};
use toy_kit::backdrop::{Backdrop, BackdropParams};
use toy_kit::layer::Layer;
use toy_kit::paint::Painter;
use toy_kit::{info, Ctx, Haptic, Phase, PointerEvent, Synth, Toy};

/// Where it is: Schroda Dam, Mapungubwe National Park (lon, lat).
pub const PLACE: (f64, f64) = (29.27, -22.21);

/// Drawings a second, each photographed once (a hand-cranked camera at sixteen).
const DRAWINGS: f64 = 16.0;
/// The iris: closing, shut, opening (s).
const IRIS: [f64; 3] = [0.8, 0.25, 0.8];

#[derive(Clone, Copy, Debug, PartialEq)]
enum Mode {
    /// before a touch: the fish hunts by itself
    Attract,
    Play {
        start: f64,
    },
    Iris {
        start: f64,
    },
}

pub struct Tigerfish {
    hunt: Hunt,
    sound: Sound,
    painter: Painter,
    sheet: Layer,
    print: Backdrop,
    drawn: Option<i64>,
    drawing: i64,
    pose: Pose,
    mode: Mode,
    t: f64,
    size: [u32; 2],
    ppp: f64,
    still: bool,
    /// this round's catches (or the last round's, while the fish hunts alone), and the best ever
    score: u32,
    best: u32,
    burst: Option<([f64; 2], f64)>,
    /// the fish's own hunting: until its next try (s), and its aim's errors
    wait: f64,
    rng: Rng,
    /// a catch's bloom on the print
    bloom: f64,
}

const PRINT: &str = include_str!("print.wgsl");

impl Tigerfish {
    fn layout(&self) -> Sheet {
        let (w, h) = (self.size[0] as f64, self.size[1] as f64);
        let s = (w / 2.7).min(h / 3.2);
        Sheet {
            s,
            origin: [w * 0.5, h * 0.6],
            ppp: self.ppp,
            size: [w, h],
        }
    }

    fn world_of(&self, e: &PointerEvent) -> [f64; 2] {
        self.layout().world([e.x * self.ppp, e.y * self.ppp])
    }

    fn pt(&self, w: [f64; 2]) -> [f64; 2] {
        let q = self.layout().px(w);
        [q[0] / self.ppp, q[1] / self.ppp]
    }

    fn progress(&self) -> f64 {
        match self.mode {
            Mode::Play { start } => ((self.t - start) / ROUND).clamp(0.0, 1.0),
            _ => 0.0,
        }
    }

    fn pose_now(&self) -> Pose {
        let h = &self.hunt;
        let sun = match self.mode {
            Mode::Play { .. } => 1.0 - self.progress(),
            Mode::Iris { .. } => 0.0,
            Mode::Attract => 0.8,
        };
        let airborne = matches!(h.fish, Fish::Leap { .. });
        Pose {
            birds: h
                .swallows
                .iter()
                .map(|s| Bird {
                    p: s.p,
                    dir: s.heading(),
                    beat: s.beat,
                    climb: ((s.p[1] - s.last[1]) * 40.0).clamp(-1.0, 1.0),
                })
                .collect(),
            fish: h.p,
            angle: h.body_angle(),
            airborne,
            caught: matches!(h.fish, Fish::Leap { caught: true }),
            gape: if airborne && h.v[1] > 0.0 { 1.0 } else { 0.15 },
            drops: h.drops.clone(),
            ripples: h.ripples.clone(),
            score: self.score,
            best: self.best,
            sun,
            burst: self.burst.map(|(p, at)| (p, self.t - at)),
            streak: h.streak,
            speed: (h.v[0] * h.v[0] + h.v[1] * h.v[1]).sqrt(),
        }
    }

    fn draw_sheet(&mut self, ctx: &mut Ctx, d: i64) {
        let sheet = self.layout();
        let seed = if self.still { 7 } else { d as u64 };
        let mut pen = Pen::new(&mut self.painter, sheet, seed);
        scene::draw(&mut pen, &self.pose);
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.painter.render(
            &ctx.gpu,
            &mut enc,
            &self.sheet.view,
            self.sheet.size,
            Some([0.0, 0.0, 0.0, 0.0]),
        );
        ctx.gpu.queue.submit([enc.finish()]);
    }

    /// The fish hunting alone: it goes for what it can meet, not always well.
    fn hunt_alone(&mut self, dt: f64) {
        self.wait -= dt;
        if self.wait > 0.0 || !self.hunt.ready() {
            return;
        }
        match self.hunt.intercept() {
            Some(q) => {
                let miss = 0.28 * self.rng.signed();
                self.hunt.leap([q[0] + miss, q[1]], false);
                self.wait = 1.2 + 1.6 * self.rng.unit();
            }
            None => {
                if let Some(s) = self.hunt.swallows.first() {
                    let half = self.hunt.half * 0.8;
                    self.hunt.aim_x = (s.p[0] + s.pass.dir * 0.6).clamp(-half, half);
                }
            }
        }
    }

    fn take_events(&mut self, ctx: &mut Ctx) {
        let w = self.layout().half().max(0.5);
        let playing = matches!(self.mode, Mode::Play { .. });
        for i in 0..self.hunt.events.len() {
            match self.hunt.events[i] {
                Event::Leap { high, .. } => self.sound.hit(Hit::Leap {
                    high: (high as f32).clamp(0.0, 1.0),
                }),
                Event::Breach { x } => self.sound.hit(Hit::Splash {
                    big: 0.5,
                    pan: (x / w) as f32,
                }),
                Event::Catch { x, y, streak } => {
                    if playing {
                        self.score += 1 + u32::from(streak >= 3);
                    }
                    self.burst = Some(([x, y], self.t));
                    self.bloom = 1.0;
                    self.sound.hit(Hit::Catch {
                        streak: streak as f32,
                    });
                    ctx.feel(Haptic::Firm);
                }
                Event::Miss { x } => {
                    self.sound.hit(Hit::Miss);
                    self.sound.hit(Hit::Splash {
                        big: 1.0,
                        pan: (x / w) as f32,
                    });
                    if playing {
                        ctx.feel(Haptic::Soft);
                    }
                }
                Event::Home { x } => self.sound.hit(Hit::Splash {
                    big: 0.9,
                    pan: (x / w) as f32,
                }),
                Event::Sip { x } => self.sound.hit(Hit::Sip {
                    pan: (x / w) as f32,
                }),
                Event::Flare { x } => self.sound.hit(Hit::Flare {
                    pan: (x / w) as f32,
                }),
            }
        }
        self.hunt.events.clear();
    }

    fn run_mode(&mut self, ctx: &mut Ctx) {
        match self.mode {
            Mode::Play { start } => {
                if self.t - start >= ROUND && !matches!(self.hunt.fish, Fish::Leap { .. }) {
                    self.mode = Mode::Iris { start: self.t };
                    self.best = self.best.max(self.score);
                    self.sound.hit(Hit::Cadence);
                    ctx.feel(Haptic::Thud);
                }
            }
            Mode::Iris { start } => {
                let k = self.t - start;
                if k > IRIS[0] && self.hunt.hard > 0.0 {
                    // shut: a new sheet behind it
                    self.hunt.reset();
                    self.hunt.p = [0.0, -self.hunt.lie()];
                }
                if k > IRIS[0] + IRIS[1] + IRIS[2] {
                    self.mode = Mode::Attract;
                    self.wait = 1.5;
                }
            }
            Mode::Attract => {}
        }
    }

    /// The iris's radius now (px), wide open when there is none.
    fn iris(&self) -> f64 {
        let open = (self.size[0] as f64).hypot(self.size[1] as f64);
        match self.mode {
            Mode::Iris { start } => {
                let k = self.t - start;
                let u = if k < IRIS[0] {
                    1.0 - k / IRIS[0]
                } else if k < IRIS[0] + IRIS[1] {
                    0.0
                } else {
                    ((k - IRIS[0] - IRIS[1]) / IRIS[2]).min(1.0)
                };
                open * u * u
            }
            _ => open,
        }
    }
}

impl Toy for Tigerfish {
    // (its print's pipeline is made on a thread of its own: toy_kit::backdrop)
    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.print.ready()
    }

    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let size = [ctx.width.max(1), ctx.height.max(1)];
        let sheet = Layer::new(&ctx.gpu, size);
        let print = Backdrop::textured(&ctx.gpu, "tigerfish print", PRINT, &sheet.view);
        let mut me = Tigerfish {
            hunt: Hunt::new(5),
            sound: Sound::default(),
            painter: Painter::new(&ctx.gpu),
            sheet,
            print,
            drawn: None,
            drawing: 0,
            pose: Pose::default(),
            mode: Mode::Attract,
            t: 0.0,
            size,
            ppp: ctx.ppp,
            still: ctx.reduce_motion,
            score: 0,
            best: 0,
            burst: None,
            wait: 0.8,
            rng: Rng::new(11),
            bloom: 0.0,
        };
        me.hunt.half = me.layout().inner();
        me.pose = me.pose_now();
        Ok(me)
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size = [ctx.width.max(1), ctx.height.max(1)];
        self.ppp = ctx.ppp;
        self.sheet = Layer::new(&ctx.gpu, self.size);
        self.print = Backdrop::textured(&ctx.gpu, "tigerfish print", PRINT, &self.sheet.view);
        self.hunt.half = self.layout().inner();
        self.drawn = None;
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.still = ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        if e.phase != Phase::Down {
            return;
        }
        let w = self.world_of(&e);
        match self.mode {
            Mode::Iris { .. } => return,
            Mode::Attract => {
                self.mode = Mode::Play { start: self.t };
                self.score = 0;
                self.hunt.streak = 0;
                self.sound.hit(Hit::Start);
            }
            Mode::Play { .. } => {}
        }
        if self.hunt.leap(w, true) {
            ctx.feel(Haptic::Tick);
        }
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        self.t = t;
        self.hunt.hard = match self.mode {
            Mode::Play { .. } => self.progress(),
            _ => 0.0,
        };
        if self.mode == Mode::Attract {
            self.hunt_alone(dt);
        }
        self.hunt.run(dt);
        self.take_events(ctx);
        self.run_mode(ctx);
        self.bloom = (self.bloom - dt * 4.0).max(0.0);
        let (bpm, level) = match self.mode {
            Mode::Play { .. } => (104.0 + 56.0 * self.progress() as f32, 0.85),
            Mode::Iris { .. } => (100.0, 0.0),
            Mode::Attract => (96.0, 0.5),
        };
        let lift = if self.hunt.streak >= 3 { 1.0 } else { 0.0 };
        self.sound.tempo(bpm, level, lift);
        let rate = if self.still { DRAWINGS / 2.0 } else { DRAWINGS };
        let d = (t * rate).floor() as i64;
        if d != self.drawing || self.drawn.is_none() {
            self.drawing = d;
            self.pose = self.pose_now();
        }
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        if self.drawn != Some(self.drawing) {
            let d = self.drawing;
            self.draw_sheet(ctx, d);
            self.drawn = Some(d);
        }
        let mut r = Rng::new(self.drawing as u64 ^ 0xA11CE);
        let k = if self.still { 0.0 } else { 1.0 };
        let reg = [
            r.signed() * 1.2 * self.ppp * k,
            r.signed() * 0.9 * self.ppp * k,
        ];
        let turn = r.signed() * 0.001 * k;
        // a hand-cranked camera: each exposure a little different
        let flicker = 1.0 + 0.045 * r.signed() * k;
        let fish = self.layout().px(self.hunt.p);
        let params = BackdropParams {
            time: self.bloom as f32,
            scale: self.iris() as f32,
            center: [fish[0] as f32, fish[1] as f32],
            p: [
                reg[0] as f32,
                reg[1] as f32,
                turn as f32,
                (self.drawing.rem_euclid(100_000)) as f32,
                (self.drawing.rem_euclid(997)) as f32 * 0.37,
                flicker as f32,
                self.ppp as f32,
                if self.still { 1.0 } else { 0.0 },
            ],
        };
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.print
            .render(&ctx.gpu, &mut enc, target, [ctx.width, ctx.height], &params);
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn save(&self) -> Option<String> {
        Some(format!("{}", self.best))
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        if let Ok(b) = saved.trim().parse::<u32>() {
            self.best = b.min(200);
        }
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let mut out = vec![
            ("sky".to_string(), self.pt([0.0, 0.6])),
            ("left".to_string(), self.pt([-1.0, 0.4])),
            ("right".to_string(), self.pt([1.0, 0.4])),
            ("high".to_string(), self.pt([0.0, 2.2])),
        ];
        // where the fish would meet each swallow now, if it leapt (the plans' scripted good taps)
        let drink = self.hunt.on[game::DRINK];
        let lead = self.hunt.intercept().or_else(|| {
            let s = self.hunt.swallows.first()?;
            Some(s.ahead(0.5, drink))
        });
        out.push(("lead".to_string(), self.pt(lead.unwrap_or([0.0, 0.6]))));
        // and somewhere no swallow will be: a sure miss
        let edge = self.hunt.half * 0.8;
        let wide = (0..=8)
            .map(|k| -edge + 2.0 * edge * k as f64 / 8.0)
            .max_by(|&a, &b| {
                let far = |x: f64| {
                    self.hunt
                        .swallows
                        .iter()
                        .map(|s| (s.ahead(0.45, drink)[0] - x).abs())
                        .fold(9.0, f64::min)
                };
                far(a).total_cmp(&far(b))
            })
            .unwrap_or(0.0);
        out.push(("wide".to_string(), self.pt([wide, 0.5])));
        out
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let a = self.pt([0.6, 0.45]);
        let b = self.pt([-0.7, 0.35]);
        Some(info::Demo::new(
            "Tigerfish and swallows. Tap where the bird will be.",
            vec![info::Stroke::tap(0.5, a), info::Stroke::tap(2.0, b)],
        ))
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "At Schroda Dam in Limpopo, swallows skim the lake to drink, and tigerfish leap out and take them in flight.",
            "Struck from deep water, about one try in three works: the bird never sees the fish. From a chase at the surface, one in seven.",
            "The rules are above.",
            "Tap where a swallow will be: the fish leaps to meet that spot. A round lasts until the sun is on the hills.",
        ]))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "The Artist's Dream",
            maker: "African Film Productions",
            place: "Johannesburg",
            year: 1916,
        })
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        use toy_kit::info::Exhibit;
        vec![
            Exhibit::look(
                "The Artist's Dream",
                "African Film Productions, Johannesburg, 1916",
                "South Africa's first cartoon: a cartoonist's drawings come to life. It seems lost. Here, pen and ink, a new drawing every frame.",
            )
            .see(
                "Read about the studio",
                "https://en.wikipedia.org/wiki/Killarney_Film_Studios",
            ),
            Exhibit::sound(
                "Boeremusiek",
                "South Africa's dance bands",
                "The concertina leads most of its bands. Here one plays a vastrap of its own in the bioscope, quicker as the sun sets.",
            )
            .see("Read about it", "https://en.wikipedia.org/wiki/Boeremusiek"),
            Exhibit::real(
                "Tigerfish predating on barn swallows in flight",
                "O'Brien, Jacobs, Evans and Smit, Journal of Fish Biology, 2014",
                "Found while radio-tracking the fish. About twenty leaps a day, and some 300 swallows taken in fifteen days.",
            )
            .see(
                "Read about the study",
                "https://phys.org/news/2014-01-capture-video-freshwater-fish-birds.html",
            ),
            Exhibit::place(
                "Schroda Dam, Mapungubwe National Park",
                "Limpopo, South Africa, by Botswana and Zimbabwe",
                "The swallows come for the southern summer. Watch the water where they drink, not the sky.",
            )
            .see(
                "Read about the park",
                "https://en.wikipedia.org/wiki/Mapungubwe_National_Park",
            ),
        ]
    }

    fn switches(&self) -> Vec<toy_kit::switches::Switch> {
        toy_kit::switches::Switch::all(&game::RULES, &self.hunt.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(o) = self.hunt.on.get_mut(i) {
            *o = on;
        }
    }
}

toy_kit::ios_shell!(Tigerfish);
