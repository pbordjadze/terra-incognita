//! Dominoes (a working title): the double-nine game in pairs as Havana plays it on the street tables, one
//! phone flat on a table with four seats round it. People take seats by touching their edge; the toy plays
//! every empty seat, from that seat's own tiles only (`bot.rs`). Drag a tile to an open end and it snaps
//! there; who can't go knocks. The rules are `game.rs`'s, the table's time `table.rs`'s, the places
//! `layout.rs`'s.
//!
//! Drawn as Juan Padrón's *¡Vampiros en La Habana!* (ICAIC, Havana, 1985) was made: hand-drawn cels, inked
//! on the front and painted flat on the back (`cel.rs`), laid over a painted background and photographed
//! on a rostrum, twelve drawings a second (`camera.rs`); the lights' flicker is the studio's own (the power
//! dipped whenever someone welded nearby). The sound is the street and a radio's son on the film's optical
//! track (`sound.rs`).

pub mod bot;
pub mod camera;
pub mod cel;
pub mod cues;
pub mod draw;
pub mod ending;
pub mod game;
pub mod input;
pub mod layout;
pub mod museum;
pub mod scene;
pub mod sound;
pub mod table;

use camera::Camera;
use cel::{Cels, Sheet};
use game::{Result as HandResult, Variant, SEATS};
use layout::Table;
use serde::{Deserialize, Serialize};
use table::{Ev, Play, Sit};
use toy_kit::rounds::{Match, Outcome, Play as Turns, Rules, Stage};
use toy_kit::{info, Ctx, PointerEvent, Synth, Toy};

/// Where it is: Centro Habana, Havana (lon, lat).
pub const PLACE: (f64, f64) = (-82.3666, 23.1367);

/// Drawings a second (on twos) and frames a second.
const DRAWINGS: f64 = 12.0;
const FRAMES: f64 = 24.0;

pub const RULES: [&str; 3] = ["Double-nine set", "Play in pairs", "Block game"];

/// A finger on a tile of a person's hand.
#[derive(Clone, Copy, Debug)]
pub struct Drag {
    pub id: u64,
    pub seat: usize,
    pub tile: game::Tile,
    pub at: [f64; 2],
    pub from: [f64; 2],
    pub moved: bool,
    pub hidden: bool,
}

#[derive(Serialize, Deserialize)]
struct Saved {
    play: Play,
    round: String,
    variant: Variant,
}

pub struct Dominoes {
    pub(crate) play: Play,
    pub(crate) round: Match,
    pub(crate) variant: Variant,
    pub(crate) layout: Table,
    pub(crate) cels: Cels,
    pub(crate) bg: Sheet,
    pub(crate) held: Sheet,
    pub(crate) act: Sheet,
    pub(crate) camera: Camera,
    pub(crate) sound: sound::Sound,
    pub(crate) t: f64,
    pub(crate) px: [u32; 2],
    pub(crate) ppp: f64,
    pub(crate) still: bool,
    /// the painted background is for this size
    painted: bool,
    /// what the held cel last showed, and the drawing on the action cel
    held_key: u64,
    drawing: i64,
    drawn: Option<i64>,
    pub(crate) drag: Option<Drag>,
    /// a tile tapped that fits both ends: the seat and the tile
    pub(crate) chosen: Option<(usize, game::Tile)>,
    /// until when a person's tiles stand shown (two or more people at the table)
    pub(crate) peek: [f64; SEATS],
    /// the score as the chalk has written it so far, per side
    pub(crate) chalked: Vec<f64>,
    /// when each seat last knocked, laid a tile, mixed (for the players' poses)
    pub(crate) knocked: [f64; SEATS],
    /// when the game was won (and by which seat), for the cheer
    pub(crate) cheer: Option<(f64, usize)>,
    /// seconds the match's winner has stood untouched
    idle_won: f64,
    /// what the last touches stirred into the next mixing
    pub(crate) stir: u64,
    /// when the last tile was slammed (the line's tiles jump)
    pub(crate) slammed: f64,
    /// the lamp's pool over whoever's turn it is: x, y, half sizes, how bright (0 to 1)
    pub(crate) lamp: [f64; 5],
}

/// Seconds before the first game's win that the toy opens (a tenth-of-a-second step at a time).
const LEAD: f64 = 13.0;

/// The table the toy opens on: a game near its end, a few tiles down in the hand that wins it and the
/// next player thinking, so the first half minute holds a game won (the same seed plays the same game).
pub(crate) fn opening(variant: Variant, seed: u64, layout: &Table) -> Play {
    const DT: f64 = 0.05;
    let mut sim = Play::new(variant, seed);
    let mut won = 0usize;
    for i in 0..60_000 {
        sim.update(DT, layout);
        if sim
            .take_events()
            .iter()
            .any(|e| matches!(e, Ev::Won { .. }))
        {
            won = i;
            break;
        }
    }
    let mut play = Play::new(variant, seed);
    for _ in 0..won.saturating_sub((LEAD / DT) as usize) {
        play.update(DT, layout);
        play.take_events();
    }
    // on to a toy's turn with a few tiles down (not mid-slide or mid-mix)
    for _ in 0..400 {
        if matches!(play.phase, table::Phase::Turn { .. }) && play.game.hand.line.len() >= 3 {
            break;
        }
        play.update(DT, layout);
    }
    play.take_events();
    play
}

fn rules() -> Rules {
    Rules {
        players: SEATS,
        play: Turns::Turns,
        // a game is to 100 points, not to a count of hands: the match is ended by the table (`finish`)
        first_to: 999,
        countdown: 0.0,
        point_pause: 0.0,
        won_pause: 2.0,
    }
}

impl Dominoes {
    fn sheets(ctx: &Ctx, size: [u32; 2]) -> (Sheet, Sheet, Sheet) {
        (
            Sheet::new(&ctx.gpu, size, "dominoes background"),
            Sheet::new(&ctx.gpu, size, "dominoes held cel"),
            Sheet::new(&ctx.gpu, size, "dominoes action cel"),
        )
    }

    fn points(&self) -> [f64; 2] {
        [self.px[0] as f64 / self.ppp, self.px[1] as f64 / self.ppp]
    }

    /// The side's score as chalked so far (catching up with the real one a stroke at a time).
    fn chalk_up(&mut self, dt: f64) {
        let s = &self.play.game.scores;
        self.chalked.resize(s.len(), 0.0);
        for (c, &real) in self.chalked.iter_mut().zip(s) {
            let real = real as f64;
            if *c > real {
                *c = real;
            } else if *c < real {
                // ten points a stroke, a stroke in a fifth of a second
                *c = (*c + dt * 50.0).min(real);
            }
        }
    }

    /// A person sits down at seat `s`.
    pub(crate) fn sit(&mut self, s: usize) {
        if s < SEATS && self.play.sit[s] == Sit::Toy {
            self.play.sit[s] = Sit::Person;
            self.play.helped[s] = 0;
        }
    }

    /// The match is over (a side reached 100): every seat but the winner's is out, so the match's winner is it.
    fn finish(&mut self, seat: usize) {
        for s in 0..SEATS {
            if s != seat {
                self.round.out(s);
            }
        }
    }

    fn hear(&mut self, evs: &[Ev]) {
        use sound::Hit;
        let pan = |s: usize, l: &Table| {
            let c = l.seat(s).middle();
            ((c[0] / l.size[0].max(1.0)) * 2.0 - 1.0) as f32 * 0.7
        };
        for e in evs {
            match *e {
                Ev::Mix => self.sound.hit(Hit::Mix),
                Ev::Clack { seat, pips, double } => {
                    self.knocked[seat] = -10.0;
                    self.sound.hit(Hit::Clack {
                        vel: 0.7 + pips as f32 / 40.0,
                        pan: pan(seat, &self.layout),
                        double,
                    })
                }
                Ev::Slam { seat } => {
                    self.slammed = self.t;
                    self.sound.hit(Hit::Slam {
                        pan: pan(seat, &self.layout),
                    })
                }
                Ev::Knock { seat } => {
                    self.knocked[seat] = self.t;
                    self.sound.hit(Hit::Knock {
                        pan: pan(seat, &self.layout),
                    })
                }
                Ev::Draw { seat } => self.sound.hit(Hit::Draw {
                    pan: pan(seat, &self.layout),
                }),
                Ev::Chalk { side, points } => {
                    let seat = (0..SEATS)
                        .find(|&s| self.play.game.variant.side(s) == side)
                        .unwrap_or(0);
                    self.sound.hit(Hit::Chalk {
                        strokes: points.div_ceil(10).max(1),
                        pan: pan(seat, &self.layout),
                    })
                }
                Ev::Won { seat, .. } => {
                    self.cheer = Some((self.t, seat));
                    self.sound.hit(Hit::Won);
                }
                Ev::Hand { .. } | Ev::Turn { .. } => {}
            }
        }
    }

    /// The match hears what the table did.
    fn score(&mut self, evs: &[Ev]) {
        for e in evs {
            match *e {
                Ev::Hand { result, .. } if self.round.playing() => {
                    let o = match result {
                        HandResult::Domino(s) | HandResult::Blocked(s) => Outcome::Seat(s),
                        HandResult::Tied => Outcome::Draw,
                    };
                    self.round.point(o);
                }
                Ev::Won { seat, .. }
                    if !matches!(self.round.stage(), Stage::Ready | Stage::Won { .. }) =>
                {
                    self.finish(seat);
                }
                _ => {}
            }
        }
    }

    /// A new game: the tiles mixed, the variant as the switches stand.
    pub(crate) fn new_game(&mut self) {
        // (the tiles mixed by the moment and the place of the touch that started it)
        let salt = (self.t * 1000.0) as u64 ^ (self.stir.wrapping_mul(0x9E37_79B9_7F4A_7C15));
        self.play.restart(self.variant, salt);
        self.chalked = vec![0.0; self.variant.sides()];
        self.chosen = None;
        self.drag = None;
        self.cheer = None;
    }

    /// Back to the table playing itself (no one has touched the winner for a while).
    fn back_to_ready(&mut self) {
        self.round.restart();
        self.play.sit = [Sit::Toy; SEATS];
        self.new_game();
    }

    pub(crate) fn match_touch(&mut self, e: &PointerEvent) -> bool {
        let before = self.round.stage();
        let took = self.round.touch(e.t);
        let after = self.round.stage();
        match (before, after) {
            (Stage::Ready, s) if s != Stage::Ready => {
                let seat = self.layout.nearest([e.x, e.y]);
                self.play.sit = [Sit::Toy; SEATS];
                self.sit(seat);
                self.new_game();
                self.idle_won = 0.0;
            }
            (Stage::Won { .. }, s) if !matches!(s, Stage::Won { .. }) => {
                self.new_game();
                self.idle_won = 0.0;
            }
            _ => {}
        }
        took && !matches!(after, Stage::Playing { .. })
    }
}

impl Toy for Dominoes {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let px = [ctx.width.max(1), ctx.height.max(1)];
        let ppp = if ctx.ppp.is_finite() && ctx.ppp > 0.0 {
            ctx.ppp
        } else {
            1.0
        };
        let (bg, held, act) = Dominoes::sheets(ctx, px);
        let mut camera = Camera::new(&ctx.gpu);
        camera.lay(&ctx.gpu, &bg, &held, &act);
        let variant = Variant::default();
        let seed = 0xD0_0E5;
        let layout = Table::new([px[0] as f64 / ppp, px[1] as f64 / ppp]);
        let play = opening(variant, seed, &layout);
        let chalked = play.game.scores.iter().map(|&x| x as f64).collect();
        Ok(Dominoes {
            play,
            round: Match::new(rules()),
            variant,
            layout,
            cels: Cels::new(&ctx.gpu),
            bg,
            held,
            act,
            camera,
            sound: sound::Sound::default(),
            t: 0.0,
            px,
            ppp,
            still: ctx.reduce_motion,
            painted: false,
            held_key: 0,
            drawing: 0,
            drawn: None,
            drag: None,
            chosen: None,
            peek: [0.0; SEATS],
            chalked,
            knocked: [-10.0; SEATS],
            cheer: None,
            idle_won: 0.0,
            stir: 0,
            slammed: -10.0,
            lamp: [0.0; 5],
        })
    }

    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.camera.ready()
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.px = [ctx.width.max(1), ctx.height.max(1)];
        self.ppp = if ctx.ppp.is_finite() && ctx.ppp > 0.0 {
            ctx.ppp
        } else {
            1.0
        };
        let (bg, held, act) = Dominoes::sheets(ctx, self.px);
        self.camera.lay(&ctx.gpu, &bg, &held, &act);
        (self.bg, self.held, self.act) = (bg, held, act);
        self.layout = Table::new(self.points());
        self.painted = false;
        self.held_key = 0;
        self.drawn = None;
        self.drag = None;
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.still = ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        self.on_pointer(ctx, e);
    }

    fn update(&mut self, _ctx: &mut Ctx, t: f64, dt: f64) {
        self.t = t;
        let dt = if dt.is_finite() {
            dt.clamp(0.0, 0.25)
        } else {
            0.0
        };
        self.round.update(t);
        self.play.update(dt, &self.layout);
        let evs = self.play.take_events();
        self.hear(&evs);
        self.score(&evs);
        self.round.take_events();
        self.chalk_up(dt);
        self.move_lamp(dt);
        match self.round.stage() {
            Stage::Ready => {
                // the table plays on by itself; a game it finishes starts again
                if let table::Phase::Over { for_s } = self.play.phase {
                    if for_s > ending::HOLD {
                        self.new_game();
                    }
                }
            }
            Stage::Won { .. } => {
                self.idle_won += dt;
                if self.idle_won > 14.0 {
                    self.back_to_ready();
                }
            }
            _ => {}
        }
        let h = &self.play.game.hand;
        let n = self.variant.hand() as f32;
        let left = h.hands.iter().map(|x| x.len()).min().unwrap_or(0) as f32;
        let heat = if h.line.is_empty() {
            0.0
        } else {
            1.0 - left / n
        };
        self.sound.set(heat, self.play.persons_turn().is_some());
        let rate = if self.drag.is_some() {
            FRAMES
        } else {
            DRAWINGS
        };
        let rate = if self.still { rate * 0.5 } else { rate };
        self.drawing = (t * rate).floor() as i64;
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        if !self.painted {
            self.paint_background(ctx, &mut enc);
            self.painted = true;
        }
        let key = self.held_key();
        if key != self.held_key {
            self.held_key = key;
            self.draw_held(ctx, &mut enc);
        }
        if self.drawn != Some(self.drawing) {
            self.drawn = Some(self.drawing);
            self.draw_action(ctx, &mut enc);
        }
        let u = self.print();
        self.camera.shoot(&ctx.gpu, &mut enc, target, u);
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn save(&self) -> Option<String> {
        serde_json::to_string(&Saved {
            play: self.play.clone(),
            round: self.round.save(),
            variant: self.variant,
        })
        .ok()
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        let Ok(s) = serde_json::from_str::<Saved>(saved) else {
            return;
        };
        let Some(round) = Match::restored(&s.round) else {
            return;
        };
        if !s.play.whole() || s.variant != s.play.game.variant && !matches!(s.variant.top, 6 | 9) {
            return;
        }
        if round.players() != SEATS {
            return;
        }
        self.play = s.play;
        self.variant = Variant {
            top: if s.variant.top >= 9 { 9 } else { 6 },
            ..s.variant
        };
        self.round = round;
        self.chalked = self.play.game.scores.iter().map(|&x| x as f64).collect();
        self.drag = None;
        self.chosen = None;
        self.held_key = 0;
        self.drawn = None;
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        self.places()
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let from = self.layout.in_hand(0, 4, 10, 0.0).c;
        let b = self.layout.board;
        let to = [b[0] + b[2] * 0.5, b[1] + b[3] * 0.5];
        Some(info::Demo::new(
            "Dominoes on a Havana street. Drag a tile to an open end.",
            vec![
                info::Stroke::tap(0.3, from),
                info::Stroke::drag(1.4, 1.1, from, to),
            ],
        ))
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(museum::rules())
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "¡Vampiros en La Habana!",
            maker: "Juan Padrón",
            place: "ICAIC, Havana",
            year: 1985,
        })
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        museum::exhibits()
    }

    fn switches(&self) -> Vec<toy_kit::switches::Switch> {
        let v = self.variant;
        toy_kit::switches::Switch::all(&RULES, &[v.top == 9, v.pairs, !v.draw])
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        let mut v = self.variant;
        match i {
            0 => v.top = if on { 9 } else { 6 },
            1 => v.pairs = on,
            2 => v.draw = !on,
            _ => return,
        }
        if v != self.variant {
            self.variant = v;
            // the new rules take a new game: the tiles mixed again at once, the scores cleared
            self.new_game();
        }
    }

    fn label(&self, _ctx: &Ctx) -> Option<toy_kit::Label> {
        None
    }
}

toy_kit::ios_shell!(Dominoes);
