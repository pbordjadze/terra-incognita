//! Where everything lies on the page, in points: the bay at the top (Floreana's profile, the water of Post
//! Office Bay before it and its beach, the barrel on its post on the beach, the ships at anchor and one in
//! the offing), the log's hand-ruled columns (the month, the day, where the card was, what the day saw),
//! its rows, the last of them today's (or the day a friend's card reached), tall enough to hold the card
//! tucked into the page at that day, and the stamps lying loose at the foot beside their pad.

use crate::carve::TEX;
use crate::designs::{Kind, IN_BOX};
use crate::log::ROWS;

#[derive(Clone, Debug)]
pub struct Layout {
    pub size: [f32; 2],
    pub ppp: f32,
    /// how big the stamps are pressed (1: their own size), and how big they lie at the foot
    pub fit: f32,
    pub tray_fit: f32,
    pub col: [f32; 2],
    pub island: [f32; 2],
    pub bay: [f32; 2],
    pub barrel: [f32; 2],
    /// where ships lie at anchor in the bay, and where one is seen in the offing, under way
    pub anchors: [[f32; 2]; 2],
    pub offing: [f32; 2],
    /// where the barrel's cards are shown, leaning at its foot
    pub minis: [f32; 2],
    pub log_top: f32,
    pub log_bottom: f32,
    /// a day's row
    pub row_h: f32,
    /// the columns' rules (x): before the month, between month and day, after the day, after the place
    pub rules: [f32; 4],
    /// the month's and the day's middles, the place column's middle, where the remarks start and end
    pub month_x: f32,
    pub day_x: f32,
    pub place_x: f32,
    pub remarks: [f32; 2],
    pub card: [f32; 2],
    pub card_half: [f32; 2],
    pub card_turn: f32,
    pub tray: [f32; 4],
    pub slots: [[f32; 2]; IN_BOX],
    /// how each block lies turned, set down by hand
    pub slot_turn: [f32; IN_BOX],
    pub pad: [f32; 3],
}

/// Where the stamps lie at the foot of the page: the strip they take, each one's place and turn, the pad.
struct Foot {
    tray: [f32; 4],
    slots: [[f32; 2]; IN_BOX],
    slot_turn: [f32; IN_BOX],
    pad: [f32; 3],
}

/// The blocks (their sizes as they lie) in a row across the page's middle `w / 2`, ending at `bottom`.
fn foot(blocks: &[[f32; 2]], tray_fit: f32, w: f32, bottom: f32) -> Foot {
    let gap = 5.0 * tray_fit;
    let pad_r = 15.0 * tray_fit;
    let inner_w: f32 = blocks.iter().map(|b| b[0]).sum::<f32>()
        + gap * (IN_BOX as f32 - 1.0)
        + gap * 2.0
        + pad_r * 2.4;
    let tray_h = blocks.iter().map(|b| b[1]).fold(0.0, f32::max) + 12.0 * tray_fit;
    let tray_w = inner_w + 12.0 * tray_fit;
    let tray_y = bottom - tray_h;
    let tray = [w * 0.5 - tray_w * 0.5, tray_y, tray_w, tray_h];
    let mut slots = [[0.0; 2]; IN_BOX];
    let mut slot_turn = [0.0; IN_BOX];
    let mut x = tray[0] + 6.0 * tray_fit + gap * 0.5;
    let mut r = crate::noise::Rng::new(0x51075);
    for (i, b) in blocks.iter().enumerate().take(IN_BOX) {
        // (left loose on the page, not quite in a row)
        slots[i] = [
            x + b[0] * 0.5,
            tray_y + tray_h * 0.5 + r.signed() * 3.5 * tray_fit,
        ];
        slot_turn[i] = r.signed() * 0.07;
        x += b[0] + gap;
    }
    let pad = [x + gap * 0.5 + pad_r * 1.2, tray_y + tray_h * 0.5, pad_r];
    Foot {
        tray,
        slots,
        slot_turn,
        pad,
    }
}

/// A stamp's face on the page, in points, at fit 1 (its block, with the wood round it).
pub fn block_pt(w: usize, h: usize) -> [f32; 2] {
    [w as f32 / TEX, h as f32 / TEX]
}

impl Layout {
    /// `sizes`: each block's texels, in the order of `KINDS`.
    pub fn new(size: [f32; 2], ppp: f32, sizes: &[(usize, usize)]) -> Layout {
        let [w, h] = size;
        let col_w = w.min(h * 0.6).min(760.0);
        let x0 = (w - col_w) * 0.5;
        let s = col_w / 393.0;
        // the box must hold its seven blocks and the pad across the column
        let natural: f32 = sizes
            .iter()
            .take(IN_BOX)
            .map(|&(bw, _)| bw as f32 / TEX)
            .sum::<f32>()
            + 6.0 * (IN_BOX as f32 + 1.0)
            + 40.0
            + 14.0;
        let fit = s.clamp(0.7, 1.6).min(col_w * 0.97 / natural);
        let tray_fit = fit * 0.78;
        let v = |f: f32| h * f;
        let bp = |k: Kind, f: f32| {
            let (bw, bh) = sizes[k as usize];
            let b = block_pt(bw, bh);
            [b[0] * f, b[1] * f]
        };
        // the bay: the island on the horizon, the water before it, the beach coming round on the right
        let isl = bp(Kind::Island, fit);
        let island = [w * 0.5, v(0.055) + isl[1] * 0.5];
        let horizon = island[1] + isl[1] * 0.5 - 2.0 * fit;
        let bw = bp(Kind::Bay, fit);
        let bay = [island[0], horizon + bw[1] * 0.5 - 1.5 * fit];
        let bay_foot = bay[1] + bw[1] * 0.5;
        let bar = bp(Kind::Barrel, fit);
        let barrel = [bay[0] + bw[0] * 0.33, bay_foot - bar[1] * 0.5 - 1.0 * fit];
        let bark = bp(Kind::Bark, fit);
        let anchors = [
            [bay[0] - bw[0] * 0.05, horizon + bw[1] * 0.42],
            [bay[0] + bw[0] * 0.14, horizon + bw[1] * 0.36],
        ];
        let offing = [bay[0] - bw[0] * 0.34, horizon + bark[1] * 0.16];
        let minis = [barrel[0] + bar[0] * 0.95, barrel[1] + bar[1] * 0.3];
        // the blocks lying in a row at the foot, the pad at its end
        let blocks: Vec<[f32; 2]> = (0..IN_BOX)
            .map(|i| bp(crate::designs::KINDS[i], tray_fit))
            .collect();
        let Foot {
            tray,
            slots,
            slot_turn,
            pad,
        } = foot(&blocks, tray_fit, w, v(0.935));
        let tray_y = tray[1];
        // the log's columns, ruled by hand
        let rules = [x0 + 6.0 * s, x0 + 26.0 * s, x0 + 50.0 * s, x0 + 92.0 * s];
        let remarks = [rules[3] + 8.0 * s, x0 + col_w - 8.0 * s];
        let log_top = bay_foot + 12.0 * fit;
        let log_bottom = tray_y - 10.0 * fit;
        let card_half = [
            ((remarks[1] - remarks[0]) * 0.47).min(170.0 * fit),
            ((remarks[1] - remarks[0]) * 0.47 * 0.6).min(105.0 * fit),
        ];
        // eight rows: seven a day's height, the last that and the card under its line
        let row_h = ((log_bottom - log_top - 2.0 * card_half[1] - 12.0) / ROWS as f32).max(24.0);
        let mut l = Layout {
            size,
            ppp,
            fit,
            tray_fit,
            col: [x0, col_w],
            island,
            bay,
            barrel,
            anchors,
            offing,
            minis,
            log_top,
            log_bottom,
            row_h,
            rules,
            month_x: (rules[0] + rules[1]) * 0.5,
            day_x: (rules[1] + rules[2]) * 0.5,
            place_x: (rules[2] + rules[3]) * 0.5,
            remarks,
            card: [0.0; 2],
            card_half,
            card_turn: -0.028,
            tray,
            slots,
            slot_turn,
            pad,
        };
        l.place_card(ROWS);
        l
    }

    /// The rows' top lines for a log of `n` days (n + 1 of them: the last row is the tall one, the card's).
    pub fn tops(&self, n: usize) -> Vec<f32> {
        let n = n.clamp(1, ROWS);
        let mut t: Vec<f32> = (0..n)
            .map(|r| self.log_top + self.row_h * r as f32)
            .collect();
        t.push(self.log_top + self.row_h * n as f32 + 2.0 * self.card_half[1] + 12.0);
        t
    }

    /// The card tucked into the last row of a log of `n` days, under that day's line.
    pub fn place_card(&mut self, n: usize) {
        let n = n.clamp(1, ROWS);
        let top = self.log_top + self.row_h * (n - 1) as f32;
        self.card = [
            (self.remarks[0] + self.remarks[1]) * 0.5 + 2.0,
            top + self.row_h + self.card_half[1] + 4.0,
        ];
    }

    /// The card's size in pixels.
    pub fn card_px(&self) -> [usize; 2] {
        [
            (self.card_half[0] * 2.0 * self.ppp).ceil() as usize + 2,
            (self.card_half[1] * 2.0 * self.ppp).ceil() as usize + 2,
        ]
    }

    /// A point on the page into the card's own (0..1 across and down), if it is on the card.
    pub fn on_card(&self, p: [f32; 2]) -> Option<[f32; 2]> {
        let (c, s) = (self.card_turn.cos(), self.card_turn.sin());
        let d = [p[0] - self.card[0], p[1] - self.card[1]];
        let l = [c * d[0] + s * d[1], -s * d[0] + c * d[1]];
        let q = [
            l[0] / (2.0 * self.card_half[0]) + 0.5,
            l[1] / (2.0 * self.card_half[1]) + 0.5,
        ];
        (q[0] >= 0.0 && q[1] >= 0.0 && q[0] <= 1.0 && q[1] <= 1.0).then_some(q)
    }

    /// The card's (0..1) point on the page.
    pub fn card_point(&self, q: [f32; 2]) -> [f32; 2] {
        let l = [
            (q[0] - 0.5) * 2.0 * self.card_half[0],
            (q[1] - 0.5) * 2.0 * self.card_half[1],
        ];
        let (c, s) = (self.card_turn.cos(), self.card_turn.sin());
        [
            self.card[0] + c * l[0] - s * l[1],
            self.card[1] + s * l[0] + c * l[1],
        ]
    }

    /// A day's line in row `r` (its stamps' middle).
    pub fn row_y(&self, r: usize) -> f32 {
        self.log_top + self.row_h * (r as f32 + 0.5)
    }
}
