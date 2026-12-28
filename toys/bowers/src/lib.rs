//! Bowers (a working title): two satin bowerbirds on the forest floor at the Bunya Mountains, Queensland, a
//! duel for two people on one phone. Each player's half holds their male's bower, an avenue of sticks with a
//! court of straw before it; blue things lie on the floor between. Hold your half and drag: your bird
//! follows your finger, picks up what he lands on and lays it on his court when you bring him home; lift
//! and he flies home. On the other's court he steals, unless its owner is home, who flies at him and makes
//! him drop it. Crimson rosellas cross and moult blue tail feathers. After eighteen seconds a female comes,
//! and visits the court with the most blue: her visit is the round (`game.rs`, the kit's `rounds`).
//!
//! It is shot as Yoram Gross made Dot and the Kangaroo (Sydney, 1977): hand-painted cels of the animals
//! laid over live-action film of the bush on an aerial-image stand. The forest floor is a photographed
//! plate projected from beneath (`plate.wgsl` makes it, `camera.wgsl` projects it: weave, grain, the sun's
//! flecks, the field lens's hot spot), and every animal is a cel, inked and painted (`cels.rs`), drawn
//! twelve times a second and shot on twos over a plate that runs at twenty-four; the camera photographs
//! the two together (`stand.rs`), through one negative and print, and closes its iris on the court she
//! chooses. Each player's colour is the field's: their male's leg bands, and the flagging tape on the stake
//! by their bower where her choices are tied (`marks.rs`). The sound is a small studio band and the birds'
//! own calls on a mono optical track (`sound.rs`).

pub mod birds;
pub mod cels;
pub mod game;
pub mod marks;
pub mod sound;
pub mod stand;

use birds::Pose;
use cels::Pen;
use game::{At, Ev, Game, FEMALE_IN, ROUND};
use sound::{Hit, Sound};
use stand::Stand;
use toy_kit::backdrop::{Backdrop, BackdropParams};
use toy_kit::chrome::Haptic;
use toy_kit::paint::Painter;
use toy_kit::rounds::{Event, Match, Outcome, Rules, Stage};
use toy_kit::{info, Ctx, Phase, PointerEvent, Synth, Toy};

/// Where it is: the Bunya Mountains, Queensland (lon, lat).
pub const PLACE: (f64, f64) = (151.58, -26.87);

/// Cels a second (each shot on twos), and the plate's frames a second.
const DRAWINGS: f64 = 12.0;
const FRAMES: f64 = 24.0;
/// Before anyone plays: how long the birds' own round runs, and how long her visit stands after.
const SELF_ROUND: f64 = ROUND;
const SELF_VISIT: f64 = 3.5;

const PLATE: &str = include_str!("plate.wgsl");
const CAMERA: &str = include_str!("camera.wgsl");

pub struct Bowers {
    game: Game,
    m: Match,
    sound: Sound,
    painter: Painter,
    stand: Stand,
    plate_shader: Backdrop,
    camera: Backdrop,
    plate_made: bool,
    drawn: Option<i64>,
    /// the finger steering each seat's bird, and where it is
    fingers: [Option<(u64, [f64; 2])>; 2],
    /// before anyone plays: the birds' own round's clock
    self_t: f64,
    /// each seat's score as last seen, and when its newest round was won (for its tape's unrolling)
    seen: [u32; 2],
    won_at: [f64; 2],
    /// the camera's iris: its middle (points), its radius (points) and how far it is closed
    iris: ([f64; 2], f64, f64),
    t: f64,
    size: [u32; 2],
    ppp: f64,
    still: bool,
}

impl Bowers {
    fn points(&self) -> [f64; 2] {
        [
            self.size[0] as f64 / self.ppp,
            self.size[1] as f64 / self.ppp,
        ]
    }

    fn layers(ctx: &Ctx, size: [u32; 2]) -> (Stand, Backdrop) {
        let stand = Stand::new(&ctx.gpu, size);
        let camera = Backdrop::textured(&ctx.gpu, "bowers camera", CAMERA, &stand.view);
        (stand, camera)
    }

    /// Each seat's newest won round noted (its tape unrolls from then).
    fn note_scores(&mut self) {
        for s in 0..2 {
            let now = self.m.scores().get(s).copied().unwrap_or(0);
            if now > self.seen[s] {
                self.won_at[s] = self.t;
            }
            self.seen[s] = now;
        }
    }

    /// Where the camera's iris should be: closed down round the court the female chose while her choice
    /// stands, further for the match's winner, open otherwise.
    fn iris_to(&self) -> Option<(usize, f64, f64)> {
        match self.m.stage() {
            Stage::Point {
                outcome: Outcome::Seat(s),
                ..
            } => Some((s, 0.9, 0.62)),
            Stage::Won {
                outcome: Outcome::Seat(s),
                ..
            } => Some((s, 0.75, 0.78)),
            Stage::Ready => self
                .game
                .female
                .and_then(|f| f.visiting)
                .map(|s| (s, 1.0, 0.4)),
            _ => None,
        }
    }

    fn iris_step(&mut self, dt: f64) {
        let k = 1.0 - (-dt * 3.0).exp();
        let to = self.iris_to();
        let (c, r, a) = &mut self.iris;
        match to {
            Some((s, wide, shut)) => {
                let b = &self.game.bowers[s];
                let [w, h] = b.seat.size();
                // round the court and the bird on it, the stake's tapes inside
                let to = b
                    .seat
                    .to_screen([b.court[0] - 20.0, (b.court[1] + b.bower[1]) * 0.5]);
                let rr = w.min(h) * 0.5 * wide;
                if *a < 0.02 {
                    *c = to;
                    *r = rr * 1.6;
                }
                c[0] += (to[0] - c[0]) * k;
                c[1] += (to[1] - c[1]) * k;
                *r += (rr - *r) * k;
                *a += (shut - *a) * k;
            }
            None => *a += (0.0 - *a) * k,
        }
    }

    /// The match's events, sounded and felt.
    fn match_events(&mut self, ctx: &mut Ctx) {
        for e in self.m.take_events() {
            match e {
                Event::Started(r) => {
                    self.game.reset(r);
                    for b in &mut self.game.birds {
                        b.lunge = 0.0;
                    }
                }
                Event::Beat(_) => self.sound.hit(Hit::Beat),
                Event::Go => {
                    self.sound.hit(Hit::Go);
                    ctx.feel(Haptic::Soft);
                    // a finger already down takes its bird at once
                    for s in 0..2 {
                        if let Some((_, p)) = self.fingers[s] {
                            self.game.steer(s, Some(p), self.t);
                        }
                    }
                }
                Event::Won(Outcome::Seat(s)) => {
                    self.sound.hit(Hit::Won(s));
                    ctx.feel(Haptic::Thud);
                }
                _ => {}
            }
        }
    }

    /// The floor's events, sounded.
    fn floor_events(&mut self, ctx: &mut Ctx) {
        for e in self.game.take_events() {
            let h = match e {
                Ev::Placed { seat, count } => Hit::Laid {
                    seat,
                    step: count.saturating_sub(1),
                },
                Ev::Picked { seat } => Hit::Pick { seat },
                Ev::Stole { seat } => Hit::Steal { seat },
                Ev::Chased { seat } => {
                    ctx.feel(Haptic::Firm);
                    Hit::Churr { seat }
                }
                Ev::Moult => Hit::Rosella,
                Ev::Arrive => Hit::Female,
                Ev::Chose(w) => Hit::Display(w),
            };
            self.sound.hit(h);
        }
    }

    /// Before the first touch the two birds play a round by themselves, over and over.
    fn play_itself(&mut self, dt: f64) {
        for b in &mut self.game.birds {
            b.played = false;
        }
        self.self_t += dt;
        if self.self_t >= SELF_ROUND - FEMALE_IN && self.game.female.is_none() {
            self.game.bring_female();
        }
        if self.self_t >= SELF_ROUND && self.game.female.is_some_and(|f| f.visiting.is_none()) {
            self.game.choose();
        }
        let playing = self.self_t < SELF_ROUND;
        if self.self_t >= SELF_ROUND + SELF_VISIT {
            self.self_t = 0.0;
            let r = self.game.t as u32;
            self.game.reset(r % 97 + 1);
        }
        self.game.run(dt, self.t, playing);
    }

    fn paint_cels(&mut self, ctx: &mut Ctx, drawing: u32) {
        let ppp = self.ppp;
        let g = &self.game;
        let p = &mut self.painter;
        let stage = self.m.stage();
        for s in 0..2 {
            cels::court(p, g, s, ppp);
        }
        for it in &g.items {
            if matches!(it.at, At::Loose | At::Court(_)) {
                cels::item(p, it, ppp);
            }
        }
        for s in 0..2 {
            cels::walls(p, g, s, ppp, 0.7);
        }
        let first_to = self.m.rules().first_to;
        let shown = |s: usize| {
            if stage == Stage::Ready {
                0
            } else {
                self.m.scores().get(s).copied().unwrap_or(0)
            }
        };
        for s in 0..2 {
            // her choice's tape unrolls once she is on his court
            let unroll = (self.t - self.won_at[s] - 0.5) / 0.7;
            marks::stake(p, g, s, (shown(s), first_to), unroll, self.t, ppp);
        }
        let waiting = matches!(stage, Stage::Ready | Stage::Countdown { .. });
        for s in 0..2 {
            marks::ring(p, g, s, waiting, self.t, ppp);
        }
        for s in 0..2 {
            let b = &g.birds[s];
            let seat = g.bowers[s].seat;
            let pen = Pen::new(b.p, &seat, ppp, 1.6, b.face).drawing(drawing);
            let holding = b.carrying.and_then(|i| g.items.get(i)).map(|i| i.kind);
            let pose = Pose::of(b, self.t, drawing);
            birds::male(p, &pen, pose, holding, marks::TAPE[s]);
        }
        if let Some(f) = &g.female {
            birds::female_at(p, f, g, ppp, drawing);
        }
        for it in &g.items {
            if matches!(it.at, At::Falling(_)) {
                cels::item(p, it, ppp);
            }
        }
        for r in &g.rosellas {
            // upright for whoever's half it is over
            let seat = g.bowers[usize::from(g.bowers[1].seat.contains(r.p))].seat;
            birds::rosella(p, r, &seat, ppp, drawing);
        }
        if let Stage::Countdown { left } = stage {
            cels::count_in(p, g.size, left.ceil().max(0.0) as u32, ppp);
        }
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        let size = [
            self.stand.cels[0],
            self.stand.cels[1] + self.stand.plate_size[1],
        ];
        self.painter.render(
            &ctx.gpu,
            &mut enc,
            &self.stand.view,
            size,
            Some([0.0, 0.0, 0.0, 0.0]),
        );
        self.stand.lay_plate(&mut enc);
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn make_plate(&mut self, ctx: &mut Ctx) {
        let params = BackdropParams {
            time: 0.0,
            scale: 1.0,
            center: [0.0, 0.0],
            p: [(self.ppp * 0.5) as f32, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
        };
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.plate_shader.render(
            &ctx.gpu,
            &mut enc,
            &self.stand.plate_view,
            self.stand.plate_size,
            &params,
        );
        ctx.gpu.queue.submit([enc.finish()]);
        self.plate_made = true;
    }

    fn court_of(&self, s: usize) -> [f64; 2] {
        self.game.bowers[s].court_pt()
    }

    /// A loose blue thing in seat `s`'s half nearest the middle (for the plans and the demo).
    fn loose_in(&self, s: usize) -> [f64; 2] {
        let seat = self.game.bowers[s].seat;
        self.game
            .items
            .iter()
            .filter(|i| i.at == At::Loose && i.kind.blue() && seat.contains(i.p))
            .map(|i| i.p)
            .next()
            .unwrap_or_else(|| seat.to_screen([seat.size()[0] * 0.5, seat.size()[1] * 0.8]))
    }
}

impl Toy for Bowers {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let size = [ctx.width.max(1), ctx.height.max(1)];
        let ppp = ctx.ppp.max(0.1);
        let points = [size[0] as f64 / ppp, size[1] as f64 / ppp];
        let (stand, camera) = Self::layers(ctx, size);
        let mut game = Game::new(points);
        // it opens a few seconds into the birds' own round: both already out fetching
        for k in 0..240 {
            game.run(1.0 / 60.0, k as f64 / 60.0, true);
        }
        game.take_events();
        let t0 = game.t;
        Ok(Bowers {
            game,
            m: Match::new(rules()),
            sound: Sound::default(),
            painter: Painter::new(&ctx.gpu),
            stand,
            plate_shader: Backdrop::new(&ctx.gpu, "bowers plate", PLATE),
            camera,
            plate_made: false,
            drawn: None,
            fingers: [None; 2],
            self_t: t0,
            seen: [0; 2],
            won_at: [-10.0; 2],
            iris: ([points[0] * 0.5, points[1] * 0.5], 100.0, 0.0),
            t: t0,
            size,
            ppp,
            still: ctx.reduce_motion,
        })
    }

    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.plate_shader.ready() && self.camera.ready()
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size = [ctx.width.max(1), ctx.height.max(1)];
        self.ppp = ctx.ppp.max(0.1);
        let (stand, camera) = Self::layers(ctx, self.size);
        (self.stand, self.camera) = (stand, camera);
        self.plate_made = false;
        self.drawn = None;
        self.game.resize(self.points());
        self.game.seats.lift_all();
        self.fingers = [None; 2];
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.still = ctx.reduce_motion;
    }

    fn pointer(&mut self, _ctx: &mut Ctx, e: PointerEvent) {
        let seat = self.game.seats.finger(&e);
        let p = [e.x, e.y];
        if !(p[0].is_finite() && p[1].is_finite()) {
            return;
        }
        if e.phase == Phase::Down {
            let ready = self.m.stage() == Stage::Ready;
            if self.m.touch(e.t) && ready {
                // the one who started plays; the other bird plays himself until a finger lands there
                for b in &mut self.game.birds {
                    b.played = false;
                }
            }
        }
        let Some(s) = seat.filter(|&s| s < 2) else {
            return;
        };
        let playing = self.m.playing();
        match e.phase {
            Phase::Down => {
                self.fingers[s] = Some((e.id, p));
                self.game.birds[s].played = true;
                self.game.birds[s].touched = e.t;
                if playing {
                    self.game.steer(s, Some(p), e.t);
                }
            }
            Phase::Move => {
                if self.fingers[s].is_some_and(|(id, _)| id == e.id) {
                    self.fingers[s] = Some((e.id, p));
                    if playing {
                        self.game.steer(s, Some(p), e.t);
                    }
                }
            }
            Phase::Up | Phase::Cancel => {
                if self.fingers[s].is_some_and(|(id, _)| id == e.id) {
                    self.fingers[s] = None;
                    if playing {
                        self.game.steer(s, None, e.t);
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
        self.m.update(t);
        self.match_events(ctx);
        match self.m.stage() {
            Stage::Ready => self.play_itself(dt),
            Stage::Playing { for_s } => {
                if for_s >= ROUND - FEMALE_IN {
                    self.game.bring_female();
                }
                if for_s >= ROUND {
                    let w = self.game.choose();
                    self.m.point(w.map_or(Outcome::Draw, Outcome::Seat));
                }
                let held = [self.fingers[0].is_some(), self.fingers[1].is_some()];
                self.game.idle(t, held);
                self.game.run(dt, t, self.m.playing());
            }
            _ => self.game.run(dt, t, false),
        }
        self.game.sane();
        self.floor_events(ctx);
        self.note_scores();
        self.iris_step(dt);
        let ears = &self.sound.ears;
        for s in 0..2 {
            let b = &self.game.birds[s];
            let w = if b.played && b.speed > 60.0 {
                (b.speed / 640.0).min(1.0)
            } else {
                0.0
            };
            ears.wings[s].set(w as f32);
        }
        let (bed, pace) = match self.m.stage() {
            Stage::Playing { for_s } => (1.0, 100.0 + 60.0 * (for_s / ROUND).min(1.0)),
            Stage::Ready => (0.55, 96.0 + 40.0 * (self.self_t / SELF_ROUND).min(1.0)),
            _ => (0.0, 100.0),
        };
        ears.bed.set(bed as f32);
        ears.pace.set(pace as f32);
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        if !self.plate_made {
            self.make_plate(ctx);
        }
        let d = (self.t * DRAWINGS).floor() as i64;
        if self.drawn != Some(d) {
            self.paint_cels(ctx, d as u32);
            self.drawn = Some(d);
        }
        let e = (self.t * FRAMES).floor();
        let mut r = game::Rng::new(e as u64 ^ 0x5EED);
        let k = if self.still { 0.0 } else { self.ppp * 0.5 };
        let (c, ir, shut) = self.iris;
        let px = |v: f64| (v * self.ppp) as f32;
        let params = BackdropParams {
            time: (self.t % 10_000.0) as f32,
            scale: 1.0,
            center: [px(c[0]), px(c[1])],
            p: [
                (r.signed() * k) as f32,
                (r.signed() * k * 0.7) as f32,
                px(ir),
                (e % 100_000.0) as f32,
                self.ppp as f32,
                if self.still { 1.0 } else { 0.0 },
                shut as f32,
                px(60.0),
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
        Some(self.m.save())
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        if let Some(m) = Match::restored(saved) {
            self.m = m;
            self.game.reset(self.m.round());
        }
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        vec![
            ("near-court".into(), self.court_of(0)),
            ("far-court".into(), self.court_of(1)),
            ("near-loose".into(), self.loose_in(0)),
            ("far-loose".into(), self.loose_in(1)),
            (
                "middle".into(),
                [self.points()[0] * 0.5, self.points()[1] * 0.5],
            ),
        ]
    }

    fn buttons(&self, _ctx: &Ctx) -> Vec<(String, [f64; 2])> {
        let [w, h] = self.points();
        vec![(self.m.say(), [w * 0.5, h * 0.5])]
    }

    fn press(&mut self, _ctx: &mut Ctx, _i: usize, t: f64) {
        self.m.touch(t);
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        // a touch to start (a touch mid-round only nudges a bird), then after the count-in both fingers at
        // once, each fetching a blue thing home
        let go = 0.4 + self.m.rules().countdown + 0.3;
        let fetch = |s: usize, start: f64| info::Stroke {
            start,
            seconds: 2.6,
            path: vec![self.court_of(s), self.loose_in(s), self.court_of(s)],
        };
        Some(info::Demo::new(
            "Two of you. Drag your bird; bring the most blue home.",
            vec![
                info::Stroke::tap(0.4, self.court_of(0)),
                fetch(0, go),
                fetch(1, go + 0.15),
            ],
        ))
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "Satin bowerbirds in the Bunya Mountains lay blue things on the court of their bower, and steal them from each other's.",
            "A male at home flies at a thief, who drops what he holds. Which court does the female visit? The one with the most blue.",
            "The rules are above.",
            "Hold your half and drag: your bird, banded in your colour, follows. Lift, and he flies home to guard. Each round she chooses you is tied on your stake.",
        ]))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "Dot and the Kangaroo",
            maker: "Yoram Gross",
            place: "Sydney",
            year: 1977,
        })
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        museum()
    }

    fn switches(&self) -> Vec<toy_kit::switches::Switch> {
        toy_kit::switches::Switch::all(&game::RULES, &self.game.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(o) = self.game.on.get_mut(i) {
            *o = on;
        }
    }
}

/// A duel, first to three, each round's result standing long enough for her visit to be seen.
fn rules() -> Rules {
    Rules {
        point_pause: 4.4,
        ..Rules::duel()
    }
}

fn museum() -> Vec<info::Exhibit> {
    use toy_kit::info::Exhibit;
    vec![
        Exhibit::look(
            "Dot and the Kangaroo",
            "Yoram Gross, Sydney, 1977",
            "Hand-painted animals laid over film of the real bush, the Blue Mountains and Jenolan Caves, by an aerial-image technique.",
        )
        .see(
            "Read about it",
            "https://en.wikipedia.org/wiki/Dot_and_the_Kangaroo_(film)",
        ),
        Exhibit::sound(
            "Satin bowerbird calls",
            "BirdLife Australia",
            "Whistles, buzzing and hissing, and mimicry; the male's loud weeoo. Here with a small studio band on a mono optical track.",
        )
        .see(
            "Read about the bird",
            "https://www.birdlife.org.au/bird-profile/satin-bowerbird",
        ),
        Exhibit::real(
            "Theft of bower decorations among male Satin Bowerbirds",
            "Wojcieszek, Nicholls, Marshall and Goldizen, Emu, 2006",
            "They labelled every decoration on 21 bowers at the Bunya Mountains. Crimson rosella tail feathers were stolen most.",
        )
        .see(
            "Read the paper",
            "https://connectsci.au/mu/article/106/3/175/93266/Theft-of-bower-decorations-among-male-Satin",
        ),
        Exhibit::place(
            "Bunya Mountains National Park, Queensland",
            "The most westerly subtropical rainforest in southern Queensland",
            "Under the bunya pines, look low for an avenue of sticks with blue things laid before it.",
        )
        .see(
            "Read about it",
            "https://en.wikipedia.org/wiki/Bunya_Mountains_National_Park",
        ),
    ]
}

toy_kit::ios_shell!(Bowers);
