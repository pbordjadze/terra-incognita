//! Where everything lies: the box opened flat on the table, its 24 points in two rows of twelve with the
//! hinge (the bar) between the halves, the open middle where the dice are thrown, each side's borne-off
//! checkers and its dice at rest, the toy's cups. Laid out on an upright sheet (the screen's short side
//! across, white's seat at the bottom, black's at the top) and turned to the screen when it lies on its
//! side, as the kit's seats turn (`toy_kit::seats`). Every length here is in points.

use crate::game::{index, Variant, BAR, OFF};

#[derive(Clone, Copy, Debug)]
pub struct Table {
    /// the screen, points
    pub screen: [f64; 2],
    /// the upright sheet: across, tall
    pub sheet: [f64; 2],
    /// the screen lies on its side (the sheet turned a quarter)
    pub turned: bool,
    /// the box: left, top, right, bottom
    pub frame: [f64; 4],
    /// the rail's width
    pub rail: f64,
    /// a point's width, and a checker's radius
    pub cw: f64,
    pub r: f64,
    /// the bar's middle (across) and width
    pub bar_x: f64,
    pub bar_w: f64,
    /// a row's depth (a point's length)
    pub depth: f64,
    /// the open middle: top, bottom
    pub mid: [f64; 2],
}

/// Which row a point index lies in, and its column from the left (0 to 11).
pub fn place(i: usize) -> (bool, usize) {
    if i < 12 {
        (false, 11 - i)
    } else {
        (true, i - 12)
    }
}

impl Table {
    pub fn new(screen: [f64; 2]) -> Table {
        let (w, h) = (screen[0].max(1.0), screen[1].max(1.0));
        let turned = w > h;
        let sheet = if turned { [h, w] } else { [w, h] };
        let [sw, sh] = sheet;
        // clear of the status bar and the back and info buttons at the top, the home bar at the bottom
        let (top, bottom) = (sh * 0.064, sh * 0.045);
        let side = (sw * 0.02).max(6.0);
        let cw_across = (sw - 2.0 * side) / 13.4;
        let cw_tall = (sh - top - bottom) / 15.0;
        let cw = cw_across.min(cw_tall);
        let rail = cw * 0.3;
        let bar_w = cw * 0.8;
        let box_w = cw * 12.0 + bar_w + 2.0 * rail;
        let x0 = (sw - box_w) * 0.5;
        let box_h = (sh - top - bottom).min(cw * 22.0);
        let y0 = top + (sh - top - bottom - box_h) * 0.5;
        // the points as long as the box allows, the middle left room for the dice
        let depth = ((box_h - 2.0 * rail - cw * 5.5) * 0.5).clamp(cw * 4.0, cw * 7.0);
        let mid = [y0 + rail + depth, y0 + box_h - rail - depth];
        Table {
            screen: [w, h],
            sheet,
            turned,
            frame: [x0, y0, x0 + box_w, y0 + box_h],
            rail,
            cw,
            r: cw * 0.47,
            bar_x: x0 + rail + cw * 6.0 + bar_w * 0.5,
            bar_w,
            depth,
            mid,
        }
    }

    /// A sheet point on the screen.
    pub fn to_screen(&self, p: [f64; 2]) -> [f64; 2] {
        if self.turned {
            // the upright sheet turned a quarter counter-clockwise, as the seats are
            [p[1], self.sheet[0] - p[0]]
        } else {
            p
        }
    }

    /// A screen point on the sheet.
    pub fn to_sheet(&self, s: [f64; 2]) -> [f64; 2] {
        if self.turned {
            [self.sheet[0] - s[1], s[0]]
        } else {
            s
        }
    }

    /// The column's middle, across.
    pub fn col_x(&self, c: usize) -> f64 {
        let gap = if c >= 6 { self.bar_w } else { 0.0 };
        self.frame[0] + self.rail + self.cw * (c as f64 + 0.5) + gap
    }

    /// A point's base (on the rail) and the direction it runs into the box (+1 down, -1 up).
    pub fn base(&self, i: usize) -> ([f64; 2], f64) {
        let (top, c) = place(i);
        let x = self.col_x(c);
        if top {
            ([x, self.frame[1] + self.rail], 1.0)
        } else {
            ([x, self.frame[3] - self.rail], -1.0)
        }
    }

    /// The gap between checkers piled `n` high on a point (they close up past five).
    pub fn spacing(&self, n: usize) -> f64 {
        let d = self.r * 2.0;
        if n <= 5 {
            d
        } else {
            d.min((self.depth * 1.25 - d) / (n as f64 - 1.0))
        }
    }

    /// The middle of the `k`-th checker (from the rail) of `n` on point index `i`.
    pub fn on_point(&self, i: usize, k: usize, n: usize) -> [f64; 2] {
        let (b, dir) = self.base(i);
        [b[0], b[1] + dir * (self.r + k as f64 * self.spacing(n))]
    }

    /// The middle of `side`'s `k`-th checker on the bar.
    pub fn on_bar(&self, side: u8, k: usize) -> [f64; 2] {
        let c = (self.mid[0] + self.mid[1]) * 0.5;
        let dir = if side == 0 { 1.0 } else { -1.0 };
        [
            self.bar_x,
            c + dir * (self.r * 1.2 + k as f64 * self.r * 1.7),
        ]
    }

    /// The middle of `side`'s `k`-th borne-off checker: laid in rows of five on its own side of the middle,
    /// toward its right hand (beyond its home).
    pub fn on_off(&self, side: u8, k: usize) -> [f64; 2] {
        let (row, col) = ((k / 5) as f64, (k % 5) as f64);
        let x = self.col_x(7) + col * self.cw * 1.02;
        let y = self.mid[1] - self.r * 1.3 - row * self.r * 1.75;
        self.facing(side, [x, y])
    }

    /// The borne-off checkers' place for `side`: its middle and half-size (a drop there bears off).
    pub fn off_area(&self, side: u8) -> ([f64; 2], [f64; 2]) {
        let c = self.facing(
            side,
            [self.col_x(9), self.mid[1] - self.r * 1.3 - self.r * 1.75],
        );
        (c, [self.cw * 3.0, self.r * 3.4])
    }

    /// A sheet point as `side` sees it: white's as it is, black's turned half round the box's middle.
    pub fn facing(&self, side: u8, p: [f64; 2]) -> [f64; 2] {
        if side == 0 {
            p
        } else {
            let c = self.centre();
            [2.0 * c[0] - p[0], 2.0 * c[1] - p[1]]
        }
    }

    pub fn centre(&self) -> [f64; 2] {
        [
            (self.frame[0] + self.frame[2]) * 0.5,
            (self.mid[0] + self.mid[1]) * 0.5,
        ]
    }

    /// Where `side`'s dice wait to be thrown.
    pub fn dice_rest(&self, side: u8, k: usize) -> [f64; 2] {
        let x = self.col_x(3) + (k as f64 - 0.5) * self.cw * 1.25;
        let y = self.mid[1] - self.cw * 1.6;
        self.facing(side, [x, y])
    }

    /// The toy's three cups (its strength), down the middle's left.
    pub fn cup(&self, k: usize) -> [f64; 2] {
        let c = self.centre();
        [
            self.col_x(0) + self.cw * 0.1,
            c[1] + (k as f64 - 1.0) * self.cw * 1.2,
        ]
    }

    /// Where a side's score is kept, chalked: the start of its row of marks.
    pub fn tally(&self, side: u8) -> [f64; 2] {
        self.facing(side, [self.col_x(0), self.mid[1] - self.cw * 0.6])
    }

    /// The point (in `side`'s numbering) a sheet point falls in, if any: the column and the row's depth.
    pub fn point_at(&self, v: Variant, side: u8, p: [f64; 2]) -> Option<u8> {
        (1..=24u8).find(|&n| {
            let i = index(v, side, n);
            self.in_point(i, p, 0.0)
        })
    }

    /// Whether a sheet point is over point index `i` (its column, its row and a little into the middle),
    /// with `slack` points more all round.
    pub fn in_point(&self, i: usize, p: [f64; 2], slack: f64) -> bool {
        let (b, dir) = self.base(i);
        let x_ok = (p[0] - b[0]).abs() <= self.cw * 0.5 + slack;
        let along = (p[1] - b[1]) * dir;
        x_ok && along >= -self.rail - slack && along <= self.depth * 1.25 + slack
    }

    /// How far a sheet point is from where a checker of `side` would land on its point `to` (its own
    /// numbering; 0 is off): 0 inside.
    pub fn distance_to(&self, v: Variant, side: u8, to: u8, p: [f64; 2]) -> f64 {
        if to == OFF {
            let (c, h) = self.off_area(side);
            let dx = ((p[0] - c[0]).abs() - h[0]).max(0.0);
            let dy = ((p[1] - c[1]).abs() - h[1]).max(0.0);
            return dx.hypot(dy);
        }
        if to == BAR {
            return f64::INFINITY;
        }
        let i = index(v, side, to);
        let (b, dir) = self.base(i);
        let dx = ((p[0] - b[0]).abs() - self.cw * 0.5).max(0.0);
        let along = (p[1] - b[1]) * dir;
        let dy = if along < 0.0 {
            -along
        } else {
            (along - self.depth * 1.25).max(0.0)
        };
        dx.hypot(dy)
    }

    /// Whether a sheet point is inside the open middle (where dice fly), less a checker's radius.
    pub fn mid_rect(&self) -> [f64; 4] {
        [
            self.frame[0] + self.rail + self.r * 0.2,
            self.mid[0] + self.r * 0.3,
            self.frame[2] - self.rail - self.r * 0.2,
            self.mid[1] - self.r * 0.3,
        ]
    }
}
