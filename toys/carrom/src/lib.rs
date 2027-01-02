//! Carrom (a working title): the board game of South Asia, by the International Carrom Federation's laws, as
//! the carrom clubs of North Chennai play it. Two players face each other across a phone laid flat on a table,
//! four sit round an iPad, partners across; anyone alone plays the toy. Before a touch the toy plays itself.
//! On your turn, slide the striker along your base line, draw it back, and let go.
//!
//! The laws are `game.rs` (tested law by law), the board's physics `board.rs`, the toy's own player `ai.rs`,
//! a game's run `table.rs`. It is printed as Sivakasi's offset presses printed matchbox and firework labels:
//! the picture made as separations, one plate an ink (`plate.rs`, `art.rs`), and the press laying the inks
//! down through halftone screens, a little out of register, a new sheet twelve times a second
//! (`print.wgsl`). The sound is the board's own and the club's radio (`sound.rs`, `music.rs`).

pub mod ai;
pub mod art;
pub mod board;
pub mod figure;
pub mod game;
pub mod label;
pub mod letters;
pub mod music;
pub mod plate;
pub mod score;
pub mod shot;
pub mod sound;
pub mod table;
pub mod trig;
pub mod view;

use board::{Hit, HALF, STRIKER_R, STRIKER_V};
use plate::Plates;
use table::{Event, Phase, Table, Who};
use toy_kit::backdrop::{Backdrop, BackdropParams};
use toy_kit::rounds::{Match, Outcome, Play, Rules};
use toy_kit::{info, Ctx, Phase as Finger, PointerEvent, Synth, Toy};
use view::View;

/// Where it is: the Cherian Nagar Carrom Club, New Washermanpet, North Chennai (lon, lat).
pub const PLACE: (f64, f64) = (80.2905, 13.1206);

/// The museum card (`Toy::museum`), for the wings' globes in Terra.
pub fn museum() -> Vec<info::Exhibit> {
    use info::Exhibit;
    vec![
        Exhibit::look(
            "Book of Labels for Coronation Fireworks",
            "Unknown maker, Sivakasi, 20th century",
            "Firework labels printed offset in a few bright inks, each its own plate. The picture here is made the same way.",
        )
        .see(
            "See it at the Museum of Art & Photography",
            "https://map-india.org/collections/cumulus/popular-culture/POP.00595/?id=63436",
        )
        // Sivakasi, where the labels were printed
        .at(77.80, 9.45),
        Exhibit::sound(
            "Viswanathan–Ramamoorthy",
            "M. S. Viswanathan and T. K. Ramamoorthy, Madras, 1952–65",
            "Tamil film songs with accordion, piccolo, xylophone and tuba. Here a radio plays a few notes for each pocket.",
        )
        .see(
            "Read about them",
            "https://en.wikipedia.org/wiki/Viswanathan%E2%80%93Ramamoorthy",
        )
        // Madras (Chennai), where they wrote for the films
        .at(80.27, 13.08),
        Exhibit::real(
            "The Laws of Carrom",
            "International Carrom Federation, founded in Chennai, 1988",
            "Nine white, nine black and the queen (red; pink here); the striker flicked from the base line; a pocketed striker costs a coin.",
        )
        .see(
            "Read the laws",
            "https://www.carrom.de/_files/ugd/944b7d_bdb04c1b32df49fbafc5b649f6e03214.pdf",
        )
        // Chennai, where the International Carrom Federation was founded
        .at(80.27, 13.08),
        Exhibit::place(
            "Cherian Nagar Carrom Club, Chennai",
            "New Washermanpet, North Chennai",
            "Six boards and a run of national champions. Its players began on the street boards.",
        )
        .see(
            "Read about it",
            "https://thefederal.com/category/news/carrom-champion-khazima-north-chennai-173425",
        ),
    ]
}

/// Sheets the press prints a second (each plate's slip new on each).
const SHEETS: f64 = 12.0;
/// A pull this long (points) is full power.
const FULL_PULL: f64 = 150.0;
/// Untouched this long (s), a game goes back to the toy playing itself.
const IDLE: f64 = 150.0;
/// The toy's first game, as it opens: the seed of its choices and its strength. Of the first 300 seeds at full
/// strength (`examples/opening.rs`), this one's breaker clears the board in eight strokes, about 17 s: a won
/// board, counted in, inside the card's first seconds. A game someone joins is played at `STRENGTH`.
const OPENING: (u64, usize) = (235, 2);
const STRENGTH: usize = 1;
/// The seed a game restored without one plays on with.
const RESTORED: u64 = 0x5EED;

const PRESS: &str = include_str!("print.wgsl");
const SWITCHES: [&str; 3] = [
    "Cover the queen",
    "Pocketed striker costs a coin",
    "Powder on the board",
];

/// What a finger on the board is doing.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Grip {
    /// Down on the striker, not yet moved enough to say.
    Undecided,
    /// Sliding the striker along the base line.
    Slide,
    /// Drawing it back to flick.
    Pull,
    /// On something else (the strength stars, a seat taken): nothing more.
    Done,
}

#[derive(Clone, Copy, Debug)]
struct Hold {
    id: u64,
    seat: usize,
    grip: Grip,
    down: [f64; 2],
    at: [f64; 2],
}

pub struct Carrom {
    table: Table,
    view: View,
    play: Match,
    plates: Plates,
    press: Backdrop,
    sound: sound::Sound,
    hold: Option<Hold>,
    on: [bool; 3],
    t: f64,
    ppp: f64,
    size: [u32; 2],
    still: bool,
    last_touch: f64,
    /// The pocketed run this turn (for the xylophone's climb).
    run: u32,
    /// When the demo game ended (to start another).
    over_at: Option<f64>,
    /// A won board's points counted in so far (for the sound of each).
    counted: u32,
    /// The toy's strength as last chosen at its stars (a new game is played at it).
    chosen: usize,
}

impl Carrom {
    fn points(&self) -> [f64; 2] {
        [
            self.size[0] as f64 / self.ppp.max(0.1),
            self.size[1] as f64 / self.ppp.max(0.1),
        ]
    }

    /// Two seats on a phone, four on anything as big as an iPad.
    fn players(points: [f64; 2]) -> usize {
        if points[0].min(points[1]) >= 700.0 {
            4
        } else {
            2
        }
    }

    fn plate_k(ppp: f64, points: [f64; 2]) -> f32 {
        // two plate pixels a point at most, and never past a texture's 8192
        let most = 8000.0 / (points[0] * 2.0 + plate::GUTTER as f64).max(1.0);
        (ppp.min(2.0).min(most).max(0.25)) as f32
    }

    /// A fresh table: the toy playing every seat, the break already on its way.
    fn fresh(players: usize, on: [bool; 3], seed: u64) -> Table {
        // (a switch already off is the game's first line, so the game plays again under it)
        let mut t = Table::new(players, game::Laws::default(), true, seed);
        for (i, &o) in on.iter().enumerate() {
            if !o {
                t.switch(i, false);
            }
        }
        t
    }

    /// A new game with these seats played by fingers.
    fn new_game(&mut self, hands: [Who; 4]) {
        let seed = (self.t * 1000.0) as u64 ^ 0x5EED;
        self.table = Self::fresh(self.view.players(), self.on, seed);
        self.table.strength = self.strength();
        for (i, w) in hands.iter().enumerate() {
            self.table.sit(i, *w);
        }
        self.run = 0;
        self.over_at = None;
    }

    fn strength(&self) -> usize {
        self.chosen
    }

    /// The match is between the two sides, in singles or doubles: one game of carrom.
    fn rules_for() -> Rules {
        Rules {
            players: 2,
            play: Play::Against,
            first_to: 1,
            countdown: 0.0,
            point_pause: 1.0,
            won_pause: 2.5,
        }
    }

    /// The striker on screen (points).
    fn striker_pt(&self) -> [f64; 2] {
        self.view.pt(self.table.striker_at())
    }

    fn sounds(&mut self, ctx: &mut Ctx) {
        self.radio_cues();
        // (the phone buzzes only for a game someone is playing, never for the toy playing itself)
        let feel = self.play.playing() && self.table.who.contains(&Who::Hand);
        let haptic = |ctx: &mut Ctx, h: toy_kit::chrome::Haptic| {
            if feel {
                ctx.feel(h);
            }
        };
        let mut slide = 0.0;
        for d in self.table.board.d.iter().filter(|d| d.on) {
            slide += (d.v[0] * d.v[0] + d.v[1] * d.v[1]).sqrt();
        }
        self.sound.slide(slide as f32);
        let x_of = |v: &View, p: [f64; 2]| {
            let q = v.pt(p);
            ((q[0] / v.size[0]) * 2.0 - 1.0) as f32
        };
        for k in 0..self.table.events.len() {
            let e = self.table.events[k];
            let c = match e {
                Event::Hit(Hit::Disc { a, speed, at, .. }) => {
                    if a == board::STRIKER && speed > 1.2 {
                        haptic(ctx, toy_kit::chrome::Haptic::Tick);
                    }
                    sound::Cue::Knock {
                        speed: speed as f32,
                        striker: a == board::STRIKER,
                        x: x_of(&self.view, at),
                    }
                }
                Event::Hit(Hit::Cushion { speed, at, .. }) => sound::Cue::Cushion {
                    speed: speed as f32,
                    x: x_of(&self.view, at),
                },
                Event::Hit(Hit::Pocket { a, pocket, speed }) => {
                    let inside = self.inside(pocket);
                    let p = board::POCKETS[pocket];
                    self.sound.cue(sound::Cue::Drop {
                        speed: speed as f32,
                        x: x_of(&self.view, p),
                        inside,
                    });
                    haptic(ctx, toy_kit::chrome::Haptic::Soft);
                    let mine = self
                        .table
                        .game
                        .colour(self.table.game.team(self.table.game.turn));
                    let own = matches!(
                        (board::kind(a), mine),
                        (board::Kind::White, game::Colour::White)
                            | (board::Kind::Black, game::Colour::Black)
                    );
                    if a == board::QUEEN {
                        sound::Cue::Queen
                    } else if own {
                        self.run += 1;
                        sound::Cue::Pocketed(self.run)
                    } else {
                        continue;
                    }
                }
                Event::Flick(p) => {
                    haptic(ctx, toy_kit::chrome::Haptic::Firm);
                    sound::Cue::Flick {
                        power: p as f32,
                        x: x_of(&self.view, self.table.striker_at()),
                    }
                }
                Event::Covered(_) => sound::Cue::Covered,
                Event::Due(_) => sound::Cue::Due,
                Event::Board(..) => sound::Cue::Board,
                Event::Game(_) => sound::Cue::Game,
                Event::Turn(s) => {
                    self.run = 0;
                    if self.table.who[s] == Who::Hand {
                        sound::Cue::Turn
                    } else {
                        continue;
                    }
                }
                Event::Back(_) | Event::QueenBack => continue,
            };
            self.sound.cue(c);
        }
        self.table.events.clear();
    }

    /// The radio's own cues: it strikes up at a board's break, and counts a won board's points into the
    /// winner's numerals one by one.
    fn radio_cues(&mut self) {
        let g = &self.table.game;
        let flicked = self
            .table
            .events
            .iter()
            .any(|e| matches!(e, Event::Flick(_)));
        if flicked && g.breaking && g.tries == 0 {
            self.sound.cue(sound::Cue::Opening);
        }
        let now = match self.table.board_won() {
            Some((_, pts, at)) => score::counted(pts, self.table.time - at),
            None => 0,
        };
        if now > self.counted {
            self.sound.cue(sound::Cue::Count(now));
        }
        self.counted = now;
    }

    /// How many carrommen this pocket's net already holds (as the eye counts the ones that fell there).
    fn inside(&self, pocket: usize) -> u32 {
        let c = board::POCKETS[pocket];
        self.table
            .board
            .d
            .iter()
            .skip(1)
            .filter(|d| !d.on && d.p == c)
            .count()
            .saturating_sub(1) as u32
    }

    /// A finger came down at `q` in seat `seat`.
    fn down(&mut self, ctx: &mut Ctx, e: &PointerEvent, seat: usize) {
        let q = [e.x, e.y];
        let mut grip = Grip::Done;
        // the strength stars of a seat the toy plays
        let (stars, gap) = label::Panel::of(&self.view, seat).stars();
        let near = |a: [f64; 2], b: [f64; 2], r: f64| (a[0] - b[0]).hypot(a[1] - b[1]) < r;
        if self.table.who[seat] == Who::Toy && near(q, stars, (gap * 1.8).max(26.0)) {
            self.table.strength = (self.table.strength + 1) % 3;
            self.chosen = self.table.strength;
            ctx.feel(toy_kit::chrome::Haptic::Tick);
            self.sound.cue(sound::Cue::Turn);
        } else if !self.play.playing() {
            // the first touch starts a game, its seat taken by the finger; after a game's end, another
            let ready = self.play.stage() == toy_kit::rounds::Stage::Ready;
            if self.play.touch(e.t) && self.play.playing() {
                let mut hands = if ready { [Who::Toy; 4] } else { self.table.who };
                hands[seat] = Who::Hand;
                self.new_game(hands);
            }
        } else {
            if self.table.who[seat] == Who::Toy {
                self.table.sit(seat, Who::Hand);
                ctx.feel(toy_kit::chrome::Haptic::Tick);
            }
            if self.table.hand_turn() && self.table.game.turn == seat {
                let s = self.striker_pt();
                if near(q, s, (self.view.len(STRIKER_R) * 2.6).max(26.0)) {
                    grip = Grip::Undecided;
                } else {
                    grip = Grip::Slide;
                    self.slide_to(seat, q);
                }
            }
        }
        self.hold = Some(Hold {
            id: e.id,
            seat,
            grip,
            down: q,
            at: q,
        });
    }

    fn slide_to(&mut self, seat: usize, q: [f64; 2]) {
        let l = self.view.local(seat, q);
        self.table.place(l[0]);
    }

    fn moved(&mut self, q: [f64; 2]) {
        let Some(mut h) = self.hold else {
            return;
        };
        h.at = q;
        if h.grip == Grip::Undecided {
            let d = [q[0] - h.down[0], q[1] - h.down[1]];
            if d[0].hypot(d[1]) > 8.0 {
                // along the base line slides it; away from it draws it back
                let a = self.view.local(h.seat, h.down);
                let b = self.view.local(h.seat, q);
                let (du, dv) = (b[0] - a[0], b[1] - a[1]);
                h.grip = if du.abs() > dv.abs() * 1.6 {
                    Grip::Slide
                } else {
                    Grip::Pull
                };
            }
        }
        match h.grip {
            Grip::Slide => self.slide_to(h.seat, q),
            Grip::Pull => {
                let s = self.view.local(h.seat, self.striker_pt());
                let f = self.view.local(h.seat, q);
                let d = [s[0] - f[0], s[1] - f[1]];
                let pull = self.view.len(d[0].hypot(d[1]));
                let power = (pull / FULL_PULL).min(1.0);
                self.table.draw_back(Some((d[0].atan2(d[1]), power)));
            }
            _ => {}
        }
        self.hold = Some(h);
    }

    fn lifted(&mut self, cancel: bool) {
        if let Some(h) = self.hold.take() {
            if h.grip == Grip::Pull {
                if cancel {
                    self.table.draw_back(None);
                } else {
                    self.table.flick();
                }
            }
        }
    }

    fn follow_match(&mut self) {
        if self.play.playing() {
            if let Some(w) = self.table.game.winner {
                if self.table.phase == Phase::Over {
                    self.play.point(Outcome::Seat(w));
                }
            }
            if self.t - self.last_touch > IDLE {
                // no one has touched it in a long while: the toy plays itself again
                self.play.restart();
                self.new_game([Who::Toy; 4]);
            }
        } else if self.play.stage() == toy_kit::rounds::Stage::Ready
            && self.table.phase == Phase::Over
        {
            let at = *self.over_at.get_or_insert(self.t);
            if self.t - at > 6.0 {
                self.new_game([Who::Toy; 4]);
            }
        }
        let _ = self.play.take_events();
    }

    /// The winning team while the match's end stands.
    fn winner(&self) -> Option<usize> {
        match self.play.stage() {
            toy_kit::rounds::Stage::Won {
                outcome: Outcome::Seat(w),
                ..
            } => Some(w),
            _ => match self.table.phase {
                Phase::Over => self.table.game.winner,
                _ => None,
            },
        }
    }
}

impl Toy for Carrom {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let size = [ctx.width.max(1), ctx.height.max(1)];
        let ppp = ctx.ppp.max(0.1);
        let points = [size[0] as f64 / ppp, size[1] as f64 / ppp];
        let players = Self::players(points);
        let view = View::new(players, points);
        let plates = Plates::new(&ctx.gpu, points, Self::plate_k(ppp, points));
        let press = Backdrop::textured(&ctx.gpu, "carrom press", PRESS, &plates.view);
        let on = [true; 3];
        let mut table = Self::fresh(players, on, OPENING.0);
        table.strength = OPENING.1;
        // it opens with the toy's hand already drawing the striker back for the break: the flick comes
        // a fifth of a second in, and the pack scatters in the first second
        for _ in 0..240 {
            if table.phase != Phase::Aim || table.aim.is_some_and(|(_, p)| p > 0.55) {
                break;
            }
            table.update(1.0 / 60.0);
        }
        table.events.clear();
        Ok(Carrom {
            table,
            view,
            play: Match::new(Self::rules_for()),
            plates,
            press,
            sound: sound::Sound::default(),
            hold: None,
            on,
            t: 0.0,
            ppp,
            size,
            still: ctx.reduce_motion,
            last_touch: 0.0,
            run: 0,
            over_at: None,
            counted: 0,
            chosen: STRENGTH,
        })
    }

    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.press.ready()
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size = [ctx.width.max(1), ctx.height.max(1)];
        self.ppp = ctx.ppp.max(0.1);
        let points = self.points();
        self.view = View::new(self.table.seats(), points);
        self.plates = Plates::new(&ctx.gpu, points, Self::plate_k(self.ppp, points));
        self.press = Backdrop::textured(&ctx.gpu, "carrom press", PRESS, &self.plates.view);
        self.hold = None;
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.still = ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        if !(e.x.is_finite() && e.y.is_finite()) {
            return;
        }
        let seat = self.view.seats.finger(&e);
        self.last_touch = self.t;
        match e.phase {
            Finger::Down => {
                if self.hold.is_some() {
                    return;
                }
                if let Some(s) = seat {
                    self.down(ctx, &e, s);
                }
            }
            Finger::Move => {
                if self.hold.is_some_and(|h| h.id == e.id) {
                    self.moved([e.x, e.y]);
                }
            }
            Finger::Up | Finger::Cancel => {
                if self.hold.is_some_and(|h| h.id == e.id) {
                    self.moved([e.x, e.y]);
                    self.lifted(e.phase == Finger::Cancel);
                }
            }
        }
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        self.t = t;
        self.play.update(t);
        self.table.update(dt);
        self.sounds(ctx);
        self.follow_match();
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        let scene = art::Scene {
            table: &self.table,
            view: &self.view,
            t: self.table.time,
            winner: self.winner(),
        };
        art::draw(&mut self.plates, &scene);
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.plates.render(&ctx.gpu, &mut enc);
        let sheet = if self.still {
            1.0
        } else {
            ((self.t * SHEETS).floor() % 9973.0) as f32
        };
        let params = BackdropParams {
            time: 0.0,
            scale: 1.0,
            center: [0.0, 0.0],
            p: [
                sheet,
                self.ppp as f32,
                self.plates.k,
                if self.still { 1.0 } else { 0.0 },
                self.plates.size[0] as f32,
                self.plates.size[1] as f32,
                plate::GUTTER as f32,
                2.4,
            ],
        };
        self.press
            .render(&ctx.gpu, &mut enc, target, [ctx.width, ctx.height], &params);
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn save(&self) -> Option<String> {
        let who: Vec<u8> = self
            .table
            .who
            .iter()
            .map(|w| u8::from(*w == Who::Hand))
            .collect();
        let v = serde_json::json!({
            "v": 1,
            "seats": self.table.seats(),
            "shots": self.table.lines(),
            "who": who,
            "strength": self.table.strength,
            "seed": self.table.seed(),
            "on": self.on,
            "match": self.play.save(),
        });
        Some(v.to_string())
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        let Ok(v) = serde_json::from_str::<serde_json::Value>(saved) else {
            return;
        };
        if v["v"] != 1 || v["seats"].as_u64() != Some(self.table.seats() as u64) {
            return;
        }
        let Some(lines) = v["shots"].as_array() else {
            return;
        };
        let lines: Vec<String> = lines
            .iter()
            .take(table::MOST_LINES + 1)
            .filter_map(|l| l.as_str().map(String::from))
            .collect();
        let seed = v["seed"].as_u64().unwrap_or(RESTORED);
        let Some(mut t) = Table::replay(self.table.seats(), &lines, seed) else {
            return;
        };
        // (the strength first: the toy's player starts thinking as soon as he is seated)
        t.strength = v["strength"].as_u64().unwrap_or(1).min(2) as usize;
        self.chosen = t.strength;
        if let Some(who) = v["who"].as_array() {
            for (i, w) in who.iter().take(4).enumerate() {
                t.sit(
                    i,
                    if w.as_u64() == Some(1) {
                        Who::Hand
                    } else {
                        Who::Toy
                    },
                );
            }
        }
        if let Some(on) = v["on"].as_array() {
            for (i, o) in on.iter().take(3).enumerate() {
                self.on[i] = o.as_bool().unwrap_or(true);
            }
        }
        if let Some(m) = v["match"].as_str().and_then(Match::restored) {
            if m.rules().players == 2 {
                self.play = m;
            }
        }
        self.table = t;
        self.hold = None;
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let v = &self.view;
        let turn = self.table.game.turn.min(v.players() - 1);
        let u = self.table.u;
        let stars = |i: usize| label::Panel::of(v, i).stars().0;
        vec![
            // the seat at turn's striker, a place along its base line, and behind it to draw it back to
            ("striker".into(), self.striker_pt()),
            (
                "slide".into(),
                v.from_local(turn, [(u + 0.12).min(0.2), STRIKER_V]),
            ),
            // (drawn back straight away from the middle of the board: a shot at the pack)
            ("behind".into(), {
                let away = [u, STRIKER_V];
                let n = away[0].hypot(away[1]).max(1e-6);
                v.from_local(
                    turn,
                    [u + away[0] / n * 0.24, STRIKER_V + away[1] / n * 0.24],
                )
            }),
            ("soft".into(), v.from_local(turn, [u, STRIKER_V - 0.08])),
            // somewhere in seat 0's margin and in the last seat's
            ("near".into(), v.from_local(0, [0.12, -HALF - 0.12])),
            (
                "far".into(),
                v.from_local(v.players() - 1, [0.12, -HALF - 0.12]),
            ),
            ("stars".into(), stars(0)),
            ("middle".into(), v.pt([0.0, 0.0])),
        ]
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let v = &self.view;
        let a = v.from_local(0, [-0.12, STRIKER_V]);
        let b = v.from_local(0, [0.05, STRIKER_V]);
        let pull = v.from_local(0, [-0.02, STRIKER_V - 0.22]);
        Some(info::Demo::new(
            "Slide the striker on your line. Pull it back and let go.",
            vec![
                info::Stroke::drag(0.3, 0.8, a, b),
                info::Stroke {
                    start: 1.4,
                    seconds: 1.0,
                    path: vec![b, pull],
                },
            ],
        ))
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "Carrom by the International Carrom Federation's laws, as North Chennai plays it.",
            "Flick the striker from your line. Pocket your nine first; score the other side's coins left. First to 25.",
            "The pink queen adds 3 to a board you win if your coin follows her in, until your score reaches 22.",
            "The turbaned man is the toy. Touch your end and your hand takes his place; touch his stars for his strength.",
            "The rules are above. Turn a switch off to play without it.",
        ]))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "the matchbox and firework labels",
            maker: "the offset presses of Sivakasi",
            place: "Tamil Nadu",
            year: 1947,
        })
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        crate::museum()
    }

    fn switches(&self) -> Vec<toy_kit::switches::Switch> {
        toy_kit::switches::Switch::all(&SWITCHES, &self.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if i < 3 && self.on[i] != on {
            self.on[i] = on;
            self.table.switch(i, on);
        }
    }
}

toy_kit::ios_shell!(Carrom);
