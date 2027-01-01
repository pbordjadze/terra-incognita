//! The toy as the kit holds it: its life (`Toy`), its words, its switches, its museum card and its save.

use crate::game::board::*;
use crate::table::{square_middle, Table, Who};
use crate::{Chess, Layout, Painter, Sound, Stand, RULES};
use toy_kit::info::{self, Exhibit};
use toy_kit::{Ctx, PointerEvent, Synth, Toy};

impl Toy for Chess {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let size = [ctx.width.max(1), ctx.height.max(1)];
        let ppp = if ctx.ppp.is_finite() && ctx.ppp > 0.0 {
            ctx.ppp
        } else {
            1.0
        };
        let layout = Layout::new([size[0] as f64 / ppp, size[1] as f64 / ppp]);
        let mut table = Table::new(Rules::default());
        table.prize_row = layout.prize_row();
        Ok(Chess {
            table,
            layout,
            stand: Stand::new(&ctx.gpu, size),
            painter: Painter::new(&ctx.gpu),
            sound: Sound::default(),
            sprites: Vec::with_capacity(48),
            size,
            ppp,
            t: 0.0,
            step: 0,
            still: ctx.reduce_motion,
            on: [true; 3],
            lit: [false; 2],
            out_at: [-10.0; 2],
            lamp: [0.0, 0.0],
            tock: false,
            seated: [Who::Toy; 2],
            leaving: [Who::Toy; 2],
            seat_at: [-10.0; 2],
            landed: false,
        })
    }

    // the cards are drawn and cut one a slice, and the print's pipelines made on a thread of their own
    fn warm(&mut self, ctx: &mut Ctx) -> bool {
        self.stand.warm(&ctx.gpu)
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.new_size(ctx);
        self.layout.seats.lift_all();
        self.stand.resize(&ctx.gpu, self.size);
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.still = ctx.reduce_motion;
    }

    fn pointer(&mut self, _ctx: &mut Ctx, e: PointerEvent) {
        if e.x.is_finite() && e.y.is_finite() && e.t.is_finite() {
            self.pointer_at(&e);
        }
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, _dt: f64) {
        if t.is_finite() {
            self.update_at(ctx, t);
        }
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        let Some(d) = self.stand.cine.next(&ctx.gpu, target, self.t) else {
            return;
        };
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.paint(ctx, &mut enc);
        if self.stand.cut() {
            self.lay_cards(d);
        } else {
            self.stand.lay(&[]);
        }
        let e = self.exposure(d);
        self.stand.expose(&ctx.gpu, &mut enc, d, &e);
        self.stand.cine.show(&mut enc, target);
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.synth_box())
    }

    fn save(&self) -> Option<String> {
        let t = &self.table;
        let who = |w: Who| if w == Who::Person { 'p' } else { 't' };
        Some(format!(
            "1;{}{};{}{};{},{};{};{}",
            who(t.who[0]),
            who(t.who[1]),
            t.strength[0].index(),
            t.strength[1].index(),
            t.wins[0],
            t.wins[1],
            u8::from(t.alone),
            // the toy playing itself starts its game again when given back, so it keeps no moves
            if t.alone {
                String::new()
            } else {
                t.game.line()
            }
        ))
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        if let Some(mut t) = restored(saved, self.rules_on()) {
            t.prize_row = self.layout.prize_row();
            for c in &mut t.cards {
                if matches!(c.place, crate::table::Place::Taken { .. }) {
                    c.pos = c.target(t.prize_row);
                }
            }
            self.seated = t.who;
            self.leaving = t.who;
            self.seat_at = [-10.0; 2];
            self.table = t;
        }
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let mut out = Vec::new();
        for i in 0..64 {
            let s = from64(i);
            out.push((name(s), self.layout.to_screen(square_middle(s))));
        }
        for (side, n) in [(WHITE, "white"), (BLACK, "black")] {
            let (c, _) = self.layout.light_at(side);
            out.push((format!("{n}-light"), self.layout.to_screen(c)));
        }
        out
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let from = self.layout.to_screen(square_middle(0x14));
        let e4 = square_middle(0x34);
        let to = self.layout.to_screen([e4[0], e4[1] - 0.35]);
        Some(info::Demo::new(
            "Lift a piece and set it down where it may go.",
            vec![info::Stroke::drag(0.5, 1.2, from, to)],
        ))
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "The Lewis chessmen, found in Uig's dunes, play by FIDE's Laws of Chess.",
            "The lit side moves. Touch a piece to see where it may go; touch a square or drag it there. A pawn on the last rank becomes the piece you touch.",
            "A young islander by a lamp sits at your side when you play; the toy is the old one in green by a candle. Touch the candle to make him stronger; past the tallest, a friend plays.",
            "The rules are above.",
        ]))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "Noggin the Nog",
            maker: "Peter Firmin and Oliver Postgate",
            place: "Blean, Kent",
            year: 1959,
        })
    }

    fn switches(&self) -> Vec<toy_kit::switches::Switch> {
        toy_kit::switches::Switch::all(&RULES, &self.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(o) = self.on.get_mut(i) {
            *o = on;
            let r = self.rules_on();
            self.table.set_rules(r);
        }
    }

    fn museum(&self) -> Vec<Exhibit> {
        crate::museum()
    }
}

/// The museum card (`Toy::museum`), and where each label comes from for its wing's globe in Terra.
pub(crate) fn exhibits() -> Vec<Exhibit> {
    vec![
        Exhibit::look(
            "Noggin the Nog",
            "Peter Firmin and Oliver Postgate, Smallfilms, BBC, 1959–65",
            "Cardboard cut-outs on a drawn background, pushed bit by bit and shot a frame at a time on 16 mm. Its look came from the Lewis chessmen.",
        )
        .see("Read about it", "https://en.wikipedia.org/wiki/Noggin_the_Nog")
        // Smallfilms, in a cowshed at Blean, near Canterbury, Kent
        .at(1.04, 51.31),
        Exhibit::sound(
            "The music for Smallfilms",
            "Vernon Elliott, from 1959",
            "A bassoon leading, with woodwind and piano. Here it plays over ivory knocking on a wooden board.",
        )
        .see("Read about it", "https://en.wikipedia.org/wiki/Vernon_Elliott")
        // written for Smallfilms at Blean, near Canterbury, Kent
        .at(1.04, 51.31),
        Exhibit::real(
            "The Lewis chessmen",
            "Probably Trondheim, Norway, about 1150–1200",
            "Carved in walrus ivory and whale tooth. The British Museum holds 82 pieces, National Museums Scotland 11.",
        )
        .see(
            "See the British Museum's pieces",
            "https://artsandculture.google.com/asset/the-lewis-chessmen/QwF6Au2fAMWStQ",
        )
        // Trondheim, Norway, where they were probably carved
        .at(10.40, 63.43),
        Exhibit::place(
            "Uig, Isle of Lewis",
            "The Outer Hebrides, Scotland",
            "The hoard came out of the sand by Camas Uig before 1831. A chessman carved in oak stands on the dunes near the place.",
        )
        .see("Read about it", "https://en.wikipedia.org/wiki/Uig,_Lewis"),
    ]
}

/// A table from a save, or None for one that isn't whole (the toy keeps its own).
fn restored(saved: &str, rules: Rules) -> Option<Table> {
    let mut parts = saved.splitn(6, ';');
    if parts.next()? != "1" {
        return None;
    }
    let who: Vec<Who> = parts
        .next()?
        .chars()
        .map(|c| match c {
            'p' => Some(Who::Person),
            't' => Some(Who::Toy),
            _ => None,
        })
        .collect::<Option<_>>()?;
    let strength: Vec<usize> = parts
        .next()?
        .chars()
        .map(|c| c.to_digit(10).filter(|&d| d < 3).map(|d| d as usize))
        .collect::<Option<_>>()?;
    let wins: Vec<u32> = parts
        .next()?
        .split(',')
        .map(|w| w.parse().ok())
        .collect::<Option<_>>()?;
    let alone = parts.next()? == "1";
    let line = parts.next().unwrap_or("");
    if who.len() != 2 || strength.len() != 2 || wins.len() != 2 || line.len() > 4000 {
        return None;
    }
    let mut t = Table::new(rules);
    t.wins = [wins[0].min(9999), wins[1].min(9999)];
    t.strength = [
        crate::engine::Strength::from_index(strength[0]),
        crate::engine::Strength::from_index(strength[1]),
    ];
    if alone {
        return Some(t);
    }
    t.alone = false;
    t.opera = None;
    t.new_game([who[0], who[1]]);
    // the game played again on the table, so the prizes lie where they were won
    for l in line.split_whitespace() {
        let m = t.game.from_line(l)?;
        t.apply(m);
    }
    t.settle();
    Some(t)
}
