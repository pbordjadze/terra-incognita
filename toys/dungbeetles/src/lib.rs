//! Dung Beetles (a working title): a duel for two people on one phone, each on their own half. Night on
//! the veld near Vryburg, North West, South Africa, under the Milky Way: two dung beetles shape balls at
//! the pile in the middle and roll them away, each toward its own player's edge, in the straight line the
//! Milky Way lets them hold (`game.rs`). A finger steers its beetle; a cloud over the Milky Way sets both
//! wandering; a beetle that meets the other wrestles for a ball, and the faster tapper throws the other
//! off. First ball home wins the round, first to three the match (`toy_kit::rounds`). Before anyone
//! touches, and in any half no finger has landed in, the veld plays itself (`ai.rs`).
//!
//! Shown as the Royal Observatory at the Cape of Good Hope made its astrographic plates for the Carte du
//! Ciel (`plate.rs`): a fresh glass negative a round, the sky on it in three graded exposures shifted
//! north, the réseau impressed, the beetles' paths building up on it as the exposure runs.

pub mod ai;
pub mod beetle;
pub mod game;
pub mod ink;
pub mod plate;
pub mod sound;

use beetle::Doing;
use game::Game;
use ink::{Cheer, Score};
use plate::Plate;
use sound::Sound;
use toy_kit::rounds::{Event, Match, Outcome, Rules, Stage};
use toy_kit::switches::Switch;
use toy_kit::{info, Ctx, Haptic, Phase, PointerEvent, Synth, Toy};

/// Near Vryburg (lon, lat).
pub const PLACE: (f64, f64) = (24.73, -26.96);

pub struct DungBeetles {
    game: Game,
    plate: Plate,
    sound: Sound,
    m: Match,
    t: f64,
    /// Ready: seconds since a ball came home in the veld's own game, before it starts again
    rest: Option<f64>,
    /// the last round's winner, dancing on
    dancer: Option<usize>,
    round_no: u32,
    /// the round or match just won, for the ink's beat
    cheer: Option<Cheer>,
    /// Ready: the veld's own match, kept in the rings as a real one is
    veld_score: [u32; 2],
}

/// How long the veld's own game rests after a round, and after its match (seconds).
const REST_S: f64 = 2.4;
const REST_WON_S: f64 = 4.5;

#[derive(serde::Serialize, serde::Deserialize)]
struct Saved {
    m: String,
    on: [bool; 3],
}

fn points(ctx: &Ctx) -> [f64; 2] {
    let k = ctx.ppp.max(0.01);
    [ctx.width as f64 / k, ctx.height as f64 / k]
}

impl DungBeetles {
    fn fresh_round(&mut self) {
        self.game.reset();
        self.round_no = self.round_no.wrapping_add(1);
        self.plate.seed = self.round_no.wrapping_mul(2654435761) ^ 0x5eed;
        self.plate.fresh = true;
        self.dancer = None;
        self.cheer = None;
        // a cloud comes over at some point in about half the rounds
        if !self.game.cloud.up {
            self.game.next_cloud = 2.0 + 12.0 * self.game.rand();
        }
    }

    fn events(&mut self, ctx: &mut Ctx) {
        for ev in self.m.take_events() {
            match ev {
                Event::Started(_) => {
                    self.veld_score = [0, 0];
                    self.fresh_round();
                }
                Event::Beat(_) => {
                    self.sound.0.beat.add(1.0);
                    self.sound.0.pat.add(1.0);
                }
                Event::Go => {
                    self.game.go();
                    self.sound.0.cap.add(1.0);
                    ctx.feel(Haptic::Tick);
                }
                Event::Point(o) | Event::Won(o) => {
                    let big = matches!(ev, Event::Won(_));
                    self.sound.0.cap.add(1.0);
                    if big {
                        self.sound.0.won.add(1.0);
                    }
                    if let Outcome::Seat(i) = o {
                        self.dancer = Some(i);
                        self.cheer = Some(Cheer {
                            seat: i,
                            age: 0.0,
                            big,
                        });
                    }
                    ctx.feel(Haptic::Firm);
                }
                _ => {}
            }
        }
    }

    /// Tell the sound what the game did this step.
    fn hear(&mut self) {
        let e = &self.sound.0;
        let h = std::mem::take(&mut self.game.heard);
        for i in 0..2 {
            e.clack[i].add(h.clack[i] as f32);
            let b = &self.game.beetles[i];
            let rolling = matches!(b.doing, Doing::Rolling) as u8 as f32;
            e.roll[i].set(rolling);
            let dancing = matches!(b.doing, Doing::Dancing { .. }) || self.dancer == Some(i);
            e.dance[i].set(if dancing { 1.0 } else { 0.0 });
        }
        e.flung.add(h.flung as f32);
        e.knock.add(h.knock as f32);
        e.home.add(h.home as f32);
        e.took.add(h.took as f32);
        e.pat.add(h.pat as f32);
        e.cloud.set(self.game.cover as f32);
        let running =
            matches!(self.m.stage(), Stage::Playing { .. } | Stage::Ready) && self.rest.is_none();
        e.clock.set(if running { 1.0 } else { 0.0 });
    }

    /// The veld's own game before anyone touches: a ball home rests a moment, then a fresh plate.
    fn attract(&mut self, dt: f64) {
        if let Some(r) = self.rest.as_mut() {
            *r += dt;
            let left = *r;
            self.game.idle(dt, self.dancer);
            let won = self
                .veld_score
                .iter()
                .any(|&s| s >= self.m.rules().first_to);
            if left > if won { REST_WON_S } else { REST_S } {
                if won {
                    self.veld_score = [0, 0];
                }
                self.rest = None;
                self.fresh_round();
                self.game.go();
            }
            return;
        }
        if let Some(i) = self.game.step(dt) {
            self.rest = Some(0.0);
            self.dancer = Some(i);
            self.veld_score[i] = (self.veld_score[i] + 1).min(self.m.rules().first_to);
            let big = self.veld_score[i] >= self.m.rules().first_to;
            self.cheer = Some(Cheer {
                seat: i,
                age: 0.0,
                big,
            });
            self.sound.0.cap.add(1.0);
            if big {
                self.sound.0.won.add(1.0);
            }
        }
    }
}

impl Toy for DungBeetles {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let mut game = Game::new(points(ctx), 0x00D0_0B1E);
        game.go();
        Ok(DungBeetles {
            game,
            plate: Plate::new(ctx),
            sound: Sound::default(),
            m: Match::new(Rules::duel()),
            t: 0.0,
            rest: None,
            dancer: None,
            round_no: 0,
            cheer: None,
            veld_score: [0, 0],
        })
    }

    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.plate.ready()
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.game.resize(points(ctx));
        self.plate.resize(ctx);
        if matches!(self.m.stage(), Stage::Playing { .. } | Stage::Ready) {
            self.game.go();
        }
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        if !(e.x.is_finite() && e.y.is_finite() && e.t.is_finite()) {
            return;
        }
        let seat = self.game.seats.finger(&e);
        let Some(i) = seat else { return };
        let p = [e.x, e.y];
        match e.phase {
            Phase::Down => {
                let b = &mut self.game.beetles[i];
                b.human = true;
                b.idle = 0.0;
                if self.m.touch(e.t) {
                    self.game.beetles[i].finger = Some(p);
                    return;
                }
                // in a wrestle a touch is a push; else it steers
                if self.game.tap(i) {
                    ctx.feel(Haptic::Tick);
                } else {
                    self.game.beetles[i].finger = Some(p);
                }
            }
            Phase::Move => {
                let b = &mut self.game.beetles[i];
                if b.finger.is_some() {
                    b.finger = Some(p);
                    b.idle = 0.0;
                }
            }
            Phase::Up | Phase::Cancel => {
                if self.game.seats.down_in(i) == 0 {
                    self.game.beetles[i].finger = None;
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
        if let Some(c) = self.cheer.as_mut() {
            c.age = (c.age + dt).min(1e4);
        }
        self.events(ctx);
        match self.m.stage() {
            Stage::Ready => self.attract(dt),
            Stage::Countdown { left } => {
                let total = self.m.rules().countdown.max(0.1);
                let grown = ((total - left) / total * 3.0).floor() / 3.0 + 0.2;
                self.game.shape(grown, dt);
            }
            Stage::Playing { for_s } => {
                if let Some(i) = self.game.step(dt) {
                    self.m.point(Outcome::Seat(i));
                } else if for_s > game::ROUND_S {
                    self.m.point(Outcome::Draw);
                }
                self.events(ctx);
                if self.game.heard.flung > 0 {
                    ctx.feel(Haptic::Thud);
                }
            }
            Stage::Point { .. } | Stage::Won { .. } => self.game.idle(dt, self.dancer),
        }
        self.hear();
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        let s = self.m.scores();
        let scores = if matches!(self.m.stage(), Stage::Ready) {
            self.veld_score
        } else {
            [
                s.first().copied().unwrap_or(0),
                s.get(1).copied().unwrap_or(0),
            ]
        };
        let score = Score {
            scores,
            first_to: self.m.rules().first_to,
            cheer: self.cheer,
        };
        self.plate
            .draw(ctx, &self.game, &score, self.dancer, target);
        self.game.trails.clear();
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn save(&self) -> Option<String> {
        serde_json::to_string(&Saved {
            m: self.m.save(),
            on: self.game.on,
        })
        .ok()
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        let Ok(s) = serde_json::from_str::<Saved>(saved) else {
            return;
        };
        self.game.on = s.on;
        if let Some(m) = Match::restored(&s.m) {
            self.m = m;
            self.fresh_round();
            if !matches!(self.m.stage(), Stage::Countdown { .. }) {
                self.game.go();
            }
        }
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let g = &self.game;
        let s0 = g.seats.seat(0);
        let s1 = g.seats.seat(1);
        let d = s0.size()[1];
        let w = s0.size()[0];
        vec![
            ("pile".into(), g.middle()),
            ("near".into(), s0.to_screen([w * 0.5, d * 0.45])),
            ("near-home".into(), s0.to_screen([w * 0.3, d * 0.12])),
            ("near-left".into(), s0.to_screen([w * 0.15, d * 0.55])),
            ("far".into(), s1.to_screen([w * 0.5, d * 0.45])),
            ("far-home".into(), s1.to_screen([w * 0.7, d * 0.12])),
            ("far-right".into(), s1.to_screen([w * 0.85, d * 0.55])),
        ]
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let g = &self.game;
        let s0 = g.seats.seat(0);
        let s1 = g.seats.seat(1);
        let [w, d] = s0.size();
        Some(info::Demo::new(
            "Two of you, a half each. Steer your beetle's ball home.",
            vec![
                // a touch starts the match; after the count-in both steer at once
                info::Stroke::tap(0.2, s0.to_screen([w * 0.55, d * 0.6])),
                info::Stroke::drag(
                    3.5,
                    2.6,
                    s0.to_screen([w * 0.55, d * 0.6]),
                    s0.to_screen([w * 0.35, d * 0.12]),
                ),
                info::Stroke::drag(
                    3.5,
                    2.6,
                    s1.to_screen([w * 0.55, d * 0.6]),
                    s1.to_screen([w * 0.35, d * 0.12]),
                ),
            ],
        ))
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "Near Vryburg at night, a dung beetle rolls its ball away from the pile in a straight line, by the Milky Way. The rules are above.",
            "Why so straight? At the pile, rivals steal balls. Under cloud they wander, and take three times as long.",
            "Two of you, a half each. Drag to steer your ball to your edge. Drag onto the other ball to steal it; tap fast to wrestle. First to three.",
        ]))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "Cape Astrographic Zones",
            maker: "the Royal Observatory",
            place: "Cape of Good Hope",
            year: 1897,
        })
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        use toy_kit::info::Exhibit;
        vec![
            Exhibit::look(
                "Cape Astrographic Zones",
                "The Royal Observatory, Cape of Good Hope, 1897 to 1904",
                "Each glass plate took three exposures, 6 minutes, 3 minutes and 20 seconds, moved north between them. Every star shows three times.",
            )
            .see("Read the Cape zone's own account", "https://archive.org/details/capeastrographic04capeuoft"),
            Exhibit::sound(
                "The astrograph's driving clock",
                "The Royal Observatory, Cape of Good Hope",
                "A clockwork drive turned the telescope with the sky while a plate was exposed. Its log notes when the clock drove badly.",
            )
            .see("Read how the telescope was driven", "https://archive.org/details/capeastrographic07capeuoft"),
            Exhibit::real(
                "Dung beetles steer by the Milky Way",
                "Dacke and others, Current Biology, 2013",
                "Scarabaeus satyrus rolls its ball straight under the stars, and with only the Milky Way. Under cloud it can't hold a line.",
            )
            .see("Read the study", "https://lup.lub.lu.se/record/3438257"),
            Exhibit::place(
                "Near Vryburg, North West, South Africa",
                "A clear night with no moon",
                "Go out on a clear night with no moon, far from town lights. Find the dung first, then look up.",
            )
            .see("Read about Vryburg", "https://en.wikipedia.org/wiki/Vryburg"),
        ]
    }

    fn switches(&self) -> Vec<Switch> {
        Switch::all(&game::RULES, &self.game.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(r) = self.game.on.get_mut(i) {
            *r = on;
        }
        if i == game::STEAL && !on {
            self.game.wrestle = None;
            for b in self.game.beetles.iter_mut() {
                if b.doing == Doing::Wrestling {
                    b.doing = if b.ball.is_some() {
                        Doing::Rolling
                    } else {
                        Doing::Running
                    };
                }
            }
        }
    }

    fn about(&self, _ctx: &Ctx) -> Option<toy_kit::chrome::About> {
        Some(toy_kit::chrome::About {
            name: "Dung Beetles".into(),
            place: "Near Vryburg, South Africa".into(),
            line: format!("Two beetles roll for home. Rounds: {}.", self.m.say()),
        })
    }

    fn paused(&mut self) {
        self.game.seats.lift_all();
        for b in self.game.beetles.iter_mut() {
            b.finger = None;
        }
    }
}

toy_kit::ios_shell!(DungBeetles);
