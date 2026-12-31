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
//! state into the next (`camera.rs`). The sound follows Maurice Blackburn's score for it, saxophones and
//! synthetic sound, its synthetic notes shot from striped cards as McLaren later did for *Synchromy*
//! (`sound.rs`).

pub mod camera;
pub mod deer;
pub mod duel;
pub mod game;
pub mod pastel;
pub mod sound;

use camera::{Camera, Shot};
use duel::{Duel, Phase as DPhase, Rng};
use game::{Cue, Game};
use pastel::{Chalk, Pose, View};
use toy_kit::layer::Layer;
use toy_kit::paint::Painter;
use toy_kit::rounds::{self, Match, Outcome, Stage};
use toy_kit::seats::Seats;
use toy_kit::{info, Ctx, PointerEvent, Synth, Toy};

/// Where it is: Kilmory Glen, Isle of Rùm (lon, lat).
pub const PLACE: (f64, f64) = (-6.355, 57.05);

/// A state of the drawing lasts this long (s): each is mixed into the next over all of it.
const STATE: f64 = 0.125;
/// The same under Reduce Motion: fewer, slower changes.
const STATE_STILL: f64 = 0.4;
/// How long a won hind takes to walk to its bed and lie down (s).
const HIND_WALK: f64 = 2.4;

pub struct Rut {
    g: Game,
    view: View,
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
        self.g.seats.resize(p);
        self.view = View::new(&self.g.seats, self.ppp);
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

    fn cues(&mut self, ctx: &mut Ctx) {
        for c in self.g.cues.drain(..) {
            match c {
                Cue::Hit(h) => self.sound.hit(h),
                Cue::Haptic => ctx.haptic(),
            }
        }
    }

    fn pose(&self, i: usize) -> Pose {
        let s = &self.g.duel.stags[i];
        let lower = match self.g.duel.phase {
            DPhase::Lock => 1.0,
            DPhase::Walk => (self.g.duel.phase_t / duel::WALK_LEN - 0.75).clamp(0.0, 0.25) * 4.0,
            _ => 0.0,
        };
        // a choked roar or a slip: the head drops and jerks a moment
        let stumble = (1.0 - s.stumble / 0.35).max(0.0) * 0.6;
        Pose {
            lift: s.lift(),
            lower: (lower + stumble).min(1.0),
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
        let (seats, duel) = (&self.g.seats, &self.g.duel);
        paint_cues(&mut c, seats, self.g.human, duel);
        paint_hinds(&mut c, seats, &self.g.m, self.g.hind_t, self.t);
        paint_ground_work(&mut c, &self.g.duel);
        if let Stage::Countdown { left } = self.g.m.stage() {
            let gone = (self.g.m.rules().countdown - left).max(0.0);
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
            let s = self.g.duel.stags[i];
            pastel::stag(&mut c, &s, poses[i], pastel::MINE[i], duel::dir(i));
        }
        for i in 0..2 {
            for p in &self.g.duel.stags[i].puffs {
                pastel::puff(&mut c, p, duel::dir(i), self.g.duel.stags[i].at);
            }
        }
    }

    fn mid(&self, i: usize) -> [f64; 2] {
        self.g.seats.seat(i).middle()
    }
}

/// Each player's chalk rubbed into the ground where their thumb goes, while their stag still plays
/// itself: their half, waiting for them. A patch scumbled with the side of the stick and a few strokes
/// at the slant of the floor's hatching, laid in the same place every state (only the stick's grain
/// changes), that spreads a little as their stag roars.
fn paint_cues(c: &mut Chalk, seats: &Seats, human: [bool; 2], duel: &Duel) {
    let (sa, ca) = 0.42f64.sin_cos();
    for i in 0..2 {
        if human[i] {
            continue;
        }
        let at = c.view.world(seats.seat(i).middle());
        let at = [at[0], at[1] - duel::dir(i) * 0.6];
        let r = 0.5 + 0.12 * duel.stags[i].lift();
        let mut lay = Rng::new(31 + i as u64);
        for _ in 0..7 {
            let q = [at[0] + lay.signed() * r, at[1] + lay.signed() * r * 0.7];
            c.rub(q, r * (0.35 + 0.2 * lay.unit()), pastel::MINE[i], 0.22);
        }
        for _ in 0..9 {
            let q = [at[0] + lay.signed() * r, at[1] + lay.signed() * r * 0.8];
            let l = 0.14 + 0.12 * lay.unit();
            c.stroke(
                [q[0] - ca * l, q[1] - sa * l],
                [q[0] + ca * l, q[1] + sa * l],
                0.07,
                pastel::MINE[i],
                0.5,
            );
        }
    }
}

/// The score: each player's hinds in their beds along their edge. A hind just won walks in from the
/// side of the glen and lies down; the match's winner's hinds stand and watch it.
fn paint_hinds(c: &mut Chalk, seats: &Seats, m: &Match, hind_t: [f64; 2], t: f64) {
    let first = m.rules().first_to;
    let crowned = match m.stage() {
        Stage::Won {
            outcome: Outcome::Seat(w),
            ..
        } => Some(w),
        _ => None,
    };
    let [rv, _] = c.view.reach();
    for i in 0..2 {
        let seat = seats.seat(i);
        let score = m.scores().get(i).copied().unwrap_or(0);
        for (k, mark) in rounds::tally(seat, score, first, 50.0, 84.0)
            .iter()
            .enumerate()
        {
            let bed = c.view.world(mark.at);
            if !mark.won {
                pastel::hind(c, bed, pastel::MINE[i], None);
                continue;
            }
            // side on to her player, facing along the row toward the middle of their edge
            let lying = if bed[0] > 0.05 {
                -std::f64::consts::FRAC_PI_2
            } else {
                std::f64::consts::FRAC_PI_2
            };
            let mut st = deer::Stance {
                at: [bed[0] - 0.05, bed[1]],
                heading: lying,
                lie: 1.0,
                alpha: 1.0,
                mine: Some(pastel::MINE[i]),
                view: duel::dir(i),
                ..Default::default()
            };
            let age = t - hind_t[i];
            if k + 1 == score as usize && (0.0..HIND_WALK).contains(&age) {
                hind_walk(&mut st, [bed[0] - 0.05, bed[1]], [rv + 1.2, 0.0], age);
            } else if crowned == Some(i) {
                // they get up and look to the stag that won them
                st.lie = 0.0;
                st.lift = 0.5;
            }
            pastel::hind(c, bed, pastel::MINE[i], Some(&st));
        }
    }
}

/// A hind `age` seconds into her walk from `from` to her bed: walking, then lying down.
fn hind_walk(st: &mut deer::Stance, bed: [f64; 2], from: [f64; 2], age: f64) {
    let walk = HIND_WALK - 0.5;
    let u = (age / walk).clamp(0.0, 1.0);
    let e = u * u * (3.0 - 2.0 * u);
    st.at = [
        from[0] + (bed[0] - from[0]) * e,
        from[1] + (bed[1] - from[1]) * e,
    ];
    let d = (bed[0] - from[0]).hypot(bed[1] - from[1]);
    st.gait = d * e / 1.0;
    st.speed = if u < 1.0 { 2.2 } else { 0.0 };
    st.heading = if u < 0.9 {
        (bed[0] - from[0]).atan2(bed[1] - from[1])
    } else {
        st.heading
    };
    st.lie = ((age - walk) / 0.5).clamp(0.0, 1.0);
    st.alpha = (age / 0.3).clamp(0.0, 1.0) as f32;
}

/// What the lock does to the ground: the furrows the hooves plough as a stag is pushed back, the turf
/// flung up as they dig in.
fn paint_ground_work(c: &mut Chalk, d: &Duel) {
    for (i, &dug) in d.dug.iter().enumerate() {
        if d.phase != duel::Phase::Lock {
            break;
        }
        // stag 0 is pushed back as the lock goes −, stag 1 as it goes +: two furrows from its hind hooves
        // toward the middle, as long as it has been driven back, seen as its player sees it
        let back = if i == 0 { -dug } else { dug };
        if back < 0.05 {
            continue;
        }
        let (o, vd) = (d.stags[i].at, duel::dir(i));
        let hooves = o[1] - vd * 0.6;
        for x in [-0.14, 0.14] {
            let a = deer::seen_by(o, [o[0] + x, hooves], 0.0, vd);
            let b = deer::seen_by(o, [o[0] + x, hooves + vd * back.min(1.6)], 0.0, vd);
            c.stroke(a, b, 0.1, pastel::FURROW, 1.4);
        }
    }
    for ch in d.chips.iter().filter(|ch| ch.live) {
        let k = (1.0 - ch.age / 1.6).clamp(0.0, 1.0) as f32;
        // a clod is seen as its stag is, by that stag's player
        let i = usize::from(ch.at[1] > 0.0);
        let at = deer::seen_by(d.stags[i].at, ch.at, ch.h, duel::dir(i));
        c.rub(at, 0.07, pastel::FURROW, 1.4 * k);
        c.rub([at[0] + 0.02, at[1]], 0.04, pastel::TURF, 1.2 * k);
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
        let g = Game::new([size[0] as f64 / ppp, size[1] as f64 / ppp], 11);
        let view = View::new(&g.seats, ppp);
        let mut r = Rut {
            g,
            view,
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

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        self.g.pointer(&e);
        self.cues(ctx);
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        self.t = t;
        self.g.update(t, dt);
        self.cues(ctx);
        let d = &self.g.duel;
        // the lock groans the whole time it holds, louder with each heave
        let strain = if d.phase == DPhase::Lock {
            [0.35 + d.stags[0].push, 0.35 + d.stags[1].push]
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
            .g
            .duel
            .on
            .iter()
            .map(|b| u8::from(*b).to_string())
            .collect();
        Some(format!("{}\n{}", on.join(" "), self.g.m.save()))
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        let mut lines = saved.splitn(2, '\n');
        if let Some(on) = lines.next() {
            let v: Vec<bool> = on.split_whitespace().map(|s| s == "1").collect();
            if v.len() == self.g.duel.on.len() {
                self.g.duel.on.copy_from_slice(&v);
            }
        }
        if let Some(m) = lines.next().and_then(Match::restored) {
            if m.players() == 2 {
                self.g.restored(m);
            }
        }
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let mut out = vec![
            ("bottom".to_string(), self.mid(0)),
            ("top".to_string(), self.mid(1)),
        ];
        for (i, name) in ["bottom-stag", "top-stag"].iter().enumerate() {
            out.push((name.to_string(), self.view.pt(self.g.duel.stags[i].at)));
        }
        out
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let (a, b) = (self.mid(0), self.mid(1));
        let mut strokes = Vec::new();
        for k in 0..5 {
            strokes.push(info::Stroke::tap(0.3 + k as f64 * 1.05, a));
            strokes.push(info::Stroke::tap(0.6 + k as f64 * 1.1, b));
        }
        Some(info::Demo::new(
            "Two of you, a half each. Roar again each time your roar ends.",
            strokes,
        ))
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "Two red deer stags in the October rut on Rùm. Which one gives way?",
            "The one that can't keep roaring as fast. If neither, they walk side by side, then lock antlers and push. Roaring tires a stag.",
            "The rules are above.",
            "Your stag glows in your colour, its hinds' beds by your edge. Tap to roar. Wait for each roar to finish before tapping again, or he chokes. Locked, tap to heave twice a second; faster, he slips.",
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
        toy_kit::switches::Switch::all(&duel::RULES, &self.g.duel.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(o) = self.g.duel.on.get_mut(i) {
            *o = on;
        }
    }

    fn about(&self, _ctx: &Ctx) -> Option<toy_kit::chrome::About> {
        Some(toy_kit::chrome::About {
            name: "The Rut".into(),
            place: "Kilmory Glen, Isle of Rùm, Scotland".into(),
            line: format!(
                "Two red deer stags roar, then lock antlers. {}",
                self.g.m.say()
            ),
        })
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        museum()
    }
}

toy_kit::ios_shell!(Rut);

/// The museum card (`Toy::museum`), for Terra's wings too.
pub fn museum() -> Vec<info::Exhibit> {
    use info::Exhibit;
    vec![
        Exhibit::look(
            "A Phantasy",
            "Norman McLaren, National Film Board of Canada, Montreal, 1952",
            "One pastel drawing, changed a little between exposures, each state mixed into the next.",
        ).at(-73.57, 45.50)
        .see("Read about it at the NFB", "https://www.nfb.ca/film/phantasy_a/"),
        Exhibit::sound(
            "Synchromy",
            "Norman McLaren, NFB, 1971",
            "A later McLaren film of the same craft: every note a striped card shot a frame at a time, and you see the cards as you hear them.",
        ).at(-73.57, 45.50)
        .see("Watch it at the NFB", "https://www.nfb.ca/film/synchromy/"),
        Exhibit::real(
            "Red deer stags use formants as assessment cues",
            "Reby, McComb, Cargnelutti, Darwin, Fitch and Clutton-Brock, 2005",
            "They played the stags of Rùm roars with only the formants changed, and the stags judged a rival's size by them.",
        ).here()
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
