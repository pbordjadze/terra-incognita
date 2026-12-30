//! Carousel (a working title): orcas in Kaldfjorden, off Kvaløya by Tromsø, in winter, herding a school of
//! herring into a tight ball by the surface and slapping its edge with their flukes, then eating the
//! stunned fish one by one (Similä and Ugarte 1993). You swim one orca round the ball: a drag takes it
//! round, a tap flashes its white belly and blows bubbles, a tap on the ball slaps. Alone, the pod's own
//! orcas circle with you; friends each swim one on their own phone, each drawn its own way (solid,
//! cross-hatched, stippled, ruled), and the pod makes room. A round is a carousel; its best moment the boil;
//! the gulls on the water are its catch.
//!
//! It is drawn as Victor Bergdahl drew *Kapten Grogg skall fiska* (Sweden, 1921): figures in pen and ink on
//! paper and cut-outs over a background shot in its own pass, printed black and white at 18 frames a second
//! (`stage.rs`, `set.wgsl`, `orca.wgsl`, `pieces.wgsl`, `film.wgsl`), and played on a harmonium (`sound.rs`).
//! The world is `sea.rs`, on a fixed step of the shared clock; what goes between phones `net.rs`; the small
//! pieces `school.rs`; the words `words.rs`.

pub mod look;
pub mod net;
pub mod school;
pub mod sea;
pub mod sound;
pub mod stage;
pub mod words;

use look::Cam;
use net::{Net, Seen};
use school::Pieces;
use sea::{Sea, Steer, ORCAS, RING, STEP};
use sound::{Hit, Sound};
use stage::{Figure, Stage, Uni};
use toy_kit::together::Together;
use toy_kit::{info, Ctx, Haptic, Phase, PointerEvent, Synth, Toy};

/// Drawings a second, as the silent print ran (18 frames a second).
const FRAMES: f64 = 18.0;
/// How long the opening has already been going when the toy opens (s).
const AHEAD: f64 = 3.0;

/// A finger on the glass.
#[derive(Clone, Copy, Debug)]
struct Finger {
    id: u64,
    t: f64,
    at: [f64; 2],
    moved: bool,
}

/// What the sound has already been told, so each thing is heard once.
#[derive(Clone, Copy, Debug, Default)]
struct Heard {
    flash: [f64; ORCAS],
    slap: [f64; ORCAS],
    eaten: u32,
    gulls: u32,
    boil: f64,
    calls: u32,
    /// each orca's coming or going already heard blowing
    blew: [bool; ORCAS],
}

pub struct Carousel {
    sea: Sea,
    net: Net,
    sound: Sound,
    stage: Stage,
    cam: Cam,
    pieces: Pieces,
    figs: Vec<Figure>,
    seats: Vec<u8>,
    me: usize,
    steer: Steer,
    finger: Option<Finger>,
    heard: Heard,
    t: f64,
    started: bool,
    shot: i64,
    cam_t: f64,
    size: [u32; 2],
    ppp: f64,
    still: bool,
    /// this phone has left its room: its orca dives with the friends' (as it does on theirs), and comes up
    /// again alone once it is gone
    away: bool,
}

impl Carousel {
    /// A point on the screen (points) on the scene's pixels.
    fn scene_px(&self, x: f64, y: f64) -> [f64; 2] {
        [x * self.ppp * 0.5, y * self.ppp * 0.5]
    }

    fn ball_on_screen(&self, now: f64) -> ([f64; 2], f64) {
        let (at, sk, _) = self.cam.screen([0.0, self.sea.depth(now), 0.0]);
        (at, self.sea.radius() * sk)
    }

    fn now(&self) -> f64 {
        self.net.now(self.t)
    }

    /// A tap: on the ball, a slap; anywhere else, a flash of the belly and a breath of bubbles.
    fn tap(&mut self, ctx: &mut Ctx, at: [f64; 2]) {
        let now = self.now();
        let (c, r) = self.ball_on_screen(now);
        let d = ((at[0] - c[0]).powi(2) + (at[1] - c[1]).powi(2)).sqrt();
        let me = self.me;
        let line = &mut ctx.together;
        if d < r * 1.35 + 20.0 {
            if now - self.sea.orcas[me].slap < 0.9 {
                return;
            }
            let a = self.sea.orcas[me].a;
            self.sea.orcas[me].slap = now;
            if line.keeper() {
                if let Some(s) = self.sea.strike(me as u8, a, now) {
                    Net::struck(line, &s);
                }
            } else {
                self.net.slap(line, a, now);
            }
            ctx.feel(Haptic::Firm);
        } else {
            if now - self.sea.orcas[me].flash < 0.5 {
                return;
            }
            self.sea.orcas[me].flash = now;
            self.net.flash(line, now);
            ctx.haptic();
        }
    }

    /// The room's comings and goings, and which orca is this phone's.
    fn seat(&mut self, ctx: &mut Ctx) {
        let me = net::mine(&ctx.together, self.me);
        net::seats(&ctx.together, me, &mut self.seats);
        self.net.me = me;
        if me != self.me {
            // a new seat (joining a room, or a reconnect): my orca comes up again where it was, under its
            // new seat's figure, and blows; so do the friends already in the water here, as they do on
            // their phones when I come
            let mut o = self.sea.orcas[self.me];
            o.on = true;
            o.here = 0.02;
            self.sea.orcas[me] = o;
            for (i, f) in self.sea.orcas[..RING].iter_mut().enumerate() {
                if i != me && f.on {
                    f.here = f.here.min(0.02);
                }
            }
            self.me = me;
        }
        if self.away {
            let o = self.sea.orcas[me];
            if ctx.together.with_friends() || (!o.on && o.here <= 0.0) {
                self.away = false;
            } else {
                self.seats.retain(|&s| s as usize != me);
            }
        }
        let now = self.now();
        self.sea.seat(&self.seats, now);
    }

    /// One orca's flash and slap, heard once each.
    fn listen_orca(&mut self, ctx: &mut Ctx, i: usize, now: f64, people: bool) {
        let s = &self.sea;
        let o = s.orcas[i];
        let who = if i < RING { i as u8 } else { 4 };
        let pan = sound::pan_of(o.a);
        let near = (o.flash - now).abs() < 1.0;
        if o.flash > self.heard.flash[i] + 0.05 && near && o.here > 0.2 {
            self.heard.calls = self.heard.calls.wrapping_add(1);
            let vel = if i < RING { 0.34 } else { 0.16 };
            self.sound.hit(Hit::Call {
                who,
                pitch: sound::call(who, self.heard.calls, true),
                dur: 0.55,
                vel,
                pan,
            });
            if s.on[sea::BUBBLES] {
                self.sound.hit(Hit::Bubbles {
                    vel: vel * 0.8,
                    pan,
                });
            }
            if s.depth(now) + o.y > -4.0 {
                self.sound.hit(Hit::Splash { vel: 0.4, pan });
            }
        }
        self.heard.flash[i] = self.heard.flash[i].max(o.flash);
        if o.slap > self.heard.slap[i] + 0.05 && (o.slap - now).abs() < 1.0 && o.here > 0.2 {
            let big = s.boiling(now) > 0.2;
            let vel = if i < RING { 0.85 } else { 0.5 };
            self.sound.hit(Hit::Slap { vel, pan, big });
            if i == self.me || (people && i < RING) {
                ctx.feel(Haptic::Soft);
            }
        }
        self.heard.slap[i] = self.heard.slap[i].max(o.slap);
        // a blow as it comes up to arrive or to leave
        match look::since(o.on, o.here).and_then(|t| look::way(o.on, t, 0.0).blow) {
            Some(age) if age >= 0.0 && !self.heard.blew[i] => {
                self.heard.blew[i] = true;
                let vel = if i < RING { 0.55 } else { 0.35 };
                self.sound.hit(Hit::Splash { vel, pan });
                self.sound.hit(Hit::Bubbles {
                    vel: vel * 0.6,
                    pan,
                });
            }
            None => self.heard.blew[i] = false,
            _ => {}
        }
    }

    /// What the sound and the hand hear of this frame: calls, slaps, fish eaten, gulls, comings and goings.
    fn listen(&mut self, ctx: &mut Ctx) {
        let now = self.now();
        let s = &self.sea;
        let people = s.people() > 1;
        for i in 0..ORCAS {
            self.listen_orca(ctx, i, now, people);
        }
        let s = &self.sea;
        let eaten = s.eaten;
        if eaten > self.heard.eaten {
            for k in 0..(eaten - self.heard.eaten).min(3) {
                self.sound.hit(Hit::Eat {
                    pan: -0.5 + 0.3 * k as f32,
                });
            }
        }
        self.heard.eaten = eaten;
        let gulls = s.gulls();
        if gulls > self.heard.gulls {
            self.sound.hit(Hit::Gull { pan: 0.3 });
        }
        self.heard.gulls = gulls;
        if s.boil > self.heard.boil + 1.0 && (now - s.boil).abs() < 1.0 {
            // the boil: every fiddle at once
            for who in 0..4u8 {
                self.sound.hit(Hit::Call {
                    who,
                    pitch: sound::call(who, 3, true),
                    dur: 1.6,
                    vel: 0.22,
                    pan: -0.6 + 0.4 * who as f32,
                });
            }
        }
        self.heard.boil = self.heard.boil.max(s.boil);
        self.sound.hear(s.dense, s.boiling(now));
    }

    /// A friend came or went: their call, rising or falling, and a touch on the hand.
    fn news(&mut self, ctx: &mut Ctx, seen: Seen) {
        match seen {
            Seen::Came(s) => {
                ctx.feel(Haptic::Soft);
                self.sound.hit(Hit::Call {
                    who: s as u8,
                    pitch: sound::call(s as u8, 0, true),
                    dur: 1.1,
                    vel: 0.4,
                    pan: 0.3,
                });
            }
            Seen::Went(s) => {
                self.net.forget(s);
                self.sound.hit(Hit::Call {
                    who: s as u8,
                    pitch: sound::call(s as u8, 1, false),
                    dur: 1.1,
                    vel: 0.32,
                    pan: -0.3,
                });
            }
            Seen::Parted => {
                self.away = true;
                let me = self.me as u8;
                self.sound.hit(Hit::Call {
                    who: me,
                    pitch: sound::call(me, 1, false),
                    dur: 1.1,
                    vel: 0.32,
                    pan: 0.0,
                });
            }
            _ => {}
        }
    }

    /// Lay out this frame's drawn orcas and pieces.
    fn lay(&mut self, now: f64) {
        let belly = self.sea.on[sea::BELLY];
        self.figs.clear();
        self.pieces.clear();
        for i in 0..ORCAS {
            let o = self.sea.orcas[i];
            if !(o.here > 0.001 || o.on) {
                continue;
            }
            let p = look::pose(&self.sea, i, now, belly);
            let person = i < RING;
            self.figs
                .push(stage::figure(&self.cam, &p, look::fill_of(i), !person));
            if self.sea.on[sea::BUBBLES] {
                self.pieces.bubbles(&self.cam, &self.sea, i, p.at, now);
            }
            let o = self.sea.orcas[i];
            if p.at[1] > -4.5 {
                let age = (now - o.slap).min(now - o.flash);
                self.pieces
                    .spray(&self.cam, p.at[0], p.at[2], age - 0.4, i as u32 + 7, 0.0);
            }
            if person {
                self.marks(i, p.at, p.len, now);
            }
            if let Some((hole, age)) = p.blow {
                self.pieces
                    .blow(&self.cam, hole, age, i as u32 * 2 + o.on as u32 + 1);
            }
        }
        self.pieces.school(&self.cam, &self.sea, now);
        self.pieces.stunned(&self.cam, &self.sea, now);
        self.pieces.gulls(&self.cam, &self.sea, now);
        // the boil's spray over the ball
        let boil = self.sea.boiling(now);
        if boil > 0.0 {
            for j in 0..6u32 {
                let k = (now * 1.6 + j as f64 * 0.17).floor();
                let r = self.sea.radius();
                let h = school::hash(k as u32 * 3 + j);
                self.pieces.spray(
                    &self.cam,
                    (h - 0.5) * r * 1.8,
                    (school::hash(k as u32 * 3 + j + 9) - 0.5) * r,
                    now * 1.6 + j as f64 * 0.17 - k,
                    k as u32 * 3 + j,
                    boil,
                );
            }
        }
    }

    /// What a person's orca just did, marked where it did it, the same on every phone: a gleam of strokes
    /// round a flash, a star filled their way where their tail struck the ball.
    fn marks(&mut self, i: usize, at: [f64; 3], len: f64, now: f64) {
        let o = self.sea.orcas[i];
        let fa = now - o.flash;
        if (0.0..0.7).contains(&fa) && o.here > 0.3 {
            self.pieces.rays(
                &self.cam,
                at,
                len * 0.62,
                1.0 - fa / 0.7,
                fa / 0.7,
                i as u32 * 7 + 1,
            );
        }
        let sa = now - o.slap;
        if (0.3..1.2).contains(&sa) && o.here > 0.3 {
            // at the ball's edge, toward the striker
            let r = self.sea.radius();
            let yb = self.sea.depth(now);
            let p = [r * o.a.cos(), yb + 0.3 * o.y, r * o.a.sin()];
            let grow = ((sa - 0.3) / 0.12).min(1.0);
            let fade = 1.0 - ((sa - 0.85) / 0.35).clamp(0.0, 1.0);
            self.pieces.star(
                &self.cam,
                p,
                (1.3 + 0.5 * r / 3.0) * grow,
                look::fill_of(i),
                fade,
                (o.slap * 10.0) as u32,
            );
        }
    }
}

impl Toy for Carousel {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let size = [ctx.width.max(1), ctx.height.max(1)];
        let stage = Stage::new(&ctx.gpu, size);
        let mut cam = Cam::new(stage.size[0] as f64, stage.size[1] as f64);
        // the carousel already going when it opens
        let mut sea = Sea::new(-AHEAD);
        sea.seat(&[0], -AHEAD);
        let mut upto = -AHEAD;
        while upto < 0.0 {
            upto += STEP;
            while let Some(t) = sea.due(upto) {
                sea.swim(0, Steer::default(), STEP, t);
                sea.run(t, STEP);
            }
        }
        cam.follow(sea.ring_r(), sea.depth(0.0), 0.0, 1.0);
        Ok(Carousel {
            sea,
            net: Net::default(),
            sound: Sound::default(),
            stage,
            cam,
            pieces: Pieces::default(),
            figs: Vec::with_capacity(stage::FIGURES),
            seats: Vec::with_capacity(RING),
            me: 0,
            steer: Steer::default(),
            finger: None,
            heard: Heard::default(),
            t: 0.0,
            started: false,
            shot: -1,
            cam_t: 0.0,
            size,
            ppp: ctx.ppp,
            still: ctx.reduce_motion,
            away: false,
        })
    }

    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.stage.ready()
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size = [ctx.width.max(1), ctx.height.max(1)];
        self.ppp = ctx.ppp;
        self.stage = Stage::new(&ctx.gpu, self.size);
        self.cam = Cam::new(self.stage.size[0] as f64, self.stage.size[1] as f64);
        let now = self.now();
        self.cam.follow(
            self.sea.ring_r(),
            self.sea.depth(now),
            self.sea.boiling(now),
            1.0,
        );
        self.shot = -1;
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.still = ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        if !(e.x.is_finite() && e.y.is_finite()) {
            return;
        }
        let at = self.scene_px(e.x, e.y);
        let now = self.now();
        let ball_y = self.sea.depth(now);
        match e.phase {
            Phase::Down => {
                self.finger = Some(Finger {
                    id: e.id,
                    t: if e.t.is_finite() { e.t } else { self.t },
                    at,
                    moved: false,
                });
            }
            Phase::Move => {
                if let Some(f) = &mut self.finger {
                    if f.id == e.id {
                        let d = ((at[0] - f.at[0]).powi(2) + (at[1] - f.at[1]).powi(2)).sqrt();
                        if d > 6.0 * self.ppp {
                            f.moved = true;
                        }
                        if f.moved {
                            self.steer.to = Some(self.cam.ring_at(at, ball_y));
                        }
                    }
                }
            }
            Phase::Up | Phase::Cancel => {
                if let Some(f) = self.finger.take() {
                    let t = if e.t.is_finite() { e.t } else { self.t };
                    if f.id == e.id && !f.moved && e.phase == Phase::Up && t - f.t < 0.45 {
                        self.tap(ctx, at);
                    }
                }
                self.steer.to = None;
            }
        }
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, _dt: f64) {
        let t = if t.is_finite() { t } else { self.t };
        if !self.started {
            self.started = true;
            // the opening ran up to 0 on its own clock: bring it to the shell's
            self.sea.shift(t);
            self.heard.flash = [t; ORCAS];
            self.heard.slap = [t; ORCAS];
            self.heard.boil = self.sea.boil;
            self.heard.eaten = self.sea.eaten;
            self.heard.gulls = self.sea.gulls();
        }
        self.t = t;
        let asks = self.net.take(&mut ctx.together, &mut self.sea, t);
        for seen in std::mem::take(&mut self.net.seen) {
            self.news(ctx, seen);
        }
        self.seat(ctx);
        let now = self.now();
        let me = self.me;
        let keeper = ctx.together.keeper();
        if keeper {
            for (by, a) in asks {
                if let Some(s) = self.sea.strike(by, a, now) {
                    Net::struck(&mut ctx.together, &s);
                }
            }
        }
        // the world moves on the shared clock's fixed steps, never by this phone's frames
        let offset = now - t;
        while let Some(ts) = self.sea.due(now) {
            self.sea.swim(me, self.steer, STEP, ts);
            self.net.friends(&mut self.sea, me, ts - offset, STEP);
            if keeper {
                self.sea.run(ts, STEP);
            } else {
                self.sea.follow(STEP);
            }
        }
        let ease = 1.0 - (-(t - self.cam_t).clamp(0.0, 0.25) / 1.4).exp();
        self.cam_t = t;
        self.cam.follow(
            self.sea.ring_r(),
            self.sea.depth(now),
            self.sea.boiling(now),
            ease,
        );
        self.listen(ctx);
        self.net.tell(&mut ctx.together, &self.sea, me, t);
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        let frame = (self.t * FRAMES).floor() as i64;
        let now = self.now();
        if frame != self.shot {
            self.shot = frame;
            self.lay(now);
            let slapflash = self
                .sea
                .slaps
                .iter()
                .map(|s| sea::pulse(now - s.t, 0.5))
                .fold(0.0, f64::max);
            let uni = Uni {
                size: [self.cam.w as f32, self.cam.h as f32],
                k: self.cam.k as f32,
                yc: self.cam.yc as f32,
                cx: self.cam.cx as f32,
                cy: self.cam.cy as f32,
                t: (now.rem_euclid(3600.0)) as f32,
                tilt: look::TILT as f32,
                ball: [
                    self.sea.dense as f32,
                    self.sea.boiling(now) as f32,
                    self.sea.depth(now) as f32,
                    self.sea.radius() as f32,
                ],
                misc: [
                    if self.still { 1.0 } else { 0.0 },
                    frame as f32,
                    slapflash as f32,
                    (self.ppp * 0.5) as f32,
                ],
            };
            self.stage.shoot(
                &ctx.gpu,
                &uni,
                &self.figs,
                &self.pieces.opaque,
                &self.pieces.air,
            );
        }
        let k = if self.still { 0.0 } else { 1.0 };
        let h = |n: i64| school::hash((n as u32).wrapping_mul(2654435761));
        let flicker = 1.0 + 0.025 * k * (h(frame) - 0.5);
        let weave = [
            (0.0009 * k * (h(frame + 11) - 0.5)) as f32,
            (0.0012 * k * (h(frame + 23) - 0.5)) as f32,
        ];
        let fade = (self.t / 0.6).clamp(0.0, 1.0);
        let p = [
            (frame.rem_euclid(10_000)) as f32,
            flicker as f32,
            if self.still { 1.0 } else { 0.0 },
            self.ppp as f32,
            weave[0],
            weave[1],
            if ctx.gpu.format.is_srgb() { 1.0 } else { 0.0 },
            fade as f32,
        ];
        self.stage
            .print(&ctx.gpu, target, [ctx.width, ctx.height], p);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn together(&self) -> Option<Together> {
        Some(Together::new("carousel", RING as u8))
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let now = self.now();
        let (c, r) = self.ball_on_screen(now);
        let pt = |p: [f64; 2]| [p[0] * 2.0 / self.ppp, p[1] * 2.0 / self.ppp];
        vec![
            ("ball".to_string(), pt(c)),
            ("left".to_string(), pt([c[0] - r - 60.0, c[1] + 30.0])),
            ("right".to_string(), pt([c[0] + r + 60.0, c[1] + 30.0])),
            ("water".to_string(), pt([c[0] + r * 0.4, c[1] + r + 140.0])),
        ]
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let a = self.anchors();
        let get = |n: &str| {
            a.iter()
                .find(|(k, _)| k == n)
                .map(|x| x.1)
                .unwrap_or([200.0, 450.0])
        };
        Some(info::Demo::new(
            words::DEMO,
            vec![
                info::Stroke::drag(0.4, 1.6, get("left"), get("right")),
                info::Stroke::tap(2.6, get("water")),
                info::Stroke::tap(3.6, get("ball")),
            ],
        ))
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(words::rules())
    }

    fn style(&self) -> Option<info::Style> {
        Some(words::STYLE)
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        words::museum()
    }

    fn switches(&self) -> Vec<toy_kit::switches::Switch> {
        toy_kit::switches::Switch::all(&words::RULES, &self.sea.on)
    }

    fn set_switch(&mut self, ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(o) = self.sea.on.get_mut(i) {
            *o = on;
            Net::switch(&mut ctx.together, i, on);
        }
    }
}

toy_kit::ios_shell!(Carousel);
