//! The count as it is laid on the stand: what is left of each territory marked with a square of its
//! owner's paper, then, once the stones have gone home, the squares gathered into two blocks across the
//! middle of the cleared board, White's begun with his komi coins brought in from his side; at the end
//! the winner's block lifted into the lamplight with the winner's seal pressed large on the wood beyond
//! it, where both players see it.

use crate::count::Source;
use crate::cut::{Ink, Look, Stand};
use crate::scene::{lerp, Shot, SHELL, SLATE};

impl Shot<'_> {
    /// The most counters either side's block holds, which sets both blocks' shape (laid alike, so
    /// their lengths compare).
    fn most(&self) -> usize {
        let n = self.table.tally_n();
        n[0].max(n[1])
    }

    /// The seat that won, once the count is done (None for a jigo or before the end).
    fn winner(&self) -> Option<usize> {
        self.table
            .result()
            .and_then(|c| c.winner())
            .map(|w| w.index())
    }

    /// A square of a side's paper: a point of territory at the count, or a counter of its block.
    pub(crate) fn square(
        &self,
        s: &mut Stand,
        at: [f32; 2],
        r: f32,
        seat: usize,
        seed: f32,
        lift: f32,
    ) {
        let tone = if seat == 0 { SLATE } else { SHELL };
        let sq = [
            [at[0] - r, at[1] - r],
            [at[0] + r, at[1] - r],
            [at[0] + r, at[1] + r],
            [at[0] - r, at[1] + r],
        ];
        if seat == 1 {
            // a white square's pen outline, as a white stone's
            let o = r + 0.6 * self.ppp;
            let out = [
                [at[0] - o, at[1] - o],
                [at[0] + o, at[1] - o],
                [at[0] + o, at[1] + o],
                [at[0] - o, at[1] + o],
            ];
            s.piece(&out, at, 0.0, Look::plain(0.12, seed), lift + self.ppp);
            s.flat(&sq, at, Look::plain(tone, seed), 1.0);
        } else {
            s.piece(&sq, at, 0.0, Look::plain(tone, seed), lift + self.ppp);
        }
    }

    /// One of White's komi coins (the seventh cut in half), turned to face White.
    fn coin(&self, s: &mut Stand, p: [f32; 2], r: f32, i: usize, lift: f32) {
        let look = Look::inked(0.86, Ink::Rings, 0.3, 60.0 + i as f32);
        if i == 6 {
            let angle = self.table.at.seats[1].angle as f32;
            let mut half = Vec::with_capacity(10);
            for j in 0..=8 {
                let a = std::f32::consts::PI * j as f32 / 8.0 + angle;
                half.push([p[0] + r * a.cos(), p[1] + r * a.sin()]);
            }
            s.piece(&half, p, 0.0, look, lift + 1.2 * self.ppp);
        } else {
            s.disc(p, [r, r], 0.0, look, lift + 1.2 * self.ppp);
        }
    }

    /// The tally: each counter taken up off its point (or out of its lid, or for White's komi, in from his
    /// side of the table) and laid in its side's block on the cleared board, the two blocks growing
    /// together. Once the count is done the winner's block stands lifted in a pool of lamplight.
    pub(crate) fn tally(&self, s: &mut Stand) {
        let t = self.table;
        let most = self.most();
        let (_, step) = t.at.block_shape(most);
        let k = self.ppp;
        let won = self.winner();
        if let Some(w) = won {
            self.block_light(s, w, t.tally_n()[w], most);
        }
        for (c, at) in t.tally() {
            if at <= 0.0 {
                continue;
            }
            let place = &t.at.seats[c.seat];
            let from = match c.from {
                Source::Point(p) => t.screen(p),
                Source::Lid(i) => t.in_lid(c.seat, i),
                Source::Komi(_) => place.shoulder,
            };
            let to = t.at.block(c.seat, c.slot, most);
            let e = at * at * (3.0 - 2.0 * at);
            let p = [
                from[0] + (to[0] - from[0]) * e,
                from[1] + (to[1] - from[1]) * e,
            ];
            let mut lift = (std::f64::consts::PI * at).sin() as f32 * 10.0 * k;
            if won == Some(c.seat) {
                lift += 7.0 * k;
            }
            if let Source::Komi(i) = c.from {
                let r = (step * 0.42) as f32 * k;
                self.coin(s, self.px(p), r, i, lift);
                continue;
            }
            let r0 = t.at.stone_r * 0.34;
            let r1 = step * 0.36;
            let r = (r0 + (r1 - r0) * e) as f32 * k;
            self.square(s, self.px(p), r, c.seat, 300.0 + c.slot as f32, lift);
        }
    }

    /// The lamp's pool on the winner's block: a soft wash over it and a brighter heart.
    fn block_light(&self, s: &mut Stand, seat: usize, n: usize, most: usize) {
        let at = &self.table.at;
        let (per_row, step) = at.block_shape(most);
        let n = n.max(1);
        let corners = [0, per_row.min(n) - 1, n - 1].map(|i| self.px(at.block(seat, i, most)));
        let lo = [0, 1].map(|j| corners.iter().map(|p| p[j]).fold(f32::MAX, f32::min));
        let hi = [0, 1].map(|j| corners.iter().map(|p| p[j]).fold(f32::MIN, f32::max));
        let c = lerp(lo, hi, 0.5);
        let k = self.ppp;
        let pad = step as f32 * k;
        let half = [
            (hi[0] - lo[0]) * 0.5 + pad * 1.3,
            (hi[1] - lo[1]) * 0.5 + pad * 1.1,
        ];
        let mut ring = Vec::with_capacity(40);
        crate::cut::ellipse(c, half, 36, 7.0 + seat as f32, &mut ring);
        s.flat(&ring, c, Look::inked(1.0, Ink::Wash, 0.0, 122.0), 1.0);
        ring.clear();
        crate::cut::ellipse(c, [half[0] * 0.8, half[1] * 0.7], 36, 9.0, &mut ring);
        s.flat(&ring, c, Look::plain(0.8, 123.0), 0.35);
    }

    /// At the count, once the prisoners are filled in: what is left of each territory, a square of its
    /// owner's paper on each point, until the tally takes it up.
    pub(crate) fn count_marks(&self, s: &mut Stand) {
        let t = self.table;
        let r = t.at.stone_r as f32 * self.ppp * 0.34;
        for (c, at) in t.tally() {
            if let Source::Point(p) = c.from {
                if at <= 0.0 && t.tally_begun() {
                    let q = self.px(t.screen(p));
                    self.square(s, q, r, c.seat, p as f32, 0.0);
                }
            }
        }
    }

    /// At the end, the winner's seal pressed large on the board beyond their block (or at its end, where
    /// the board is full), and the same seal beside the winner's bowl (a jigo presses both).
    pub(crate) fn seal(&self, s: &mut Stand) {
        let t = self.table;
        let Some(c) = t.result() else { return };
        let most = self.most();
        let (_, step) = t.at.block_shape(most);
        let k = self.ppp;
        for seat in 0..2 {
            let won = match c.winner() {
                Some(w) => w.index() == seat,
                None => true,
            };
            if !won {
                continue;
            }
            let n = t.tally_n()[seat];
            // large in the open wood beyond the block, or else in the place after its last counter
            match t.at.seal_spot(seat, n, most) {
                Some((at, r)) => self.stamp(s, self.px(at), r as f32 * k, seat),
                None => {
                    let end = self.px(t.at.block(seat, n, most));
                    self.stamp(s, end, (step * 0.62) as f32 * k, seat);
                }
            }
            let place = &t.at.seats[seat];
            let mid = lerp(self.px(place.lid), self.px(place.bowl), 0.5);
            self.stamp(s, mid, place.r as f32 * k * 0.5, seat);
        }
    }

    /// A seal: a square of dark paper, a lighter field inside, and a stone's circle cut in its middle. It
    /// is the same turned either way up, so it reads from both sides of the table.
    fn stamp(&self, s: &mut Stand, mid: [f32; 2], r: f32, seat: usize) {
        let k = self.ppp;
        let angle = self.table.at.seats[seat].angle as f32;
        let (sa, ca) = angle.sin_cos();
        let rot = |x: f32, y: f32| [mid[0] + x * ca - y * sa, mid[1] + x * sa + y * ca];
        let sq = [rot(-r, -r), rot(r, -r), rot(r, r), rot(-r, r)];
        s.piece(
            &sq,
            mid,
            angle,
            Look::inked(0.14, Ink::Hatch, 0.25, 95.0),
            2.0 * k,
        );
        let r2 = r * 0.7;
        let inner = [rot(-r2, -r2), rot(r2, -r2), rot(r2, r2), rot(-r2, r2)];
        s.flat(&inner, mid, Look::inked(0.8, Ink::None, 0.0, 96.0), 1.0);
        let tone = if seat == 0 { SLATE } else { 0.14 };
        s.disc(mid, [r * 0.42, r * 0.42], 0.0, Look::plain(tone, 97.0), 0.0);
        if seat == 1 {
            // White's seal holds a white stone: a shell circle inside its pen ring
            s.disc(
                mid,
                [r * 0.34, r * 0.34],
                0.0,
                Look::plain(SHELL, 98.0),
                0.0,
            );
        }
    }
}
