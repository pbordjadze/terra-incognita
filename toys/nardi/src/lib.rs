//! Nardi (a working title): backgammon as it is played in the courtyards of Old Tbilisi, where it is called
//! nardi. Short nardi by default (the game most Georgians play, two sides going round opposite ways, a lone
//! checker hit to the bar), long nardi a switch away (both round the same way from one head point, nothing
//! hit, a wall of six barred). For two facing each other across a phone laid on a table, or one against the
//! toy, which plays both sides by itself until someone touches it.
//!
//! A flick throws the dice into the box, where they tumble and knock; a checker is lifted and slid to a
//! point, the points it may go to marked; an illegal drop slides back. At the end the box is slammed shut.
//!
//! Painted as Niko Pirosmani painted the signboards and pictures of Tbilisi's taverns (1900s–1910s): oil
//! paint straight onto black oilcloth, one layer, a few hues, wide strokes, the black of the cloth left for
//! the dark of the box, the night and the shadows (`brush.rs`, `art.rs`, `cloth.wgsl`). The sound is the box
//! itself and the city's duduki and doli (`sound.rs`). The rules are `game/`, the toy's player `engine/`.

pub mod art;
pub mod brush;
pub mod dice;
mod draw;
mod end;
pub mod engine;
pub mod feast;
pub mod game;
mod input;
mod keep;
pub mod men;
mod play;
pub mod sound;
pub mod table;

use dice::Die;
use engine::{Strength, Think};
use game::{Game, Rules, Step, Variant};
use men::Men;
use table::Table;
use toy_kit::backdrop::Backdrop;
use toy_kit::layer::Layer;
use toy_kit::rounds::{Match, Play as Plays, Rules as MatchRules};
use toy_kit::seats::Seats;
use toy_kit::{info, Ctx, PointerEvent, Synth, Toy};

/// The museum card (`Toy::museum`), and where each label comes from for its wing's globe in Terra.
pub fn museum() -> Vec<info::Exhibit> {
    use toy_kit::info::Exhibit;
    vec![
        Exhibit::look(
            "Oil on black oilcloth",
            "Niko Pirosmani, Tbilisi, 1900s–1910s",
            "A painter of tavern signs who painted on black oilcloth in one thin layer, leaving the black for the dark.",
        )
        .see(
            "Read the essay",
            "https://www.tretyakovgallerymagazine.com/articles/1-2009-22/niko-pirosmani-glory-right-hand",
        )
        // Tbilisi, the toy's own place
        .here(),
        Exhibit::sound(
            "Urban music of Tiflis",
            "Taverns and courtyards of Tbilisi, about 1900",
            "Duduki over a held drone, the doli under them. Here the duduki calls each throw.",
        )
        .see(
            "Read about it",
            "https://www.uni-saarland.de/fachrichtung/musikwissenschaft/gfm-tagung-2023/programm-gfm-tagung-2023/zwischen-stadt-und-nation-die-urbane-musikkultur-von-tiflis/tbilissi-um-1900.html",
        )
        // Tbilisi, the toy's own place
        .here(),
        Exhibit::real(
            "Vijârishn i Chatrang",
            "A Sasanian Persian text, tr. J. C. Tarapore, 1932",
            "The board made like the earth, thirty pieces like the days and nights, the turning like the sky.",
        )
        .see("Read the text", "https://www.avesta.org/mp/chatrang.htm")
        // Ctesiphon, the Sasanian capital (SOURCES.md)
        .at(44.58, 33.09),
        Exhibit::place(
            "Old Tbilisi, Georgia",
            "Courtyards, parks and pavements below Narikala",
            "Nardi is played on boards on knees and doorsteps here. Listen for the dice called, and the box slammed shut.",
        )
        .see(
            "Read a visitor's account",
            "https://ukbgf.com/triumphs-and-tribulations-in-tbilisi/",
        ),
    ]
}

/// Where it is: the old town of Tbilisi, below Narikala (lon, lat).
pub const PLACE: (f64, f64) = (44.8085, 41.6895);

const CLOTH: &str = include_str!("cloth.wgsl");

/// What the table is doing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Show {
    /// Each side throws one die to see who starts.
    Opening { at: f64, thrown: bool },
    /// The dice wait for the side to move to throw them.
    Wait { at: f64 },
    /// The dice are in the air.
    Rolling,
    /// The side to move is playing its throw.
    Play { at: f64 },
    /// The game is over (or begun afresh): the checkers gathered and the box slammed shut, and opened again.
    End { at: f64, shut: bool },
}

/// A checker in the air, from where it was to the top of a stack.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Flight {
    pub id: u8,
    pub from: [f64; 2],
    pub side: u8,
    /// where it lands, in its side's numbering (25 the bar, 0 off)
    pub to: u8,
    pub t0: f64,
    pub dur: f64,
    /// it hops up off the board (a step), or slides (a drop from a finger)
    pub hop: bool,
}

/// A checker held up by a finger.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Held {
    pub finger: u64,
    pub id: u8,
    pub from: u8,
    pub at: [f64; 2],
    pub down: [f64; 2],
    pub moved: bool,
    /// last place and time, for the scrape's speed
    pub last: ([f64; 2], f64),
}

/// A finger on the dice, about to throw them.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Throwing {
    pub finger: u64,
    pub samples: [([f64; 2], f64); 4],
    pub n: usize,
}

pub struct Nardi {
    pub(crate) game: Game,
    pub(crate) men: Men,
    pub(crate) table: Table,
    pub(crate) seats: Seats,
    pub(crate) brush: brush::Brush,
    pub(crate) boxed: Layer,
    pub(crate) frame: Layer,
    pub(crate) cloth: Backdrop,
    pub(crate) boxed_dirty: bool,
    pub(crate) dirty: bool,
    pub(crate) dice: [Die; 2],
    pub(crate) flights: Vec<Flight>,
    pub(crate) show: Show,
    /// which seats a person has taken (the toy plays the rest)
    pub(crate) humans: [bool; 2],
    pub(crate) last_touch: [f64; 2],
    pub(crate) think: Option<Think>,
    pub(crate) plan: Vec<Step>,
    pub(crate) next_step: f64,
    pub(crate) held: Option<Held>,
    /// a checker lifted by a tap, waiting for a tap on where it goes
    pub(crate) chosen: Option<Held>,
    pub(crate) throwing: Option<Throwing>,
    pub(crate) strength: Strength,
    pub(crate) points: [u32; 2],
    /// the rules as the switches stand (a new game takes them)
    pub(crate) rules: Rules,
    pub(crate) sound: sound::Sound,
    pub(crate) rng: u64,
    pub(crate) t: f64,
    pub(crate) ppp: f64,
    pub(crate) still: bool,
    pub(crate) matched: Match,
    /// the box's fold: 0 open, 1 shut
    pub(crate) fold: f64,
    pub(crate) knocks: Vec<dice::Knock>,
    /// the finger's speed sliding a checker (for the scrape)
    pub(crate) slide: f64,
    /// the computer's think time this frame (ms), for the measure
    pub(crate) think_ms: f64,
    /// how much each side's end is lit (the lamp over the side to move, or the winner)
    pub(crate) glow: [f64; 2],
}

fn match_rules() -> MatchRules {
    MatchRules {
        players: 2,
        play: Plays::Turns,
        first_to: 1,
        countdown: 0.0,
        point_pause: 0.0,
        won_pause: 1.5,
    }
}

impl Nardi {
    pub(crate) fn rand(&mut self) -> f64 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 7;
        self.rng ^= self.rng << 17;
        (self.rng >> 11) as f64 / (1u64 << 53) as f64
    }

    pub(crate) fn die(&mut self) -> u8 {
        ((self.rand() * 6.0) as u8).min(5) + 1
    }

    fn layout(&mut self, ctx: &Ctx) {
        let pts = [
            ctx.width.max(1) as f64 / ctx.ppp,
            ctx.height.max(1) as f64 / ctx.ppp,
        ];
        self.table = Table::new(pts);
        self.seats.resize(pts);
        self.ppp = ctx.ppp;
        self.boxed_dirty = true;
        self.dirty = true;
    }

    /// A checker's place on screen (points), for the plans and the demo.
    fn point_pt(&self, side: u8, p: u8) -> [f64; 2] {
        let i = game::index(self.game.rules.variant, side, p);
        let n = self.men.pts[i].len().max(1);
        self.table.to_screen(self.table.on_point(i, n - 1, n))
    }

    fn dice_pt(&self) -> [f64; 2] {
        let d = &self.dice[0];
        self.table.to_screen(d.at)
    }
}

impl Toy for Nardi {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let size = [ctx.width.max(1), ctx.height.max(1)];
        let pts = [size[0] as f64 / ctx.ppp, size[1] as f64 / ctx.ppp];
        let table = Table::new(pts);
        let frame = Layer::new(&ctx.gpu, size);
        let boxed = Layer::new(&ctx.gpu, size);
        let cloth = Backdrop::textured(&ctx.gpu, "nardi cloth", CLOTH, &frame.view);
        let rules = Rules::default();
        let game = Game::new(rules);
        let men = Men::from_position(&game.pos);
        let mut n = Nardi {
            men,
            game,
            dice: [
                Die::at_rest(table.dice_rest(0, 0), 6, 0.2),
                Die::at_rest(table.dice_rest(1, 1), 5, -0.3),
            ],
            table,
            seats: Seats::facing(2, pts),
            brush: brush::Brush::new(&ctx.gpu),
            boxed,
            frame,
            cloth,
            boxed_dirty: true,
            dirty: true,
            flights: Vec::with_capacity(8),
            show: Show::Opening {
                at: -0.6,
                thrown: false,
            },
            humans: [false; 2],
            last_touch: [0.0; 2],
            think: None,
            plan: Vec::new(),
            next_step: 0.0,
            held: None,
            chosen: None,
            throwing: None,
            strength: Strength::Player,
            points: [0; 2],
            rules,
            sound: sound::Sound::default(),
            rng: 0x6e61_7264_6931_7a1d,
            t: 0.0,
            ppp: ctx.ppp,
            still: ctx.reduce_motion,
            matched: Match::new(match_rules()),
            fold: 0.0,
            knocks: Vec::with_capacity(16),
            slide: 0.0,
            think_ms: 0.0,
            glow: [0.5; 2],
        };
        // it opens in the middle of a game the toy is playing with itself, the dice already thrown
        n.run_ahead();
        Ok(n)
    }

    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        let a = self.cloth.ready();
        let b = self.brush.ready();
        a && b
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        let size = [ctx.width.max(1), ctx.height.max(1)];
        self.frame = Layer::new(&ctx.gpu, size);
        self.boxed = Layer::new(&ctx.gpu, size);
        self.cloth = Backdrop::textured(&ctx.gpu, "nardi cloth", CLOTH, &self.frame.view);
        self.layout(ctx);
        self.seats.lift_all();
        self.let_go();
        self.throwing = None;
        self.rehome();
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.still = ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        self.touch(ctx, e);
    }

    fn shaken(&mut self, ctx: &mut Ctx) {
        // a shake throws the dice for a person whose throw it is
        if matches!(self.show, Show::Wait { .. }) && self.humans[self.game.side as usize] {
            let s = self.game.side;
            let up = if s == 0 { -1.0 } else { 1.0 };
            let vx = -up * (300.0 + self.rand() * 300.0);
            self.throw_dice([vx, up * 450.0]);
            ctx.haptic();
        }
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        self.t = t;
        self.step_table(ctx, t, dt);
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        self.paint(ctx, target);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn save(&self) -> Option<String> {
        Some(self.saved())
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        self.restore_from(saved);
    }

    fn paused(&mut self) {
        self.seats.lift_all();
        self.let_go();
        self.throwing = None;
        self.rehome();
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let mut out = vec![("dice".to_string(), self.dice_pt())];
        out.push(("white-13".into(), self.point_pt(0, 13)));
        out.push(("white-8".into(), self.point_pt(0, 8)));
        out.push(("white-6".into(), self.point_pt(0, 6)));
        out.push(("black-13".into(), self.point_pt(1, 13)));
        let hs = self.horn_sides().last().unwrap_or(1);
        out.push(("cups".into(), self.table.to_screen(self.table.cup(hs, 1))));
        out.push(("middle".into(), self.table.to_screen(self.table.centre())));
        let c = self.table.centre();
        out.push((
            "near".into(),
            self.table
                .to_screen([c[0], self.table.mid[1] - self.table.cw]),
        ));
        out.push((
            "far".into(),
            self.table
                .to_screen([c[0], self.table.mid[0] + self.table.cw]),
        ));
        // the first legal step: its checker and where it lands (for plans that play a turn)
        let first = self
            .game
            .legal()
            .first()
            .copied()
            .filter(|_| self.humans[self.game.side as usize]);
        if let Some(s) = first {
            let side = self.game.side;
            out.push((
                "movable".into(),
                self.table.to_screen(self.top(side, s.from)),
            ));
            let v = self.game.rules.variant;
            let to = if s.to == game::OFF {
                self.table.off_area(side).0
            } else {
                let (b, dir) = self.table.base(game::index(v, side, s.to));
                [b[0], b[1] + dir * self.table.cw]
            };
            out.push(("target".into(), self.table.to_screen(to)));
        } else {
            // (none: both name the middle, where a touch does nothing)
            let m = self.table.to_screen(self.table.centre());
            out.push(("movable".into(), m));
            out.push(("target".into(), m));
        }
        out
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let from = self.table.to_screen(self.table.dice_rest(0, 0));
        let f = self.table.field(0);
        let to = self
            .table
            .to_screen([self.table.col_x(4), (f[1] + f[3]) * 0.5]);
        Some(info::Demo::new(
            "Flick the dice across your half. Slide a checker to a marked point.",
            vec![info::Stroke::drag(0.5, 0.35, from, to)],
        ))
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "Nardi as Tbilisi plays it: move a checker by each die, doubles four times.",
            "A lone checker is hit and re-enters first. Bring all fifteen home, bear them off: first off wins, two for a mars.",
            "Turn off Short nardi for long nardi: all start on one point, both run the same way, no hitting. The rules are above.",
            "Touch your end to sit; the toy plays the other, harder the fuller its wine horns (touch them). A friend sits by touching the far dice.",
        ]))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "Tavern signs",
            maker: "Niko Pirosmani",
            place: "Tbilisi",
            year: 1901,
        })
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        museum()
    }

    fn switches(&self) -> Vec<toy_kit::switches::Switch> {
        let r = &self.rules;
        toy_kit::switches::Switch::all(
            &play::SWITCHES,
            &[
                r.variant == Variant::Short,
                r.doubles_four,
                r.hitting,
                r.six_block,
                r.forced,
            ],
        )
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        self.switch(i, on);
    }
}

toy_kit::ios_shell!(Nardi);
