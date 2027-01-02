//! Oware (a working title): oware abapa, the game of twelve houses and forty-eight seeds as it is played in
//! Kumasi, for one player against the toy or two facing each other over a phone flat on a table. The game
//! itself is `game.rs` (no drawing), the toy's player `engine.rs`, the table and its sowing `play.rs`.
//!
//! It is printed as adinkra cloth is printed at Ntonso, near Kumasi, and was on the oldest cloth that
//! survives (Kumase, 1817): the grid ruled freehand with a corded comb in boiled badie-bark dye, each
//! square stamped with a symbol carved in calabash, the game's seeds stamped in their houses (`print.rs`,
//! `stamps.rs`, `draw.rs`, `cloth.wgsl`). The whole cloth is printed again a dozen times a second. The
//! sound is the seeds in carved wood and a palm-wine guitar the sowing plays (`sound.rs`).

pub mod draw;
pub mod engine;
pub mod game;
pub mod layout;
pub mod lessons;
pub mod marks;
pub mod play;
pub mod print;
pub mod seeds;
pub mod sound;
pub mod stamps;

use game::Rules;
use layout::Layout;
use play::{Ev, Table};
use toy_kit::backdrop::{Backdrop, BackdropParams};
use toy_kit::layer::Layer;
use toy_kit::paint::Painter;
use toy_kit::seats::Seats;
use toy_kit::{info, Ctx, Phase, PointerEvent, Synth, Toy};

/// Where it is: Kumasi, Ashanti, Ghana (lon, lat).
pub const PLACE: (f64, f64) = (-1.625, 6.7);

/// Positions the computer looks at in one frame's slice (about 1 ms on this VM natively: `examples/think.rs`).
pub const SLICE: u32 = 6_000;

/// Pictures printed a second.
const PRINTS: f64 = 12.0;

/// The rules a reader can switch off, in `Rules`' order.
pub const RULES: [&str; 4] = [
    "Skip the house you emptied",
    "Take a run of houses",
    "Never take every seed",
    "Give seeds to an empty side",
];

const CLOTH: &str = include_str!("cloth.wgsl");

pub struct Oware {
    table: Table,
    seats: Seats,
    layout: Layout,
    painter: Painter,
    ink: Layer,
    cloth: Backdrop,
    sound: sound::Sound,
    cuts: Vec<print::Cut>,
    printed: Option<i64>,
    print_no: i64,
    t: f64,
    size: [u32; 2],
    ppp: f64,
    still: bool,
    on: [bool; 4],
}

impl Oware {
    fn rules_now(&self) -> Rules {
        Rules {
            skip_origin: self.on[0],
            chain: self.on[1],
            grand_slam_forfeit: self.on[2],
            feeding: self.on[3],
        }
    }

    fn lay_out(&mut self) {
        let pts = [
            self.size[0] as f64 / self.ppp,
            self.size[1] as f64 / self.ppp,
        ];
        self.seats.resize(pts);
        self.layout = Layout::new(&self.seats, self.ppp);
    }

    /// One picture of the cloth, printed from nothing.
    fn print(&mut self, ctx: &mut Ctx, n: i64) {
        let seed = if self.still { 7 } else { n as u64 };
        let mut p = print::Printer::new(&mut self.painter, self.layout.place, seed);
        if self.still {
            p.stray = 0.0;
        }
        let look = draw::Look::of(&self.table, self.t);
        let l = &self.layout;
        draw::grid(&mut p, l, &look);
        draw::fillers(&mut p, l, &look, &mut self.cuts);
        marks::marks(&mut p, l, &self.table, &look, self.t, &mut self.cuts);
        seeds::game(&mut p, l, &self.table, &look, self.t, &mut self.cuts);
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.painter.render(
            &ctx.gpu,
            &mut enc,
            &self.ink.view,
            self.ink.size,
            Some([0.0, 0.0, 0.0, 0.0]),
        );
        ctx.gpu.queue.submit([enc.finish()]);
    }

    /// The table's events heard.
    fn hear(&mut self, ctx: &mut Ctx) {
        let mv = self.table.game.moves.len() as u16;
        let x_of = |h: usize| -> f32 {
            let k = (h % 6) as f32 - 2.5;
            (if h < 6 { k } else { -k }) / 2.5
        };
        for e in std::mem::take(&mut self.table.events) {
            use sound::Hit;
            let hit = match e {
                Ev::Drop { house, nth, into } => Hit::Drop {
                    x: x_of(house),
                    house: house as u8,
                    seeds: into,
                    nth: nth as u16,
                    mv,
                },
                Ev::Scoop { house, seeds } => Hit::Scoop {
                    x: x_of(house),
                    seeds,
                },
                Ev::Rise { houses, seeds } => Hit::Rise { houses, seeds, mv },
                Ev::Take { house, seeds, .. } => Hit::Take {
                    x: x_of(house),
                    seeds,
                },
                Ev::Land {
                    side, seeds, nth, ..
                } => {
                    ctx.haptic();
                    Hit::Land {
                        x: if side == 0 { 0.2 } else { -0.2 },
                        seeds,
                        nth: nth as u8,
                        mv,
                    }
                }
                Ev::Lift { house } => Hit::Knock {
                    x: x_of(house),
                    soft: true,
                },
                Ev::Knock { house } | Ev::Forfeit { house } => Hit::Knock {
                    x: x_of(house),
                    soft: false,
                },
                Ev::Over { winner } => Hit::Over {
                    won: winner.is_some(),
                },
                Ev::Turn { .. } => Hit::Turn { mv },
                Ev::Begin | Ev::Wise { .. } => continue,
            };
            self.sound.hit(hit);
        }
    }

    fn house_pt(&self, h: usize) -> [f64; 2] {
        self.layout.screen_of(self.layout.house(h))
    }
}

impl Toy for Oware {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let size = [ctx.width.max(1), ctx.height.max(1)];
        let ppp = ctx.ppp.max(0.1);
        let pts = [size[0] as f64 / ppp, size[1] as f64 / ppp];
        let seats = Seats::facing(2, pts);
        let layout = Layout::new(&seats, ppp);
        let ink = Layer::new(&ctx.gpu, size);
        let cloth = Backdrop::textured(&ctx.gpu, "oware cloth", CLOTH, &ink.view);
        let mut table = Table::new(Rules::ABAPA);
        // it opens on a game the toy is already playing with itself
        let mut t = 0.0;
        table.quick = true;
        while table.game.moves.len() < 14 && t < 60.0 {
            t += 0.05;
            table.update(t, SLICE * 4);
        }
        table.events.clear();
        table.quick = false;
        let mut toy = Oware {
            table,
            seats,
            layout,
            painter: Painter::new(&ctx.gpu),
            ink,
            cloth,
            sound: sound::Sound::default(),
            cuts: Vec::with_capacity(64),
            printed: None,
            print_no: 0,
            t: 0.0,
            size,
            ppp,
            still: ctx.reduce_motion,
            on: [true; 4],
        };
        toy.table.rebase(-t);
        Ok(toy)
    }

    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.cloth.ready()
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size = [ctx.width.max(1), ctx.height.max(1)];
        self.ppp = ctx.ppp.max(0.1);
        self.ink = Layer::new(&ctx.gpu, self.size);
        self.cloth = Backdrop::textured(&ctx.gpu, "oware cloth", CLOTH, &self.ink.view);
        self.lay_out();
        self.printed = None;
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.still = ctx.reduce_motion;
        self.printed = None;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        if !(e.x.is_finite() && e.y.is_finite() && e.t.is_finite()) {
            return;
        }
        let seat = self.seats.finger(&e);
        let spot = self.layout.spot([e.x, e.y]);
        match e.phase {
            Phase::Down => {
                if let Some(s) = seat {
                    let before = self.table.lift;
                    self.table.down(s as u8, spot, e.id, e.t);
                    if self.table.lift != before {
                        ctx.haptic();
                    }
                }
            }
            Phase::Move => self.table.moved(e.id, spot),
            Phase::Up => self.table.up(e.id, spot, false, e.t),
            Phase::Cancel => self.table.up(e.id, spot, true, e.t),
        }
        self.printed = None;
        self.hear(ctx);
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, _dt: f64) {
        if !t.is_finite() {
            return;
        }
        self.t = t;
        self.table.update(t, SLICE);
        self.hear(ctx);
        let rate = if self.still { PRINTS / 4.0 } else { PRINTS };
        self.print_no = (t * rate).floor() as i64;
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        if self.printed != Some(self.print_no) {
            let n = self.print_no;
            self.print(ctx, n);
            self.printed = Some(n);
        }
        let pl = self.layout.place;
        let k = pl.scale().max(1e-6);
        let seed = if self.still {
            7.0
        } else {
            (self.print_no.rem_euclid(997)) as f32 * 0.37
        };
        let params = BackdropParams {
            time: self.t as f32,
            scale: 1.0,
            center: [0.0, 0.0],
            p: [
                self.ppp as f32,
                seed,
                if self.still { 1.0 } else { 0.0 },
                0.0,
                (pl.ex[0] / k) as f32,
                (pl.ex[1] / k) as f32,
                (self.layout.u * 2.0) as f32,
                1.0,
            ],
        };
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.cloth
            .render(&ctx.gpu, &mut enc, target, [ctx.width, ctx.height], &params);
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn save(&self) -> Option<String> {
        Some(self.table.save())
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        self.table.restore(saved);
        // the switches as the saved game was played
        let r = self.table.rules;
        self.on = [r.skip_origin, r.chain, r.grand_slam_forfeit, r.feeding];
        self.printed = None;
    }

    fn paused(&mut self) {
        self.seats.lift_all();
        self.table.lift = None;
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let mut out: Vec<(String, [f64; 2])> = (0..12)
            .map(|h| (format!("house-{h}"), self.house_pt(h)))
            .collect();
        for side in 0..2u8 {
            let q = self.layout.screen_of(self.layout.strength(side));
            out.push((format!("wise-{side}"), q));
        }
        out
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let at = self.house_pt(2);
        Some(info::Demo::new(
            "Hold a house on your side. Let go to sow its seeds.",
            vec![info::Stroke::hold(0.5, 1.0, at)],
        ))
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "Oware abapa, as Kumasi plays it. Lift one of your six houses: its seeds are sown one to a house, counter-clockwise.",
            "A last seed making two or three in a far house takes them, and the houses before it holding two or three. 25 wins.",
            "The figure with a hand up is to move. The crowned one is the toy: tap it to play harder, one to three marks.",
            "Touch a house to sit at that side; a friend sits across. The rules are above.",
        ]))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "adinkra cloth",
            maker: "Asante stamp printers",
            place: "Kumase",
            year: 1817,
        })
    }

    fn switches(&self) -> Vec<toy_kit::switches::Switch> {
        toy_kit::switches::Switch::all(&RULES, &self.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(o) = self.on.get_mut(i) {
            *o = on;
            let r = self.rules_now();
            self.table.set_rules(r);
            self.table.lesson(i, on);
            self.printed = None;
        }
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        museum()
    }
}

/// The museum card (`Toy::museum`), and where each label comes from for its wing's globe in Terra.
pub fn museum() -> Vec<info::Exhibit> {
    use toy_kit::info::Exhibit;
    vec![
        Exhibit::look(
            "Adinkra cloth",
            "Asante printers, Kumase, 1817; Ntonso today",
            "A grid ruled with a corded comb, then symbols carved in calabash stamped square by square in boiled badie bark.",
        )
        .see(
            "Read Cooper Hewitt's account",
            "https://www.cooperhewitt.org/2018/09/07/adinkra-message-and-medium/",
        )
        // Ntonso, the adinkra village about 15 km north of Kumasi (SOURCES.md)
        .at(-1.62, 6.84),
        Exhibit::sound(
            "Amponsah",
            "The Kumasi Trio, Zonophone, London, 1928",
            "Among the first highlife records: Kwame Asare's two-finger palm-wine guitar. Here the sowing plucks it.",
        )
        .see("Read about it", "https://en.wikipedia.org/wiki/Kwame_Asare")
        // London, where Zonophone recorded it
        .at(-0.13, 51.51),
        Exhibit::real(
            "Oware abapa",
            "The Akan of Ghana; the Oware Society's rules",
            "Abapa means the proper version: the adults' game, and the one played in competitions.",
        )
        .see(
            "See an Asante board at Colgate",
            "https://emuseum.colgate.edu/objects/20486/gameboard",
        )
        // the Akan game as played at Kumasi, the toy's own place
        .here(),
        Exhibit::place(
            "Kumasi, Ghana",
            "The Asante capital; Ntonso, the adinkra village, is to its north",
            "Bowdich saw the game at the Asante court in 1817. Look for boards in the market and players in the shade.",
        )
        .see("Read about Kumasi", "https://en.wikipedia.org/wiki/Kumasi"),
    ]
}

toy_kit::ios_shell!(Oware);
