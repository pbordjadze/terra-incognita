//! What the keeper presses on the page and the card, and the picture's uniform: the bay at the top, the log's
//! rows, the card, the box and the blocks, the cards waiting in the barrel.

use crate::designs::{Kind, IN_BOX, KINDS};
use crate::keeper::{Job, On, DOWN, HELD, UP};
use crate::layout::block_pt;
use crate::log::{self, Row};
use crate::noise::{hash3, Rng};
use crate::pen::{self, Work};
use crate::render::{BlockDraw, Uniform, MINIS, WET};
use crate::{Barrel, HAND, HOME, INK};

/// How long a posted card takes to fly into the barrel, and a fresh one to come (s).
pub const FLY: f64 = 0.8;
pub const FRESH: f64 = 0.35;

impl Barrel {
    #[allow(clippy::too_many_arguments)] // (one press's every particular, named where it is laid)
    fn job(
        &self,
        on: On,
        kind: Kind,
        at: [f32; 2],
        weight: f32,
        age: f32,
        seed: u64,
        shown: bool,
    ) -> Job {
        let shown = shown && !self.still;
        let steady = !self.rules[HAND];
        let (tilt, turn, slip) = crate::press::hand(seed, weight, steady);
        let w = if steady { 0.6 } else { weight };
        Job {
            on,
            kind,
            at,
            turn,
            weight: w,
            tilt,
            slip: [slip[0] / 3.0, slip[1] / 3.0],
            age,
            load: if self.rules[INK] {
                0.85 + 0.1 * Rng::new(seed).unit()
            } else {
                0.0
            },
            seed,
            shown,
            pause: 0.0,
        }
    }

    /// The log's rows now: the friend's card's, or the barrel's own.
    pub(crate) fn rows(&self) -> Vec<Row> {
        match &self.gift {
            Some(g) => log::card_rows(&g.journey, self.now),
            None => log::barrel_rows(self.now),
        }
    }

    /// Lays the whole page again (and, with a friend's card, the card): the bay, the ruling and the dates
    /// at once, then the keeper presses the rows. While a card is being found, the bay is pressed at once
    /// and the rows wait for the card to settle.
    pub(crate) fn lay(&mut self, shown: bool, with_card: bool) {
        self.keeper.clear(On::Page);
        let rows = self.rows();
        let n = rows.len().clamp(1, log::ROWS);
        self.layout.place_card(n);
        self.sync_card();
        let finding = self.find.is_some();
        self.lay_bay(shown && !finding);
        self.rule_page(&rows);
        if with_card {
            self.lay_card(shown && !finding);
        }
        let lay = self.layout.clone();
        let today = log::day_of(self.now);
        for (r, row) in rows.iter().enumerate().take(log::ROWS) {
            let y = lay.row_y(r);
            let age = ((today - row.day) as f32 / 40.0).clamp(0.0, 1.0) * 0.55 + 0.06;
            let seed = |k: u32| hash3(row.day as i32, k as i32, 0x10C) as u64;
            if row.place != Kind::Hand {
                self.keeper.add(self.job(
                    On::Page,
                    row.place,
                    [lay.place_x, y],
                    0.55,
                    age,
                    seed(99),
                    shown,
                ));
            }
            let mut x = lay.remarks[0];
            for (k, &kind) in row.remarks.iter().enumerate() {
                let b = self.size_of(kind);
                if x + b[0] > lay.remarks[1] {
                    break;
                }
                let mut r = Rng::new(seed(k as u32));
                let at = [x + b[0] * 0.5, y + r.signed() * lay.row_h * 0.05];
                if kind == Kind::Hand {
                    // handed over: the keeper stops a moment, then presses the hand hard, beside the date
                    let mut j = self.job(On::Page, kind, at, 0.92, 0.05, seed(77), shown);
                    j.pause = 0.9;
                    j.turn = -0.04;
                    self.keeper.add(j);
                    break;
                }
                self.keeper.add(self.job(
                    On::Page,
                    kind,
                    at,
                    r.range(0.3, 0.85),
                    age,
                    seed(k as u32 + 7),
                    shown,
                ));
                x += b[0] - 4.0 * lay.fit + r.unit() * 6.0;
            }
        }
        self.shown_rows = rows;
    }

    /// The bay at the top: the water and its beach, Floreana on the horizon, the barrel on its post, a ship
    /// at anchor if one lies there; with a friend's card at sea or home, the ship that took it, in the offing.
    fn lay_bay(&mut self, shown: bool) {
        let lay = self.layout.clone();
        let s = log::day_of(self.now) as u64;
        for (kind, at, w, k) in [
            (Kind::Bay, lay.bay, 0.38, 0xBA4),
            (Kind::Island, lay.island, 0.62, 0x15),
            (Kind::Barrel, lay.barrel, 0.6, 0xBA),
        ] {
            self.keeper
                .add(self.job(On::Page, kind, at, w, 0.2, s ^ k, shown));
        }
        let ship = log::at_anchor(self.now);
        if let Some(c) = ship {
            let at = lay.anchors[usize::from(c.homeward)];
            self.keeper.add(self.job(
                On::Page,
                Kind::Bark,
                at,
                0.55,
                0.04,
                c.day as u64 ^ 0x5A1,
                shown,
            ));
        }
        if self.carried() {
            self.keeper
                .add(self.job(On::Page, Kind::Bark, lay.offing, 0.4, 0.1, s ^ 0x0FF, shown));
        }
        self.sound.ship(ship.is_some());
    }

    /// Whether a friend's card has gone from the barrel (aboard, or home).
    pub(crate) fn carried(&self) -> bool {
        self.gift
            .as_ref()
            .is_some_and(|g| !matches!(g.journey.at(self.now), log::Where::Waiting { .. }))
    }

    /// The log's ruling, by hand in iron-gall ink, and each row's date in its columns: the pen's work,
    /// queued to be done a few strokes a frame, top to bottom.
    fn rule_page(&mut self, rows: &[Row]) {
        let l = self.layout.clone();
        let tops = l.tops(rows.len());
        let x0 = l.rules[0];
        let x1 = l.remarks[1] + 2.0;
        let mut seed = 0x9E11_u64;
        let mut next = || {
            seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
            seed
        };
        let mut work: Vec<Work> = Vec::with_capacity(48);
        let line = |a: [f32; 2], b: [f32; 2], ink: f32, seed: u64| Work::Rule { a, b, ink, seed };
        // the head of the page, doubled, and the columns' rules down it
        work.push(line(
            [x0, l.log_top - 2.2],
            [x1, l.log_top - 2.2],
            0.72,
            next(),
        ));
        let mut lines: Vec<f32> = tops.clone();
        let mut y = *tops.last().unwrap_or(&l.log_top) + l.row_h;
        while y < l.log_bottom + 0.5 {
            lines.push(y);
            y += l.row_h;
        }
        let bottom = *lines.last().unwrap_or(&l.log_bottom);
        for (k, &x) in l.rules.iter().enumerate() {
            work.push(line([x, l.log_top - 4.0], [x, bottom], 0.7, next()));
            if k == 2 {
                work.push(line(
                    [x + 2.2, l.log_top - 4.0],
                    [x + 2.2, bottom],
                    0.66,
                    next(),
                ));
            }
        }
        // a line under each day (doubled where days were passed over), the dates: the month when it
        // changes, the day every row; blank days ruled on to the foot
        let size = (l.row_h * 0.30).clamp(8.0, 15.0);
        let mut month = 0;
        for (i, &y) in lines.iter().enumerate() {
            work.push(line([x0, y], [x1, y], 0.62, next()));
            let Some(row) = rows.get(i) else {
                continue;
            };
            if row.gap {
                // days passed over: the break ruled double, wide, and struck through with the pen's wave
                work.push(line([x0, y - 6.5], [x1, y - 6.5], 0.62, next()));
                work.push(Work::Wave {
                    a: [l.rules[0] + 3.0, y - 3.25],
                    b: [x1 - 6.0, y - 3.25],
                    seed: next(),
                });
            }
            let (_, m, d) = pen::civil(row.day);
            let ry = l.row_y(i);
            if m != month {
                let at = [l.month_x, ry];
                work.push(Work::Write {
                    n: m,
                    at,
                    size: size * 0.85,
                    seed: next(),
                });
                month = m;
            }
            let at = [l.day_x, ry];
            work.push(Work::Write {
                n: d,
                at,
                size,
                seed: next(),
            });
        }
        self.pen_work.clear();
        self.pen_work.extend(work);
    }

    /// A few of the pen's strokes, each frame.
    pub(crate) fn pen_on(&mut self) {
        for _ in 0..3 {
            let Some(w) = self.pen_work.pop_front() else {
                return;
            };
            w.on(&mut self.keeper.page);
        }
    }

    /// Lays the card again from its impressions.
    pub(crate) fn lay_card(&mut self, shown: bool) {
        self.keeper.clear(On::Card);
        let left = self.gift.as_ref().map_or(0.0, |g| g.left);
        for (i, m) in self.card.imps.clone().iter().enumerate() {
            let seed = hash3((left / 60.0) as i32, i as i32, 0xCA2D) as u64;
            self.keeper.add(self.card_job(m, seed, shown));
        }
    }

    pub(crate) fn card_job(&self, m: &crate::card::Imp, seed: u64, shown: bool) -> Job {
        let mut j = self.job(On::Card, m.kind, m.at, m.weight, 0.0, seed, shown);
        j.turn = m.turn;
        j.slip = m.slip;
        j.load = if self.rules[INK] { m.load } else { 0.0 };
        if !self.rules[HAND] {
            j.weight = 0.6;
            j.tilt = [0.0, 0.0];
            j.slip = [0.0, 0.0];
            j.turn = 0.0;
        }
        j
    }

    /// A block's face on the page, in points, as pressed.
    pub(crate) fn size_of(&self, k: Kind) -> [f32; 2] {
        let (w, h) = self.sizes[k as usize];
        let b = block_pt(w, h);
        [b[0] * self.layout.fit, b[1] * self.layout.fit]
    }

    fn draw_of(
        &self,
        k: Kind,
        center: [f32; 2],
        turn: f32,
        lift: f32,
        face: bool,
        alpha: f32,
    ) -> BlockDraw {
        let at = self.atlas_at[k as usize];
        let [aw, ah] = self.atlas_size;
        let half = self.size_of(k).map(|v| v * 0.5);
        let b = &self.keeper.blocks;
        let stuff = b.get(k as usize).map_or(0.0, |b| b.stuff as u8 as f32);
        BlockDraw {
            center,
            half,
            uv: [
                at[0] as f32 / aw as f32,
                at[1] as f32 / ah as f32,
                (at[0] + at[2]) as f32 / aw as f32,
                (at[1] + at[3]) as f32 / ah as f32,
            ],
            turn,
            lift,
            face,
            alpha,
            stuff,
        }
    }

    /// The card's place now: lying in the log, found, flying into the barrel, or coming fresh.
    fn card_now(&self) -> ([f32; 2], [f32; 2], f32, f32, f32) {
        let l = &self.layout;
        if let Some(f) = &self.find {
            return self.found_pose(f);
        }
        if let Some(t0) = self.posting {
            let k = ((self.t - t0) / FLY).clamp(0.0, 1.0) as f32;
            let e = k * k * (3.0 - 2.0 * k);
            let to = l.barrel;
            let c = [
                l.card[0] + (to[0] - l.card[0]) * e,
                l.card[1] + (to[1] - l.card[1]) * e - 60.0 * (e * (1.0 - e)) * 4.0,
            ];
            let s = 1.0 - e * 0.95;
            let half = [l.card_half[0] * s, l.card_half[1] * s];
            return (
                c,
                half,
                l.card_turn + 0.5 * e,
                (1.0 - (k - 0.85).max(0.0) / 0.15).max(0.0),
                0.6 * (e * (1.0 - e)) * 4.0,
            );
        }
        let shown = self
            .fresh
            .map_or(1.0, |t0| ((self.t - t0) / FRESH).clamp(0.0, 1.0) as f32);
        let c = [l.card[0] + (1.0 - shown) * 30.0, l.card[1]];
        (c, l.card_half, l.card_turn, shown, 0.0)
    }

    /// How many days the card on the page has been on its way: a friend's since it was left, one of the
    /// barrel's own a while (its own, from which it is), the reader's fresh one none.
    pub(crate) fn card_days(&self) -> f32 {
        if self.own_shown {
            let h = hash3(self.own_next as i32, 0, 0xA6E) % 140;
            return 4.0 + h as f32;
        }
        self.gift.as_ref().map_or(0.0, |g| {
            ((self.now - g.left) / log::DAY).clamp(0.0, 4000.0) as f32
        })
    }

    /// How far the stamp box has dropped out of sight (points).
    fn tray_drop(&self) -> f32 {
        (1.0 - self.tray_in) * (self.layout.size[1] - self.layout.tray[1] + 10.0)
    }

    pub(crate) fn uniform(&self, width: u32, height: u32) -> Uniform {
        let l = &self.layout;
        let mut u = Uniform {
            screen: [width as f32, height as f32, l.ppp, self.t as f32],
            ..Default::default()
        };
        let (cc, half, turn, shown, lift) = self.card_now();
        u.card = [cc[0], cc[1], half[0], half[1]];
        u.card2 = [turn, shown, lift, self.card_days()];
        let drop = self.tray_drop();
        u.tray = [l.tray[0], l.tray[1] + drop, l.tray[2], l.tray[3]];
        let wet_pad = if self.rules[INK] { 1.0 } else { 0.35 };
        u.pad = [l.pad[0], l.pad[1] + drop, l.pad[2], wet_pad];
        let pressing = self.pressing.as_ref();
        let mut n = 0;
        for (i, &k) in KINDS.iter().take(IN_BOX).enumerate() {
            let picked = self.picked == Some(i);
            let away = picked && pressing.is_some();
            let lift = if picked { 0.8 } else { 0.0 };
            let at = [l.slots[i][0], l.slots[i][1] + drop];
            let at = if picked { [at[0], at[1] - 3.0] } else { at };
            u.blocks[n] = self
                .draw_of(
                    k,
                    at,
                    l.slot_turn[i],
                    lift,
                    true,
                    if away { 0.0 } else { 1.0 },
                )
                .pack();
            // (in the box the blocks lie smaller than they print)
            let t = l.tray_fit / l.fit;
            u.blocks[n][2] *= t;
            u.blocks[n][3] *= t;
            n += 1;
        }
        if let (Some(p), Some(i)) = (pressing, self.picked) {
            u.blocks[n] = self
                .draw_of(KINDS[i], p.at, l.card_turn, 0.05, false, 1.0)
                .pack();
            n += 1;
        }
        for h in [self.keeper.lifting, self.keeper.hand]
            .into_iter()
            .flatten()
        {
            if n >= crate::render::BLOCKS {
                break;
            }
            let dt = self.t - h.start;
            let (lift, alpha) = if dt < DOWN {
                let k = (dt / DOWN) as f32;
                (1.0 - k, k.min(1.0))
            } else if dt < DOWN + HELD {
                (0.0, 1.0)
            } else {
                let k = ((dt - DOWN - HELD) / UP) as f32;
                (k, (1.0 - k).max(0.0))
            };
            let (at, turn) = match h.job.on {
                On::Page => (h.job.at, h.job.turn),
                On::Card => (l.card_point(h.job.at), l.card_turn + h.job.turn),
            };
            u.blocks[n] = self
                .draw_of(h.job.kind, at, turn, lift, false, alpha)
                .pack();
            n += 1;
        }
        for (i, w) in self.keeper.wet.iter().enumerate().take(WET) {
            u.wet[i] = w.0;
            u.wet_age[i / 4][i % 4] = if w.1.is_finite() {
                (self.t - w.1) as f32
            } else {
                -1.0
            };
        }
        let waiting = self.minis().min(MINIS);
        for k in 0..waiting {
            let f = k as f32;
            let at = [
                l.minis[0] + f * 4.5 - 6.0,
                l.minis[1] - f * 2.2 + (k % 2) as f32 * 1.5,
            ];
            let turn = 0.55 - 0.22 * f + if k % 2 == 1 { 0.18 } else { 0.0 };
            u.minis[k] = [at[0], at[1], turn, 1.0];
        }
        u
    }

    /// How many cards wait in the barrel: the barrel's own, left since the last ship that took them, and
    /// the reader's own posted since.
    pub(crate) fn minis(&self) -> usize {
        let days = log::since_taken(self.now, self.rules[HOME]);
        let own = ((days as f32 * 0.6).ceil() as usize).clamp(1, 4);
        (own + self.posted).min(MINIS)
    }
}
