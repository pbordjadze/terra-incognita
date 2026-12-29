//! Chess at Uig (a working title): chess by FIDE's Laws of Chess with the Lewis chessmen, found in the
//! dunes at Uig on the Isle of Lewis before 1831. Two people play it facing each other across a phone flat
//! on a table, White's at the bottom; one alone plays the toy, which thinks a few milliseconds a frame
//! (`engine/`) at the strength its candle shows. Before anyone touches it, it plays the Opera Game (Paris,
//! 1858) to itself.
//!
//! It is filmed as Smallfilms made *Noggin the Nog* (BBC, 1959), whose look Peter Firmin took from these
//! chessmen: each piece drawn once on card and cut out (`cards.rs`, `pen.rs`), laid on a drawn background
//! (`scene.rs`) and pushed a little at a time by hand between exposures (`hands.rs`), under a 16 mm camera
//! shooting black-and-white film (`stand.rs`, `print.wgsl`). The game itself (`game/`) has no drawing in it.

pub mod bassoon;
pub mod cards;
pub mod cine;
pub mod engine;
pub mod game;
pub mod hands;
pub mod layout;
pub mod lights;
pub mod opera;
pub mod pen;
pub mod scene;
pub mod sound;
pub mod stand;
pub mod table;
#[cfg(test)]
mod table_tests;
mod toy;

use game::board::*;
use layout::Layout;
use sound::{Hit, Sound};
use stand::{Sprite, Stand};
use table::{choice_at, square_middle, Ev, Place, Table, Who, CHOICES};
use toy_kit::paint::Painter;
use toy_kit::{Ctx, Haptic, Phase, PointerEvent, Synth};

/// Nodes the engine searches in a frame: about 2 ms on this VM (`examples/think.rs` measures it).
pub const SLICE_NODES: u64 = 3000;

/// Where it is: Uig, on the west of the Isle of Lewis (lon, lat).
pub const PLACE: (f64, f64) = (-7.026, 58.179);

/// The rules a reader can switch off.
pub const RULES: [&str; 3] = ["Pawns may step two", "Castling", "En passant"];

/// Drawings a second: the hand moves the cards on twos (every second exposure of 24).
const MOVES_HZ: f64 = 12.0;
/// A card's size on its square (squares), and a prize's beside the board.
const CARD: f64 = 0.98;
const PRIZE: f64 = 0.62;

pub struct Chess {
    table: Table,
    layout: Layout,
    stand: Stand,
    painter: Painter,
    sound: Sound,
    sprites: Vec<Sprite>,
    size: [u32; 2],
    ppp: f64,
    t: f64,
    /// the hand's moves made (one each drawing on twos)
    step: i64,
    still: bool,
    on: [bool; 3],
    /// whether each side's light burned last frame, and when it went out
    lit: [bool; 2],
    out_at: [f64; 2],
    /// each side's lamp over the table, 0 down to 1 up, turned up and down slowly
    lamp: [f32; 2],
    tock: bool,
}

/// A card's size for its piece, of a square's: the kings the tallest, the pawns the least, as the Lewis
/// pieces are (the kings and queens about 10 cm, the pawns 3.5 to 6), so each rank reads by its height.
fn stature(piece: u8) -> f64 {
    [1.0, 0.84, 0.97, 1.0, 0.95, 1.05, 1.13][kind(piece) as usize]
}

fn weight(piece: u8) -> f32 {
    [0.1, 0.1, 0.45, 0.5, 0.6, 0.8, 1.0][kind(piece) as usize]
}

impl Chess {
    fn rules_on(&self) -> Rules {
        Rules {
            double_step: self.on[0],
            castling: self.on[1],
            en_passant: self.on[2],
        }
    }

    /// The table's events heard and felt.
    fn hear(&mut self, ctx: &mut Ctx) {
        // the phone is felt only once someone plays: the toy playing itself is heard, never felt
        let felt = !self.table.alone;
        let mut feel = |h: Haptic| {
            if felt {
                ctx.feel(h);
            }
        };
        for e in std::mem::take(&mut self.table.events) {
            match e {
                Ev::Lift { .. } => {
                    self.sound.hit(Hit::Lift { x: 0.5 });
                    feel(Haptic::Tick);
                }
                Ev::Set { piece, x } => {
                    self.sound.hit(Hit::Knock {
                        weight: weight(piece),
                        x,
                    });
                    feel(Haptic::Soft);
                }
                Ev::Take { piece, x } => {
                    self.sound.hit(Hit::Take {
                        weight: weight(piece),
                        x,
                    });
                    feel(Haptic::Firm);
                }
                Ev::Castle => self.sound.hit(Hit::Tune(bassoon::Tune::Castle)),
                Ev::Promote => self.sound.hit(Hit::Tune(bassoon::Tune::Promote)),
                Ev::Check => {
                    self.sound.hit(Hit::Tune(bassoon::Tune::Check));
                    feel(Haptic::Firm);
                }
                Ev::Over { winner } => self.sound.hit(Hit::Tune(match winner {
                    Some(w) => bassoon::Tune::Mate(w >> 3),
                    None => bassoon::Tune::Draw,
                })),
                Ev::Refused => self.sound.hit(Hit::Scrape { x: 0.5 }),
                Ev::NotYours => self.sound.hit(Hit::Lift { x: 0.5 }),
                Ev::NewGame => {
                    self.sound.hit(Hit::Scrape { x: 0.3 });
                    self.sound.hit(Hit::Tune(bassoon::Tune::Start));
                }
                Ev::Candle { strength, .. } => {
                    self.sound
                        .hit(Hit::Tune(bassoon::Tune::Candle(strength as u8)));
                    feel(Haptic::Tick);
                }
                Ev::Tick { .. } => {
                    self.tock = !self.tock;
                    self.sound.hit(Hit::Tick { tock: self.tock });
                }
            }
        }
    }

    fn px(&self, b: [f64; 2]) -> [f32; 2] {
        let q = self.layout.to_screen(b);
        [(q[0] * self.ppp) as f32, (q[1] * self.ppp) as f32]
    }

    fn sq_px(&self) -> f32 {
        (self.layout.sq * self.ppp) as f32
    }

    /// A card's sprite at `pos` (squares), `size` squares, upright for side `c`, turned by `tilt`.
    fn sprite(
        &self,
        cell: usize,
        pos: [f64; 2],
        size: f64,
        c: u8,
        tilt: f64,
        held: bool,
    ) -> Sprite {
        let s = self.sq_px();
        let (off, soft, dark) = if held {
            ([0.1 * s, 0.14 * s], 0.035, 0.42)
        } else {
            ([0.025 * s, 0.035 * s], 0.008, 0.33)
        };
        Sprite {
            cell,
            at: self.px(pos),
            size: (size * self.layout.sq * self.ppp) as f32,
            angle: (self.layout.angle(c) + tilt) as f32,
            bright: 1.0,
            shadow: off,
            soft,
            dark,
        }
    }

    /// Every card to lay this exposure, in the order they lie: the prizes and the cards at rest, those
    /// being pushed, a pawn's four choices, the card in a hand.
    fn lay_cards(&mut self, d: i64) {
        let mut out = std::mem::take(&mut self.sprites);
        out.clear();
        let t = &self.table;
        let held = t.lift.as_ref().filter(|l| l.dragged).map(|l| l.card);
        let checked = if t.game.in_check() && t.outcome().is_none() {
            Some(t.game.board.kings[(t.game.side() >> 3) as usize])
        } else {
            None
        };
        // at a mate the winner's king is lifted from the table, held up over his square
        let crowned = match (t.ended, t.outcome().and_then(|o| o.winner())) {
            (Some(_), Some(w)) => Some(Place::Square(t.game.board.kings[(w >> 3) as usize])),
            _ => None,
        };
        let mut moving = Vec::new();
        let mut raised = None;
        for (i, c) in t.cards.iter().enumerate() {
            if Some(i) == held {
                continue;
            }
            let g = t.goal(i);
            // a prize lies the right way up for the player who took it
            let (size, facing) = match c.place {
                Place::Taken { by, .. } => (PRIZE * stature(c.piece), by),
                _ => (CARD * stature(c.piece), colour(c.piece)),
            };
            let mut tilt = c.tilt;
            if c.down {
                tilt += std::f64::consts::FRAC_PI_2;
            }
            if Some(c.place) == checked.map(Place::Square) && !self.still {
                tilt += 0.07 * ((d / 2) as f64 * 2.3).sin();
            }
            if Some(c.place) == crowned {
                let k = ((self.t - t.ended.unwrap_or(self.t)) / 0.4).clamp(0.0, 1.0);
                let up = if colour(c.piece) == WHITE { 1.0 } else { -1.0 };
                let at = [c.pos[0], c.pos[1] + up * 0.18 * k];
                let s = self.sprite(
                    stand::piece_cell(c.piece),
                    at,
                    CARD * stature(c.piece) * (1.0 + 0.16 * k),
                    colour(c.piece),
                    tilt,
                    k > 0.5,
                );
                raised = Some(s);
                continue;
            }
            let s = self.sprite(stand::piece_cell(c.piece), c.pos, size, facing, tilt, false);
            if (c.pos[0] - g[0]).hypot(c.pos[1] - g[1]) > 0.02 {
                moving.push(s);
            } else {
                out.push(s);
            }
        }
        out.extend(moving);
        out.extend(raised);
        self.lights(&mut out, d);
        if let Some(ch) = &t.choice {
            let side = colour(t.cards[ch.card].piece);
            for (i, k) in CHOICES.iter().enumerate() {
                let at = choice_at(ch.to, i);
                out.push(self.sprite(stand::piece_cell(k | side), at, CARD, side, 0.0, true));
            }
        }
        if let Some(i) = held {
            let c = &t.cards[i];
            out.push(self.sprite(
                stand::piece_cell(c.piece),
                c.pos,
                CARD * 1.1 * stature(c.piece),
                colour(c.piece),
                c.tilt,
                true,
            ));
        }
        self.stand.lay(&out);
        self.sprites = out;
    }

    /// Each side's light: the person's oil lamp or the toy's candle (taller for a stronger toy), its flame
    /// burning on that side's turn, a wisp of smoke when it goes out.
    fn lights(&self, out: &mut Vec<Sprite>, d: i64) {
        let t = &self.table;
        for side in [WHITE, BLACK] {
            let si = (side >> 3) as usize;
            let up = if side == WHITE { 1.0 } else { -1.0 };
            let (center, size) = self.layout.light_at(side);
            let base = [center[0], center[1] - up * size * 0.5];
            let (cell, top, aside) = if t.who[si] == Who::Toy {
                let len = [0.22, 0.46, 0.72][t.strength[si].index()];
                (stand::CANDLE + t.strength[si].index(), 0.16 + len, 0.0)
            } else {
                (stand::LAMP, 0.31, 0.27)
            };
            out.push(self.sprite(cell, center, size, side, 0.0, false));
            if t.who[si] == Who::Toy {
                // the toy's player, rocking a little as he thinks on his turn; at a mate the winner
                // hops on his stool and the loser slumps, as a cut-out is moved on its pin
                let (pc, ps) = self.layout.player_at(side);
                let (lean, rise) = self.player_pose(side);
                let pc = [pc[0], pc[1] + up * rise * ps];
                out.push(self.sprite(stand::PLAYER, pc, ps, side, lean, false));
            }
            let wick = [base[0] + up * aside * size, base[1] + up * top * size];
            if self.lit[si] {
                let f = 0.9 * size;
                let at = [wick[0], wick[1] + up * (f * 0.5 - 0.04 * f)];
                let k = if self.still {
                    1
                } else {
                    ((d / 2) as usize + si) % 3
                };
                out.push(self.sprite(stand::FLAME + k, at, f, side, 0.0, false));
            } else if self.t - self.out_at[si] < 1.4 {
                let age = self.t - self.out_at[si];
                let at = [wick[0], wick[1] + up * (0.3 + 0.3 * age) * size];
                out.push(self.sprite(stand::SMOKE, at, 0.55 * size, side, 0.0, false));
            }
        }
    }

    /// The toy's player's lean (radians) and rise (of his card's size): thinking, winning or beaten.
    fn player_pose(&self, side: u8) -> (f64, f64) {
        let t = &self.table;
        let si = (side >> 3) as usize;
        if self.still {
            return (0.0, 0.0);
        }
        match (t.ended, t.outcome().and_then(|o| o.winner())) {
            (Some(end), Some(w)) => {
                // eased in over a third of a second, so the pose is a movement and never a jump
                let k = ((self.t - end) / 0.35).clamp(0.0, 1.0);
                if w == side {
                    let hop = (self.t - end) * 5.0;
                    (0.07 * hop.sin() * k, 0.12 * hop.sin().abs() * k)
                } else {
                    (-0.3 * k, -0.06 * k)
                }
            }
            (None, _) if self.lit[si] => (0.035 * (self.t * 2.6).sin(), 0.0),
            _ => (0.0, 0.0),
        }
    }

    /// Where a side's flame burns, squares (for its glow).
    fn wick(&self, side: u8) -> [f64; 2] {
        let si = (side >> 3) as usize;
        let up = if side == WHITE { 1.0 } else { -1.0 };
        let (c, size) = self.layout.light_at(side);
        let (top, aside) = if self.table.who[si] == Who::Toy {
            (
                0.16 + [0.22, 0.46, 0.72][self.table.strength[si].index()],
                0.0,
            )
        } else {
            (0.31, 0.27)
        };
        [
            c[0] + up * aside * size,
            c[1] - up * size * 0.5 + up * (top + 0.12) * size,
        ]
    }

    /// The background, the marks and the tallies, painted into the film's scene.
    fn paint(&mut self, ctx: &mut Ctx, enc: &mut wgpu::CommandEncoder) {
        let wicks = [self.wick(WHITE), self.wick(BLACK)];
        let t = &self.table;
        let mut b = scene::Brush {
            p: &mut self.painter,
            l: &self.layout,
            ppp: self.ppp as f32,
        };
        scene::board(&mut b);
        if let Some(m) = t.game.last() {
            scene::last(&mut b, square_middle(m.from), square_middle(m.to));
        }
        if let (Some(_), Some(w)) = (t.ended, t.outcome().and_then(|o| o.winner())) {
            // the beaten king's square stained cinnabar, under his tipped card
            let k = t.game.board.kings[((w ^ 8) >> 3) as usize];
            scene::fallen(&mut b, square_middle(k));
        }
        if let Some(l) = &t.lift {
            let to: Vec<([f64; 2], bool)> = l
                .moves
                .iter()
                .filter(|m| m.promo == 0 || m.promo == QUEEN)
                .map(|m| (square_middle(m.to), m.is_capture()))
                .collect();
            scene::marks(&mut b, square_middle(l.from), &to);
        }
        if let Some(ch) = &t.choice {
            for i in 0..4 {
                let at = choice_at(ch.to, i);
                b.disc([at[0] + 0.04, at[1] - 0.05], 0.5, [0.1, 0.06, 0.03, 0.35]);
                b.disc(at, 0.5, [0.95, 0.91, 0.81, 1.0]);
                b.ring(at, 0.5, 0.03, [0.2, 0.13, 0.09, 1.0]);
            }
        }
        for side in [WHITE, BLACK] {
            let si = (side >> 3) as usize;
            if self.lamp[si] > 0.01 {
                let (_, size) = self.layout.light_at(side);
                scene::glow(&mut b, wicks[si], size as f32, self.lamp[si]);
            }
            let (c, size) = self.layout.light_at(side);
            scene::tally(&mut b, side, c, size, t.wins[si]);
        }
        let bay = self.bay_params();
        self.stand.lay_bay(&ctx.gpu, enc, &bay);
        self.painter
            .render(&ctx.gpu, enc, &self.stand.cine.scene, self.size, None);
    }

    /// Where the table lies, for the painted background: the screen's pixels to squares, each margin's
    /// depth, the board's shadow's offset.
    fn bay_params(&self) -> toy_kit::backdrop::BackdropParams {
        let ppp = self.ppp;
        let b0 = self.layout.to_board([0.0, 0.0]);
        let bx = self.layout.to_board([1.0, 0.0]);
        let by = self.layout.to_board([0.0, 1.0]);
        let m = [
            (bx[0] - b0[0]) / ppp,
            (by[0] - b0[0]) / ppp,
            (bx[1] - b0[1]) / ppp,
            (by[1] - b0[1]) / ppp,
        ];
        let s = self.sq_px();
        toy_kit::backdrop::BackdropParams {
            time: 0.0,
            scale: ppp as f32,
            center: [0.09 * s, 0.12 * s],
            p: [
                m[0] as f32,
                m[1] as f32,
                m[2] as f32,
                m[3] as f32,
                b0[0] as f32,
                b0[1] as f32,
                self.layout.margin() as f32,
                0.0,
            ],
        }
    }

    /// The print's gate and the rostrum's lamps for exposure `d`.
    fn exposure(&self, d: i64) -> cine::Exposure {
        let mid = self.px([4.0, 4.0]);
        let edge = self.px([4.0, -4.0]);
        let (dx, dy) = (edge[0] - mid[0], edge[1] - mid[1]);
        let l = dx.hypot(dy).max(1e-3);
        cine::Exposure {
            gate: self.gate(d),
            lamps: [self.lamp[0], self.lamp[1], mid[0], mid[1]],
            way: [dx / l, dy / l, 4.0 * self.sq_px(), 0.0],
        }
    }

    fn track_lights(&mut self, dt: f64) {
        let t = &self.table;
        // the lamps take about half a second to turn up or down (never a flash)
        let k = (1.0 - (-dt.clamp(0.0, 1.0) / 0.25).exp()) as f32;
        for side in [WHITE, BLACK] {
            let si = (side >> 3) as usize;
            let lit = match (t.ended, t.outcome()) {
                (Some(_), Some(o)) => o.winner() == Some(side),
                _ => t.game.side() == side && t.choice.is_none(),
            };
            if self.lit[si] && !lit {
                self.out_at[si] = self.t;
            }
            self.lit[si] = lit;
            let want = if lit { 1.0 } else { 0.0 };
            self.lamp[si] += (want - self.lamp[si]) * k;
        }
    }

    fn pointer_at(&mut self, e: &PointerEvent) {
        let seat = self.layout.seats.finger(e);
        let b = self.layout.to_board([e.x, e.y]);
        match e.phase {
            Phase::Down => {
                for side in [WHITE, BLACK] {
                    let (c, size) = self.layout.light_at(side);
                    let (pc, _) = self.layout.player_at(side);
                    let on_player = self.table.who[(side >> 3) as usize] == Who::Toy
                        && (b[0] - pc[0]).abs() < size * 0.35
                        && (b[1] - pc[1]).abs() < size * 0.5;
                    let on_light =
                        (b[0] - c[0]).abs() < size * 0.4 && (b[1] - c[1]).abs() < size * 0.5;
                    if on_light || on_player {
                        self.table.candle(side, e.t);
                        return;
                    }
                }
                let side = match seat {
                    Some(1) => BLACK,
                    _ => WHITE,
                };
                self.table.down(e.id, b, side, e.t);
            }
            Phase::Move => self.table.moved(e.id, b),
            Phase::Up => self.table.up(e.id, b, false),
            Phase::Cancel => self.table.up(e.id, b, true),
        }
    }

    fn update_at(&mut self, ctx: &mut Ctx, t: f64) {
        let dt = t - self.t;
        self.t = t;
        self.table.update(t, SLICE_NODES);
        let want = (t * MOVES_HZ).floor() as i64;
        if want != self.step {
            // a restored clock may jump: at most a few of the hand's moves at once
            let n = (want - self.step).clamp(0, 3);
            for k in 0..n {
                self.table.step_cards((self.step + k) as u64);
            }
            self.step = want;
        }
        self.track_lights(dt);
        self.hear(ctx);
    }

    /// The print's gate for exposure `d`: its weave (px), the lamps' flicker, whether it holds still.
    fn gate(&self, d: i64) -> [f32; 4] {
        if self.still {
            return [0.0, 0.0, 0.0, 1.0];
        }
        let h = |k: u64| {
            let mut x = (d as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
                ^ k.wrapping_mul(0xBF58_476D_1CE4_E5B9);
            x ^= x >> 31;
            (x % 10_000) as f32 / 10_000.0 - 0.5
        };
        let p = self.ppp as f32;
        // the flicker kept to ±1.2%: more, changing 24 times a second, counts as flashing
        [
            h(1) * 0.8 * p + 0.4 * p * (d as f32 * 0.19).sin(),
            h(2) * 1.1 * p,
            h(3) * 0.024,
            0.0,
        ]
    }

    fn new_size(&mut self, ctx: &Ctx) {
        self.size = [ctx.width.max(1), ctx.height.max(1)];
        self.ppp = if ctx.ppp.is_finite() && ctx.ppp > 0.0 {
            ctx.ppp
        } else {
            1.0
        };
        self.layout = Layout::new([
            self.size[0] as f64 / self.ppp,
            self.size[1] as f64 / self.ppp,
        ]);
        self.table.prize_row = self.layout.prize_row();
    }

    fn synth_box(&self) -> Box<dyn Synth> {
        self.sound.synth()
    }
}

toy_kit::ios_shell!(Chess);
