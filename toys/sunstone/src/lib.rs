//! Sunstone (a working title): the Norse crossing from Norway to Greenland along 61° N, under cloud. The
//! phone is the navigator's sunstone, a rhomb of Iceland spar: it shows one dot as two, and under the sky's
//! polarised light the two are equally dark only when the stone lies along the line to the sun. Turn the
//! phone (or drag) until they match and hold it there: a sighting, from which the navigator knows west, and
//! the steersman holds that course by the swell. The swell veers; sight again. Where the ship meets
//! Greenland's coast is the player's mark, by the landing at 61° N; pass the phone on (`voyage.rs`).
//!
//! Shot as Viking Eggeling and Erna Niemeyer shot Diagonal-Symphonie (Berlin, 1924): white paper and tin foil
//! cut out and laid on black card, a frame at a time (`cut.rs`, `deck.rs`, `ship.rs`, `chart.rs`,
//! `camera.rs`); heard on Jörg Mager's Elektrophon (`sound.rs`).

pub mod camera;
pub mod chart;
pub mod cut;
pub mod deck;
pub mod eye;
pub mod geo;
mod ship;
mod sound;
pub mod voyage;
mod words;

use std::sync::Arc;

use camera::Camera;
use cut::Stand;
use deck::{Cloud, Scene};
use eye::{Eye, FOV};
use geo::wrap;
use sound::Ears;
use toy_kit::switches::Switch;
use toy_kit::{info, Ctx, Haptic, Phase as Touch, PointerEvent, Toy};
use voyage::{Event, Hands, Phase, Voyage, CHART, RULES};

/// Where it is: the open Atlantic on the route, between the Faroes and Greenland, south of Iceland (lon,
/// lat).
pub const PLACE: (f64, f64) = (-22.0, 61.0);
pub const SEED: u64 = 0x5005_70ED;
/// The compass's jitter eased over this long (s).
const SETTLE: f64 = 0.08;
/// A turn this far (degrees) past where the phone lay ashore asks for the next crossing.
const NEXT_TURN: f64 = 25.0;

pub struct Sunstone {
    voyage: Voyage,
    camera: Camera,
    stand: Stand,
    ears: Arc<Ears>,
    clouds: Vec<Cloud>,
    /// Where the navigator faces (degrees), the phone's last heading, the turn read but not yet eased in.
    facing: f64,
    heading: Option<f64>,
    wanted: f64,
    turning: f64,
    /// The turn made this round (degrees, any way) and where the phone lay when the ship came ashore.
    turned: f64,
    ashore_turn: Option<f64>,
    /// The finger on the glass: its id and last x (points).
    finger: Option<(u64, f64)>,
    next: bool,
    sea: f64,
    t: f64,
    size: [f32; 2],
    ppp: f64,
    still: bool,
    laid: Option<i64>,
}

impl Sunstone {
    /// The phone's turn this frame, eased, in degrees (a jump no hand makes is the compass settling).
    fn phone(&mut self, ctx: &Ctx, dt: f64) -> f64 {
        let Some(h) = ctx.sensors.heading.filter(|h| h.is_finite()) else {
            self.heading = None;
            self.wanted = 0.0;
            return 0.0;
        };
        if let Some(last) = self.heading {
            let d = wrap(h - last);
            if d.abs() < 60.0 {
                self.wanted += d;
            }
        }
        self.heading = Some(h);
        let k = 1.0 - (-dt / SETTLE).exp();
        let step = self.wanted * k;
        self.wanted -= step;
        step
    }

    fn hands(&mut self, ctx: &Ctx, dt: f64) -> Hands {
        let phone = self.phone(ctx, dt);
        // a finger always wins over the compass while it is down
        let turn = if self.finger.is_some() { 0.0 } else { phone };
        self.facing = (self.facing + turn).rem_euclid(360.0);
        self.turned += turn.abs();
        let rate = if dt > 0.0 { turn.abs() / dt } else { 0.0 };
        self.turning += (rate - self.turning) * (1.0 - (-dt / 0.15).exp());
        if let Phase::Ashore(_) = self.voyage.phase {
            let at = *self.ashore_turn.get_or_insert(self.turned);
            if self.turned - at > NEXT_TURN {
                self.next = true;
            }
        } else {
            self.ashore_turn = None;
        }
        Hands {
            facing: Some(self.facing),
            turning: self.turning,
            played: self.turned > 10.0,
            next: std::mem::take(&mut self.next),
        }
    }

    fn react(&mut self, ctx: &mut Ctx) {
        let events = std::mem::take(&mut self.voyage.events);
        for e in &events {
            match *e {
                Event::Began => {
                    // the next navigator takes the phone: they face the bow, however they hold it
                    self.facing = self.voyage.heading;
                    self.turned = 0.0;
                    self.ears.began.add(1.0);
                    if self.voyage.rounds > 1 {
                        ctx.feel(Haptic::Tick);
                    }
                }
                Event::Sighted(..) => {
                    self.ears.sighted.add(1.0);
                    ctx.feel(Haptic::Firm);
                }
                Event::Land(_) => {
                    self.ears.land.add(1.0);
                    ctx.feel(Haptic::Soft);
                }
                Event::Ashore => {
                    self.ears.ashore.add(1.0);
                    ctx.feel(Haptic::Thud);
                }
                Event::Marked(who) => {
                    let off = self.voyage.marks[who].as_ref().map_or(1e4, |m| m.off());
                    self.ears
                        .near
                        .set((1.0 - off / 400.0).clamp(0.0, 1.0) as f32);
                    self.ears.marked.add(1.0);
                }
            }
        }
        self.voyage.events = events;
        self.voyage.events.clear();
        let e = &self.ears;
        let im = self.voyage.images;
        e.diff.set((im[0] - im[1]) as f32);
        e.hold.set(self.voyage.hold as f32);
        e.turning.set(self.turning as f32);
        e.sailing.set(if self.voyage.phase == Phase::Sail {
            1.0
        } else {
            0.0
        });
        e.sea.set(self.sea.fract() as f32);
    }

    fn eye(&self) -> Eye {
        let v = &self.voyage;
        let (bob, roll) = if self.still {
            (0.0, 0.0)
        } else {
            let s = (self.sea * std::f64::consts::TAU) as f32;
            (
                self.size[1] * 0.006 * s.sin(),
                0.012 * (s * 0.5 + 0.7).sin() * wrap(v.swell - v.heading).to_radians().sin() as f32,
            )
        };
        Eye::new(
            self.size,
            self.ppp as f32,
            self.facing,
            v.heading,
            bob,
            roll,
        )
    }
}

impl Toy for Sunstone {
    fn senses(&self) -> toy_kit::Senses {
        // the compass turns the stone; a shake also asks for the next crossing
        toy_kit::Senses {
            shake: true,
            gravity: false,
            field: false,
            heading: true,
        }
    }

    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let voyage = Voyage::new(SEED);
        let facing = voyage.heading;
        Ok(Sunstone {
            voyage,
            camera: Camera::new(
                &ctx.gpu,
                [ctx.width.max(1), ctx.height.max(1)],
                ctx.ppp as f32,
            ),
            stand: Stand::new(ctx.ppp as f32),
            ears: Arc::default(),
            clouds: deck::clouds(0x51A7),
            facing,
            heading: None,
            wanted: 0.0,
            turning: 0.0,
            turned: 0.0,
            ashore_turn: None,
            finger: None,
            next: false,
            sea: 0.0,
            t: 0.0,
            size: [ctx.width.max(1) as f32, ctx.height.max(1) as f32],
            ppp: ctx.ppp.max(0.1),
            still: ctx.reduce_motion,
            laid: None,
        })
    }

    // (the camera's pipelines are made on a thread of their own: toy_kit::later)
    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.camera.ready()
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size = [ctx.width.max(1) as f32, ctx.height.max(1) as f32];
        self.ppp = ctx.ppp.max(0.1);
        self.stand = Stand::new(ctx.ppp as f32);
        self.camera.resize(
            &ctx.gpu,
            [ctx.width.max(1), ctx.height.max(1)],
            ctx.ppp as f32,
        );
        self.laid = None;
        self.finger = None;
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.still = ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        if !(e.x.is_finite() && e.y.is_finite()) {
            return;
        }
        match e.phase {
            Touch::Down => {
                if self.finger.is_none() {
                    self.finger = Some((e.id, e.x));
                    if let Phase::Ashore(_) = self.voyage.phase {
                        self.next = true;
                    }
                    ctx.feel(Haptic::Tick);
                }
            }
            Touch::Move => {
                if let Some((id, x)) = self.finger.filter(|f| f.0 == e.id) {
                    // the scene follows the finger: drag it left and the eye turns right
                    let w = (self.size[0] as f64 / self.ppp).max(1.0);
                    let d = ((x - e.x) * FOV as f64 / w).clamp(-30.0, 30.0);
                    self.facing = (self.facing + d).rem_euclid(360.0);
                    self.turned += d.abs();
                    self.turning = (d.abs() * 60.0).min(400.0);
                    self.finger = Some((id, e.x));
                }
            }
            _ => {
                if self.finger.is_some_and(|f| f.0 == e.id) {
                    self.finger = None;
                    self.turning = 0.0;
                }
            }
        }
    }

    fn shaken(&mut self, _ctx: &mut Ctx) {
        if let Phase::Ashore(_) = self.voyage.phase {
            self.next = true;
        }
    }

    fn update(&mut self, ctx: &mut Ctx, _t: f64, dt: f64) {
        let dt = if dt.is_finite() {
            dt.clamp(0.0, 0.1)
        } else {
            0.0
        };
        self.t += dt;
        self.size = [ctx.width.max(1) as f32, ctx.height.max(1) as f32];
        let hands = self.hands(ctx, dt);
        // while a finger holds the scene still, its turning is the finger's
        if self.finger.is_some() {
            self.turning *= (-dt / 0.1).exp();
        }
        self.voyage.step(dt, &hands);
        if !self.voyage.sane() {
            let (marks, player, rounds) = (
                std::mem::take(&mut self.voyage.marks),
                self.voyage.player,
                self.voyage.rounds,
            );
            self.voyage = Voyage::new(SEED ^ rounds);
            self.voyage.marks = marks;
            self.voyage.player = player;
        }
        // the sea goes by: the swell's own speed and the ship's through it
        let into = wrap(self.voyage.heading - self.voyage.swell)
            .to_radians()
            .cos();
        self.sea += dt * (0.14 + 0.06 * into);
        self.react(ctx);
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        let d = (self.t * camera::HZ).floor() as i64;
        if self.laid != Some(d) {
            self.stand.clear();
            match self.voyage.phase {
                Phase::Sail => {
                    let eye = self.eye();
                    let scene = Scene {
                        clouds: &self.clouds,
                        sea: self.sea,
                        t: self.t,
                        still: self.still,
                    };
                    deck::lay(&mut self.stand, &eye, &self.voyage, &scene);
                }
                Phase::Ashore(since) => {
                    let since = since as f32;
                    let away = (since / 0.9).min(1.0);
                    if away < 1.0 {
                        // the crossing taken off the card piece by piece
                        let eye = self.eye();
                        let scene = Scene {
                            clouds: &self.clouds,
                            sea: self.sea,
                            t: self.t,
                            still: self.still,
                        };
                        self.stand.away = away;
                        deck::lay(&mut self.stand, &eye, &self.voyage, &scene);
                    } else {
                        let grow = ((since - 0.9) / (CHART as f32 - 0.9)).clamp(0.0, 1.0);
                        let drop = ((since - CHART as f32 - 0.6) / 1.2).clamp(0.0, 1.0);
                        chart::lay(
                            &mut self.stand,
                            self.size,
                            self.ppp as f32,
                            &self.voyage,
                            grow,
                            drop,
                        );
                    }
                }
            }
            self.camera.shoot(&ctx.gpu, &self.stand, d);
            self.laid = Some(d);
        }
        self.camera.print(&ctx.gpu, target, d, self.still);
    }

    fn synth(&mut self) -> Option<Box<dyn toy_kit::Synth>> {
        Some(Box::new(sound::Sound::new(self.ears.clone())))
    }

    fn save(&self) -> Option<String> {
        Some(self.voyage.save())
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        self.voyage.restore(saved);
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let k = self.ppp.max(0.1);
        let [w, h] = [self.size[0] as f64 / k, self.size[1] as f64 / k];
        vec![
            ("stone".into(), [w * 0.5, h * 0.8]),
            ("left".into(), [w * 0.2, h * 0.55]),
            ("right".into(), [w * 0.8, h * 0.55]),
        ]
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let k = self.ppp.max(0.1);
        let [w, h] = [self.size[0] as f64 / k, self.size[1] as f64 / k];
        Some(info::Demo::new(
            words::DEMO,
            vec![info::Stroke::drag(
                0.4,
                2.4,
                [w * 0.78, h * 0.55],
                [w * 0.3, h * 0.55],
            )],
        ))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "Diagonal-Symphonie, paper and tin foil on black",
            maker: "Viking Eggeling and Erna Niemeyer",
            place: "Berlin",
            year: 1924,
        })
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        words::museum()
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(words::rules())
    }

    fn switches(&self) -> Vec<Switch> {
        Switch::all(&RULES, &self.voyage.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(o) = self.voyage.on.get_mut(i) {
            *o = on;
        }
    }
}

toy_kit::ios_shell!(Sunstone);
