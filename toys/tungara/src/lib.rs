//! Túngara (a working title): túngara frogs calling in a puddle at Gamboa, Panama, at night. Each male
//! floats and calls a whine and then chucks; the females come to the calls they hear best; the
//! fringe-lipped bat comes to the chucks and the ripples (`pond.rs`). You are the front frog: tap to whine,
//! hold past the whine for chucks. Played together, each friend is a frog in the same puddle, on their
//! own phone (`room.rs`, `net.rs`); alone, the puddle's other males call.
//!
//! It is photographed as Harold Edgerton made his multiflash pictures (MIT, from 1931; *Quicker'n a Wink*,
//! 1940): an open shutter in the dark, a stroboscope firing, each flash adding one instant to the plate
//! (`plate.rs`, `scene.rs`, `look.rs`). It is heard on Voders, Bell Labs' speaking machine of 1939
//! (`voder.rs`).

pub mod bat;
pub mod flashes;
pub mod look;
pub mod net;
pub mod plate;
pub mod pond;
pub mod room;
pub mod scene;
pub mod voder;

use look::Look;
use net::Wire;
use plate::{Plate, FLASH_HZ};
use pond::{Event, Mode, Pond, NIGHT, RULES, SLOTS};
use scene::View;
use toy_kit::paint::Painter;
use toy_kit::{info, Ctx, Phase, PointerEvent, Synth, Toy};
use voder::{Ev, Sound};

/// Where it is: the puddles of Gamboa, by the Smithsonian's laboratory (lon, lat).
pub const PLACE: (f64, f64) = (-79.6986, 9.1167);

pub struct Tungara {
    pub(crate) pond: Pond,
    look: Look,
    plate: Plate,
    painter: Painter,
    sound: Sound,
    /// this phone's frog
    pub(crate) me: usize,
    /// the finger on the call now, and the call's number (for the friends)
    hold: Option<u64>,
    calls: u32,
    /// the last call number heard from each friend
    pub(crate) heard_n: [Option<u32>; SLOTS],
    pub(crate) sent_at: f64,
    /// what each frog was a frame ago (for what a friend's world changed)
    was: [(Mode, u8); SLOTS],
    flashed: Option<i64>,
    flashes: flashes::Flashes,
    spare: Vec<Event>,
    t: f64,
    size: [u32; 2],
    ppp: f64,
    still: bool,
}

impl Tungara {
    /// The view of one flash's exposure (half the screen).
    fn view(&self) -> View {
        View::new(self.plate.size[0] as f64, self.plate.size[1] as f64)
    }

    /// A point of the exposure (px) in points on the screen.
    fn pt(&self, q: [f32; 2]) -> [f64; 2] {
        let k = self.size[0] as f64 / self.plate.size[0].max(1) as f64 / self.ppp;
        [q[0] as f64 * k, q[1] as f64 * k]
    }

    /// Your frog on the screen (points).
    fn mine_pt(&self) -> [f64; 2] {
        let v = self.view();
        let c = v.place(0);
        self.pt(v.at(c[0], 0.5, c[1]))
    }

    /// Each frog's Voder, where its frog is in this view.
    fn mix(&self) {
        let v = self.view();
        for s in 0..SLOTS {
            let c = v.place(look::view_of(s, self.me));
            let g = (11.5 / c[1]).powf(0.85).clamp(0.12, 1.0) as f32;
            let pan = (c[0] / v.half(c[1]) * 0.7) as f32;
            self.sound.mix(s, g, pan);
        }
    }

    fn down(&mut self, ctx: &mut Ctx, e: &PointerEvent) {
        if self.hold.is_some() {
            return;
        }
        let me = self.me;
        match self.pond.frogs[me].mode {
            Mode::Calling => {
                if self.pond.begin(me, self.t, None) {
                    self.hold = Some(e.id);
                    self.calls = self.calls.wrapping_add(1);
                    ctx.together.send(Wire::Whine { n: self.calls }.text());
                }
            }
            Mode::Clasped => {
                if self.pond.kick(me, self.t) {
                    ctx.together.send(Wire::Kick.text());
                }
            }
            Mode::Gone | Mode::Coming => {}
        }
    }

    fn up(&mut self, ctx: &mut Ctx, e: &PointerEvent) {
        if self.hold != Some(e.id) {
            return;
        }
        self.hold = None;
        let c = self.pond.frogs[self.me].call.map(|c| c.chucks).unwrap_or(0);
        self.pond.finish(self.me, c);
        ctx.together.send(Wire::End { n: self.calls, c }.text());
    }

    /// What happened, heard and felt; and for a phone following a keeper, what the world's word changed.
    fn react(&mut self, ctx: &mut Ctx, events: &[Event], keep: bool) {
        let ripples = self.pond.on[pond::RIPPLES];
        for e in events {
            match *e {
                Event::Call { slot, .. } => {
                    self.sound.play(Ev::Whine { slot: slot as u8 });
                    if ripples {
                        self.look.ripple(slot, None, self.t, 1.0);
                    }
                }
                Event::Chuck { slot } => {
                    self.sound.play(Ev::Chuck { slot: slot as u8 });
                    self.look.played[slot] = self.look.played[slot].saturating_add(1);
                    if ripples {
                        self.look.ripple(slot, None, self.t, 0.75);
                    }
                }
                Event::Kick { slot } => self.sound.play(Ev::Kick { slot: slot as u8 }),
                Event::Taken { slot } => self.taken(ctx, slot),
                Event::Clasp { slot } | Event::Nest { slot } if slot == self.me => ctx.haptic(),
                _ => {}
            }
        }
        if !keep {
            for s in 0..SLOTS {
                let (m, n) = self.was[s];
                let (mode, nests) = (self.pond.frogs[s].mode, self.pond.frogs[s].nests);
                if m != Mode::Gone && mode == Mode::Gone {
                    self.taken(ctx, s);
                }
                if s == self.me && ((m != Mode::Clasped && mode == Mode::Clasped) || nests > n) {
                    ctx.haptic();
                }
            }
        }
        for s in 0..SLOTS {
            self.was[s] = (self.pond.frogs[s].mode, self.pond.frogs[s].nests);
        }
    }

    /// A friend coming or going, seen and heard: their lamp, a ring on the water, a splash; a friend
    /// gone leaves a frog that slips under (the keeper's word), and after a while a male of the pond's swims in.
    fn comings(&mut self, ctx: &mut Ctx, now: f64, moved: bool) {
        let (came, went) = self.look.friends(&self.pond.people, self.me, now, moved);
        let keep = ctx.together.keeper();
        for s in 0..SLOTS {
            if (came | went) & (1 << s) != 0 {
                self.sound.play(Ev::Kick { slot: s as u8 });
            }
            if went & (1 << s) != 0 && keep {
                self.pond.leave(s, now);
            }
        }
    }

    fn taken(&mut self, ctx: &mut Ctx, slot: usize) {
        if self.look.sinking(slot, self.t) {
            return;
        }
        self.sound.play(Ev::Swoop);
        if slot == self.me {
            self.hold = None;
            ctx.haptic();
        }
    }

    /// The stroboscope fires: the puddle painted as it is now, kept for the plate.
    fn flash(&mut self) {
        let v = self.view();
        // (at the flash's own instant, not the frame's: so the flashes find a moving thing evenly spaced
        // whatever the frame rate)
        let at = self
            .flashed
            .map(|f| f as f64 / FLASH_HZ)
            .filter(|a| (0.0..1.0 / FLASH_HZ).contains(&(self.t - a)))
            .unwrap_or(self.t);
        self.look
            .paint(&mut self.painter, &v, &self.pond, self.me, at);
        self.flashes.take(&mut self.painter);
    }

    /// The bat's nearness and the rain, for the hiss.
    fn ears(&self) {
        let near = match self.pond.bat {
            Some(b) => match b.phase {
                pond::Phase::Circle => 0.35,
                pond::Phase::Stalk => 0.35 + 0.65 * (b.age / pond::STALK).min(1.0),
                pond::Phase::Leave => (1.0 - b.age / pond::LEAVE).max(0.0) * 0.6,
            },
            None => 0.0,
        };
        self.sound.bat.set(near as f32);
        self.sound.rain.set(look::rain(self.pond.clock) as f32);
    }
}

impl Toy for Tungara {
    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.plate.ready()
    }

    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let size = [ctx.width.max(1), ctx.height.max(1)];
        let mut pond = Pond::new(0x7A6A_2026);
        // it opens some way into the night: the chorus going, a female on her way (the world's clock run
        // up to this toy's start at 0)
        let mut t = -14.0;
        pond.people = [false; SLOTS];
        while t < 0.0 {
            t += 1.0 / 30.0;
            pond.step(t, 1.0 / 30.0, true);
        }
        pond.events.clear();
        for f in &mut pond.frogs {
            f.call = None;
            f.plan = None;
        }
        pond.people[0] = true;
        let me = Tungara {
            pond,
            look: Look::default(),
            plate: Plate::new(&ctx.gpu, size),
            painter: Painter::new(&ctx.gpu),
            sound: Sound::default(),
            me: 0,
            hold: None,
            calls: 0,
            heard_n: [None; SLOTS],
            sent_at: -1.0,
            was: [(Mode::Calling, 0); SLOTS],
            flashed: None,
            flashes: flashes::Flashes::default(),
            spare: Vec::with_capacity(32),
            t: 0.0,
            size,
            ppp: ctx.ppp,
            still: ctx.reduce_motion,
        };
        me.mix();
        Ok(me)
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size = [ctx.width.max(1), ctx.height.max(1)];
        self.ppp = ctx.ppp;
        self.plate.resize(&ctx.gpu, self.size);
        self.flashes.forget();
        self.flash();
        self.mix();
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.still = ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        match e.phase {
            Phase::Down => self.down(ctx, &e),
            Phase::Move => {}
            Phase::Up | Phase::Cancel => self.up(ctx, &e),
        }
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        self.t = t;
        let old_me = self.me;
        self.news(ctx, t);
        let moved = self.me != old_me;
        if moved {
            self.mix();
            self.hold = None;
        }
        self.comings(ctx, t, moved);
        self.hear(ctx, t);
        if self.hold.is_some() {
            self.pond.chuck(self.me, t);
        }
        let keep = ctx.together.keeper();
        self.pond.step(t, dt, keep);
        // (the frame's events, traded for last frame's emptied list: nothing made anew each frame)
        let mut events = std::mem::take(&mut self.spare);
        events.clear();
        std::mem::swap(&mut events, &mut self.pond.events);
        self.react(ctx, &events, keep);
        self.tell(ctx, t, &events);
        self.spare = events;
        for s in self.look.due_chucks(&self.pond, self.me, t) {
            self.sound.play(Ev::Chuck { slot: s as u8 });
            if self.pond.on[pond::RIPPLES] {
                self.look.ripple(s, None, t, 0.75);
            }
        }
        if look::rain(self.pond.clock) > 0.0 {
            let v = self.view();
            for _ in 0..2 {
                if self.pond.rng.uniform() < look::rain(self.pond.clock) * 0.7 {
                    let z = 8.0 + self.pond.rng.uniform() * 46.0;
                    let x = (self.pond.rng.uniform() * 2.0 - 1.0) * v.half(z);
                    self.look.ripple(SLOTS, Some([x, z]), t, 0.45);
                }
            }
        }
        let v = self.view();
        self.look.follow(&self.pond, &v, self.me, t, dt);
        self.look.age(t);
        self.look.lamps(dt);
        self.ears();
        let f = (t * FLASH_HZ).floor() as i64;
        if self.flashed != Some(f) {
            self.flashed = Some(f);
            self.flash();
        }
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        let v = self.view();
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.flashes
            .expose(&ctx.gpu, &mut enc, &mut self.painter, &mut self.plate);
        let grain = if self.still {
            1.0
        } else {
            ((self.t * 24.0).floor() % 997.0) as f32
        };
        let u = [
            grain,
            look::dawn(self.pond.clock) as f32,
            if self.still { 1.0 } else { 0.0 },
            self.ppp as f32,
            (v.hy / v.h) as f32 - 0.01,
            0.0,
            0.0,
            0.0,
        ];
        self.plate
            .render(&ctx.gpu, &mut enc, target, [ctx.width, ctx.height], u);
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn together(&self) -> Option<toy_kit::together::Together> {
        Some(toy_kit::together::Together::new("tungara", 4))
    }

    fn save(&self) -> Option<String> {
        Some(format!(
            "{} {} {}",
            self.pond.clock, self.pond.night, self.pond.frogs[self.me].nests
        ))
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        let v: Vec<f64> = saved
            .split_whitespace()
            .filter_map(|s| s.parse().ok())
            .filter(|x: &f64| x.is_finite())
            .collect();
        if v.len() == 3 {
            self.pond.clock = v[0].clamp(0.0, NIGHT - 20.0);
            self.pond.night = v[1].clamp(0.0, 1e6) as u32;
            self.pond.frogs[self.me].nests = v[2].clamp(0.0, 9.0) as u8;
        }
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        vec![
            ("frog".to_string(), self.mine_pt()),
            (
                "pond".to_string(),
                self.pt([
                    self.plate.size[0] as f32 * 0.5,
                    self.plate.size[1] as f32 * 0.6,
                ]),
            ),
        ]
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let at = self.mine_pt();
        Some(info::Demo::new(
            "Frogs calling at night. Tap to call; hold to add chucks.",
            vec![
                info::Stroke::tap(0.4, at),
                info::Stroke::hold(2.2, 0.75, at),
            ],
        ))
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "Túngara frogs at a puddle in Gamboa, Panama. Each male calls a whine, then chucks, in his rivals' silences. A whine laid over a chuck hides it.",
            "Females come to the chucks they can hear. So do fringe-lipped bats, and to the ripples a call leaves. The rules are above: what if no bat came?",
            "Tap to call; hold to add chucks. When the bat comes, keep still.",
        ]))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "Quicker'n a Wink",
            maker: "Harold Edgerton",
            place: "MIT, Cambridge, Massachusetts",
            year: 1940,
        })
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        museum()
    }

    fn switches(&self) -> Vec<toy_kit::switches::Switch> {
        toy_kit::switches::Switch::all(&RULES, &self.pond.on)
    }

    fn set_switch(&mut self, ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(o) = self.pond.on.get_mut(i) {
            *o = on;
            ctx.together.send(Wire::Rule { i: i as u8, v: on }.text());
        }
    }
}

/// The museum card (`Toy::museum`), free so a host reads it without opening the toy (Terra's wings).
pub fn museum() -> Vec<info::Exhibit> {
    use toy_kit::info::Exhibit;
    vec![
        Exhibit::look(
            "Quicker'n a Wink",
            "Harold Edgerton with Pete Smith, MGM, 1940",
            "An open shutter in a dark room and a stroboscope firing again and again: each flash adds one instant to the same picture.",
        ).at(-71.09, 42.36)
        .see("Read about the film", "https://en.wikipedia.org/wiki/Quicker%27n_a_Wink"),
        Exhibit::sound(
            "The Voder",
            "Homer Dudley, Bell Labs, 1939",
            "A buzz or a hiss through ten filters, each opened by a key, the pitch on a foot pedal. Here each frog has one.",
        ).at(-74.01, 40.74)
        .see("Read about the Voder", "https://en.wikipedia.org/wiki/Voder"),
        Exhibit::real(
            "Female preferences for more elaborate signals",
            "Luke Larter and Michael Ryan, 2023",
            "In bigger choruses a rival's whine covers more chucks. Females then prefer calls with more of them.",
        ).here()
        .see("Read the paper", "https://par.nsf.gov/servlets/purl/10554926"),
        Exhibit::place(
            "Gamboa, Panama",
            "On the Chagres River, where it feeds Lake Gatun",
            "The frogs call at night from puddles around the town. The Smithsonian has a laboratory there.",
        )
        .see("Read about Gamboa", "https://en.wikipedia.org/wiki/Gamboa,_Panama"),
    ]
}

toy_kit::ios_shell!(Tungara);
