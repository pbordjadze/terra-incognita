//! Fonserannes (a working title): the staircase of eight locks at Béziers on the Canal du Midi, built for
//! Pierre-Paul Riquet's canal in the 1680s. Barques wait in the basin below to go up the stairs and in the
//! long pound above to come down; a tap on a gate raises its paddles and the water runs through until
//! the levels meet, and the gate opens for a boat once they do (`flight.rs`, `boats.rs`). Every boat
//! through before dusk wins the day; the long pound's water comes from the Montagne Noire and runs low
//! if spent, and boats can't wait in its mud. Each go is set by seed and searched so it can be done
//! (`go.rs`, `solve.rs`).
//!
//! Printed as the imagerie at Épinal printed its sheets from 1796: a woodblock's black line pulled on a
//! hand press, then each colour brushed on through its own cut stencil (pochoir), never quite in register;
//! and like its construction sheets, the moving pieces are cut out and slid. Here the cut-outs are
//! drawn into a sheet of pieces, the flight cut through along its length as an engineer's plate draws a lock (`cut.wgsl`) and the press pulls the key line from their edges and lays
//! each stencil's colour from its own offset (`press.wgsl`). The sound is the place's own (paddle gear,
//! water, gates, the plane trees' cicadas) with the bodega, the Montagne Noire's bagpipe (`sound.rs`).

pub mod boats;
pub mod flight;
pub mod go;
pub mod solve;
pub mod sound;
pub mod view;

use boats::{Boats, State};
use flight::{Flight, REGIONS};
use go::{End, Game, Phase};
use toy_kit::backdrop::{Backdrop, BackdropParams};
use toy_kit::field::Field;
use toy_kit::layer::Layer;
use toy_kit::{info, Ctx, Phase as Touch, PointerEvent, Synth, Toy};
use view::Sheet;

/// Where it is: the Fonserannes locks, Béziers (lon, lat).
pub const PLACE: (f64, f64) = (3.1979, 43.3449);

const CUT: &str = concat!(include_str!("cut.wgsl"), include_str!("figures.wgsl"));
const PRESS: &str = include_str!("press.wgsl");
/// The state the cut-outs are drawn from: 16 by 4 cells.
const GRID: [u32; 2] = [16, 4];

pub struct Locks {
    flight: Flight,
    boats: Boats,
    game: Game,
    sound: sound::Sound,
    cut: Field,
    sheet: Layer,
    press: Backdrop,
    cells: Vec<[f32; 4]>,
    t: f64,
    size: [u32; 2],
    ppp: f64,
    still: bool,
    /// when the last finger came down (s), for the hurry
    touched: f64,
    /// where it came down (sheet units), and whether a gate took it
    touch_at: [f64; 2],
    touch_gate: bool,
}

impl Locks {
    fn sheet_view(&self) -> Sheet {
        Sheet::new(self.size, self.ppp)
    }

    fn tap(&mut self, ctx: &mut Ctx, e: &PointerEvent) {
        let u = self.sheet_view().unit([e.x, e.y]);
        // every finger is answered where it lands: a gate's gear winds, or the water rings "not there"
        let gate = if self.game.playing() {
            view::gate_hit(u)
        } else {
            self.game.hurry();
            None
        };
        if let Some(g) = gate {
            self.flight.tap(g);
            ctx.haptic();
        } else {
            self.sound.plip();
        }
        self.touch_at = u;
        self.touch_gate = gate.is_some();
        self.touched = self.t;
    }

    fn fill_cells(&mut self) {
        let c = &mut self.cells;
        c.iter_mut().for_each(|v| *v = [0.0; 4]);
        let f = &self.flight;
        for r in 0..REGIONS {
            c[r] = [f.z[r] as f32, f.spill[r] as f32, 0.0, 0.0];
        }
        for (g, gate) in f.gates.iter().enumerate() {
            // a boat resting at this gate, waiting for it: its beams are painted and nod
            let waited = self.game.playing()
                && self
                    .boats
                    .live()
                    .any(|b| b.resting() && b.gate() == Some(g));
            c[16 + g] = [
                gate.rods as f32,
                gate.open as f32,
                gate.q as f32,
                f32::from(u8::from(waited)),
            ];
        }
        let end = match self.game.phase {
            Phase::Ending { end, t } => Some((end, t)),
            _ => None,
        };
        let lamps = self.game.night() as f32;
        for (i, b) in self.boats.b.iter().enumerate() {
            if !b.live || b.state == State::Done {
                continue;
            }
            let r = b.region.min(REGIONS - 1);
            let z = f.z[r] as f32;
            c[32 + 2 * i] = [b.s as f32, z, b.dir as f32, b.alpha as f32];
            c[33 + 2 * i] = [b.tilt as f32, b.look as f32, lamps, 0.0];
        }
        let feed = if !f.on[flight::FED] {
            0.0
        } else if self.game.dry {
            0.35
        } else {
            1.0
        };
        let mud = self.game.mud(f) as f32;
        c[48] = [f.pound() as f32, feed, mud, self.game.sun() as f32];
        let herons = match end {
            Some((End::Mud, t)) => (t / 2.5).min(1.0) as f32,
            _ => 0.0,
        };
        let (kind, et) = match end {
            Some((End::Won, t)) => (1.0, t),
            Some((End::Mud, t)) => (2.0, t),
            Some((End::Dusk, t)) => (3.0, t),
            None => (0.0, 0.0),
        };
        c[49] = [
            self.game.night() as f32,
            herons,
            self.game.wins.min(40) as f32,
            (self.t % 600.0) as f32,
        ];
        c[50] = [
            kind,
            et as f32,
            if self.still { 1.0 } else { 0.0 },
            self.game.danger(f) as f32,
        ];
        let age = (self.t - self.touched).clamp(0.0, 9.0);
        c[51] = [
            self.touch_at[0] as f32,
            self.touch_at[1] as f32,
            age as f32,
            f32::from(u8::from(self.touch_gate)),
        ];
        // the pound over its mud, kept fine for the gauge (a half float near 21 m steps by 1.6 cm)
        c[52] = [(f.pound() - flight::MUD) as f32, 0.0, 0.0, 0.0];
    }
}

impl Toy for Locks {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let size = [ctx.width.max(1), ctx.height.max(1)];
        let sheet = Layer::new(&ctx.gpu, size);
        let press = Backdrop::textured(&ctx.gpu, "locks press", PRESS, &sheet.view);
        let cut = Field::new(&ctx.gpu, "locks cut", GRID, CUT, None);
        let mut flight = Flight::new();
        let mut boats = Boats::default();
        let mut game = Game::new(0x0F0_5E4A);
        game.begin(go::Plan::first(), &mut flight, &mut boats);
        Ok(Locks {
            flight,
            boats,
            game,
            sound: sound::Sound::default(),
            cut,
            sheet,
            press,
            cells: vec![[0.0; 4]; (GRID[0] * GRID[1]) as usize],
            t: 0.0,
            size,
            ppp: ctx.ppp,
            still: ctx.reduce_motion,
            touched: -10.0,
            touch_at: [0.0, 0.0],
            touch_gate: false,
        })
    }

    // the cut-outs' and the press's pipelines are made on threads of their own (toy_kit::field, backdrop)
    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.cut.ready() & self.press.ready()
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size = [ctx.width.max(1), ctx.height.max(1)];
        self.ppp = ctx.ppp;
        self.sheet = Layer::new(&ctx.gpu, self.size);
        self.press = Backdrop::textured(&ctx.gpu, "locks press", PRESS, &self.sheet.view);
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.still = ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        if e.phase == Touch::Down {
            self.tap(ctx, &e);
        }
    }

    fn update(&mut self, _ctx: &mut Ctx, t: f64, dt: f64) {
        self.t = t;
        let dt = dt.clamp(0.0, 0.25);
        self.flight.events.clear();
        self.flight.run(&mut self.boats, dt);
        self.game.run(&mut self.flight, &mut self.boats, dt);
        self.sound
            .hear(&self.flight, &self.boats, &self.game, self.t - self.touched);
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        self.fill_cells();
        self.cut.upload(&ctx.gpu, &self.cells);
        let sheet = self.sheet_view();
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        let params = BackdropParams {
            time: self.t as f32,
            scale: sheet.scale as f32,
            center: [0.0, 0.0],
            p: [self.ppp as f32, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
        };
        self.cut.render(
            &ctx.gpu,
            &mut enc,
            &self.sheet.view,
            self.size,
            &params,
            true,
        );
        // each stencil laid a little off the key block, cut once for the day; and the sheet pulled
        // again five times a second, as a run of prints is, each pull's stencils a hair off the last
        let k = self.ppp as f32;
        let seed = (self.game.go % 7) as f32;
        let pull = if self.still {
            0.0
        } else {
            (self.t * 5.0).floor() as f32
        };
        let j = |i: f32| ((pull * 12.9898 + i * 78.233).sin() * 43_758.547).fract() - 0.5;
        let o = |base: f32, i: f32| (base + 0.9 * j(i)) * k;
        let press = BackdropParams {
            time: self.t as f32,
            scale: self.ppp as f32,
            center: [self.game.night() as f32, if self.still { 1.0 } else { 0.0 }],
            p: [
                o(1.6 + 0.3 * seed.sin(), 1.0),
                o(-0.9, 2.0),
                o(-1.3, 3.0),
                o(1.1, 4.0),
                o(0.7, 5.0),
                o(1.5 + 0.2 * seed.cos(), 6.0),
                o(-1.8, 7.0),
                o(-0.6, 8.0),
            ],
        };
        self.press
            .render(&ctx.gpu, &mut enc, target, [ctx.width, ctx.height], &press);
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn save(&self) -> Option<String> {
        let f = &self.flight;
        let mut s = format!(
            "{} {} {} {:.3} {:.3}",
            self.game.go,
            self.game.wins,
            self.game.seed,
            self.game.t,
            f.pound().clamp(flight::floor(REGIONS - 1), flight::RISE)
        );
        // as the flight takes them back: a level running over its coping is kept at the brim
        for r in 1..REGIONS - 1 {
            let z = f.z[r].clamp(flight::floor(r) + 0.05, flight::coping(r));
            s.push_str(&format!(" {z:.3}"));
        }
        for b in self.boats.live() {
            if !b.finished() {
                s.push_str(&format!(" b{}:{}", b.dir, b.region));
            }
        }
        Some(s)
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        let mut words = saved.split_whitespace();
        let mut num = || words.next().and_then(|w| w.parse::<f64>().ok());
        let (Some(go), Some(wins), Some(seed), Some(t), Some(pound)) =
            (num(), num(), num(), num(), num())
        else {
            return;
        };
        let mut levels = [0.0; flight::CHAMBERS];
        for v in levels.iter_mut() {
            match num() {
                Some(x) if x.is_finite() => *v = x,
                _ => return,
            }
        }
        if ![go, wins, seed, t, pound].iter().all(|x| x.is_finite()) {
            return;
        }
        let mut plan = self.game.plan;
        plan.levels = levels;
        plan.running = None;
        plan.n = 0;
        for w in saved.split_whitespace().filter_map(|w| w.strip_prefix('b')) {
            let mut it = w.split(':');
            let dir = it.next().and_then(|d| d.parse::<i8>().ok());
            let r = it.next().and_then(|d| d.parse::<usize>().ok());
            if let (Some(dir), Some(r)) = (dir, r) {
                if (dir == 1 || dir == -1) && r < REGIONS && plan.n < solve::MAX_BOATS {
                    plan.boats[plan.n] = (dir, r);
                    plan.n += 1;
                }
            }
        }
        if plan.n == 0 {
            return;
        }
        self.game.go = go.clamp(0.0, 1e6) as u32;
        self.game.wins = wins.clamp(0.0, 1e6) as u32;
        self.game.seed = seed.clamp(0.0, 1e15) as u64;
        self.game.begin(plan, &mut self.flight, &mut self.boats);
        self.game.t = t.clamp(0.0, self.game.dusk - 1.0).max(0.0);
        self.flight.z[REGIONS - 1] = pound.clamp(flight::floor(REGIONS - 1), flight::RISE);
        for b in self.boats.b.iter_mut() {
            b.alpha = 1.0;
        }
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let sheet = self.sheet_view();
        let mut out = Vec::new();
        for g in 0..flight::GATES {
            out.push((format!("gate{g}"), sheet.point(view::gate_at(g))));
        }
        out
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        // the gate the waiting boat needs (its keeper waves there), or the first boat's next gate
        let boat = self
            .boats
            .live()
            .find(|b| b.resting() && b.gate().is_some());
        let g = boat.and_then(|b| b.gate()).unwrap_or(4);
        let at = self.sheet_view().point(view::gate_at(g));
        let line = if boat.is_some_and(|b| b.dir < 0) {
            "A staircase of locks down a hill. Tap a gate to lower the boat."
        } else {
            "A staircase of locks up a hill. Tap a gate to lift the boat."
        };
        Some(info::Demo::new(line, vec![info::Stroke::tap(0.6, at)]))
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "Eight locks climb a hill at Fonserannes. How do boats rise?",
            "Water runs down until two locks are level; then the gate opens.",
            "Tap gates. Bring every boat through by dusk, before the gauge shows red. The rules are above.",
        ]))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "the imagerie of Épinal",
            maker: "Jean-Charles Pellerin's printing house",
            place: "Épinal",
            year: 1796,
        })
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        museum()
    }

    fn switches(&self) -> Vec<toy_kit::switches::Switch> {
        toy_kit::switches::Switch::all(&flight::RULES, &self.flight.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(o) = self.flight.on.get_mut(i) {
            *o = on;
        }
    }
}

pub fn museum() -> Vec<info::Exhibit> {
    use info::Exhibit;
    vec![
        Exhibit::look(
            "Images d'Épinal",
            "Jean-Charles Pellerin's imagerie, Épinal, from 1796",
            "A woodblock printed on a hand press, then each colour brushed through its own stencil. It printed sheets to cut out and build, too.",
        ).at(6.45, 48.17)
        .see(
            "Read about it",
            "https://fr.wikipedia.org/wiki/Imagerie_d%27%C3%89pinal",
        ),
        Exhibit::sound(
            "The bodega",
            "the bagpipe of the Montagne Noire, Languedoc",
            "A whole goatskin for a bag, a double-reed chanter, a drone on the shoulder. Here with the paddle gear, the water and the cicadas.",
        ).at(2.37, 43.49)
        .see("Read about it", "https://en.wikipedia.org/wiki/Bodega_(bagpipe)"),
        Exhibit::real(
            "The Canal du Midi",
            "Pierre-Paul Riquet, Languedoc, 1666–1681",
            "Its key was water for the highest point: Riquet brought it from the Montagne Noire, stored behind the dam at Saint-Ferréol.",
        ).here()
        .see("Read about it", "https://en.wikipedia.org/wiki/Canal_du_Midi"),
        Exhibit::place(
            "The Fonserannes locks, Béziers",
            "Eight oval chambers, nine gates, 21.5 m up in 300 m",
            "Since 1858 an aqueduct carries the canal over the Orb, and boats leave by the side of chamber seven. Come and watch a boat climb.",
        )
        .see("Read about it", "https://en.wikipedia.org/wiki/Fonserannes_Locks"),
    ]
}

toy_kit::ios_shell!(Locks);
