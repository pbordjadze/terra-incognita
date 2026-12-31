//! Beigoma (a working title): the cast-iron spinning tops of Tokyo's back streets, cast at Kawaguchi's
//! foundries. Two players face each other across a phone laid flat (four round an iPad), each winds a cord
//! round their top by circling a finger and flicks it onto the canvas sagging over a bucket; the tops slide
//! down into the bowl and fight, and the last one spinning wins the round; played for keeps, the winner
//! takes the loser's top. Alone, the toy throws for the other side, at three strengths (tap its hand to
//! change it). Drawn as Jun'ichi Kōuchi animated *Namakura Gatana* (1917): ink-drawn paper cut-outs moved
//! on a drawn background under a camera, a frame at a time at 16 a second, the print tinted (`cut.rs`,
//! `camera.rs`, `scene.rs`, `figures.rs`); heard with the children's call and a jinta band (`sound.rs`).
//!
//! The game itself is pure (`game.rs`, `physics.rs`), the toy's thrower thinks in slices (`ai.rs`), and the
//! table runs the match round the seats (`table.rs`, `hands.rs`).

pub mod ai;
pub mod band;
pub mod camera;
pub mod cut;
pub mod figures;
pub mod game;
pub mod hands;
pub mod invite;
pub mod keep;
pub mod physics;
pub mod save;
pub mod scene;
pub mod sound;
pub mod table;

use camera::Camera;
use cut::Stand;
use physics::{Event, State};
use scene::{Shot, Spark};
use sound::{Hit, Hum};
use table::{Cue, Table};
use toy_kit::chrome::Haptic;
use toy_kit::info::{Demo, Rules, Stroke, Style};
use toy_kit::switches::Switch;
use toy_kit::{Ctx, PointerEvent, Synth, Toy};

/// The beigoma museum, Kawaguchi City Local History Museum, Hatogaya (lon, lat; OpenStreetMap's).
pub const PLACE: (f64, f64) = (139.7405, 35.8336);

/// The museum card (`Toy::museum`), for the wings' globes in Terra.
pub fn museum() -> Vec<toy_kit::info::Exhibit> {
    use toy_kit::info::Exhibit;
    vec![
        Exhibit::look(
            "Namakura Gatana",
            "Jun'ichi Kōuchi, Kobayashi Shōkai, Tokyo, 1917",
            "Figures inked on paper, cut out and moved on a drawn street, a frame at a time, sixteen to the second.",
        )
        .see(
            "Watch it at the National Film Archive of Japan",
            "https://animation.filmarchives.jp/en/works/view/100183",
        )
        // Tokyo, where Kobayashi Shōkai made the film
        .at(139.77, 35.68),
        Exhibit::sound(
            "The jinta",
            "Tokyo's street bands, Meiji and Taishō",
            "A cornet, a clarinet and drums played waltzes outside the cinemas to draw a crowd. The call before a throw is the children's own.",
        )
        .see("Read about the jinta", "https://ja.wikipedia.org/wiki/%E3%82%B8%E3%83%B3%E3%82%BF")
        // Tokyo, whose street bands played outside the cinemas
        .at(139.77, 35.68),
        Exhibit::real(
            "Beigoma",
            "As the Japan Foundation teaches it",
            "Wind the cord, crouch by the toko and throw together on the call. The top still spinning at the end wins.",
        )
        .see(
            "Read the lesson",
            "https://www.erin.jpf.go.jp/materials/let-us-try/download/erin_lesson18_let-us-try_explanation.pdf",
        )
        // the Japan Foundation, Yotsuya, Tokyo
        .at(139.73, 35.69),
        Exhibit::place(
            "The beigoma museum, Kawaguchi",
            "Local History Museum, Hatogaya; closed Mondays",
            "About 800 tops from the Edo period to now, in the city whose foundries cast them.",
        )
        .see(
            "Read about it from Saitama Prefecture",
            "https://www.pref.saitama.lg.jp/a0314/sainokuni/sainokuni-kensei-202604p12.html",
        ),
    ]
}
/// The table's seed: the opening chosen (`--example opening`) so a top is knocked over the rim in the first
/// seconds the toy is seen, and every few seconds after.
pub const SEED: u64 = 0x1917_06fc;

/// The rules a reader can turn off.
pub const RULES: [&str; 3] = ["The canvas sags", "Friction", "Play for keeps"];

pub struct Beigoma {
    table: Table,
    camera: Camera,
    stand: Stand,
    sound: Sound,
    sparks: Vec<Spark>,
    hits: Vec<Hit>,
    ppp: f64,
    steady: bool,
    t: f64,
}

use sound::Sound;

impl Beigoma {
    fn size(ctx: &Ctx) -> [f64; 2] {
        let k = ctx.ppp.max(0.1);
        [ctx.width as f64 / k, ctx.height as f64 / k]
    }

    fn pan(&self, p: [f64; 2]) -> f32 {
        let q = self.table.to_screen(p);
        (((q[0] - self.table.centre[0]) / self.table.rim.max(1.0)) as f32).clamp(-1.0, 1.0)
    }

    fn hand_pan(&self, s: usize) -> f32 {
        let Some(p) = self.table.places.get(s) else {
            return 0.0;
        };
        (((p.hand[0] - self.table.centre[0]) / self.table.rim.max(1.0)) as f32).clamp(-1.0, 1.0)
    }

    /// The table's cues as sounds, sparks and what a finger feels.
    fn heard(&mut self, ctx: &mut Ctx) {
        let cues = std::mem::take(&mut self.table.cues);
        let mut felt: Option<Haptic> = None;
        let mut feel = |h: Haptic| {
            if felt.is_none_or(|f| (h as u8) > (f as u8)) {
                felt = Some(h);
            }
        };
        for c in &cues {
            let hit = match *c {
                Cue::Canvas(e) => self.canvas_hit(e, &mut feel),
                Cue::Beat(b) => {
                    if b == 3 {
                        self.hits.push(Hit::Band(false));
                    }
                    feel(Haptic::Tick);
                    Some(Hit::Call(b))
                }
                Cue::Go => {
                    self.hits.push(Hit::Band(true));
                    Some(Hit::Call(0))
                }
                Cue::Thrown(s) => Some(Hit::Thrown {
                    pan: self.hand_pan(s),
                }),
                Cue::Wrap(s) => Some(Hit::Wrap {
                    pan: self.hand_pan(s),
                }),
                Cue::Level(_) => {
                    feel(Haptic::Tick);
                    Some(Hit::Level)
                }
                Cue::Point(_) => Some(Hit::Point),
                Cue::Won(_) => {
                    feel(Haptic::Thud);
                    Some(Hit::Won)
                }
            };
            if let Some(h) = hit {
                if self.hits.len() < 32 {
                    self.hits.push(h);
                }
            }
        }
        self.table.cues = cues;
        self.table.cues.clear();
        // (the phone is felt only once someone has sat down: the tops fighting by themselves don't buzz it)
        let someone = self.table.hands.iter().any(|h| h.human);
        if let Some(h) = felt.filter(|_| someone) {
            ctx.feel(h);
        }
    }

    fn canvas_hit(&mut self, e: Event, feel: &mut impl FnMut(Haptic)) -> Option<Hit> {
        let tops = &self.table.round.canvas.tops;
        let poses: [[f64; 2]; physics::MOST] =
            std::array::from_fn(|i| tops.get(i).map_or([0.0; 2], |t| t.pos));
        let at = |i: usize| poses.get(i).copied().unwrap_or([0.0; 2]);
        Some(match e {
            Event::Landed { i, speed } => {
                feel(Haptic::Soft);
                Hit::Land {
                    speed: speed as f32,
                    pan: self.pan(at(i)),
                }
            }
            Event::Missed { i } => {
                feel(Haptic::Tick);
                Hit::Ground {
                    pan: self.pan(at(i)),
                    hard: 0.5,
                }
            }
            // over the rope: the sheet's snap as it goes, then the iron on the stones as it comes down
            Event::Over { i } => {
                feel(Haptic::Firm);
                Hit::Land {
                    speed: 0.9,
                    pan: self.pan(at(i)),
                }
            }
            Event::Down { i, speed } => {
                feel(Haptic::Thud);
                self.spark(at(i), 1.0, true, None);
                Hit::Ground {
                    pan: self.pan(at(i)),
                    hard: (0.6 + speed as f32).min(1.0),
                }
            }
            Event::Fell { i } => Hit::Fell {
                pan: self.pan(at(i)),
            },
            Event::Clash {
                i,
                j,
                at,
                blow,
                grind,
                pair,
            } => {
                if blow > 4.0e-4 || grind > 3.0e-4 {
                    let strength = ((blow + grind) * 160.0) as f32;
                    self.spark(at, strength, false, Some(([i, j], pair)));
                }
                if blow > 1.5e-3 {
                    feel(Haptic::Firm);
                }
                Hit::Clash {
                    blow: blow as f32,
                    grind: grind as f32,
                    pan: self.pan(at),
                }
            }
        })
    }

    /// A clash's sparks (and, struck hard, the cut-paper burst under them), or the dust where a top came
    /// down on the stones.
    fn spark(
        &mut self,
        at: [f64; 2],
        strength: f32,
        dust: bool,
        pair: Option<([usize; 2], [[f64; 2]; 2])>,
    ) {
        // (struck again within a drawing, the same burst stands)
        let now = self.table.clock;
        if let Some(last) = self.sparks.last_mut() {
            let near = (last.at[0] - at[0]).hypot(last.at[1] - at[1]) < 0.02;
            if near && now - last.t < 0.06 && last.dust == dust {
                if strength > last.strength {
                    last.strength = strength;
                    last.pair = pair.or(last.pair);
                }
                return;
            }
        }
        if self.sparks.len() >= 24 {
            self.sparks.remove(0);
        }
        self.sparks.push(Spark {
            at,
            t: now,
            strength,
            seed: (now * 97.0).fract() as f32 * 100.0,
            dust,
            pair,
        });
    }

    fn hums(&self) -> [Hum; 8] {
        let mut h = [Hum::default(); 8];
        for (k, t) in self.table.round.canvas.tops.iter().take(8).enumerate() {
            if t.state != State::Spinning {
                continue;
            }
            let s = t.kind.shape();
            let w = t.spin.abs().max(1.0);
            h[k] = Hum {
                spin: t.spin.abs() as f32,
                lean: ((t.tilt[0].hypot(t.tilt[1])) + t.nut) as f32,
                precess: (s.mass * physics::G * s.com / (s.is * w) / std::f64::consts::TAU) as f32,
                pan: self.pan(t.pos),
            };
        }
        h
    }
}

impl Toy for Beigoma {
    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.camera.ready()
    }

    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let mut table = Table::new(Self::size(ctx), SEED);
        // the toy has been playing a moment already: hands wound, tops thrown and about to meet
        for _ in 0..70 {
            table.update(1.0 / 60.0);
        }
        table.cues.clear();
        let mut hits = Vec::with_capacity(64);
        hits.push(Hit::Band(true));
        Ok(Beigoma {
            camera: Camera::new(&ctx.gpu, [ctx.width, ctx.height], ctx.ppp as f32),
            stand: Stand::new(ctx.ppp as f32),
            table,
            sound: Sound::default(),
            sparks: Vec::with_capacity(24),
            hits,
            ppp: ctx.ppp,
            steady: ctx.reduce_motion,
            t: 0.0,
        })
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.table.resize(Self::size(ctx));
        self.ppp = ctx.ppp;
        self.stand = Stand::new(ctx.ppp as f32);
        self.camera
            .resize(&ctx.gpu, [ctx.width, ctx.height], ctx.ppp as f32);
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.steady = ctx.reduce_motion;
    }

    fn pointer(&mut self, _ctx: &mut Ctx, e: PointerEvent) {
        if e.x.is_finite() && e.y.is_finite() && e.t.is_finite() {
            self.table.pointer(e);
        }
    }

    fn update(&mut self, ctx: &mut Ctx, _t: f64, dt: f64) {
        let dt = if dt.is_finite() {
            dt.clamp(0.0, 0.1)
        } else {
            0.0
        };
        self.t += dt;
        self.table.update(dt);
        self.heard(ctx);
        let hums = self.hums();
        let band = if self.table.alone() { 0.32 } else { 0.5 };
        self.sound.tell(&mut self.hits, &hums, band);
        let now = self.table.clock;
        self.sparks.retain(|s| now - s.t < 0.3);
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        let Some(d) = self.camera.due(&ctx.gpu, target, self.t) else {
            return;
        };
        let shot = Shot {
            table: &self.table,
            ppp: ctx.ppp as f32,
            drawing: d,
            sparks: &self.sparks,
        };
        shot.lay(&mut self.stand);
        self.camera.load(&ctx.gpu, &self.stand);
        self.camera.expose(&ctx.gpu, target, d, self.steady);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let t = &self.table;
        let mut a = vec![("canvas".to_string(), t.centre)];
        for (s, p) in t.places.iter().enumerate() {
            a.push((format!("hand {s}"), p.hand));
        }
        a
    }

    fn demo(&self, _ctx: &Ctx) -> Option<Demo> {
        let p = self.table.places.first()?;
        let h = p.hand;
        let circle: Vec<[f64; 2]> = (0..=36)
            .map(|k| {
                let a = k as f64 / 12.0 * std::f64::consts::TAU;
                [h[0] - 50.0 + 26.0 * a.cos(), h[1] + 10.0 + 26.0 * a.sin()]
            })
            .collect();
        let from = [h[0], h[1] + 30.0];
        let to = [from[0] + p.up[0] * 260.0, from[1] + p.up[1] * 260.0];
        Some(Demo::new(
            "Circle a finger to wind the cord. Flick to throw.",
            vec![
                Stroke {
                    start: 0.3,
                    seconds: 2.4,
                    path: circle,
                },
                Stroke::drag(3.1, 0.14, from, to),
            ],
        ))
    }

    fn rules(&self) -> Option<Rules> {
        Some(Rules::lines(&[
            "Tokyo's iron tops, wound with a cord and thrown together onto a canvas tied over a bucket.",
            "A top knocked over the rim, or the first to stop, loses; the winner keeps it. First to three rounds wins.",
            "To play, touch the hand print on your mat, circle a finger to wind the cord, then flick. The tops on the toy's mat show how hard it throws; tap its hand for more.",
            "The rules are above. Each switch turns one of them off.",
        ]))
    }

    fn style(&self) -> Option<Style> {
        Some(Style {
            name: "Namakura Gatana",
            maker: "Jun'ichi Kōuchi",
            place: "Tokyo",
            year: 1917,
        })
    }

    fn museum(&self) -> Vec<toy_kit::info::Exhibit> {
        crate::museum()
    }

    fn save(&self) -> Option<String> {
        save::save(&self.table)
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        save::restore(&mut self.table, saved);
    }

    fn switches(&self) -> Vec<Switch> {
        let r = self.table.rules;
        Switch::all(&RULES, &[r.sag, r.friction, self.table.keeps])
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        let t = &mut self.table;
        match i {
            0 => t.rules.sag = on,
            1 => t.rules.friction = on,
            2 => {
                t.keeps = on;
                t.game.keeps = on;
            }
            _ => return,
        }
        // the canvas under the tops now changes at once
        t.round.set_rules(t.rules);
        t.game.rules = t.rules;
    }
}

toy_kit::ios_shell!(Beigoma);
