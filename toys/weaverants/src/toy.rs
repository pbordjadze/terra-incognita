//! The toy: who this device is (the big screen, a phone in the room, or alone), its finger, and what it
//! draws and plays for that part.

use crate::camera::Camera;
use crate::dye::Dye;
use crate::music::{self, Pianist};
use crate::pad::{self, Grip};
use crate::room::{self, stage_of};
use crate::scene::{self, Layout, View};
use crate::shows::{Hint, Shows};
use crate::sim::{Event, Nest, Stage, Who, RULES};
use crate::sound::{Bowed, Hit, Params, Sound, DESKS};
use crate::stand::Stand;
use crate::{chalk, finale};
use toy_kit::chrome::Haptic;
use toy_kit::info::{self, Exhibit};
use toy_kit::together::{Role, Together};
use toy_kit::{Ctx, Label, Phase, PointerEvent, Synth, Toy};

/// A finger on this device's own ant lets it go back to the colony after this long untouched.
const HAND_IDLE: f64 = 10.0;

pub struct WeaverAnts {
    nest: Nest,
    screen: room::Screen,
    pad: room::Pad,
    camera: Camera,
    stand: Stand,
    dye: Dye,
    work: Vec<[f32; 2]>,
    /// The room's ant numbers, for the finale.
    crew: Vec<u8>,
    layout: Layout,
    /// The gap the stand is framed on (follows the nest's, a little behind, as the stand is moved by hand).
    framed: f32,
    forest: Vec<Vec<[f32; 2]>>,
    cloud: Vec<Vec<[f32; 2]>>,
    sound: Sound,
    pianist: Pianist,
    grip: Option<Grip>,
    /// When this device's finger last pulled (its ant leaves after a while).
    touched: f64,
    began: f64,
    t: f64,
    size: [u32; 2],
    ppp: f64,
    steady: bool,
    role: Role,
    /// What this device shows: alone, the screen, an ant round it, or an ant whose room has gone.
    shows: Shows,
    /// When the hand shows the pull.
    hint: Hint,
    /// A pad's memory of the world: its last stage and movement, and when it last buzzed.
    was: (u8, i8),
    buzzed: f64,
    /// A pad's plucks still to play (when, the note).
    pending: Vec<(f64, f32)>,
}

impl WeaverAnts {
    fn points(&self) -> [f64; 2] {
        [
            self.size[0] as f64 / self.ppp,
            self.size[1] as f64 / self.ppp,
        ]
    }

    fn effort(&self) -> f32 {
        pad::effort(self.grip, self.points()[1])
    }

    /// The middle of the gap, in points (the plans' "leaf").
    fn gap_pt(&self) -> [f64; 2] {
        let l = &self.layout;
        let x = l.size[0] * 0.5;
        let y = (l.edge_f(x) + l.edge_m(x, self.nest.gap)) * 0.5;
        [x as f64 / self.ppp, y as f64 / self.ppp]
    }

    fn begin(&mut self) {
        self.began = self.t;
        let seed = (self.nest.built as f32) * 3.7 + 1.0;
        self.forest = chalk::forest(seed);
    }

    /// The big screen's turn (and alone's): the finger's ant, the room, the nest, the music.
    fn keep(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        let e = self.effort();
        self.hint.feel(e, t, dt);
        let here = self.nest.find(Who::Hand).is_some();
        // alone, one of the ants is always yours (pointed out, the pull shown), so a phone handed over cold says
        // what to do; round a big screen the screen's own finger joins only while it pulls
        let alone = self.role == Role::Alone;
        if e > 0.0 || alone {
            if e > 0.0 {
                self.touched = t;
            }
            if !here {
                self.nest.join(Who::Hand);
            }
        } else if here && t - self.touched > HAND_IDLE {
            self.nest.leave(Who::Hand);
        }
        self.nest.want(Who::Hand, e);
        let chord = music::chord(self.nest.progress(), self.nest.stage);
        if self.role == Role::Screen {
            self.screen
                .tick(&mut ctx.together, &mut self.nest, chord, t);
        } else if !self.screen.ants.is_empty() {
            // the room is over: its ants go back to the colony
            for s in std::mem::take(&mut self.screen.ants).into_keys() {
                self.nest.leave(Who::Pad(s));
            }
            self.screen.gone.clear();
        }
        if self.nest.chains.len() != self.layout.slots {
            self.nest.slots(self.layout.slots);
        }
        self.nest.step(dt as f32);
        self.reframe(dt as f32);
        let phones = !self.screen.ants.is_empty();
        self.pianist.play(&self.sound, &self.nest, t, false);
        self.sound
            .set(music::screen_desks(&self.nest, phones, self.nest.rain()));
        let events = std::mem::take(&mut self.nest.events);
        for ev in &events {
            match ev {
                Event::Begin => self.begin(),
                Event::Woven if here => ctx.feel(Haptic::Firm),
                Event::Gives if e > 0.0 => ctx.feel(Haptic::Soft),
                _ => {}
            }
        }
        self.nest.events = events;
        self.nest.events.clear();
    }

    /// Moves the stand a little toward the gap it should be framed on: the next seam's once the woven one
    /// is sliding off.
    fn reframe(&mut self, dt: f32) {
        let goal = match self.nest.stage {
            Stage::Shift(s) if s > crate::scene::SLIDE_AT => {
                self.nest.next_gap().unwrap_or(self.nest.gap)
            }
            _ => self.nest.gap,
        };
        self.framed += (goal - self.framed) * (dt / 1.2).clamp(0.0, 1.0);
        if !self.framed.is_finite() {
            self.framed = goal;
        }
        self.layout.frame(self.framed);
    }

    /// A phone's turn: say how hard it pulls, hear the world, feel and play its own ant.
    fn play_pad(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        let e = self.effort();
        self.hint.feel(e, t, dt);
        self.pad.tick(&mut ctx.together, e, t);
        let away = self.pad.away(&ctx.together, t);
        let (st, m, tension, h) = match (&self.pad.world, away) {
            (Some(w), false) => (w.st, w.m, w.t, w.h),
            _ => (0, 0, 0.7, 0),
        };
        let number = self.pad.mine(&ctx.together).map_or(1, |m| m.a);
        // what the hand feels: a tick for the strain, quicker the harder the room pulls; a give; a seam done
        if e > 0.0 && t - self.buzzed > 1.0 / (2.0 + 7.0 * tension.min(1.2) as f64 * e as f64) {
            self.buzzed = t;
            ctx.feel(Haptic::Tick);
        }
        if (st, m) != self.was {
            if m < 0 && self.was.1 >= 0 && e > 0.0 {
                ctx.feel(Haptic::Soft);
            }
            if st == 2 && self.was.0 != 2 {
                ctx.feel(Haptic::Firm);
                let (midi, _) = music::desk(7, number);
                self.sound.hit(Hit::Pizz {
                    midi,
                    vel: 0.6,
                    pan: 0.0,
                });
            }
            // the nest done: every phone plucks its own arpeggio, so the room plays the last chord together
            if st == 3 && self.was.0 != 3 {
                ctx.feel(Haptic::Firm);
                let c = music::CHORDS[7];
                let up = if number % 2 == 1 { 12.0 } else { 0.0 };
                for (k, m) in [c[1], c[2], c[3], c[1] + 12.0].iter().enumerate() {
                    let at = t + 0.12 * k as f64 + 0.03 * f64::from(number % 4);
                    self.pending.push((at, m + up));
                }
            }
            self.was = (st, m);
        }
        while let Some(i) = self.pending.iter().position(|p| p.0 <= t) {
            let (_, midi) = self.pending.swap_remove(i);
            self.sound.hit(Hit::Pizz {
                midi,
                vel: 0.55,
                pan: 0.0,
            });
        }
        let (midi, body) = music::desk(h, number);
        let pulling = matches!(stage_of(st), Stage::Pull | Stage::Weave);
        let mut desks = [Bowed::default(); DESKS];
        desks[0] = Bowed {
            midi,
            level: if pulling {
                e * (0.55 + 0.45 * tension.min(1.0))
            } else {
                0.0
            },
            agitato: if m > 0 { 1.0 } else { 0.0 },
            pan: 0.0,
            body,
        };
        self.sound.set(Params { desks, rain: 0.0 });
    }
}

impl Toy for WeaverAnts {
    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.camera.ready()
    }

    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let size = [ctx.width.max(1), ctx.height.max(1)];
        let ppp = ctx.ppp;
        let mut layout = Layout::new(size, ppp as f32);
        let mut nest = Nest::new(layout.slots, 0x00da_17ee);
        // it opens on the colony already at a seam, the leaf a third come and coming now
        for _ in 0..(60 * 30) {
            nest.step(1.0 / 30.0);
            if nest.progress() > 0.3 && nest.moving() < 0 {
                break;
            }
        }
        nest.events.clear();
        layout.frame(nest.gap);
        Ok(WeaverAnts {
            framed: nest.gap,
            nest,
            screen: room::Screen::default(),
            pad: room::Pad::default(),
            camera: Camera::new(&ctx.gpu, size, ppp as f32),
            stand: Stand::new(ppp as f32),
            dye: Dye::new(ppp as f32),
            work: Vec::with_capacity(256),
            crew: Vec::with_capacity(16),
            layout,
            forest: chalk::forest(1.0),
            cloud: chalk::cloud(),
            sound: Sound::new(),
            pianist: Pianist::default(),
            grip: None,
            touched: -100.0,
            began: -10.0,
            t: 0.0,
            size,
            ppp,
            steady: ctx.reduce_motion,
            role: Role::Alone,
            shows: Shows::Alone,
            hint: Hint::default(),
            was: (0, 0),
            buzzed: 0.0,
            pending: Vec::with_capacity(8),
        })
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size = [ctx.width.max(1), ctx.height.max(1)];
        self.ppp = ctx.ppp;
        self.layout = Layout::new(self.size, ctx.ppp as f32);
        self.layout.frame(self.framed);
        self.camera.resize(&ctx.gpu, self.size, ctx.ppp as f32);
        self.stand.ppp = ctx.ppp as f32;
        self.dye.ppp = ctx.ppp as f32;
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.steady = ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        if self.shows == Shows::Left {
            // the room has gone: only the reader's own touch starts the nest alone
            if e.phase == Phase::Down {
                self.shows = Shows::Alone;
                self.grip = None;
                ctx.haptic();
            }
            return;
        }
        match e.phase {
            Phase::Down => {
                if self.grip.is_none() {
                    self.grip = Some(Grip {
                        id: e.id,
                        from: e.y,
                        down: 0.0,
                    });
                    ctx.haptic();
                }
            }
            Phase::Move => {
                if let Some(g) = self.grip.as_mut().filter(|g| g.id == e.id) {
                    let d = e.y - g.from;
                    g.down = if d.is_finite() { d.max(0.0) } else { 0.0 };
                }
            }
            Phase::Up | Phase::Cancel => {
                if self.grip.is_some_and(|g| g.id == e.id) {
                    self.grip = None;
                }
            }
        }
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        self.t = t;
        let role = ctx.together.role();
        if role != self.role {
            self.role = role;
            self.was = (0, 0);
        }
        let shows = self.shows.after(role);
        if shows == Shows::Left && self.shows != Shows::Left {
            self.grip = None;
            self.pending.clear();
        }
        self.shows = shows;
        match shows {
            Shows::Pad => self.play_pad(ctx, t, dt),
            // waiting: its ant still on the card, silent, until a touch
            Shows::Left => self.sound.set(Params {
                desks: [Bowed::default(); DESKS],
                rain: 0.0,
            }),
            Shows::Screen | Shows::Alone => self.keep(ctx, t, dt),
        }
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        let Some(d) = self.camera.due(self.t) else {
            self.camera.show(&ctx.gpu, target);
            return;
        };
        let frame = (d % 10_000) as f32;
        self.stand.clear();
        self.dye.clear(frame, self.steady);
        let t = if self.steady { 0.0 } else { self.t as f32 };
        let size = self.layout.size;
        if self.shows.phone() {
            let left = self.shows == Shows::Left;
            let away = left || self.pad.away(&ctx.together, self.t);
            let world = if away { None } else { self.pad.world.as_ref() };
            let mine = if left {
                self.pad.kept.as_ref()
            } else if away {
                None
            } else {
                self.pad.mine(&ctx.together)
            };
            let e = self.effort();
            let hint = !left && self.hint.shows(e, self.t);
            pad::draw(
                &mut self.stand,
                &mut self.dye,
                size,
                self.ppp as f32,
                world,
                mine,
                e,
                hint,
                t,
                frame,
                &mut self.work,
            );
        } else if let Stage::Done(s) = self.nest.stage {
            self.crew.clear();
            self.crew.extend(self.screen.ants.values().copied());
            finale::draw(
                &mut self.stand,
                &mut self.dye,
                &self.layout,
                s,
                t,
                frame,
                self.nest.built,
                &self.crew,
                &self.forest,
                &mut self.work,
            );
        } else {
            let (ants, gone) = (&self.screen.ants, &self.screen.gone);
            let number = |w: Who| match w {
                Who::Pad(s) => ants
                    .get(&s)
                    .copied()
                    .or_else(|| gone.iter().rev().find(|g| g.0 == s).map(|g| g.1)),
                _ => None,
            };
            let v = View {
                nest: &self.nest,
                number: &number,
                t,
                frame,
                since_begin: (self.t - self.began) as f32,
                forest: &self.forest,
                cloud: &self.cloud,
                steady: self.steady,
                you: (self.shows == Shows::Alone).then(|| self.hint.shows(self.effort(), self.t)),
            };
            scene::close(
                &mut self.stand,
                &mut self.dye,
                &self.layout,
                &v,
                &mut self.work,
            );
        }
        let steady = self.steady;
        self.camera
            .expose(&ctx.gpu, target, d, &self.stand, &self.dye, steady);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn label(&self, ctx: &Ctx) -> Option<Label> {
        if !self.shows.phone() {
            return None;
        }
        let [w, h] = self.points();
        let left = self.shows == Shows::Left;
        let away = self.pad.away(&ctx.together, self.t);
        let e = self.effort();
        let hint = self.hint.shows(e, self.t);
        let lines = pad::words(self.pad.world.as_ref(), e, hint, away, left);
        if lines.is_empty() {
            return None;
        }
        let top = f64::from(pad::FOOT) * h + 12.0;
        Some(Label {
            at: [18.0, top, w - 36.0, h - top - 8.0],
            alpha: 1.0,
            dark: true,
            lines,
        })
    }

    fn together(&self) -> Option<Together> {
        Some(Together::room("weaverants", 16))
    }

    fn save(&self) -> Option<String> {
        Some(format!("{}", self.nest.built))
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        if let Ok(n) = saved.trim().parse::<u32>() {
            self.nest.built = n.min(1000);
        }
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let [w, h] = self.points();
        vec![
            ("leaf".to_string(), self.gap_pt()),
            ("pad".to_string(), [0.5 * w, 0.5 * h]),
        ]
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let at = self.gap_pt();
        let to = [at[0], at[1] + 0.22 * self.points()[1]];
        Some(info::Demo::new(
            "Weaver ants folding a leaf. Hold and pull down.",
            vec![info::Stroke::drag(0.4, 2.6, at, to)],
        ))
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "Weaver ants in the Daintree pull leaves together into a nest. How many does it take to move a leaf? Enough, pulling at once.",
            "Where the gap is wider than an ant, they hang in chains, each holding the one in front. Too few, and the leaf springs back. Larvae spin the silk that holds the seam.",
            "The rules are above.",
            "Hold anywhere and pull down to pull with them. Round a big screen, each phone is one ant.",
        ]))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "Cartoons of the Moment",
            maker: "Harry Julius",
            place: "Sydney",
            year: 1915,
        })
    }

    fn museum(&self) -> Vec<Exhibit> {
        museum()
    }

    fn switches(&self) -> Vec<toy_kit::switches::Switch> {
        toy_kit::switches::Switch::all(&RULES, &self.nest.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(o) = self.nest.on.get_mut(i) {
            *o = on;
        }
    }
}

/// The museum card (`Toy::museum`), and where each label comes from for its wing's globe in Terra.
pub fn museum() -> Vec<Exhibit> {
    vec![
            Exhibit::look(
                "Cartoons of the Moment",
                "Harry Julius, Australasian Gazette, Sydney, 1915–16",
                "A weekly cartoon for a newsreel, drawn live in chalk on a board. His later studio patented cut-out animation and coloured its prints by hand.",
            ).at(151.21, -33.87)
            .see("Read about Julius", "https://www.lambiek.net/artists/j/julius_harry.htm"),
            Exhibit::sound(
                "The State Theatre Collection",
                "Union Theatres and Australasian Films, Sydney, from about 1915",
                "The music lent to their cinemas for silent films, for piano and small orchestra. Here, a waltz on a hall piano, and each phone a desk of strings.",
            ).at(151.21, -33.87)
            .see(
                "See the collection",
                "https://www.library.gov.au/research/guides-and-resources/guides-selected-collections/state-theatre-collection",
            ),
            Exhibit::real(
                "Pulling Chain Formation in the Nest-Weaving Ant",
                "T. Bochynek and S. Robson, James Cook University, 2014",
                "They filmed weaver ants rolling a leaf. Newcomers join a group already pulling, and a chain starts by gripping the ant in front.",
            ).at(146.76, -19.33)
            .see("Read the paper", "https://pmc.ncbi.nlm.nih.gov/articles/PMC3997362/"),
            Exhibit::place(
                "The Daintree, Queensland, Australia",
                "North of Cairns, part of the Wet Tropics World Heritage Area",
                "Green tree ants keep to the forest's edges: tracks, clearings, riverbanks. Look up for a ball of living leaves, and don't touch. They bite.",
            )
            .see("Read about it", "https://en.wikipedia.org/wiki/Daintree_Rainforest"),
        ]
}
