//! Where everything lies on the page, in points: the bay at the top (Floreana's profile, the barrel on its
//! post, the ships at anchor), the log's ruled rows, the card lying on the page, and the stamp box at the
//! foot with its pad.

use crate::carve::TEX;
use crate::designs::{Kind, IN_BOX};

#[derive(Clone, Debug)]
pub struct Layout {
    pub size: [f32; 2],
    pub ppp: f32,
    /// how big the stamps are pressed (1: their own size)
    pub fit: f32,
    pub col: [f32; 2],
    pub island: [f32; 2],
    pub barrel: [f32; 2],
    /// where ships lie at anchor in the bay
    pub anchors: [[f32; 2]; 2],
    /// where the barrel's cards are shown, leaning at its foot
    pub minis: [f32; 2],
    pub log_top: f32,
    pub row_h: f32,
    /// the left-hand column's middle, the margin's rule, and where the remarks start and end
    pub place_x: f32,
    pub margin_x: f32,
    pub remarks: [f32; 2],
    pub card: [f32; 2],
    pub card_half: [f32; 2],
    pub card_turn: f32,
    pub tray: [f32; 4],
    pub slots: [[f32; 2]; IN_BOX],
    pub pad: [f32; 3],
}

/// A stamp's face on the page, in points, at fit 1 (its block, with the wood round it).
pub fn block_pt(w: usize, h: usize) -> [f32; 2] {
    [w as f32 / TEX, h as f32 / TEX]
}

impl Layout {
    /// `sizes`: each block's texels, in the order of `KINDS`.
    pub fn new(size: [f32; 2], ppp: f32, sizes: &[(usize, usize)]) -> Layout {
        let [w, h] = size;
        let col_w = w.min(h * 0.56).min(560.0);
        let x0 = (w - col_w) * 0.5;
        let s = col_w / 393.0;
        // the box must hold its seven blocks and the pad across the column
        let natural: f32 = sizes
            .iter()
            .take(IN_BOX)
            .map(|&(bw, _)| bw as f32 / TEX)
            .sum::<f32>()
            + 6.0 * (IN_BOX as f32 + 1.0)
            + 34.0
            + 14.0;
        let fit = s.clamp(0.7, 1.3).min(col_w * 0.97 / natural);
        let v = |f: f32| h * f;
        let bp = |k: Kind| {
            let (bw, bh) = sizes[k as usize];
            let b = block_pt(bw, bh);
            [b[0] * fit, b[1] * fit]
        };
        let isl = bp(Kind::Island);
        let island = [w * 0.5, v(0.07) + isl[1] * 0.5];
        let shore = island[1] + isl[1] * 0.5;
        let bar = bp(Kind::Barrel);
        let barrel = [island[0] + isl[0] * 0.18, shore + bar[1] * 0.38];
        let bark = bp(Kind::Bark);
        let anchors = [
            [island[0] - isl[0] * 0.30, shore + bark[1] * 0.38],
            [island[0] - isl[0] * 0.04, shore + bark[1] * 0.50],
        ];
        let minis = [barrel[0] + bar[0] * 0.82, barrel[1] + bar[1] * 0.22];
        let log_top = barrel[1] + bar[1] * 0.5 + 16.0 * fit;
        let card_top_room = v(0.615);
        let row_h = (card_top_room - log_top) / crate::log::ROWS as f32;
        let place_x = x0 + 32.0 * s;
        let margin_x = x0 + 62.0 * s;
        let remarks = [x0 + 74.0 * s, x0 + col_w - 10.0 * s];
        // the box: the blocks in a row, the pad at its end
        let gap = 6.0 * fit;
        let pad_r = 17.0 * fit;
        let blocks: Vec<[f32; 2]> = (0..IN_BOX).map(|i| bp(crate::designs::KINDS[i])).collect();
        let inner_w: f32 = blocks.iter().map(|b| b[0]).sum::<f32>()
            + gap * (IN_BOX as f32 - 1.0)
            + gap * 2.0
            + pad_r * 2.0;
        let tray_h = blocks.iter().map(|b| b[1]).fold(0.0, f32::max) + 14.0 * fit;
        let tray_w = inner_w + 14.0 * fit;
        let tray_y = v(0.93) - tray_h;
        let tray = [w * 0.5 - tray_w * 0.5, tray_y, tray_w, tray_h];
        let mut slots = [[0.0; 2]; IN_BOX];
        let mut x = tray[0] + 7.0 * fit + gap * 0.5;
        for (i, b) in blocks.iter().enumerate() {
            slots[i] = [x + b[0] * 0.5, tray_y + tray_h * 0.5];
            x += b[0] + gap;
        }
        let pad = [x + gap * 0.5 + pad_r, tray_y + tray_h * 0.5, pad_r];
        let card_mid = (v(0.615) + tray_y) * 0.5;
        let card_half = [
            (150.0 * fit).min(col_w * 0.44),
            ((tray_y - v(0.615)) * 0.5 - 8.0).clamp(40.0, 92.0 * fit),
        ];
        Layout {
            size,
            ppp,
            fit,
            col: [x0, col_w],
            island,
            barrel,
            anchors,
            minis,
            log_top,
            row_h,
            place_x,
            margin_x,
            remarks,
            card: [w * 0.5 + 4.0 * s, card_mid + 2.0],
            card_half,
            card_turn: -0.032,
            tray,
            slots,
            pad,
        }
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

    /// The row's middle line.
    pub fn row_y(&self, r: usize) -> f32 {
        self.log_top + self.row_h * (r as f32 + 0.5)
    }
}
