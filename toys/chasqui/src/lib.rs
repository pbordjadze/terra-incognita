//! Chasqui (a working title): the relay runners of the Inca road between Cusco and Quito. A message (a
//! quipu and a few words) goes from hut to hut, a runner a stage: hold to run hard, let go to get your
//! breath back, tap to blow the conch so the next runner is out and running when you reach him, and give
//! him the words with breath to say them, or they change (`relay.rs`). Six pages, Cusco to Quito; in by
//! sunset, whole, and the message is hung with the others. Friends on their own phones run the stages in
//! turn (`net.rs`); alone, the road's own runners wait at the huts and you carry every stage.
//!
//! Drawn as Mario Acha made *El mito de Inkarri* (Lima, 1977): Guaman Poma's drawings of the Nueva corónica
//! (1615) laid as cut pieces on plates and moved for stop motion, shot on high-contrast black-and-white
//! 35 mm (`ink.rs`, `figure.rs`, `scenery.rs`, `page.rs`, `film.wgsl`); its sound a percussionist's score
//! with the road's conchs and flute (`sound.rs`).

pub mod closeup;
pub mod figure;
pub mod fore;
pub mod ink;
pub mod letters;
pub mod marks;
pub mod net;
pub mod page;
pub mod places;
pub mod relay;
pub mod road;
pub mod scenery;
pub mod sound;

use ink::{Ink, InkPass};
use net::Net;
use page::{Call, Leaver, Scene, CALL_S, LEAVE_S};
use relay::{Phase, Relay, CORDS, JOG, RULES};
use road::{Kind, LEN};
use scenery::Frame;
use sound::{Ears, Sound, CONCH_HZ};
use std::sync::Arc;
use toy_kit::backdrop::{Backdrop, BackdropParams};
use toy_kit::switches::Switch;
use toy_kit::together::Together;
use toy_kit::{info, Ctx, Phase as Touch, PointerEvent, Synth, Toy};

/// Where it is: the road at Cusco (lon, lat).
pub const PLACE: (f64, f64) = (-71.97, -13.52);
/// Drawings a second (the stop motion is shot on ones).
const DRAWINGS_HZ: f64 = 24.0;
/// How many may play at once.
const MOST: u8 = 4;
/// A touch shorter than this is a tap (the conch), longer a hold (running).
const TAP_S: f64 = 0.22;

pub struct Chasqui {
    relay: Relay,
    net: Net,
    ink: Ink,
    pass: InkPass,
    film: Backdrop,
    plate: wgpu::TextureView,
    ears: Arc<Ears>,
    sound: Option<Sound>,
    t: f64,
    drawn: Option<i64>,
    motion: bool,
    size: [u32; 2],
    ppp: f32,
    /// The camera: the world point at the frame's anchor.
    cam: [f32; 2],
    /// Fingers down now, and when the first came down.
    fingers: u32,
    down_at: f64,
    calls: Vec<Call>,
    leavers: Vec<Leaver>,
    here_for: [f32; 8],
    /// A word being shown changing, and the cords already changed when last looked (and in which round).
    knot: Option<closeup::Knot>,
    knot_was: ([bool; CORDS], u32),
    /// Time not yet stepped (s).
    owed: f32,
}

fn plate_texture(ctx: &Ctx) -> wgpu::TextureView {
    ctx.gpu
        .texture(&wgpu::TextureDescriptor {
            label: Some("chasqui-plate"),
            size: wgpu::Extent3d {
                width: ctx.width.max(1),
                height: ctx.height.max(1),
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: ctx.gpu.format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        })
        .create_view(&Default::default())
}

/// The round the toy opens on: a runner already out from Cusco, a little way down the first stage.
pub fn opening() -> Relay {
    let mut r = Relay::new(0, 0x1532_0001);
    r.giver.x = 3.2;
    r.giver.v = JOG;
    r.giver.stride = 0.3;
    r.day = 4.0;
    r
}

impl Chasqui {
    fn frame(&self) -> Frame {
        Frame::new(self.size[0] as f32, self.size[1] as f32, self.cam)
    }

    /// The camera follows the quipu: the giver, or the pair as the words are given.
    fn follow(&mut self, dt: f32) {
        let r = &self.relay;
        let mut x = r.giver.x + 0.15;
        if let Phase::Pass { .. } = r.phase {
            x = (r.giver.x + r.receiver.x) * 0.5;
        }
        if let Phase::Arrive { .. } = r.phase {
            x = r.giver.x;
        }
        let y = r.stage.height(x);
        let jump = (x - self.cam[0]).abs() > 4.0;
        if jump || !self.motion {
            self.cam = [x, y];
        } else {
            let k = (dt * 5.0).min(1.0);
            self.cam[0] += (x - self.cam[0]) * k;
            self.cam[1] += (y - self.cam[1]) * (dt * 2.5).min(1.0);
        }
    }

    /// The conch blown here.
    fn blow(&mut self, ctx: &mut Ctx) {
        let me = self.relay.me;
        let x = self.relay.mine().map_or(self.relay.giver.x, |m| m.x);
        if ctx.together.keeper() || !ctx.together.with_friends() {
            self.relay.conch(Some(me), x);
        } else if self.relay.giver.seat == Some(me) {
            // (the keeper will say whether it was heard; your breath goes now)
            let b = &mut self.relay.giver.breath;
            *b = (*b - 0.06 * self.relay.on[relay::TIRE] as u8 as f32).max(0.0);
        }
        self.net.conch(&mut ctx.together, &self.relay, x);
        self.heard_conch(Some(me));
        ctx.haptic();
    }

    fn heard_conch(&mut self, seat: Option<u8>) {
        self.calls.retain(|c| c.seat != seat);
        self.calls.push(Call { seat, age: 0.0 });
        self.ears.conch[horn(seat)].add(1.0);
    }

    /// What the relay and the line said this frame, for the sound, the haptics and the pictures.
    fn react(&mut self, ctx: &mut Ctx, h: relay::Happened, heard: net::Heard) {
        let me = self.relay.me;
        if let Some((seat, _)) = h.conch {
            self.heard_conch(seat);
        }
        for s in heard.conchs {
            self.heard_conch(s);
        }
        self.comings(&heard.came, &heard.went);
        if h.pass || heard.pass.is_some() {
            self.words_given(ctx);
        }
        if h.stumble {
            self.ears.stumble.add(1.0);
        }
        if h.arrive || heard.arrive {
            // the keeper of quipus reads the message out: its phrase again, as it came in
            self.words_given(ctx);
            for s in self.relay.here.clone() {
                self.ears.conch[horn(Some(s))].add(2.0);
            }
            let (whole, day) = self.relay.result().unwrap_or((true, true));
            self.ears.arrive.set(match (whole, day) {
                (true, true) => 2.0,
                (false, false) => 0.5,
                _ => 1.0,
            });
            ctx.haptic();
        }
        if h.passed || heard.passed || h.round || heard.round {
            self.calls.retain(|c| c.seat == Some(me));
        }
        self.footfalls(&h);
    }

    /// Each footfall on its own drum: yours, a friend's, the road's.
    fn footfalls(&mut self, h: &relay::Happened) {
        let me = self.relay.me;
        for (i, s) in h.steps.iter().enumerate() {
            if let Some(seat) = s {
                let ear = match seat {
                    Some(x) if *x == me => &self.ears.step_me,
                    Some(_) => &self.ears.step_friend,
                    None => &self.ears.step_road,
                };
                if i == 0 || seat.is_some() {
                    ear.add(1.0);
                }
            }
        }
    }

    /// The words given: the flute's phrase, a sour note for each changed word.
    fn words_given(&mut self, ctx: &mut Ctx) {
        let me = self.relay.me;
        let mut packed = 0u32;
        for (i, k) in self.relay.knots.iter().enumerate().take(CORDS) {
            packed |= ((*k as u32) % 5) << (3 * i);
        }
        let wrong = self
            .relay
            .changed
            .iter()
            .enumerate()
            .fold(0u32, |a, (i, c)| a | ((*c as u32) << i));
        self.ears.notes.set(packed as f32);
        self.ears.wrong.set(wrong as f32);
        self.ears.phrase.add(1.0);
        if self.relay.giver.seat == Some(me) || self.relay.receiver.seat == Some(me) {
            ctx.haptic();
        }
    }

    /// Friends who came and went: a greeting, or a leaver walking off.
    fn comings(&mut self, came: &[u8], went: &[(u8, Option<f32>)]) {
        let me = self.relay.me;
        for &s in came {
            if let Some(f) = self.here_for.get_mut(s as usize) {
                *f = 0.0;
            }
            self.ears.hail[horn(Some(s))].add(1.0);
            self.calls.push(Call {
                seat: Some(s),
                age: -0.5,
            });
        }
        for &(s, x) in went {
            if s == me {
                continue;
            }
            if let Some(x) = x {
                if self.leavers.len() < 6 {
                    self.leavers.push(Leaver {
                        seat: s,
                        x,
                        age: 0.0,
                    });
                }
            }
            self.ears.hail[horn(Some(s))].add(-1.0);
        }
    }

    /// A cord newly tangled, on any phone (decided here, or by the keeper's word): the close-up, the
    /// cord's sound, a tap in the hand.
    fn knots(&mut self, ctx: &mut Ctx) {
        let r = &self.relay;
        let (was, round) = self.knot_was;
        let now = r.changed;
        self.knot_was = (now, r.round);
        if round != r.round {
            return;
        }
        let fresh: [bool; CORDS] = std::array::from_fn(|i| now[i] && !was[i]);
        if fresh.iter().any(|c| *c) {
            let running = r.phase == Phase::Run;
            self.knot = Some(closeup::Knot {
                age: 0.0,
                fresh,
                running,
                at: None,
            });
            self.ears.knot.add(1.0);
            ctx.haptic();
        }
    }

    fn listen(&mut self) {
        let r = &self.relay;
        let tired = r
            .mine()
            .filter(|m| m.v > 0.2)
            .map_or(0.0, |m| 1.0 - m.breath);
        self.ears.tired.set(tired);
        let wind = match r.stage.kind {
            Kind::Puna => 0.85,
            Kind::Volcano => 0.7,
            Kind::Bridge => 0.55,
            _ => 0.35,
        };
        self.ears.wind.set(wind);
        let sway = if r.stage.on_bridge(r.giver.x) {
            r.giver.sway
        } else {
            0.0
        };
        self.ears.sway.set(sway);
    }

    fn age(&mut self, dt: f32) {
        for c in self.calls.iter_mut() {
            c.age += dt;
        }
        self.calls.retain(|c| c.age < CALL_S);
        for l in self.leavers.iter_mut() {
            l.age += dt;
        }
        self.leavers.retain(|l| l.age < LEAVE_S);
        if let Some(k) = self.knot.as_mut() {
            k.age += dt;
            if k.age > closeup::KNOT_S {
                self.knot = None;
            }
        }
        for f in self.here_for.iter_mut() {
            *f = (*f + dt).min(99.0);
        }
    }
}

/// Which conch a seat blows (its tunic's), the road's own last.
fn horn(seat: Option<u8>) -> usize {
    seat.map_or(CONCH_HZ.len() - 1, |s| (s % 4) as usize)
}

impl Toy for Chasqui {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let plate = plate_texture(ctx);
        let ears = Arc::new(Ears::default());
        Ok(Chasqui {
            relay: opening(),
            net: Net::default(),
            ink: Ink::default(),
            pass: InkPass::new(&ctx.gpu, ctx.gpu.format),
            film: Backdrop::textured(&ctx.gpu, "chasqui-film", include_str!("film.wgsl"), &plate),
            plate,
            sound: Some(Sound::new(ears.clone())),
            ears,
            t: 0.0,
            drawn: None,
            motion: !ctx.reduce_motion,
            size: [ctx.width, ctx.height],
            ppp: ctx.ppp as f32,
            cam: [3.35, 0.0],
            fingers: 0,
            down_at: 0.0,
            calls: Vec::with_capacity(8),
            leavers: Vec::with_capacity(6),
            here_for: [99.0; 8],
            knot: None,
            knot_was: ([false; CORDS], 0),
            owed: 0.0,
        })
    }

    // (both pipelines made on threads of their own; `&`, not `&&`, so both are polled)
    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.pass.ready() & self.film.ready()
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size = [ctx.width, ctx.height];
        self.ppp = ctx.ppp as f32;
        self.plate = plate_texture(ctx);
        self.film = Backdrop::textured(
            &ctx.gpu,
            "chasqui-film",
            include_str!("film.wgsl"),
            &self.plate,
        );
        self.drawn = None;
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.motion = !ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        match e.phase {
            Touch::Down => {
                if self.fingers == 0 {
                    self.down_at = self.t;
                }
                self.fingers += 1;
            }
            Touch::Up | Touch::Cancel => {
                self.fingers = self.fingers.saturating_sub(1);
                if self.fingers == 0 && e.phase == Touch::Up && self.t - self.down_at < TAP_S {
                    self.blow(ctx);
                }
            }
            Touch::Move => {}
        }
    }

    fn paused(&mut self) {
        self.fingers = 0;
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        let dt = (dt as f32).clamp(0.0, 0.1);
        self.t = t;
        // (a tap is the conch: a finger only runs once it has been down longer than a tap)
        let hold = self.fingers > 0 && t - self.down_at >= TAP_S;
        let heard = self.net.tick(&mut ctx.together, &mut self.relay, t, hold);
        let keeper = ctx.together.keeper() || !ctx.together.with_friends();
        let h = self.relay.advance(&mut self.owed, dt, hold, keeper);
        self.react(ctx, h, heard);
        self.knots(ctx);
        self.listen();
        self.follow(dt);
        self.age(dt);
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        let d = (self.t * DRAWINGS_HZ).floor() as i64;
        if self.drawn != Some(d) {
            self.ink.clear();
            let scene = Scene {
                relay: &self.relay,
                frame: self.frame(),
                t: self.t as f32,
                calls: &self.calls,
                leavers: &self.leavers,
                here_for: &self.here_for,
                knot: self.knot,
            };
            let at = page::page(&mut self.ink, &scene);
            if let Some(k) = self.knot.as_mut() {
                k.at = at;
            }
            self.pass
                .draw(&ctx.gpu, &mut enc, &self.plate, self.size, &self.ink);
            self.drawn = Some(d);
        }
        let m = if self.motion { 1.0 } else { 0.0 };
        let params = BackdropParams {
            time: self.t as f32,
            scale: 1.0,
            center: [0.0, 0.0],
            p: [(d % 1009) as f32 * m, 1.0, self.ppp, m, 0.0, 0.0, 0.0, 0.0],
        };
        self.film
            .render(&ctx.gpu, &mut enc, target, self.size, &params);
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        self.sound.take().map(|s| Box::new(s) as Box<dyn Synth>)
    }

    fn save(&self) -> Option<String> {
        let tally: String = self
            .relay
            .tally
            .iter()
            .map(|t| char::from(b'0' + (t & 3)))
            .collect();
        Some(format!(
            "{} {} {}",
            self.relay.round,
            self.relay.seed,
            if tally.is_empty() { "-" } else { &tally }
        ))
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        let parts: Vec<&str> = saved.split_whitespace().collect();
        let [round, seed, tally] = parts[..] else {
            return;
        };
        let (Ok(round), Ok(seed)) = (round.parse::<u32>(), seed.parse::<u32>()) else {
            return;
        };
        let tally: Vec<u8> = if tally == "-" {
            Vec::new()
        } else {
            tally
                .bytes()
                .filter(|b| (b'0'..=b'3').contains(b))
                .map(|b| b - b'0')
                .collect()
        };
        if round >= 100_000 || tally.len() > relay::TALLY {
            return;
        }
        if round != self.relay.round || seed != self.relay.seed {
            let (on, here, me) = (self.relay.on, self.relay.here.clone(), self.relay.me);
            self.relay = Relay::new(round, seed);
            self.relay.on = on;
            self.relay.here = here;
            self.relay.me = me;
            self.relay.giver.seat = Some(me);
            self.relay.giver.x = 3.2;
            self.relay.giver.v = JOG;
            self.relay.day = 4.0;
            self.cam = [3.35, 0.0];
        }
        self.relay.tally = tally;
    }

    fn together(&self) -> Option<Together> {
        Some(Together::new("chasqui", MOST))
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let f = self.frame();
        let k = self.ppp.max(0.1) as f64;
        let pt = |p: [f32; 2]| [p[0] as f64 / k, p[1] as f64 / k];
        let r = &self.relay;
        vec![
            ("road".into(), pt([f.w * 0.5, f.t + (f.b - f.t) * 0.45])),
            (
                "runner".into(),
                pt(f.at(r.giver.x, r.stage.height(r.giver.x) + 0.5, 1.0)),
            ),
            ("hut".into(), pt(f.at(LEN, 0.5, 1.0))),
        ]
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let f = self.frame();
        let k = self.ppp.max(0.1) as f64;
        let at = [f.w as f64 * 0.5 / k, (f.t + (f.b - f.t) * 0.45) as f64 / k];
        Some(info::Demo::new(
            "Relay runners on the Inca road. Hold to run, tap to blow the conch.",
            vec![info::Stroke::hold(0.5, 2.2, at), info::Stroke::tap(3.4, at)],
        ))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "El mito de Inkarri",
            maker: "Mario Acha",
            place: "Lima",
            year: 1977,
        })
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "Chasquis ran the Inca road between Cusco and Quito, hut to hut, passing on a quipu and a few spoken words.",
            "Why were the stages so short? Each was as far as a runner could go fast without tiring. The rules are above: what if no one tired?",
            "Hold to run, tap to blow the conch. Breathless, you change the words: watch the quipu's cords.",
            "With friends, each runs a stage in turn.",
        ]))
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        museum()
    }

    fn switches(&self) -> Vec<Switch> {
        Switch::all(&RULES, &self.relay.on)
    }

    fn set_switch(&mut self, ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(r) = self.relay.on.get_mut(i) {
            *r = on;
            self.net.switch(&mut ctx.together, i, on);
        }
    }
}

/// The museum card (`Toy::museum`), free so a host reads it without opening the toy (Terra's wings).
pub fn museum() -> Vec<info::Exhibit> {
    use info::Exhibit;
    vec![
        Exhibit::look(
            "El mito de Inkarri",
            "Mario Acha, Lima, 1977",
            "Guaman Poma's drawings of 1615, made into photographic collages and moved a frame at a time on acetates, in black and white.",
        ).at(-77.04, -12.05)
        .see("Read about the film", "https://ars.electronica.art/newdigitaldeal/?p=6134"),
        Exhibit::sound(
            "The pututu",
            "Chavín de Huántar, Peru",
            "Conch shells cut for blowing. Each of Chavín's holds one steady note, and two played near in pitch beat against each other.",
        ).at(-77.18, -9.59)
        .see("Read the acoustics study", "https://ccrma.stanford.edu/groups/chavin/pututus.html"),
        Exhibit::real(
            "The chasquis",
            "Guaman Poma, Nueva corónica, 1615",
            "He drew the runner with a white feather on his head, so the next could see him from far off, and a conch to call him.",
        ).here()
        .see("See his drawing", "https://poma.kb.dk/permalink/2006/poma/352/en/text/"),
        Exhibit::place(
            "The Qhapaq Ñan",
            "Colombia to Chile and Argentina",
            "A World Heritage Site since 2014, the road crosses six countries. Stretches of it are still walked, the Inca Trail to Machu Picchu among them.",
        )
        .see("Read about the road", "https://en.wikipedia.org/wiki/Inca_road_system"),
    ]
}

toy_kit::ios_shell!(Chasqui);
