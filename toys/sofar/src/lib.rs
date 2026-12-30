//! Sofar (a working title): fin whales in the deep Atlantic off Bermuda, far apart, finding each other by
//! the waits of their calls. Sound slows with cold and speeds with pressure, so its speed is least about a
//! kilometre down, and a call's rays, bending toward slower water, are held in that channel and carried
//! far (`channel.rs`). A whale that hears a call answers; the wait for the answer, there and back at the
//! sound's speed, is a distance, drawn as a ring round where you called. Two rings cross where the other
//! whale is (`world.rs`). Swim to meet before the winter ends (`season.rs`); each winter they start further
//! apart.
//!
//! Alone, the sea's own whale answers and looks for you too. Played together by link, each friend's
//! phone is a whale, and a friend who comes in takes over the sea's whale where it is (`room.rs`).
//!
//! Drawn as R. W. Wood photographed sound waves (1899–1900), by the light of a spark through Toepler's
//! lens and knife edge, the plates run in order as a film (`look.rs`, `scene.wgsl`, `print.wgsl`); heard
//! on the lecture hall's siren, resonators and tuning fork (`sound.rs`).

pub mod channel;
pub mod look;
pub mod marks;
pub mod paint;
pub mod room;
pub mod sea;
pub mod season;
pub mod ships;
pub mod sound;
pub mod words;
pub mod world;

use channel::Water;
use look::Look;
use marks::{Mark, Presence};
use paint::{Front, Lay};
use room::Room;
use season::Phase;
use sound::{Kind, Note, Sound};
use toy_kit::switches::Switch;
use toy_kit::together::Together;
use toy_kit::{info, Ctx, Phase as Touch, PointerEvent, Synth, Toy};
use world::{swim, Ev, Who, World, SWIM_KM_S};

/// Where it is on Terra's globe: Bermuda (lon, lat).
pub const PLACE: (f64, f64) = (-64.8, 32.3);
/// The most whales in a room.
pub const MOST: u8 = 4;

/// Each seat's own pitch, as a ratio of the call's: a third, a sixth and a second apart, so two whales
/// are two voices.
const PITCH: [f32; 4] = [1.0, 1.26, 0.84, 1.12];
/// A finger held this long, or moved this far (points), swims.
const HOLD_S: f64 = 0.22;
const MOVE_PT: f64 = 10.0;
/// The least time between this whale's calls (s): a call lasts about a second.
const CALL_GAP: f64 = 1.0;

struct Finger {
    id: u64,
    at: [f64; 2],
    last: [f64; 2],
    t0: f64,
    swimming: bool,
}

pub struct Sofar {
    world: World,
    room: Room,
    look: Look,
    sound: Sound,
    fingers: Vec<Finger>,
    t: f64,
    size: [f64; 2],
    on: [bool; 3],
    reduce: bool,
    cam_heading: f64,
    called: f64,
    /// A finger came down: 1 then, easing to 0 in about half a second.
    press: f64,
    last_call: f64,
    /// Calls heard lately, for the chart: where from, when made, how loud.
    incoming: Vec<Front>,
    phase_was: Phase,
    /// A switch's water being traced in `warm`.
    tracing: Option<channel::Tracing>,
    /// Whether the sea has begun (its water traced, the opening call made).
    begun: bool,
    /// Whether the begun sea's water is in the field.
    watered: bool,
    /// The rings' crossings now, and who is in the sea.
    marks: Vec<Mark>,
    presence: Presence,
}

impl Sofar {
    fn keeps(&self, ctx: &Ctx, w: usize) -> bool {
        Room::keeps(&self.world, &ctx.together, w)
    }

    fn call(&mut self) {
        if self.world.now - self.last_call < CALL_GAP {
            return;
        }
        self.last_call = self.world.now;
        let me = self.world.me;
        self.world.call(me, None);
    }

    /// The water as the switches have it, and its rays.
    fn set_water(&mut self, ctx: &mut Ctx) {
        let water = Water {
            cold: self.on[0],
            pressure: self.on[1],
        };
        self.world.water = water;
        self.world.ships_on = self.on[2];
        if let Some(f) = self.world.fields.get(water.index()) {
            let cells = f.cells.clone();
            self.look.rays(&ctx.gpu, &cells);
        }
    }

    /// This whale under the reader's fingers: held or dragged, it swims, turning as the finger is
    /// across from where it went down.
    fn steer(&mut self, dt: f64) {
        let swimming = self.fingers.iter().find(|f| f.swimming);
        let me = self.world.me;
        let w = &mut self.world.whales[me];
        // a finger coming down sets the whale off at once (a tap's lurch, then its call as it lifts);
        // held or dragged, it swims on, turning as the finger is across from where it went down
        let target = if let Some(f) = swimming {
            let across = (f.last[0] - f.at[0]) / 90.0;
            w.heading += across.clamp(-1.0, 1.0) * 1.4 * dt;
            SWIM_KM_S
        } else if !self.fingers.is_empty() {
            SWIM_KM_S * 0.5
        } else {
            0.0
        };
        let k = if target > w.speed { 7.0 } else { 1.2 };
        w.speed += (target - w.speed) * (dt * k).min(1.0);
        if w.speed < 0.01 {
            w.speed = 0.0;
        }
        swim(w, dt);
        w.heading = world::wrap(w.heading);
    }

    /// What the step's events sound and show as.
    fn hear(&mut self) {
        let evs = std::mem::take(&mut self.world.evs);
        let me = self.world.me;
        for e in evs {
            match e {
                Ev::Called { .. } => {
                    self.called = 1.0;
                    self.sound.play(Note {
                        gain: 0.85,
                        pitch: PITCH[me % 4],
                        kind: Kind::Mine,
                        ..Note::default()
                    });
                }
                Ev::Heard {
                    from,
                    km,
                    db,
                    side,
                    at,
                    ..
                } => {
                    let gain = ((db - 76.0) / 30.0).clamp(0.12, 1.0);
                    // a friend's call in a friend's voice; the sea's own in the sea's
                    let friend = self.world.whales.get(from).map(|w| w.who) == Some(Who::Friend);
                    self.sound.play(Note {
                        gain: gain as f32,
                        pitch: PITCH[from % 4],
                        pan: (side.sin() * 0.8) as f32,
                        // (a friend's voice kept nearer and drier, so it is heard as theirs)
                        far: ((km / 1100.0).clamp(0.05, 1.0) * if friend { 0.45 } else { 1.0 })
                            as f32,
                        spread: (0.1 + km / 1000.0 * 0.4) as f32,
                        kind: if friend { Kind::Friend } else { Kind::Sea },
                    });
                    self.incoming.push(Front {
                        at,
                        km: 0.0,
                        strength: 0.35 + 0.65 * gain,
                        who: from,
                    });
                    if self.incoming.len() > 2 {
                        self.incoming.remove(0);
                    }
                }
                // a wait measured: the fork struck once, softly
                Ev::Ring { .. } => self.sound.play(Note {
                    gain: 0.5,
                    kind: Kind::Fork,
                    ..Note::default()
                }),
                Ev::Sent { .. } => {}
            }
        }
    }

    /// The calls' fronts shown: this whale's last two, and the last two heard.
    fn fronts(&mut self) -> [Front; 4] {
        let now = self.world.now;
        let me = self.world.me;
        let mut out = [Front::default(); 4];
        let mine: Vec<&world::Call> = self.world.calls.iter().filter(|c| c.from == me).collect();
        for (i, c) in mine.iter().rev().take(2).enumerate() {
            let km = c.front(now);
            let fade = (1.0 - km / 1400.0).clamp(0.0, 1.0);
            out[i] = Front {
                at: c.at,
                km,
                strength: fade,
                who: me,
            };
        }
        // a heard call's front: as far out as it is from where it was made, fading over a few seconds
        for (i, f) in self.incoming.iter().enumerate() {
            let src = self
                .world
                .calls
                .iter()
                .find(|c| c.at == f.at)
                .map(|c| c.front(now))
                .unwrap_or(0.0);
            out[2 + i] = Front { km: src, ..*f };
        }
        self.incoming.retain(|f| f.strength > 0.02);
        out
    }

    /// The sea already going: this whale called a few seconds ago, and the answer is on its way.
    fn begin(&mut self) {
        let places = season::placings(&mut self.room.dice, 0, &[0, 1]);
        for (w, p, h) in places {
            let who = if w == 0 { Who::Me } else { Who::Ai };
            self.world.whales[w] = world::Whale::at(who, p, h);
        }
        // the camera looks the way of the other whale, a little off
        let b = world::bearing(self.world.whales[0].pos, self.world.whales[1].pos);
        self.world.whales[0].heading = b + 0.5;
        self.cam_heading = b + 0.5;
        self.world.whales[1].next_call = 5.0;
        self.world.now = -4.6;
        self.room.season.start = self.world.now;
        self.world.call(0, None);
        let keeps = |w: usize| w < 2;
        while self.world.now < 0.0 {
            self.world.now += 1.0 / 30.0;
            self.world.hear(&keeps);
        }
        self.world.evs.clear();
        self.last_call = -4.6;
    }
}

impl Toy for Sofar {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        // the waters' rays are traced in `warm`, the sea's own first
        let world = World::new(Vec::new());
        Ok(Sofar {
            world,
            room: Room::new(0x5F0A_2B17),
            look: Look::new(&ctx.gpu),
            sound: Sound::default(),
            fingers: Vec::new(),
            t: 0.0,
            size: ctx.points(),
            on: [true; 3],
            reduce: ctx.reduce_motion,
            cam_heading: 0.0,
            called: 0.0,
            press: 0.0,
            last_call: -10.0,
            incoming: Vec::new(),
            phase_was: Phase::Search,
            tracing: None,
            begun: false,
            watered: false,
            marks: Vec::new(),
            presence: Presence::default(),
        })
    }

    fn warm(&mut self, ctx: &mut Ctx) -> bool {
        let traced = |w: &World, i: usize| w.fields.get(i).is_some_and(|f| !f.level.is_empty());
        let missing = std::iter::once(Water::ALL.index())
            .chain(0..4)
            .find(|i| !traced(&self.world, *i));
        if !self.begun && traced(&self.world, Water::ALL.index()) {
            self.begin();
            self.begun = true;
            return false;
        }
        if self.begun && !self.watered {
            self.set_water(ctx);
            self.watered = true;
            return false;
        }
        if let Some(i) = missing {
            let t = self
                .tracing
                .get_or_insert_with(|| channel::Tracing::new(Water::of(i)));
            if let Some(f) = t.step(2) {
                self.world.put_field(i, f);
                self.tracing = None;
            }
            return false;
        }
        self.look.ready()
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size = ctx.points();
        self.look.redraw();
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.reduce = ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        let p = [e.x, e.y];
        if !(p[0].is_finite() && p[1].is_finite()) {
            return;
        }
        match e.phase {
            Touch::Down => {
                if self.fingers.len() >= 10 || self.fingers.iter().any(|f| f.id == e.id) {
                    return;
                }
                self.fingers.push(Finger {
                    id: e.id,
                    at: p,
                    last: p,
                    t0: self.t,
                    swimming: false,
                });
                // answered at once: the whale lit and its flukes driving, the fork struck
                self.press = 1.0;
                self.sound.play(Note {
                    gain: 0.8,
                    pitch: 0.75,
                    kind: Kind::Fork,
                    ..Note::default()
                });
            }
            Touch::Move => {
                if let Some(f) = self.fingers.iter_mut().find(|f| f.id == e.id) {
                    f.last = p;
                    if (p[0] - f.at[0]).hypot(p[1] - f.at[1]) > MOVE_PT {
                        f.swimming = true;
                    }
                }
            }
            _ => {
                if let Some(i) = self.fingers.iter().position(|f| f.id == e.id) {
                    let f = self.fingers.remove(i);
                    if !f.swimming && e.phase == Touch::Up {
                        self.call();
                        ctx.haptic();
                    }
                }
            }
        }
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        let dt = if dt.is_finite() {
            dt.clamp(0.0, 0.1)
        } else {
            0.0
        };
        self.t = t;
        self.world.now += dt;
        for f in self.fingers.iter_mut() {
            if t - f.t0 > HOLD_S {
                f.swimming = true;
            }
        }
        self.steer(dt);
        let keeps: Vec<bool> = (0..world::WHALES).map(|w| self.keeps(ctx, w)).collect();
        self.world.hear(&|w| keeps.get(w).copied().unwrap_or(false));
        self.room.step(&mut self.world, &mut ctx.together, dt);
        room::ease(&mut self.world, &ctx.together, dt);
        // a friend coming or going is felt, seen in their spark gap at the lens's rim and heard on the fork
        let news = std::mem::take(&mut self.room.news);
        self.presence.step(&self.world, &news, dt);
        for (_, came) in &news {
            ctx.haptic();
            self.sound.play(Note {
                gain: if *came { 0.8 } else { 0.35 },
                pitch: if *came { 1.0 } else { 0.5 },
                kind: Kind::Fork,
                ..Note::default()
            });
        }
        if self.room.greet(self.world.now) {
            self.call();
        }
        self.marks = marks::crossings(&self.world);
        self.hear();
        let phase = self.room.season.phase;
        if phase != self.phase_was {
            if phase == Phase::Met {
                // the duet: both whales, near
                let me = self.world.me;
                self.sound.play(Note {
                    gain: 0.8,
                    pitch: PITCH[me % 4],
                    pan: -0.3,
                    far: 0.3,
                    kind: Kind::Mine,
                    ..Note::default()
                });
                let friend = self.world.whales.iter().any(|w| w.who == Who::Friend);
                self.sound.play(Note {
                    gain: 0.7,
                    pitch: PITCH[(me + 1) % 4],
                    pan: 0.3,
                    far: 0.4,
                    spread: 0.25,
                    kind: if friend { Kind::Friend } else { Kind::Sea },
                });
                ctx.haptic();
            }
            self.phase_was = phase;
        }
        // the camera turns after the whale
        let k = (dt * 2.5).min(1.0);
        self.cam_heading += world::wrap(self.world.mine().heading - self.cam_heading) * k;
        self.called = (self.called - dt * 0.8).max(0.0);
        self.press = (self.press - dt * 2.2).max(0.0);
        for f in self.incoming.iter_mut() {
            f.strength *= (-dt / 3.0).exp();
        }
        let ships = if self.on[2] {
            let near = ships::near(self.world.now, self.world.mine().pos);
            (1.0 - near / 400.0).clamp(0.08, 1.0)
        } else {
            0.0
        };
        let swim = self.world.mine().speed / SWIM_KM_S;
        self.sound.set(ships as f32, swim as f32);
    }

    fn draw(&mut self, ctx: &mut Ctx, out: &wgpu::TextureView) {
        let k = (ctx.ppp * 0.5) as f32;
        let size = [ctx.width.div_ceil(2) as f32, ctx.height.div_ceil(2) as f32];
        let exposure = (self.t * look::HZ).floor() as i64;
        let fronts = self.fronts();
        let lay = Lay {
            world: &self.world,
            season: &self.room.season,
            size,
            k,
            t: exposure as f64 / look::HZ,
            cam_heading: self.cam_heading,
            called: self.called,
            press: self.press,
            fronts,
            reduce: self.reduce,
            marks: &self.marks,
            presence: &self.presence,
        };
        let u = lay.uniforms();
        let steady = self.reduce;
        let f = exposure as f32;
        let h = |a: f32| ((f * 12.9898 + a * 78.233).sin() * 43758.547).fract();
        let ppp = ctx.ppp as f32;
        let (wx, wy, flick) = if steady {
            (0.0, 0.0, 0.0)
        } else {
            (
                (h(1.0) - 0.5) * 0.8 * ppp,
                (h(2.0) - 0.5) * 1.0 * ppp,
                (h(3.0) - 0.5) * 0.03,
            )
        };
        let print = [
            ctx.width as f32,
            ctx.height as f32,
            (exposure % 10_000) as f32,
            flick,
            wx,
            wy,
            if steady { 1.0 } else { 0.0 },
            ppp,
        ];
        self.look
            .draw(&ctx.gpu, out, [ctx.width, ctx.height], exposure, &u, print);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let (w, h) = (self.size[0], self.size[1]);
        vec![
            ("sea".to_string(), [w * 0.5, h * 0.48]),
            ("whale".to_string(), [w * 0.5, h * 0.65]),
            ("deep".to_string(), [w * 0.5, h * 0.86]),
        ]
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let (w, h) = (self.size[0], self.size[1]);
        Some(info::Demo::new(
            words::DEMO,
            vec![
                info::Stroke::tap(0.5, [w * 0.5, h * 0.45]),
                info::Stroke::drag(2.2, 2.0, [w * 0.5, h * 0.5], [w * 0.7, h * 0.48]),
            ],
        ))
    }

    fn style(&self) -> Option<info::Style> {
        Some(words::style())
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        words::museum()
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(words::rules())
    }

    fn switches(&self) -> Vec<Switch> {
        Switch::all(&words::RULES, &self.on)
    }

    fn set_switch(&mut self, ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(r) = self.on.get_mut(i) {
            *r = on;
        }
        self.set_water(ctx);
    }

    fn together(&self) -> Option<Together> {
        Some(Together::new("sofar", MOST))
    }
}

toy_kit::ios_shell!(Sofar);
