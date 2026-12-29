//! Where everything lies: the box opened flat on the table, its 24 points in two rows of twelve with the
//! hinge (the bar) between the halves, the open middle where the dice are thrown, each side's borne-off
//! checkers and its dice at rest, the toy's cups. Laid out on an upright sheet (the screen's short side
//! across, white's seat at the bottom, black's at the top) and turned to the screen when it lies on its
//! side, as the kit's seats turn (`toy_kit::seats`). Every length here is in points.

use crate::game::{index, Variant, BAR, OFF};

/// How far into the box a point's pile may reach, in its lengths: past five checkers they close up to fit.
const STACK: f64 = 1.12;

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
        let avail = (sh - top - bottom).max(1.0);
        let side = (sw * 0.02).max(6.0);
        // at the least: two rows of points a little short of five checkers deep (a pile of five stands a
        // little past the point's tip, as on a real board), each player's field for the dice between
        // them, and each player's end of the cloth for the feast (in a point's widths)
        let (depth0, field0, feast0) = (4.3, 2.6, 2.2);
        let least = 0.6 + 2.0 * depth0 + 2.0 * field0 + 2.0 * feast0;
        let cw = ((sw - 2.0 * side) / 13.4).min(avail / least);
        // what is left over goes half to the feasts, a little to the points, the rest to the fields
        let extra = (avail / cw - least).max(0.0);
        let feast = (feast0 + extra * 0.3).min(5.0);
        let depth = (depth0 + extra * 0.03).min(4.6);
        let field = field0 + (extra - 2.0 * (feast - feast0) - 2.0 * (depth - depth0)) * 0.5;
        let field = field.min(3.7);
        let rail = cw * 0.3;
        let bar_w = cw * 0.8;
        let box_w = cw * 12.0 + bar_w + 2.0 * rail;
        let x0 = (sw - box_w) * 0.5;
        let box_h = 2.0 * rail + cw * (2.0 * depth + 2.0 * field);
        let y0 = top + (avail - box_h) * 0.5;
        let depth = depth * cw;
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
            d.min((self.depth * STACK - d) / (n as f64 - 1.0))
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

    /// `side`'s field in the middle of the box (left, top, right, bottom), as the sheet has it: the half of
    /// the middle nearer its player, where its dice are thrown and its borne-off checkers laid.
    pub fn field(&self, side: u8) -> [f64; 4] {
        let c = self.centre()[1];
        let (l, r) = (self.frame[0] + self.rail, self.frame[2] - self.rail);
        if side == 0 {
            [l, c, r, self.mid[1]]
        } else {
            [l, self.mid[0], r, c]
        }
    }

    /// Where `side`'s dice tumble, inside its tray: its field's left half, as its player sees it (the right
    /// half holds the checkers it has borne off), clear of the point's tips.
    pub fn dice_rect(&self, side: u8) -> [f64; 4] {
        let c = self.centre()[1];
        let m = self.r * 0.45;
        let white = [
            self.frame[0] + self.rail + m,
            c + self.rail * 0.3 + m,
            self.bar_x - self.bar_w * 0.5 - m,
            self.mid[1] - m * 1.6,
        ];
        if side == 0 {
            white
        } else {
            let a = self.facing(1, [white[0], white[1]]);
            let b = self.facing(1, [white[2], white[3]]);
            [b[0], b[1], a[0], a[1]]
        }
    }

    /// Where `side`'s dice wait to be thrown: at its own edge of its field, toward its left.
    pub fn dice_rest(&self, side: u8, k: usize) -> [f64; 2] {
        let x = self.col_x(1) + (k as f64 - 0.5) * self.cw * 1.25;
        let y = self.mid[1] - self.cw * 0.75;
        self.facing(side, [x, y])
    }

    /// The feast's strip at the near end of the cloth: its middle (down the sheet) and the size of its things.
    pub fn feast(&self) -> (f64, f64) {
        let [_, y0, _, y1] = self.frame;
        let room = (self.sheet[1] - y1 - self.sheet[1] * 0.045).min(y0 - self.sheet[1] * 0.064);
        (y1 + room * 0.5, room.min(self.cw * 3.8))
    }

    /// The toy's three wine horns (its strength), in the feast of the side it plays, as that side sees it.
    pub fn cup(&self, side: u8, k: usize) -> [f64; 2] {
        let (y, s) = self.feast();
        let x = self.frame[0] + (self.frame[2] - self.frame[0]) * (0.51 + 0.07 * k as f64);
        self.facing(side, [x, y + s * 0.06])
    }

    /// Where a side's score is kept, chalked: the start of its row of marks, by the field's inner edge.
    pub fn tally(&self, side: u8) -> [f64; 2] {
        self.facing(side, [self.col_x(0), self.centre()[1] + self.cw * 0.85])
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
        x_ok && along >= -self.rail - slack && along <= self.depth * STACK + slack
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
            (along - self.depth * STACK).max(0.0)
        };
        dx.hypot(dy)
    }
}

#[cfg(test)]
mod tests {
    use super::Table;

    /// Each side's dice wait inside its own tray and the trays keep to their own side of the hinge, on a
    /// phone either way up and an iPad, so a turn's dice never lie on the bar.
    #[test]
    fn the_dice_rest_inside_their_own_tray() {
        for screen in [
            [390.0, 844.0],
            [844.0, 390.0],
            [1024.0, 1366.0],
            [1366.0, 1024.0],
        ] {
            let t = Table::new(screen);
            for side in 0..2u8 {
                let r = t.dice_rect(side);
                let (l, rt) = (r[0].min(r[2]), r[0].max(r[2]));
                let clear = rt < t.bar_x - t.bar_w * 0.5 || l > t.bar_x + t.bar_w * 0.5;
                assert!(clear, "{screen:?} side {side}: tray {r:?} over the bar");
                for k in 0..2 {
                    let p = t.dice_rest(side, k);
                    let inside =
                        p[0] >= l && p[0] <= rt && p[1] >= r[1].min(r[3]) && p[1] <= r[1].max(r[3]);
                    assert!(
                        inside,
                        "{screen:?} side {side} die {k}: {p:?} outside {r:?}"
                    );
                }
            }
        }
    }
}
