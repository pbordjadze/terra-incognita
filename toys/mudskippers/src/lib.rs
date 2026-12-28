//! Mudskippers (a working title): a duel for two on one phone. Low tide on the mudflat at Kuala Selangor,
//! where the Selangor river meets the Straits of Malacca; two male mudskippers, neighbours, each holding his
//! mud-walled patch by display. A finger in your half coils your fish; let go and he leaps, the longer the
//! coil the higher. Up at the same moment, the higher keeps the ground and the wall between them goes back
//! toward the lower one's burrow; leaping dries him, so the next leap is lower until he rests (`flat.rs`).
//! The tide comes back over the flat and ends each round: whoever holds more of it wins the round, and a
//! male pushed back to his own burrow has lost it already. First to three. A side no one is touching plays
//! itself (`ai.rs`), so before anyone touches it the two fish are already at it.
//!
//! It is played as the Kelantan shadow play, Wayang Kulit Siam, is: cut and punched cowhide figures on
//! sticks between a kerosene pressure lamp and a white cloth, seen from the shadow side (`kelir.wgsl`): a
//! leaping fish is lifted off the cloth toward the lamp, so his shadow grows and softens. The pohon beringin
//! opens each round and closes the match. The sound is the play's own ensemble (`sound.rs`).

pub mod ai;
pub mod flat;
pub mod screen;
pub mod sound;

use flat::{Act, End, Event as FlatEvent, Flat};
use toy_kit::rounds::{Event, Match, Outcome, Rules, Stage};
use toy_kit::seats::Seats;
use toy_kit::{info, Ctx, Phase, PointerEvent, Synth, Toy};

/// Where it is: the mudflats at the mouth of the Selangor river, by Kuala Selangor Nature Park (lon, lat).
pub const PLACE: (f64, f64) = (101.2440, 3.3410);

/// A seat no finger has touched for this long plays itself again (s).
const ALONE: f64 = 10.0;

/// The tree of life's place and how far it is drawn toward the lamp (0 at the cloth), how much of it shows,
/// and how it rocks.
#[derive(Clone, Copy, Default)]
struct Beringin {
    lift: f64,
    shown: f64,
    lift_to: f64,
    shown_to: f64,
}

pub struct Mudskippers {
    flat: Flat,
    ai: [ai::Ai; 2],
    m: Match,
    seats: Seats,
    sound: sound::Sound,
    screen: screen::Screen,
    size: [f64; 2],
    ppp: f64,
    t: f64,
    still: bool,
    /// the finger coiling each seat's fish
    finger: [Option<u64>; 2],
    /// when each seat was last touched (s)
    touched: [f64; 2],
    tree: Beringin,
    /// Ready: when the practice round between the two sides ended
    rested: Option<f64>,
    /// the round's winner while it stands (Point, Won), who keeps displaying
    winner: Option<usize>,
    /// when each seat last won a round (its newest mark is pressed onto the cloth from the lamp)
    scored_at: [f64; 2],
    /// the coil cue under each untouched fish before a round (0..1), and the match winner's parade
    cue: [f64; 2],
    parade: f64,
    parade_done: bool,
}

/// The duel's frame on the screen: the middle, seat 0's "toward the middle" and its right hand (screen
/// directions), and a duel unit in points.
#[derive(Clone, Copy)]
struct Geo {
    c: [f64; 2],
    up: [f64; 2],
    right: [f64; 2],
    unit: f64,
    across: f64,
}

impl Geo {
    fn pt(&self, x: f64, s: f64) -> [f64; 2] {
        [
            self.c[0] + (self.up[0] * s + self.right[0] * x) * self.unit,
            self.c[1] + (self.up[1] * s + self.right[1] * x) * self.unit,
        ]
    }
}

impl Mudskippers {
    fn geo(&self) -> Geo {
        let s0 = self.seats.seat(0);
        let up = s0.edge.up();
        let [across, deep] = s0.size();
        let unit = deep.max(1.0);
        Geo {
            c: [self.size[0] * 0.5, self.size[1] * 0.5],
            up,
            right: [-up[1], up[0]],
            unit,
            across: across * 0.5 / unit,
        }
    }

    fn human(&self, i: usize) -> bool {
        self.finger[i].is_some() || self.t - self.touched[i] < ALONE
    }

    /// The match's events: the count-in, the start, a round's end.
    fn match_events(&mut self, ctx: &mut Ctx) {
        for ev in self.m.take_events() {
            match ev {
                Event::Started(_) => {
                    self.flat.reset();
                    self.flat.running = false;
                    self.winner = None;
                    self.rested = None;
                    self.parade_done = false;
                    self.tree.shown_to = 1.0;
                    self.tree.lift_to = 0.0;
                }
                Event::Beat(n) => {
                    self.sound.hit(sound::Hit::Beat);
                    // drawn back toward the lamp a beat at a time
                    self.tree.lift_to = 0.12 * (4.0 - n as f64);
                }
                Event::Go => {
                    self.flat.running = true;
                    self.sound.hit(sound::Hit::Clap(1.0));
                    self.sound.hit(sound::Hit::Gong {
                        ibu: false,
                        vel: 1.0,
                    });
                    self.tree.lift_to = 0.9;
                    self.tree.shown_to = 0.0;
                }
                Event::Point(o) => {
                    self.sound.hit(sound::Hit::Clap(1.2));
                    self.sound.hit(sound::Hit::Gong {
                        ibu: true,
                        vel: 0.9,
                    });
                    self.winner = seat_of(o);
                    if let Some(w) = self.winner {
                        self.scored_at[w] = self.t;
                        self.flat.fish[w].proud = true;
                    }
                    ctx.haptic();
                }
                Event::Won(o) => {
                    self.winner = seat_of(o);
                    self.sound.hit(sound::Hit::Cadence);
                }
                _ => {}
            }
        }
    }

    /// A round on the flat came out so.
    fn ended(&mut self, end: End) {
        self.flat.running = false;
        let outcome = match end {
            End::Driven(i) => {
                self.flat.go_home(i);
                Outcome::Seat(1 - i)
            }
            End::Tide(lead) => {
                // the one who held more stays out on the flat, fins up; the other goes down
                for i in 0..2 {
                    if lead != Some(i) {
                        self.flat.go_home(i);
                    }
                }
                lead.map_or(Outcome::Draw, Outcome::Seat)
            }
        };
        if matches!(self.m.stage(), Stage::Ready) {
            self.rested = Some(self.t);
        } else {
            self.m.point(outcome);
        }
    }

    /// The flat's events, for the sound.
    fn flat_events(&mut self, ctx: &mut Ctx) {
        for k in 0..self.flat.events.len() {
            let e = self.flat.events[k];
            match e {
                FlatEvent::Leap(i, h) => self.sound.hit(sound::Hit::Leap(i, h as f32)),
                FlatEvent::Land(_, h) => self.sound.hit(sound::Hit::Land(h as f32)),
                FlatEvent::Clash(w, d) => {
                    self.sound.hit(sound::Hit::Clap(0.6 + d.min(1.0) as f32));
                    if let Some(w) = w {
                        self.sound.hit(sound::Hit::Pop(w));
                    }
                    if self.m.playing() {
                        ctx.haptic();
                    }
                }
                FlatEvent::Coil(_) | FlatEvent::Home(_) => {}
            }
        }
        self.flat.events.clear();
    }

    /// Who plays which side this step.
    fn play_sides(&mut self, dt: f64) {
        let stage = self.m.stage();
        for i in 0..2 {
            let run = match stage {
                Stage::Ready => self.rested.is_none(),
                Stage::Playing { .. } => !self.human(i),
                Stage::Point { .. } => self.winner == Some(i),
                // (the match's winner is held up to the lamp instead)
                Stage::Won { .. } => false,
                Stage::Countdown { .. } => false,
            };
            if run && self.flat.fish[i].act != Act::Home {
                let mut a = self.ai[i];
                a.step(&mut self.flat, i, dt);
                self.ai[i] = a;
            }
        }
    }

    /// Before a round, a coil pulses under each fish no finger is on (your side: hold here); the match's
    /// winner is lifted to the lamp.
    fn ease_cues(&mut self, dt: f64) {
        let before = matches!(self.m.stage(), Stage::Ready | Stage::Countdown { .. });
        for i in 0..2 {
            let out = self.flat.fish[i].down < 0.3;
            let to = if before && out && !self.human(i) {
                1.0
            } else {
                0.0
            };
            ease(&mut self.cue[i], to, dt, 0.3);
        }
        let won = matches!(self.m.stage(), Stage::Won { .. });
        let to = if won && self.winner.is_some() && !self.parade_done {
            1.0
        } else {
            0.0
        };
        ease(&mut self.parade, to, dt, 0.6);
    }

    /// Where fish `i`'s figure is drawn (s, and its lift): a leap carries the figure up off the cloth toward
    /// the lamp and out over the wall toward the middle, as high as he is, while his sharp shadow stays on
    /// the mud beneath; the match's winner is held up to the lamp in his half.
    fn figure(&self, i: usize) -> (f64, f64) {
        let f = &self.flat.fish[i];
        let side = flat::side(i);
        let z = f.z();
        let s = self.flat.place(i) - side * 0.3 * z;
        // his shadow, swollen about the lamp's foot, reaches over the wall but never far into the other's
        // half however far the wall has gone
        let k = 1.0 - 0.3 * z.clamp(0.0, 1.0);
        let reach = self.flat.wall - side * 0.2;
        let shadow = if side < 0.0 {
            (s / k).min(reach)
        } else {
            (s / k).max(reach)
        };
        let s = shadow * k;
        let p = if self.winner == Some(i) {
            self.parade
        } else {
            0.0
        };
        let hold = 0.55 + 0.06 * (self.t * 1.3).sin();
        (s + (side * 0.32 - s) * p, z + (hold - z) * p)
    }

    fn scene(&self) -> screen::Scene {
        let g = self.geo();
        let p = self.ppp as f32;
        let unit = (g.unit * self.ppp) as f32;
        let mut v = [[0f32; 4]; screen::VEC4S];
        v[0] = [
            (self.size[0] * self.ppp) as f32,
            (self.size[1] * self.ppp) as f32,
            self.t.rem_euclid(1000.0) as f32,
            p,
        ];
        v[1] = [
            (g.c[0] * self.ppp) as f32,
            (g.c[1] * self.ppp) as f32,
            unit,
            g.across as f32,
        ];
        v[2] = [
            g.up[0] as f32,
            g.up[1] as f32,
            g.right[0] as f32,
            g.right[1] as f32,
        ];
        let k = if self.still { 0.0 } else { 1.0 };
        // the pressure lamp burns steady, with a slow breath in its mantle
        let flick = 1.0 + k * (0.012 * (self.t * 1.3).sin() + 0.008 * (self.t * 3.7).sin());
        v[3] = [
            self.flat.wall as f32,
            self.flat.tide as f32,
            flick as f32,
            k as f32,
        ];
        let rock = k * 0.04 * (self.t * 0.9).sin();
        v[4] = [
            0.0,
            self.tree.lift as f32,
            self.tree.shown as f32,
            rock as f32,
        ];
        // the lamp hangs at the cloth's middle, swaying a hair on its cord
        let sway = k * 1.5 * (self.t * 0.7).sin();
        v[5] = [
            ((g.c[0] + sway) * self.ppp) as f32,
            (g.c[1] * self.ppp) as f32,
            7.0 * p,
            14.0 * p,
        ];
        for i in 0..2 {
            let f = &self.flat.fish[i];
            let (s, z) = self.figure(i);
            let fin = f.fin.max(if self.winner == Some(i) { 1.0 } else { 0.0 });
            v[6 + 2 * i] = [s as f32, f.x as f32, z as f32, f.coil() as f32];
            v[7 + 2 * i] = [fin as f32, f.gape as f32, f.cowed as f32, f.down as f32];
            // his shadow on the mud, pressed sharp, under where he left it
            v[13 + i] = [self.flat.place(i) as f32, f.x as f32, f.z() as f32, 0.0];
        }
        let first = self.m.rules().first_to.min(3);
        let score = |i: usize| self.m.scores().get(i).copied().unwrap_or(0).min(first);
        let age = |i: usize| (self.t - self.scored_at[i]).clamp(0.0, 9.0);
        v[10] = [
            score(0) as f32,
            age(0) as f32,
            score(1) as f32,
            age(1) as f32,
        ];
        v[11] = [first as f32, 0.0, 0.0, 0.0];
        v[12] = [self.cue[0] as f32, self.cue[1] as f32, 0.0, 0.0];
        v[17] = [(self.t * k).rem_euclid(1000.0) as f32, 1.0, 0.0, 0.0];
        v
    }
}

fn seat_of(o: Outcome) -> Option<usize> {
    match o {
        Outcome::Seat(i) => Some(i),
        _ => None,
    }
}

fn ease(x: &mut f64, to: f64, dt: f64, tau: f64) {
    *x += (to - *x) * (1.0 - (-dt / tau).exp());
}

impl Toy for Mudskippers {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let size = ctx.points();
        let mut flat = Flat::new();
        let mut ai = [ai::Ai::new(3), ai::Ai::new(11)];
        // it opens a few seconds into the two sides' stand-off: already at it
        // (and caught with one of them already coiled to spring)
        for k in 0..900 {
            for (i, a) in ai.iter_mut().enumerate() {
                a.step(&mut flat, i, 1.0 / 60.0);
            }
            flat.step(1.0 / 60.0);
            let coiled = flat
                .fish
                .iter()
                .any(|f| f.coil() > 0.3 && matches!(f.act, Act::Coil { .. }));
            if k > 180 && coiled {
                break;
            }
        }
        flat.events.clear();
        Ok(Mudskippers {
            flat,
            ai,
            m: Match::new(Rules::duel()),
            seats: Seats::facing(2, size),
            sound: sound::Sound::default(),
            screen: screen::Screen::new(&ctx.gpu),
            size,
            ppp: ctx.ppp,
            t: 0.0,
            still: ctx.reduce_motion,
            finger: [None; 2],
            touched: [f64::NEG_INFINITY; 2],
            tree: Beringin::default(),
            rested: None,
            winner: None,
            scored_at: [f64::NEG_INFINITY; 2],
            cue: [1.0; 2],
            parade: 0.0,
            parade_done: false,
        })
    }

    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.screen.ready()
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size = ctx.points();
        self.ppp = ctx.ppp;
        self.seats.resize(self.size);
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.still = ctx.reduce_motion;
    }

    fn pointer(&mut self, _ctx: &mut Ctx, e: PointerEvent) {
        let seat = self.seats.finger(&e).filter(|&i| i < 2);
        match e.phase {
            Phase::Down => {
                if let Some(i) = seat {
                    self.touched[i] = e.t;
                }
                if self.m.touch(e.t) {
                    return;
                }
                if let Some(i) = seat {
                    if self.finger[i].is_none() {
                        self.finger[i] = Some(e.id);
                        self.flat.coil(i);
                    }
                }
            }
            Phase::Move => {}
            Phase::Up | Phase::Cancel => {
                for i in 0..2 {
                    if self.finger[i] == Some(e.id) {
                        self.finger[i] = None;
                        self.touched[i] = e.t;
                        if self.m.playing() && e.phase == Phase::Up {
                            self.flat.spring(i);
                        } else if let Act::Coil { .. } = self.flat.fish[i].act {
                            self.flat.fish[i].act = Act::Sit;
                        }
                    }
                }
            }
        }
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        self.t = t;
        let dt = if dt.is_finite() {
            dt.clamp(0.0, 0.1)
        } else {
            0.0
        };
        self.m.update(t);
        self.match_events(ctx);
        // Ready: the two sides' practice rounds go on by themselves
        if let (Stage::Ready, Some(at)) = (self.m.stage(), self.rested) {
            if t - at > 3.5 || t < at {
                self.flat.reset();
                self.flat.running = true;
                self.rested = None;
            }
        }
        if matches!(self.m.stage(), Stage::Ready) && self.rested.is_none() {
            self.flat.running = true;
        }
        self.play_sides(dt);
        if let Some(end) = self.flat.step(dt) {
            self.ended(end);
        }
        self.flat_events(ctx);
        self.ease_cues(dt);
        // the match won: its winner is held up to the lamp, then the tree of life closes the play
        if let Stage::Won { for_s, .. } = self.m.stage() {
            if for_s > 3.0 {
                self.tree.shown_to = 1.0;
                self.tree.lift_to = 0.08;
                self.parade_done = true;
            }
        }
        let b = &mut self.tree;
        ease(&mut b.lift, b.lift_to, dt, 0.18);
        let tau = if b.shown_to > b.shown { 0.35 } else { 0.25 };
        ease(&mut b.shown, b.shown_to, dt, tau);
        let ears = &self.sound.ears;
        for i in 0..2 {
            ears.coil[i].set(
                self.flat.fish[i].coil() as f32
                    * f32::from(matches!(self.flat.fish[i].act, Act::Coil { .. })),
            );
        }
        ears.tide.set(self.flat.tide as f32);
        let level = if matches!(self.m.stage(), Stage::Ready) {
            0.7
        } else {
            1.0
        };
        ears.level.set(level);
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        let scene = self.scene();
        self.screen.render(&ctx.gpu, target, &scene);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn paused(&mut self) {
        self.seats.lift_all();
        self.finger = [None; 2];
    }

    fn save(&self) -> Option<String> {
        Some(format!("{}\n{}", self.flat.wall_to(), self.m.save()))
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        let (wall, m) = saved.split_once('\n').unwrap_or((saved, ""));
        if let Ok(w) = wall.trim().parse::<f64>() {
            self.flat.set_wall(w);
        }
        if let Some(m) = Match::restored(m) {
            self.m = m;
            // (a round restored mid-play plays on; one between rounds counts in again)
            self.flat.running = self.m.playing();
        }
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let g = self.geo();
        vec![
            ("seat0".into(), g.pt(0.25, -0.5)),
            ("seat1".into(), g.pt(-0.25, 0.5)),
            (
                "fish0".into(),
                g.pt(self.flat.fish[0].x, self.flat.place(0)),
            ),
            (
                "fish1".into(),
                g.pt(self.flat.fish[1].x, self.flat.place(1)),
            ),
        ]
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let g = self.geo();
        let (a, b) = (g.pt(0.3, -0.6), g.pt(-0.3, 0.6));
        let strokes = vec![
            info::Stroke::tap(0.3, a),
            info::Stroke::hold(3.9, 0.8, a),
            info::Stroke::hold(4.0, 0.45, b),
            info::Stroke::hold(5.8, 0.35, a),
            info::Stroke::hold(5.75, 0.85, b),
        ];
        Some(info::Demo::new(
            "Two of you. Hold your half, let go to leap higher.",
            strokes,
        ))
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "Low tide on the Kuala Selangor mudflat. Each male mudskipper holds his walled patch by leaping, fins up.",
            "When neighbours leap at once, who keeps the ground? The higher. Each leap dries him a little, and the tide ends the round.",
            "The rules are above.",
            "One half each: hold to coil, let go to leap. First to three.",
        ]))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "Wayang Kulit Siam",
            maker: "the shadow play's dalang",
            place: "Kelantan, Malaysia",
            year: 1982,
        })
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        museum()
    }

    fn switches(&self) -> Vec<toy_kit::switches::Switch> {
        toy_kit::switches::Switch::all(&flat::RULES, &self.flat.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(o) = self.flat.on.get_mut(i) {
            *o = on;
        }
    }
}

fn museum() -> Vec<info::Exhibit> {
    use info::Exhibit;
    vec![
        Exhibit::look(
            "Wayang Kulit Siam",
            "The Kelantan shadow play, Malaysia",
            "Cowhide dried in the sun, punched with nails and a hammer, painted, and moved on sticks between a lamp and a white cloth.",
        )
        .see(
            "Read about a puppet maker",
            "https://bernama.com/en/bfokus/news.php?id=2613594",
        ),
        Exhibit::sound(
            "Musical Instruments and Musicians of the Malay Shadow Puppet Theater",
            "Patricia Matusky, 1982",
            "The serunai's reed, the drums' dong, chap and ting, two gongs, two canang, the kesi, and the dalang's clapper for battles.",
        )
        .see("Read the paper", "https://amis.mircat.org/jamis/1982_038.pdf"),
        Exhibit::real(
            "Boddart's goggle-eyed goby",
            "Boleophthalmus boddarti",
            "At low tide males fight for their burrows with dorsal fins raised, and leap into the air, fins up, to court.",
        )
        .see(
            "Read about it",
            "https://en.wikipedia.org/wiki/Boleophthalmus_boddarti",
        ),
        Exhibit::place(
            "Kuala Selangor Nature Park, Malaysia",
            "Where the Selangor river meets the Straits of Malacca",
            "Its mangrove walkway runs 1.5 km through the mud. Come when the tide is out, and stand still.",
        )
        .see(
            "Read about it",
            "https://en.wikipedia.org/wiki/Kuala_Selangor_Nature_Park",
        ),
    ]
}

toy_kit::ios_shell!(Mudskippers);
