//! The Rut (a working title): two red deer stags on the glen floor at Kilmory, on the Isle of Rùm, in the
//! October rut, seen from the hill above, one for each of two people on one phone. Each player's half is
//! their stag's. They roar at each other (a tap is a roar; a roar costs breath), and the one that keeps
//! roaring faster is believed and the other gives way; if neither can, they walk side by side, then turn
//! in, lock antlers and push (hold, and push or tap toward the middle), and the one pushed back turns and
//! runs. First to three hinds. Before anyone touches, and in a half no finger has landed in, the stags
//! play themselves (`duel.rs`).
//!
//! It is drawn as Norman McLaren made *A Phantasy* (NFB, Montreal, 1952): one pastel drawing on card,
//! changed a little between exposures and joined state to state by a chain of mixes, the old state fading
//! out over the frames the new one fades in. Here the glen floor is drawn once and kept, the stags and
//! their breath drawn again in pastel for every state (`pastel.rs`), and the rostrum camera mixes each
//! state into the next (`camera.rs`). The sound is Maurice Blackburn's score for it: saxophones and
//! animated sound shot from cards (`sound.rs`).

pub mod camera;
pub mod duel;
pub mod pastel;
pub mod sound;

use camera::{Camera, Shot};
use duel::{Duel, Ev, Phase as DPhase, Rng};
use pastel::{Chalk, Pose, View};
use toy_kit::layer::Layer;
use toy_kit::paint::Painter;
use toy_kit::rounds::{self, Event, Match, Outcome, Rules, Stage};
use toy_kit::seats::Seats;
use toy_kit::{info, Ctx, Phase, PointerEvent, Synth, Toy};

/// Where it is: Kilmory Glen, Isle of Rùm (lon, lat).
pub const PLACE: (f64, f64) = (-6.355, 57.05);

/// A state of the drawing lasts this long (s): each is mixed into the next over all of it.
const STATE: f64 = 0.125;
/// The same under Reduce Motion: fewer, slower changes.
const STATE_STILL: f64 = 0.4;
/// A player whose half has had no finger for this long (s) hands their stag back to itself.
const IDLE: f64 = 6.0;

/// A finger down: its seat and how far toward the middle it was (points, the seat's own frame).
#[derive(Clone, Copy)]
struct Finger {
    id: u64,
    seat: usize,
    toward: f64,
}

pub struct Rut {
    seats: Seats,
    view: View,
    m: Match,
    duel: Duel,
    /// a seat a finger has landed in this match: its stag is the player's, not self-played
    human: [bool; 2],
    /// when a finger last came down in each seat (a player who has gone hands it back to its stag)
    touched: [f64; 2],
    fingers: Vec<Finger>,
    /// whether the round being played has been scored
    scored: bool,
    sound: sound::Sound,
    painter: Painter,
    ground: Layer,
    sheets: [Layer; 2],
    camera: Camera,
    /// the sheet with the newest state, when it was drawn, its number; the floor drawn yet
    cur: usize,
    state_t: f64,
    state_n: u64,
    due: bool,
    ground_drawn: bool,
    t: f64,
    size: [u32; 2],
    ppp: f64,
    still: bool,
    /// the clock when a self-played contest ended (for the next)
    rest_t: f64,
}

impl Rut {
    fn points(&self) -> [f64; 2] {
        [
            self.size[0] as f64 / self.ppp,
            self.size[1] as f64 / self.ppp,
        ]
    }

    fn lay_out(&mut self, ctx: &Ctx) {
        self.size = [ctx.width.max(1), ctx.height.max(1)];
        self.ppp = if ctx.ppp.is_finite() && ctx.ppp > 0.0 {
            ctx.ppp
        } else {
            1.0
        };
        let p = self.points();
        self.seats.resize(p);
        self.view = View::new(&self.seats, self.ppp);
    }

    fn make_sheets(&mut self, ctx: &Ctx) {
        self.ground = Layer::new(&ctx.gpu, self.size);
        self.sheets = [
            Layer::new(&ctx.gpu, self.size),
            Layer::new(&ctx.gpu, self.size),
        ];
        self.camera
            .sheets(&ctx.gpu, [&self.sheets[0].view, &self.sheets[1].view]);
        self.ground_drawn = false;
        self.due = true;
    }

    fn period(&self) -> f64 {
        if self.still {
            STATE_STILL
        } else {
            STATE
        }
    }

    /// Whether the stags are playing themselves (no match on).
    fn alone(&self) -> bool {
        match self.m.stage() {
            Stage::Ready => true,
            Stage::Won { for_s, .. } => for_s > 4.0,
            _ => false,
        }
    }

    fn match_events(&mut self, ctx: &mut Ctx) {
        for e in self.m.take_events() {
            match e {
                Event::Started(_) => {
                    self.duel.reset();
                    self.scored = false;
                }
                Event::Beat(_) => self.sound.hit(sound::Hit::Beat { last: false }),
                Event::Go => {
                    self.sound.hit(sound::Hit::Beat { last: true });
                    self.duel.begin();
                    self.scored = false;
                }
                Event::Point(Outcome::Seat(i)) => {
                    self.sound.hit(sound::Hit::Point { i });
                    ctx.haptic();
                }
                Event::Won(_) => ctx.haptic(),
                _ => {}
            }
        }
    }

    fn duel_events(&mut self, ctx: &mut Ctx) {
        for e in self.duel.events.drain(..) {
            match e {
                Ev::Roar { i, strength } => self.sound.hit(sound::Hit::Roar {
                    i,
                    strength: strength as f32,
                }),
                Ev::Clash { hard } => {
                    self.sound.hit(sound::Hit::Clash { hard: hard as f32 });
                    ctx.haptic();
                }
                Ev::Shove { i, hard } => self.sound.hit(sound::Hit::Shove {
                    i,
                    hard: hard as f32,
                }),
                Ev::Step { i, hard } => self.sound.hit(sound::Hit::Step {
                    i,
                    hard: hard as f32,
                }),
                Ev::Broke { .. } => {}
            }
        }
    }

    /// The stags play themselves: a contest, a rest, the next.
    fn self_play(&mut self, t: f64) {
        self.duel.own = [true, true];
        match self.duel.phase {
            DPhase::Wait if t - self.rest_t > 1.2 => self.duel.begin(),
            DPhase::Run { .. } if self.duel.phase_t > 3.2 => {
                self.duel.reset();
                self.rest_t = t;
            }
            _ => {}
        }
    }

    fn pose(&self, i: usize) -> Pose {
        let s = &self.duel.stags[i];
        let lower = match self.duel.phase {
            DPhase::Lock => 1.0,
            DPhase::Walk => (self.duel.phase_t / duel::WALK_LEN - 0.75).clamp(0.0, 0.25) * 4.0,
            _ => 0.0,
        };
        Pose {
            lift: s.lift(),
            lower,
            tired: 1.0 - s.stamina,
        }
    }

    /// Draws a new state of the drawing onto the sheet that isn't showing it.
    fn draw_state(&mut self, ctx: &mut Ctx) {
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        if !self.ground_drawn {
            let mut c = Chalk {
                p: &mut self.painter,
                view: self.view,
                rng: Rng::new(17),
                strength: 1.0,
                lit: true,
            };
            pastel::ground(&mut c);
            let card = pastel::CARD;
            self.painter.render(
                &ctx.gpu,
                &mut enc,
                &self.ground.view,
                self.ground.size,
                Some([card[0] as f64, card[1] as f64, card[2] as f64, 1.0]),
            );
            self.ground_drawn = true;
        }
        // (the first state, or one after the drawing stood still a while: both sheets alike, no mix from
        // a long-gone state)
        let first = self.state_n == 0 || (self.t - self.state_t).abs() > 2.5 * self.period();
        self.cur = 1 - self.cur;
        self.state_n += 1;
        self.paint_moving();
        for k in 0..2 {
            if k == self.cur || first {
                let sheet = &self.sheets[k];
                self.ground.composite(&mut enc, &sheet.view);
            }
        }
        if first {
            // both sheets start alike: the same state on each
            let other = &self.sheets[1 - self.cur];
            self.painter
                .render(&ctx.gpu, &mut enc, &other.view, other.size, None);
            self.paint_moving();
        }
        let sheet = &self.sheets[self.cur];
        self.painter
            .render(&ctx.gpu, &mut enc, &sheet.view, sheet.size, None);
        ctx.gpu.queue.submit([enc.finish()]);
        self.state_t = self.t;
        self.due = false;
    }

    /// What moves, in pastel, for this state: the mist, the hinds, the count-in's stones, the stags and
    /// their breath.
    fn paint_moving(&mut self) {
        let poses = [self.pose(0), self.pose(1)];
        let mut c = Chalk {
            p: &mut self.painter,
            view: self.view,
            rng: Rng::new(self.state_n.wrapping_mul(7919)),
            strength: 1.0,
            lit: false,
        };
        pastel::mist(&mut c, self.t);
        let first = self.m.rules().first_to;
        for i in 0..2 {
            let seat = self.seats.seat(i);
            let score = self.m.scores().get(i).copied().unwrap_or(0);
            for (k, mark) in rounds::tally(seat, score, first, 40.0, 70.0)
                .iter()
                .enumerate()
            {
                let at = c.view.world(mark.at);
                let h = std::f64::consts::FRAC_PI_2 * if k % 2 == 0 { 1.0 } else { -1.0 }
                    + duel::dir(i) * 0.2;
                pastel::hind(&mut c, at, h, if mark.won { 1.0 } else { 0.0 });
            }
        }
        if let Stage::Countdown { left } = self.m.stage() {
            let gone = (self.m.rules().countdown - left).max(0.0);
            for k in 0..3 {
                let lit = if (k as f64) < gone.floor() + 1.0 {
                    1.0
                } else {
                    0.0
                };
                pastel::beat(&mut c, [(k as f64 - 1.0) * 0.9, 0.0], lit);
            }
        }
        for i in 0..2 {
            let s = self.duel.stags[i];
            pastel::stag(&mut c, &s, poses[i]);
        }
        for i in 0..2 {
            for p in &self.duel.stags[i].puffs {
                pastel::puff(&mut c, p);
            }
        }
    }

    fn mid(&self, i: usize) -> [f64; 2] {
        self.seats.seat(i).middle()
    }
}

impl Toy for Rut {
    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.camera.ready()
    }

    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let size = [ctx.width.max(1), ctx.height.max(1)];
        let ppp = if ctx.ppp.is_finite() && ctx.ppp > 0.0 {
            ctx.ppp
        } else {
            1.0
        };
        let seats = Seats::facing(2, [size[0] as f64 / ppp, size[1] as f64 / ppp]);
        let view = View::new(&seats, ppp);
        let mut duel = Duel::new(11);
        // it opens with the roaring already under way
        duel.begin();
        for _ in 0..120 {
            duel.run(0.01);
        }
        duel.events.clear();
        let mut r = Rut {
            seats,
            view,
            m: Match::new(Rules::duel()),
            duel,
            human: [false; 2],
            touched: [0.0; 2],
            fingers: Vec::with_capacity(16),
            scored: false,
            sound: sound::Sound::new(),
            painter: Painter::new(&ctx.gpu),
            ground: Layer::new(&ctx.gpu, [1, 1]),
            sheets: [Layer::new(&ctx.gpu, [1, 1]), Layer::new(&ctx.gpu, [1, 1])],
            camera: Camera::new(&ctx.gpu),
            cur: 0,
            state_t: 0.0,
            state_n: 0,
            due: true,
            ground_drawn: false,
            t: 0.0,
            size,
            ppp,
            still: ctx.reduce_motion,
            rest_t: -10.0,
        };
        r.make_sheets(ctx);
        Ok(r)
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.lay_out(ctx);
        self.make_sheets(ctx);
        self.state_n = 0;
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.still = ctx.reduce_motion;
    }

    fn pointer(&mut self, _ctx: &mut Ctx, e: PointerEvent) {
        let seat = self.seats.finger(&e);
        let toward = |r: &Rut, s: usize| r.seats.seat(s).to_local([e.x, e.y])[1];
        match e.phase {
            Phase::Down => {
                let Some(s) = seat.map(|s| s.min(1)) else {
                    return;
                };
                let took = self.m.touch(e.t);
                self.touched[s] = e.t;
                if !matches!(self.m.stage(), Stage::Ready | Stage::Won { .. }) {
                    if !self.human[s] {
                        self.human[s] = true;
                    }
                    self.duel.own[s] = false;
                }
                if self.fingers.len() < 16 {
                    let tw = toward(self, s);
                    self.fingers.push(Finger {
                        id: e.id,
                        seat: s,
                        toward: tw,
                    });
                }
                if !took {
                    self.duel.tap(s);
                }
            }
            Phase::Move => {
                if let Some(k) = self.fingers.iter().position(|f| f.id == e.id) {
                    let s = self.fingers[k].seat;
                    let now = toward(self, s);
                    let d = now - self.fingers[k].toward;
                    self.fingers[k].toward = now;
                    if self.m.playing() {
                        self.duel.stroke(s, d);
                    }
                }
            }
            Phase::Up | Phase::Cancel => self.fingers.retain(|f| f.id != e.id),
        }
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        self.t = t;
        self.m.update(t);
        self.match_events(ctx);
        if self.alone() {
            if self.human != [false; 2] {
                self.human = [false; 2];
            }
            self.self_play(t);
        } else {
            for i in 0..2 {
                let held = self.fingers.iter().any(|f| f.seat == i);
                if self.human[i] && !held && t - self.touched[i] > IDLE {
                    self.human[i] = false;
                }
                self.duel.own[i] = !self.human[i];
                if self.human[i] {
                    self.duel.stags[i].braced = self.fingers.iter().any(|f| f.seat == i);
                }
            }
        }
        self.duel.run(dt);
        if self.m.playing() && !self.scored {
            if let Some(w) = self.duel.result() {
                self.scored = true;
                self.m.point(match w {
                    Some(i) => Outcome::Seat(i),
                    None => Outcome::Draw,
                });
            }
        }
        self.match_events(ctx);
        self.duel_events(ctx);
        let strain = if self.duel.phase == DPhase::Lock {
            [self.duel.stags[0].push, self.duel.stags[1].push]
        } else {
            [0.0; 2]
        };
        self.sound.strain(strain);
        if t - self.state_t >= self.period() || t < self.state_t {
            self.due = true;
        }
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        if self.due || self.state_n == 0 {
            self.draw_state(ctx);
        }
        let mix = ((self.t - self.state_t) / self.period()).clamp(0.0, 1.0);
        let e = (self.t * 24.0).floor();
        let mut r = Rng::new(e as u64 ^ 0x5eed);
        let shot = Shot {
            mix: mix as f32,
            frame: (e % 10_000.0) as f32,
            flicker: if self.still {
                1.0
            } else {
                1.0 + 0.025 * r.signed() as f32
            },
            ppp: self.ppp as f32,
            still: if self.still { 1.0 } else { 0.0 },
        };
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.camera.shoot(
            &ctx.gpu,
            &mut enc,
            target,
            [ctx.width, ctx.height],
            1 - self.cur,
            &shot,
        );
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn save(&self) -> Option<String> {
        let on: Vec<String> = self
            .duel
            .on
            .iter()
            .map(|b| u8::from(*b).to_string())
            .collect();
        Some(format!("{}\n{}", on.join(" "), self.m.save()))
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        let mut lines = saved.splitn(2, '\n');
        if let Some(on) = lines.next() {
            let v: Vec<bool> = on.split_whitespace().map(|s| s == "1").collect();
            if v.len() == self.duel.on.len() {
                self.duel.on.copy_from_slice(&v);
            }
        }
        if let Some(m) = lines.next().and_then(Match::restored) {
            if m.players() == 2 {
                self.m = m;
                self.duel.reset();
                if self.m.playing() {
                    self.duel.begin();
                }
            }
        }
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let mut out = vec![
            ("bottom".to_string(), self.mid(0)),
            ("top".to_string(), self.mid(1)),
        ];
        for (i, name) in ["bottom-stag", "top-stag"].iter().enumerate() {
            out.push((name.to_string(), self.view.pt(self.duel.stags[i].at)));
        }
        out
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let (a, b) = (self.mid(0), self.mid(1));
        let mut strokes = Vec::new();
        for k in 0..6 {
            strokes.push(info::Stroke::tap(0.3 + k as f64 * 0.62, a));
            strokes.push(info::Stroke::tap(0.6 + k as f64 * 0.7, b));
        }
        Some(info::Demo::new(
            "Two of you, a half each. Tap to roar faster than the other.",
            strokes,
        ))
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "Two red deer stags in the October rut on Rùm. Which one gives way?",
            "The one that can't keep roaring as fast. If neither, they walk side by side, then lock antlers and push. Roaring tires a stag.",
            "The rules are above.",
            "A half each. Tap to roar. Locked, push toward the middle.",
        ]))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "A Phantasy",
            maker: "Norman McLaren",
            place: "Montreal",
            year: 1952,
        })
    }

    fn switches(&self) -> Vec<toy_kit::switches::Switch> {
        toy_kit::switches::Switch::all(&duel::RULES, &self.duel.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(o) = self.duel.on.get_mut(i) {
            *o = on;
        }
    }

    fn about(&self, _ctx: &Ctx) -> Option<toy_kit::chrome::About> {
        Some(toy_kit::chrome::About {
            name: "The Rut".into(),
            place: "Kilmory Glen, Isle of Rùm, Scotland".into(),
            line: format!(
                "Two red deer stags roar, then lock antlers. {}",
                self.m.say()
            ),
        })
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        use info::Exhibit;
        vec![
            Exhibit::look(
                "A Phantasy",
                "Norman McLaren, National Film Board of Canada, Montreal, 1952",
                "One pastel drawing, changed a little between exposures, each state mixed into the next.",
            )
            .see("Read about it at the NFB", "https://www.nfb.ca/film/phantasy_a/"),
            Exhibit::sound(
                "Synchromy",
                "Norman McLaren, NFB, 1971",
                "The animated sound of A Phantasy's score: notes shot a frame at a time from striped cards.",
            )
            .see("Watch it at the NFB", "https://www.nfb.ca/film/synchromy/"),
            Exhibit::real(
                "Red deer stags use formants as assessment cues",
                "Reby, McComb, Cargnelutti, Darwin, Fitch and Clutton-Brock, 2005",
                "They played the stags of Rùm roars with only the formants changed, and the stags judged a rival's size by them.",
            )
            .see("Read the paper", "https://pmc.ncbi.nlm.nih.gov/articles/PMC1564087/"),
            Exhibit::place(
                "Kilmory Glen, Isle of Rùm, Scotland",
                "In the north of the island, a walk from Kinloch",
                "The deer here have been watched one by one since 1972. Come in October to hear the rut.",
            )
            .see(
                "Read about it",
                "https://www.isleofrum.com/things-to-do/bird-wildlife-watching/",
            ),
        ]
    }
}

toy_kit::ios_shell!(Rut);
