//! How the two seats are laid each frame: each bird, his four cards standing on his ribbon (risen to say
//! which to press), his half of the roll in his colour, and his score as feathers beside him; and, once
//! for a size, the paper, the forest and the floors that stay put.

use crate::bird::{self, Xf};
use crate::calls::{Mode, CALLS};
use crate::roll::{self, Lane, Read, Sewn};
use crate::scene::{self, Lay};
use crate::{Lyrebirds, SEWN};
use toy_kit::rounds::Stage;

impl Lyrebirds {
    /// How far card `k` of seat `s` rises to say "this one": the next call of the copy (fully while the
    /// song is short or the birds sing alone, fading as it grows), every open card at the add, and a card
    /// echoing the other bird's call as he sings it (so a call heard is matched to its card).
    /// How far it rises, and how strongly it is ringed (only "this one next", never an echo).
    fn hint(&self, s: usize, k: usize, turn: bool) -> (f32, f32) {
        let c = &self.d.contest;
        let echo = {
            let o = &self.birds[1 - s];
            let since = (self.t - o.sang.1) as f32;
            if o.sang.0 == k && since >= 0.0 {
                0.6 * (1.0 - since / 0.5).clamp(0.0, 1.0)
            } else {
                0.0
            }
        };
        let alone = matches!(self.d.game.stage(), Stage::Ready);
        // (the birds alone, resting while the winner sings the song back: no card is next)
        if !turn || (alone && self.t < self.d.rest_until) {
            return (echo, 0.0);
        }
        let song = c.song();
        let here = if c.pos < song.len() {
            let teach = if alone {
                1.0
            } else {
                ((4.5 - song.len() as f32) / 2.5).clamp(0.0, 1.0)
            };
            if song[c.pos] as usize == k {
                teach
            } else {
                0.0
            }
        } else if c.folded() == Some(k) {
            0.0
        } else {
            0.4
        };
        (here.max(echo), here)
    }

    pub(crate) fn draw_seat(&mut self, s: usize) {
        let xf = self.xf(s);
        let lay = self.lay(s);
        let band = scene::BANDS[s];
        let mut o = std::mem::take(&mut self.outline);
        let b = &self.birds[s];
        let mut pose = b.pose;
        pose.band = band;
        bird::draw(&mut self.table, &xf, &pose, &mut o);
        let playing = self.d.game.playing() || matches!(self.d.game.stage(), Stage::Ready);
        let turn = playing && self.d.contest.turn == s && self.d.contest.end.is_none();
        let folded = if turn { self.d.contest.folded() } else { None };
        let bob = if self.still {
            0.0
        } else {
            (self.t as f32 * std::f32::consts::TAU * 1.4).sin()
        };
        for k in 0..CALLS {
            let press = if b.sang.0 == k {
                (1.0 - (self.t - b.sang.1) as f32 / 0.3).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let btn = scene::Button {
                k,
                mode: self.mode,
                tone: 0.5 + 0.5 * b.cards,
                stand: b.cards,
                fold: if folded == Some(k) { 1.0 } else { 0.0 },
                press,
                hint: self.hint(s, k, turn).0 * (1.0 - press),
                ring: self.hint(s, k, turn).1 * (1.0 - press),
                bob,
                band,
            };
            scene::button(&mut self.table, &xf, &lay, &btn, &mut o);
        }
        let list: [Sewn; SEWN] = std::array::from_fn(|i| {
            b.pieces[i].unwrap_or(Sewn {
                k: 0,
                mode: Mode::Recital,
                wrong: false,
                seq: u32::MAX / 2,
            })
        });
        let lane = Lane {
            pieces: &list,
            at: b.at,
            color: band,
            read: self.reading(s),
            jolt: self.jolt(),
        };
        roll::roll(&mut self.table, &xf, &lay, &lane, &mut o);
        if turn && self.d.game.playing() {
            let left = self.d.contest.patience_left() as f32;
            scene::patience(&mut self.table, &xf, &lay, left, band);
        }
        self.marks(s, &xf, &lay, &mut o);
        self.outline = o;
    }

    /// The other bird copying seat `s`'s song: where on `s`'s roll, and how far (None: no one is).
    pub(crate) fn reading(&self, s: usize) -> Option<Read> {
        let c = &self.d.contest;
        let copier = 1 - s;
        let copying = match c.end {
            None => matches!(self.d.game.stage(), Stage::Playing { .. } | Stage::Ready),
            Some(crate::song::End::Wrong(w)) => w == copier,
            _ => false,
        };
        let len = c.len();
        // (the winner singing the song back: his roll runs on with it)
        if c.end.is_some() && self.birds[s].encore.2 > 0 {
            return None;
        }
        if c.turn != copier || !copying || c.pos >= len || (self.birds[s].seq as usize) < len {
            return None;
        }
        Some(Read {
            from: self.birds[s].seq - len as u32,
            pos: c.pos,
            len,
            show: self.d.alone() || len <= 3,
            color: scene::BANDS[copier],
        })
    }

    /// A tear's tug on the roll: both halves jerk along and pull apart, settling in half a second.
    pub(crate) fn jolt(&self) -> [f32; 2] {
        match self.torn {
            Some((_, t0)) if !self.still => {
                let a = (self.t - t0) as f32;
                if !(0.0..0.8).contains(&a) {
                    return [0.0, 0.0];
                }
                [
                    7.0 * (a * 52.0).sin() * (-a / 0.12).exp(),
                    6.0 * (-a / 0.2).exp(),
                ]
            }
            _ => [0.0, 0.0],
        }
    }

    /// The tear across both halves of the roll, while the round it lost stands.
    pub(crate) fn draw_tear(&mut self) {
        let Some((s, t0)) = self.torn else {
            return;
        };
        let open = if self.still {
            1.0
        } else {
            ((self.t - t0) as f32 / 0.18).clamp(0.05, 1.0)
        };
        let (xf, lay) = (self.xf(s), self.lay(s));
        let mut o = std::mem::take(&mut self.outline);
        roll::tear(
            &mut self.table,
            &xf,
            &lay,
            open,
            330.0 + (t0 as f32).fract() * 50.0,
            &mut o,
        );
        self.outline = o;
    }

    /// The paper, the forest and both floors: everything that stays put.
    pub(crate) fn lay_back(&mut self) {
        let size = [self.size[0] as f32, self.size[1] as f32];
        let mut o = std::mem::take(&mut self.outline);
        self.back.clear();
        scene::sheet(&mut self.back, size);
        for s in 0..2 {
            let (xf, lay) = (self.xf(s), self.lay(s));
            scene::far(&mut self.back, &xf, &lay, 400.0 + 9.0 * s as f32, &mut o);
        }
        scene::trunks(&mut self.back, size, &mut o);
        for s in 0..2 {
            let (xf, lay) = (self.xf(s), self.lay(s));
            scene::ground(&mut self.back, &xf, &lay, 200.0 + 50.0 * s as f32, &mut o);
            scene::ribbon(
                &mut self.back,
                &xf,
                &lay,
                scene::BANDS[s],
                500.0 + 9.0 * s as f32,
            );
        }
        self.outline = o;
        self.back_for = Some(self.size);
    }

    /// The score as feathers beside each bird, and the count-in's discs punched out one a beat.
    fn marks(&mut self, s: usize, xf: &Xf, lay: &Lay, o: &mut Vec<[f32; 2]>) {
        let first = self.d.game.rules().first_to.clamp(1, 3) as usize;
        let b = &self.birds[s];
        let score = b.scored.0 as usize;
        let since = (self.t - b.scored.1) as f32;
        let big = self.champion() == Some(s) && !self.still;
        let t = &mut self.table;
        for i in 0..first.min(3) {
            let won = i < score;
            let fresh = won && i + 1 == score && since < 0.6;
            let pop = if fresh && !self.still {
                1.0 - since / 0.6
            } else {
                0.0
            };
            let bob = if big && won {
                4.0 * (self.t as f32 * 5.2 - i as f32 * 0.9).sin().max(0.0)
            } else {
                0.0
            };
            let m = scene::Mark {
                fill: if won { 1.0 } else { 0.0 },
                pop,
                bob,
            };
            scene::mark(t, xf, lay.mark(i), scene::BANDS[s], m, o);
        }
        if let Stage::Countdown { left } = self.d.game.stage() {
            let n = left.ceil().clamp(0.0, 3.0) as usize;
            let y = lay.deep - scene::BAND * 0.5;
            for i in 0..3 {
                let c = [lay.arm_x() + 70.0 + 30.0 * i as f32, y];
                if i < n {
                    scene::disc_at(t, xf, c, 9.0, 310.0 + i as f32, o);
                } else {
                    scene::hole_at(t, xf, c, 9.0, o);
                }
            }
        }
    }
}
