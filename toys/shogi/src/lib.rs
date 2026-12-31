//! Shogi (a working title): Japanese chess as the Japan Shogi Association's rules have it (`game/`), at
//! the shogi clubs of Janjan Yokocho in Shinsekai, Osaka, where you watch the games through the glass.
//! Two people face each other across a phone flat on the table, each with their pieces pointing at the
//! other and their stand at their right hand; one alone plays the toy (`engine/`), and before a touch
//! the toy plays itself (`table.rs`).
//!
//! It is printed as Osaka's deluxe chūban actor prints were, Kamigata-e of the 1840s to 60s: the scene
//! carved into nine blocks (`carve.rs`), each printed onto washi with its own registration, the baren's
//! unevenness, the indigo ground wiped to a bokashi, brass dust sifted onto glue and the emboss block
//! pressed last with no ink (`press.rs`); every move set down is a new sheet. The sound is wood and the
//! kabuki theatre (`sound.rs`).

pub mod actor;
pub mod carve;
pub mod engine;
pub mod furniture;
pub mod game;
pub mod layout;
pub mod press;
pub mod promote;
pub mod scene;
pub mod sound;
pub mod table;

use carve::Carver;
use game::Rules;
use layout::Layout;
use press::Press;
use table::{Hit, Table};
use toy_kit::gpu::textures::{decode, Texture};
use toy_kit::later::Later;
use toy_kit::seats::Seats;
use toy_kit::switches::Switch;
use toy_kit::{info, Ctx, Haptic, Phase, PointerEvent, Synth, Toy};

/// Where it is: Janjan Yokocho, Shinsekai, Osaka (lon, lat).
pub const PLACE: (f64, f64) = (135.5063, 34.6496);

/// The rules a reader can switch off.
const SWITCHES: [&str; 3] = [
    "Taken pieces fight again",
    "No two pawns on a file",
    "A stuck piece must turn over",
];

/// Nodes the toy thinks a frame when there is no clock to stop by (the headless check: the same every
/// run), and a slice's share when there is.
const SLICE_NODES: u64 = 1_200;
const STEP_NODES: u64 = 400;
/// How long a frame's thinking may take, seconds.
const SLICE_SECONDS: f64 = 0.0025;

/// The museum card (`Toy::museum`).
pub fn museum() -> Vec<info::Exhibit> {
    use info::Exhibit;
    vec![
        Exhibit::look(
            "Kamigata-e",
            "Gosōtei Hirosada and the Osaka printers, 1847–60s",
            "Osaka's deluxe actor prints: a key block, colour blocks rubbed with the baren, brass dust sifted onto glue, then embossing.",
        )
        .see("See Osaka prints at the MFA", "https://www.mfa.org/node/23375")
        // Osaka, where the prints were designed and printed
        .at(135.50, 34.69),
        Exhibit::sound(
            "Tsuke and hyōshigi",
            "The kabuki stage, Kamigata",
            "Oak clappers beaten on a zelkova board to point a pose. In Osaka a junior playwright beat them. Here, for check.",
        )
        .see(
            "Read about it at Ritsumeikan",
            "https://www.arc.ritsumei.ac.jp/lib/vm/kabuki2015_e/2015/11/post-18.html",
        )
        // Osaka, Kamigata's kabuki stages
        .at(135.50, 34.67),
        Exhibit::real(
            "Rules of play",
            "Japan Shogi Association",
            "The same position four times is sennichite, and the game is played again. Unless one side checked every move: that side loses.",
        )
        .see("Read the rules", "https://www.shogi.or.jp/match/taikyoku_rules/")
        // the Japan Shogi Association's Shogi Kaikan, Sendagaya, Tokyo
        .at(139.71, 35.68),
        Exhibit::place(
            "Janjan Yokocho, Shinsekai, Osaka",
            "The arcade south of Tsūtenkaku",
            "Go and shogi clubs line the arcade. Watch the games through the glass, then ask for a seat.",
        )
        .see(
            "Read about it",
            "https://osaka-info.jp/en/spot/janjan-yokocho-alley/",
        ),
    ]
}

pub struct Shogi {
    table: Table,
    seats: Seats,
    /// The carving's and the press's pipelines, compiled off the frame (their shaders took 20 to 100 ms
    /// to build under lavapipe, past a warm slice's 25), then the blocks and the press made in `warm`.
    pipes: Option<Later<(carve::Pipes, press::Pipes)>>,
    carver: Option<Carver>,
    press: Option<Press>,
    faces: Texture,
    sound: sound::Sound,
    layout: Layout,
    size: [u32; 2],
    ppp: f64,
    still: bool,
    /// the last impression's cuts, by a hash of them (none pulled yet: None)
    pulled: Option<u64>,
    /// the sheet the blocks are registered for (a new one each move)
    sheet: u64,
    t: f64,
}

/// A hash of the cuts' bytes: the same picture twice is the same impression.
fn fnv(bytes: &[u8], mut h: u64) -> u64 {
    for &b in bytes {
        h ^= b as u64;
        h = h.wrapping_mul(0x0100_0000_01B3);
    }
    h
}

impl Shogi {
    fn points(&self) -> [f64; 2] {
        [
            self.size[0] as f64 / self.ppp.max(1e-6),
            self.size[1] as f64 / self.ppp.max(1e-6),
        ]
    }

    fn relayout(&mut self) {
        let pts = self.points();
        self.layout = Layout::new(pts);
        self.seats.resize(pts);
    }

    /// A square's middle on the screen, by its USI name ("7g").
    fn square_on_screen(&self, name: &str) -> Option<[f64; 2]> {
        let b = name.as_bytes();
        if b.len() != 2 {
            return None;
        }
        let file = (b[0] as char).to_digit(10)? as i32;
        let rank = (b[1] as i32) - ('a' as i32) + 1;
        let p = scene::square_point(&self.table, &self.layout, file, rank)?;
        Some(self.layout.to_screen(p))
    }

    fn think(th: &mut engine::Think) -> Option<game::Move> {
        match toy_kit::work_clock() {
            None => th.step(SLICE_NODES),
            Some(start) => loop {
                if let Some(m) = th.step(STEP_NODES) {
                    return Some(m);
                }
                match toy_kit::work_clock() {
                    Some(now) if now - start < SLICE_SECONDS => {}
                    _ => return None,
                }
            },
        }
    }

    fn sound_and_feel(&mut self, ctx: &mut Ctx) {
        // the phone is felt only once someone plays: the toy playing itself is heard, not felt
        let felt = self.table.mode == table::Mode::Play;
        for h in self.table.take_hits() {
            match h {
                _ if !felt => {}
                Hit::Set { hard, .. } => ctx.feel(if hard > 0.9 {
                    Haptic::Firm
                } else {
                    Haptic::Tick
                }),
                Hit::Check => ctx.feel(Haptic::Thud),
                Hit::Won { .. } => ctx.feel(Haptic::Soft),
                _ => {}
            }
            self.sound.hit(h);
        }
    }
}

impl Toy for Shogi {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let size = [ctx.width.max(1), ctx.height.max(1)];
        let px = decode(&ctx.assets.read("shogi-faces.png")?, 1)?;
        let faces = Texture::from_pixels(&ctx.gpu, "shogi faces", &px, false);
        let ppp = ctx.ppp.max(0.1);
        let pts = [size[0] as f64 / ppp, size[1] as f64 / ppp];
        Ok(Shogi {
            table: Table::new(),
            seats: Seats::facing(2, pts),
            pipes: Some({
                let gpu = ctx.gpu.clone();
                Later::new(move || (carve::Pipes::new(&gpu), press::Pipes::new(&gpu)))
            }),
            carver: None,
            press: None,
            faces,
            sound: sound::Sound::default(),
            layout: Layout::new(pts),
            size,
            ppp,
            still: ctx.reduce_motion,
            pulled: None,
            sheet: 1,
            t: 0.0,
        })
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size = [ctx.width.max(1), ctx.height.max(1)];
        self.ppp = ctx.ppp.max(0.1);
        if let Some(c) = self.carver.as_mut() {
            c.resize(&ctx.gpu, self.size);
            if let Some(p) = self.press.as_mut() {
                p.resize(&ctx.gpu, self.size, &c.views);
            }
        }
        self.relayout();
        self.pulled = None;
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.still = ctx.reduce_motion;
        self.pulled = None;
    }

    fn pointer(&mut self, _ctx: &mut Ctx, e: PointerEvent) {
        if !(e.x.is_finite() && e.y.is_finite()) {
            return;
        }
        let seat = self.seats.finger(&e);
        let p = self.layout.to_table([e.x, e.y]);
        match e.phase {
            Phase::Down => {
                let s = seat.unwrap_or(0).min(1);
                self.table.down(&self.layout, e.id, p, s, e.t);
            }
            Phase::Move => self.table.moved(&self.layout, e.id, p),
            Phase::Up => self.table.up(&self.layout, e.id, p, e.t),
            Phase::Cancel => self.table.cancel(),
        }
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, _dt: f64) {
        if !t.is_finite() {
            return;
        }
        self.t = t;
        self.table.update(t, &mut Shogi::think);
        self.sound_and_feel(ctx);
    }

    fn warm(&mut self, ctx: &mut Ctx) -> bool {
        if self.carver.is_some() {
            return true;
        }
        let Some(later) = self.pipes.as_mut() else {
            return true;
        };
        if !later.ready() {
            return false;
        }
        let Some((cp, pp)) = self.pipes.take().and_then(|mut l| l.take()) else {
            return true;
        };
        let carver = Carver::new(&ctx.gpu, self.size, &self.faces.view, cp);
        self.press = Some(Press::new(&ctx.gpu, self.size, &carver.views, pp));
        self.carver = Some(carver);
        true
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        let (Some(carver), Some(press)) = (self.carver.as_mut(), self.press.as_mut()) else {
            return;
        };
        let mut s = scene::Scene {
            c: carver,
            l: self.layout,
            ppp: self.ppp,
        };
        scene::lay(&mut s, &self.table, self.t);
        let sig = carver.signature(fnv);
        let sheet = self.table.games * 1000 + self.table.game.moves().len() as u64;
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        if self.pulled != Some(sig) || sheet != self.sheet {
            if sheet != self.sheet {
                self.sheet = sheet;
                press.new_sheet(sheet, self.ppp as f32);
            }
            carver.carve(&ctx.gpu, &mut enc, self.ppp as f32);
            let tilt = if self.still {
                0.0
            } else {
                (sheet % 13) as f32 * 0.5
            };
            press.pull(&ctx.gpu, &mut enc, self.ppp as f32, tilt);
            self.pulled = Some(sig);
        } else {
            carver.discard();
        }
        press.sheet.composite(&mut enc, target);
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
        self.pulled = None;
    }

    fn paused(&mut self) {
        self.table.cancel();
        self.seats.lift_all();
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let mut out = Vec::new();
        for file in 1..=9 {
            for rank in 0..9u8 {
                let name = format!("{file}{}", (b'a' + rank) as char);
                if let Some(p) = self.square_on_screen(&name) {
                    out.push((name, p));
                }
            }
        }
        let l = &self.layout;
        let [x, y, w, h] = l.stand;
        let stand = [x + w * 0.5, y + h * 0.5];
        let [cx, cy, cw, ch] = l.cartouche;
        let card = [cx + cw * 0.5, cy + ch * 0.5];
        for (name, p) in [
            ("stand", stand),
            ("far-stand", l.mirror(stand)),
            ("card", card),
            ("far-card", l.mirror(card)),
            ("near", [l.table[0] * 0.5, l.table[1] * 0.93]),
            ("far", [l.table[0] * 0.5, l.table[1] * 0.07]),
        ] {
            out.push((name.to_string(), l.to_screen(p)));
        }
        for c in [game::Color::Black, game::Color::White] {
            for (i, &n) in self.table.game.pos.hands[c.index()].iter().enumerate() {
                if n > 0 {
                    let p = scene::place_at(&self.table, l, table::Place::Stand(c, i), n as usize);
                    let who = if self.table.seat_of(c) == 0 {
                        "near"
                    } else {
                        "far"
                    };
                    let name = format!("{who}-{}", game::HAND[i].letter());
                    out.push((name, l.to_screen(p)));
                }
            }
        }
        if let Some(c) = &self.table.choice {
            let [promo, plain] = self.table.choice_points(l, c);
            out.push(("promote".to_string(), l.to_screen(promo)));
            out.push(("plain".to_string(), l.to_screen(plain)));
        }
        out
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let from = self.square_on_screen("7g")?;
        let to = self.square_on_screen("7f")?;
        let near = self
            .layout
            .to_screen([self.layout.table[0] * 0.5, self.layout.table[1] * 0.93]);
        Some(info::Demo::new(
            "Shogi for two across a table. Lift a piece, set it on a dot.",
            vec![
                info::Stroke::tap(0.3, near),
                info::Stroke::drag(1.4, 0.9, from, to),
            ],
        ))
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "Shogi as Osaka's clubs play it, by the Japan Shogi Association's rules. Mate the other king: leave it no way out.",
            "A piece you take goes to your stand. Setting it on an empty square is a move.",
            "In the far three ranks a piece may turn over and grow stronger. That is the gist. The rules are above.",
            "Touch a piece to take a side. The painted actor is the toy: touch its face for a fiercer one. Whoever is to move looks up.",
        ]))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "Kamigata-e",
            maker: "Gosōtei Hirosada and his printers",
            place: "Osaka",
            year: 1847,
        })
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        crate::museum()
    }

    fn switches(&self) -> Vec<Switch> {
        let r = self.table.rules;
        Switch::all(&SWITCHES, &[r.drops, r.two_pawns, r.forced])
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        let mut r = self.table.rules;
        match i {
            0 => r.drops = on,
            1 => r.two_pawns = on,
            2 => r.forced = on,
            _ => return,
        }
        self.table.set_rules(Rules { ..r });
    }
}

toy_kit::ios_shell!(Shogi);
