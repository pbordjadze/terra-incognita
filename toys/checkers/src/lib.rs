//! Checkers (a working title): pool checkers as the players of Vine City, Atlanta play it (the Georgia Pool
//! Checkers Association's house at Griffin Street and Martin Luther King Jr. Drive), by the American Pool
//! Checkers Association's rules, with soda caps on a painted board. Two people face each other across a phone
//! laid flat on a table (White at the first seat's edge, Black across from it); one plays against the toy;
//! before anyone touches it, it plays itself. Turn two rules off and it is straight checkers.
//!
//! The game is `game/` (no drawing), the toy's player `engine/`, the table (who plays, the move played
//! out) `table.rs` and `input.rs`. It is cut and printed as Hale Woodruff cut and printed his linocuts of
//! Atlanta (1931–46): the block (`print.rs`, `scene.rs`, and the fixed part in `press.wgsl`) is cut again for
//! every print, twelve prints a second, and each is pulled on a new sheet of mulberry paper. The sound is a
//! twelve-string and the caps on a 1927 Victor 78 (`sound.rs`).

pub mod engine;
pub mod figure;
pub mod game;
pub mod input;
pub mod layout;
pub mod print;
pub mod scene;
pub mod seated;
pub mod sound;
pub mod table;

use game::board::{col, Side};
use game::Rules;
use layout::Layout;
use table::{Heard, Table, Who};
use toy_kit::backdrop::{Backdrop, BackdropParams};
use toy_kit::layer::Layer;
use toy_kit::paint::Painter;
use toy_kit::{info, Ctx, Haptic, PointerEvent, Synth, Toy};

/// Where it is: the Georgia Pool Checkers Association's house, Griffin St NW and MLK Jr Dr, Vine City,
/// Atlanta (lon, lat).
pub const PLACE: (f64, f64) = (-84.4087, 33.7537);

/// Prints a second.
const PRINTS: f64 = 12.0;

/// The moves the toy has played before it opens: a game of its own, some way in.
pub const OPENING: [&str; 31] = [
    "11-15", "23-19", "8-11", "22-17", "9-14", "17-13", "14-18", "25-22", "18x25", "29x22", "5-9",
    "22-18", "15x22", "26x17", "10-15", "19x10", "7x14", "17x10", "6x15", "13x6", "1x10", "27-23",
    "11-16", "24-19", "15x24", "28x19", "3-7", "30-25", "2-6", "25-22", "7-11",
];

const PRESS: &str = include_str!("press.wgsl");

pub const SWITCHES: [&str; 3] = ["Must jump", "Flying kings", "Men jump back"];

pub struct Checkers {
    pub table: Table,
    sound: sound::Sound,
    painter: Painter,
    sheet: Layer,
    press: Backdrop,
    lay: Layout,
    size: [u32; 2],
    ppp: f64,
    still: bool,
    t: f64,
    print: i64,
    drawn: Option<i64>,
}

fn rules_of(on: [bool; 3]) -> Rules {
    Rules {
        forced: on[0],
        flying: on[1],
        men_back: on[2],
    }
}

/// What is kept: the game's moves, its rules, who plays which side, the toy's strength.
#[derive(serde::Serialize, serde::Deserialize)]
struct Saved {
    lines: Vec<String>,
    rules: [bool; 3],
    who: [Who; 2],
    strength: usize,
}

impl Checkers {
    fn points(&self) -> [f64; 2] {
        [
            self.size[0] as f64 / self.ppp,
            self.size[1] as f64 / self.ppp,
        ]
    }

    fn relayout(&mut self) {
        self.lay = Layout::new(self.points());
    }

    fn pan_of(&self, s: usize) -> f32 {
        let p = self.lay.square(s);
        ((p[0] / self.lay.size[0]) * 2.0 - 1.0).clamp(-1.0, 1.0) as f32
    }

    /// What the table did, heard and felt.
    fn sounds(&mut self, ctx: &mut Ctx) {
        let heard = std::mem::take(&mut self.table.heard);
        let last = self.table.game.played.last().copied();
        let pan = last.map(|m| self.pan_of(m.to())).unwrap_or(0.0);
        for h in heard {
            use sound::Hit;
            match h {
                Heard::Lift => self.sound.hit(Hit::Lift { pan }),
                Heard::Slap { hard, jump } => {
                    self.sound.hit(Hit::Cap { hard, pan });
                    let white = self.table.game.pos.to_move == Side::Black;
                    if let Some(m) = last {
                        self.sound.hit(sound::note_for(white, col(m.to()), jump));
                        // the thumb's alternating bass under it, on the move's last landing
                        if hard > 0.6 || !jump {
                            let n = self.table.game.played.len();
                            self.sound.hit(sound::thumb(n));
                        }
                    }
                    // felt by the person who put it down, not when the toy plays
                    let mover = if white { Side::White } else { Side::Black };
                    if self.table.who[mover.index()] == Who::Person {
                        ctx.feel(Haptic::Tick);
                    }
                }
                Heard::Taken => self.sound.hit(Hit::Pile { pan: -pan }),
                Heard::Counted => self.sound.hit(Hit::Pile { pan: 0.0 }),
                Heard::Crown => self.sound.hit(Hit::Crown { pan }),
                Heard::Back => self.sound.hit(Hit::Back { pan }),
                Heard::Won(_) => self.sound.hit(Hit::Turnaround { win: true }),
                Heard::Drawn => self.sound.hit(Hit::Turnaround { win: false }),
                Heard::Bottles(n) => {
                    self.sound.hit(Hit::Glass {
                        n: n as u32,
                        pan: 0.0,
                    });
                    ctx.feel(Haptic::Tick);
                }
            }
        }
    }

    fn cut(&mut self, ctx: &mut Ctx) {
        let mut c = print::Cutter {
            p: &mut self.painter,
            lay: self.lay,
            ppp: self.ppp,
        };
        scene::cut(&self.table, &mut c, self.t, self.print);
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.painter.render(
            &ctx.gpu,
            &mut enc,
            &self.sheet.view,
            self.sheet.size,
            Some([0.0, 0.0, 0.0, 0.0]),
        );
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn rules_on(&self) -> [bool; 3] {
        let r = self.table.game.rules;
        [r.forced, r.flying, r.men_back]
    }
}

impl Toy for Checkers {
    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.press.ready()
    }

    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let size = [ctx.width.max(1), ctx.height.max(1)];
        let sheet = Layer::new(&ctx.gpu, size);
        let press = Backdrop::textured(&ctx.gpu, "checkers press", PRESS, &sheet.view);
        let ppp = ctx.ppp.max(0.1);
        let mut table = Table::new(Rules::POOL);
        // it opens on a game the toy is already well into with itself, a man two steps from his crown
        let (last, before) = OPENING.split_last().unwrap_or((&"", &[]));
        let opening: Vec<String> = before.iter().map(|l| l.to_string()).collect();
        table.restore_game(Rules::POOL, &opening);
        table.open_with(last);
        Ok(Checkers {
            table,
            sound: sound::Sound::default(),
            painter: Painter::new(&ctx.gpu),
            sheet,
            press,
            lay: Layout::new([size[0] as f64 / ppp, size[1] as f64 / ppp]),
            size,
            ppp,
            still: ctx.reduce_motion,
            t: 0.0,
            print: 0,
            drawn: None,
        })
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size = [ctx.width.max(1), ctx.height.max(1)];
        self.ppp = ctx.ppp.max(0.1);
        self.sheet = Layer::new(&ctx.gpu, self.size);
        self.press = Backdrop::textured(&ctx.gpu, "checkers press", PRESS, &self.sheet.view);
        self.relayout();
        self.drawn = None;
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.still = ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        let lay = self.lay;
        self.table.pointer(&lay, &e);
        self.sounds(ctx);
        self.drawn = None;
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, _dt: f64) {
        if !t.is_finite() {
            return;
        }
        self.t = t;
        self.table.update(t);
        self.sounds(ctx);
        let rate = if self.still { PRINTS / 3.0 } else { PRINTS };
        self.print = (t * rate).floor() as i64;
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        if self.drawn != Some(self.print) {
            self.cut(ctx);
            self.drawn = Some(self.print);
        }
        // each print laid a little differently on the block
        let n = self.print as f64;
        let h = |k: f64| ((n * 12.9898 + k * 78.233).sin() * 43758.5453).fract() - 0.5;
        let k = if self.still { 0.0 } else { 1.0 };
        let ppp = self.ppp;
        let c = self.lay.screen([0.0, 0.0]);
        let lit = seated::lights(&self.table, self.t);
        let params = BackdropParams {
            time: self.t as f32,
            scale: (self.lay.sq * ppp) as f32,
            center: [(c[0] * ppp) as f32, (c[1] * ppp) as f32],
            p: [
                self.lay.angle as f32,
                (self.print.rem_euclid(9973)) as f32,
                (h(1.0) * 1.6 * ppp * k) as f32,
                (h(2.0) * 1.2 * ppp * k) as f32,
                ppp as f32,
                if self.still { 1.0 } else { 0.0 },
                lit[0],
                lit[1],
            ],
        };
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.press
            .render(&ctx.gpu, &mut enc, target, [ctx.width, ctx.height], &params);
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn save(&self) -> Option<String> {
        let s = Saved {
            lines: self.table.game.lines(),
            rules: self.rules_on(),
            who: self.table.who,
            strength: self.table.strength.index(),
        };
        serde_json::to_string(&s).ok()
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        let Ok(s) = serde_json::from_str::<Saved>(saved) else {
            return;
        };
        if s.lines.len() > game::MOST_MOVES {
            return;
        }
        if self.table.restore_game(rules_of(s.rules), &s.lines) {
            self.table.who = s.who;
            self.table.strength = engine::Strength::from_index(s.strength);
            if !self.table.anyone() {
                self.table.matched.restart();
            }
        }
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let mut v: Vec<(String, [f64; 2])> = (0..32)
            .map(|s| (format!("s{}", s + 1), self.lay.square(s)))
            .collect();
        v.push((
            "bottles-white".into(),
            self.lay.screen(self.lay.bottles(Side::White)),
        ));
        v.push((
            "bottles-black".into(),
            self.lay.screen(self.lay.bottles(Side::Black)),
        ));
        v.push(("board".into(), self.lay.screen([0.0, 0.0])));
        // a legal move for the side to move now, for plans that play on whatever the toy has done
        if let Some(m) = self.table.game.legal().first() {
            v.push(("hint-from".into(), self.lay.square(m.from())));
            v.push(("hint-to".into(), self.lay.square(m.to())));
        }
        v
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let g = &self.table.game;
        let m = g
            .legal()
            .iter()
            .find(|m| !m.is_capture())
            .or(g.legal().first())?;
        let a = self.lay.square(m.from());
        let b = self.lay.square(m.to());
        Some(info::Demo::new(
            "Slide a cap to a ringed square. Jump to take.",
            vec![info::Stroke::drag(0.5, 1.2, a, b)],
        ))
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "Pool checkers as Vine City in Atlanta plays it, with soda caps. The lamp lights whose turn it is.",
            "Men step forward and jump either way; a jump must be taken, to its end. A man on the far row is crowned with a second cap; kings fly.",
            "Lift a cap at your end to play the man in the hat. Tap his soda bottles: the more, the better he plays.",
            "The rules are above: turn off the last two and it is straight checkers.",
        ]))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "the Atlanta linocuts",
            maker: "Hale Woodruff",
            place: "Atlanta",
            year: 1933,
        })
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        museum()
    }

    fn switches(&self) -> Vec<toy_kit::switches::Switch> {
        toy_kit::switches::Switch::all(&SWITCHES, &self.rules_on())
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        let mut r = self.rules_on();
        if let Some(x) = r.get_mut(i) {
            *x = on;
            self.table.set_rules(rules_of(r));
            self.drawn = None;
        }
    }
}

/// The museum card: the look, the sound, the real game, the place.
pub fn museum() -> Vec<info::Exhibit> {
    use toy_kit::info::Exhibit;
    vec![
        Exhibit::look(
            "Selections from the Atlanta Period",
            "Hale Woodruff, Atlanta, 1931–46",
            "Linoleum cuts of Atlanta and its people, printed in black. The gouge clears what prints as paper.",
        )
        .see(
            "See the prints at Princeton",
            "https://artmuseum.princeton.edu/art/collections/objects/65197",
        ),
        Exhibit::sound(
            "Blind Willie McTell",
            "Victor Records, Atlanta, 1927",
            "He played a twelve-string on Decatur Street for tips, and cut his first record for Victor in 1927.",
        )
        .see(
            "Read about him",
            "https://www.georgiaencyclopedia.org/articles/arts-culture/blind-willie-mctell-1898-1959/",
        ),
        Exhibit::real(
            "The Rules of APCA Tournament Play",
            "American Pool Checkers Association",
            "Men jump backward, kings fly, and every jump must be taken to its end.",
        )
        .see(
            "Read the rules",
            "https://www.americanpoolcheckers.us/index.php/history-of-the-apca/tournament-results/the-rules-of-apca-tournament-play",
        ),
        Exhibit::place(
            "Vine City, Atlanta, Georgia",
            "Griffin Street and Martin Luther King Jr. Drive",
            "The Georgia Pool Checkers Association kept a shotgun house here. Its members played most days.",
        )
        .see(
            "Read about the club",
            "https://bittersoutherner.com/unsung-southern-champions-pool-checkers",
        ),
    ]
}

toy_kit::ios_shell!(Checkers);
