//! The table's furniture as the carver cut it (`scene.rs` lays the rest): the kaya board and each
//! player's piece stand, flat colour inside the key block's line, the wood's depth a printer's bokashi and
//! its figure carved as lines, never shaded.

use crate::carve::{Block, Lay, Shape};
use crate::scene::{Scene, GROUND, LINES};
use std::f64::consts::PI;

impl Scene<'_> {
    /// The board as the carver cut it: the key block's heavy line round its top and its thickness, the top
    /// one flat kaya yellow with a darker yellow wiped onto the block from its far edge (a bokashi, the
    /// printer's way of giving the wood its depth), the thickness the same yellow under a band of the dark
    /// wood's ink, wiped darker toward its foot.
    pub(crate) fn board(&mut self) {
        let (g, b) = (self.l.grid, self.l.border);
        let sq = self.l.sq[0];
        let gs = [self.l.sq[0] * 9.0, self.l.sq[1] * 9.0];
        let mid = [g[0] + gs[0] * 0.5, g[1] + gs[1] * 0.5];
        let half = [gs[0] * 0.5 + b, gs[1] * 0.5 + b];
        let key = 1.5;
        let wobble = self.len(0.35);
        // the thickness, a flat darker band under the top's front edge
        let depth = sq * 0.32;
        let front = [mid[0], mid[1] + half[1] + depth * 0.5];
        let fh = [half[0], depth * 0.5 + 1.0];
        let line = self.shape(Shape::Box(0.0), front, [fh[0] + key, fh[1] + key], 0.0);
        self.put(LINES, Lay::Over, line.ink(Block::Sumi, 1.0).knife(wobble));
        let face = self
            .shape(Shape::Box(0.0), front, fh, 0.0)
            .ink(Block::Kaya, 1.0)
            .ink(Block::Shitan, 0.4);
        self.put(LINES, Lay::Over, face);
        // its foot wiped darker: the band's full edge is its -y, turned to face down
        let foot = self.shape(Shape::Box(0.0), front, fh, PI);
        self.put(LINES, Lay::Ink, foot.ink(Block::Shitan, 0.75).fade(0.1));
        let r = self.len(1.0);
        let edge = self.shape(Shape::Box(r), mid, [half[0] + key, half[1] + key], 0.0);
        self.put(LINES, Lay::Over, edge.ink(Block::Sumi, 1.0).knife(wobble));
        let top = self
            .shape(Shape::Box(r), mid, half, 0.0)
            .ink(Block::Kaya, 1.0);
        self.put(LINES, Lay::Over, top);
        // the bokashi: the dark wood's block inked thin along the far edge, wiped off toward the middle
        let far = [half[0], half[1] * 0.34];
        let at = [mid[0], mid[1] - half[1] + far[1]];
        let wipe = self.shape(Shape::Box(0.0), at, far, 0.0);
        self.put(
            LINES,
            Lay::Ink,
            wipe.ink(Block::Shitan, 0.34).fade(0.04).soft(0.5),
        );
        // and a narrower one up from the near edge, so the top lies flat between them
        let near = [half[0], half[1] * 0.12];
        let at = [mid[0], mid[1] + half[1] - near[1]];
        let wipe = self.shape(Shape::Box(0.0), at, near, PI);
        self.put(
            LINES,
            Lay::Ink,
            wipe.ink(Block::Shitan, 0.22).fade(0.0).soft(0.5),
        );
    }

    /// A player's piece stand (komadai) as the carver cut it: a top plate of rosewood inside the key line, a
    /// raised rim cut round it, its grain carved as a knot's rings with the straight grain running out of
    /// them, and under its front an apron with its arch cut in and two short legs. The side to move has a
    /// vermilion bokashi rubbed round its stand and brass round its plate.
    pub(crate) fn stand(&mut self, seat: usize, lit: bool) {
        let [x, y, w, h] = self.l.stand;
        let sq = self.l.sq[0];
        let mid = self.seat_point(seat, [x + w * 0.5, y + h * 0.5]);
        let half = [w * 0.5, h * 0.5];
        let r = self.len(1.5);
        let key = 1.3;
        let wobble = self.len(0.3);
        let apron = sq * 0.22;
        let legs = sq * 0.2;
        let below = apron + legs;
        if lit {
            // the side to move: a vermilion bokashi rubbed round its stand with no line to stop it
            // (atenashi bokashi), the plate framed in brass
            let pool = self
                .shape(
                    Shape::Box(self.len(sq * 1.2)),
                    [mid[0], mid[1] + below * 0.5],
                    [half[0] + sq * 0.55, half[1] + below * 0.5 + sq * 0.55],
                    0.0,
                )
                .ink(Block::Beni, 0.9)
                .soft(self.len(sq * 0.9));
            self.put(GROUND, Lay::Ink, pool);
        }
        if lit {
            let rim = sq * 0.14;
            let frame = self.shape(
                Shape::Box(r * 2.0),
                mid,
                [half[0] + rim, half[1] + rim],
                0.0,
            );
            self.put(
                LINES,
                Lay::Over,
                frame.ink(Block::Brass, 1.0).ink(Block::Kaya, 0.5),
            );
        }
        // the legs, then the apron across them, each inside the key line
        let foot_y = mid[1] + half[1] + apron + legs * 0.5;
        for side in [-1.0, 1.0] {
            let at = [mid[0] + side * (half[0] - sq * 0.36), foot_y - 1.0];
            let lh = [sq * 0.16, legs * 0.5 + 1.0];
            let line = self.shape(Shape::Box(0.0), at, [lh[0] + key, lh[1] + key], 0.0);
            self.put(LINES, Lay::Over, line.ink(Block::Sumi, 1.0).knife(wobble));
            let leg = self.shape(Shape::Box(0.0), at, lh, 0.0);
            self.put(
                LINES,
                Lay::Over,
                leg.ink(Block::Shitan, 1.0).ink(Block::Sumi, 0.3),
            );
        }
        let ah = [half[0] - sq * 0.12, apron * 0.5 + 1.0];
        let at = [mid[0], mid[1] + half[1] + apron * 0.5];
        let line = self.shape(Shape::Box(0.0), at, [ah[0] + key, ah[1] + key], 0.0);
        self.put(LINES, Lay::Over, line.ink(Block::Sumi, 1.0).knife(wobble));
        let face = self
            .shape(Shape::Box(0.0), at, ah, 0.0)
            .ink(Block::Shitan, 1.0)
            .ink(Block::Usuzumi, 0.55);
        self.put(LINES, Lay::Over, face);
        // the apron's arch (kōzama) cut up between the legs, and the shadow under the stand seen through
        // it and down to the legs' feet: one flat oval of pale ink
        let span = ah[0] - sq * 0.55;
        let arch = self
            .shape(
                Shape::Oval,
                [at[0], at[1] + ah[1]],
                [span, apron * 0.5],
                0.0,
            )
            .ink(Block::Usuzumi, 1.0)
            .ink(Block::Sumi, 0.7)
            .soft(0.8);
        self.put(LINES, Lay::Over, arch);
        let edge = self.shape(Shape::Box(r), mid, [half[0] + key, half[1] + key], 0.0);
        self.put(LINES, Lay::Over, edge.ink(Block::Sumi, 1.0).knife(wobble));
        let top = self
            .shape(Shape::Box(r), mid, half, 0.0)
            .ink(Block::Shitan, 1.0);
        self.put(LINES, Lay::Over, top);
        // the raised rim: a fine line cut a little inside the plate's edge
        let inset = sq * 0.13;
        let ring = [half[0] - inset, half[1] - inset];
        let rim = self.shape(Shape::Box(r), mid, [ring[0] + 0.55, ring[1] + 0.55], 0.0);
        self.put(LINES, Lay::Over, rim.ink(Block::Sumi, 0.85));
        let well = self.shape(Shape::Box(r), mid, ring, 0.0);
        self.put(
            LINES,
            Lay::Over,
            well.ink(Block::Shitan, 1.0).ink(Block::Usuzumi, 0.18),
        );
        self.grain(mid, ring, seat);
    }

    /// The rosewood's figure carved in the key block on a stand's plate (`half` its well): a knot's rings
    /// toward one end and the straight grain flowing out of them to the other, as a carver draws wood.
    fn grain(&mut self, mid: [f64; 2], half: [f64; 2], seat: usize) {
        // each seat's plate is its own plank: the figure's heart at the far end from the board's middle,
        // each ring wider than the last and drifting toward the open end, so the rings open into the
        // straight grain (a cathedral figure, not a target)
        let side = if seat == 0 { 1.0 } else { -1.0 };
        let heart = [mid[0] + side * half[0] * 0.5, mid[1] + half[1] * 0.08];
        let ink = 0.42;
        // each ring: its half size (shares of the well) and how far it drifts back
        const RINGS: [(f64, f64, f64); 5] = [
            (0.05, 0.07, 0.0),
            (0.13, 0.17, 0.04),
            (0.23, 0.29, 0.1),
            (0.33, 0.43, 0.17),
            (0.42, 0.6, 0.26),
        ];
        for (i, &(fx, fy, back)) in RINGS.iter().enumerate() {
            let (rx, ry) = (half[0] * fx, half[1] * fy);
            let c = [
                heart[0] - side * half[0] * back,
                heart[1] - half[1] * 0.02 * i as f64,
            ];
            let ring = self
                .shape(Shape::Ring(self.len(0.3)), c, [rx, ry], 0.0)
                .ink(Block::Sumi, ink)
                .soft(self.len(0.5));
            self.put(LINES, Lay::Ink, ring);
            if i < 2 {
                continue;
            }
            // the ring's grain running on from its sides to the plate's other end
            let x0 = c[0];
            let x1 = mid[0] - side * half[0] * (0.95 - 0.05 * i as f64);
            for dy in [-ry, ry] {
                let y = c[1] + dy;
                let at = [(x0 + x1) * 0.5, y];
                let len = (x0 - x1).abs() * 0.5;
                let mut l = self
                    .shape(Shape::Taper(0.35), at, [len, 0.34], 0.0)
                    .ink(Block::Sumi, ink)
                    .soft(self.len(0.5));
                if side < 0.0 {
                    // the taper's thin end toward the plate's end
                    l.a[0] += std::f32::consts::PI;
                }
                self.put(LINES, Lay::Ink, l);
            }
        }
        // and the straight grain beyond the figure, unevenly spaced as a plank's is
        for (f, from) in [(-0.9, 0.2), (-0.78, 0.0), (0.74, 0.1), (0.88, 0.3)] {
            let y = mid[1] + half[1] * f;
            let x0 = mid[0] - half[0] * 0.96;
            let x1 = mid[0] + half[0] * (0.96 - from);
            let x1 = if side > 0.0 { x1 } else { mid[0] * 2.0 - x1 };
            let x0 = if side > 0.0 { x0 } else { mid[0] * 2.0 - x0 };
            let l = self
                .shape(
                    Shape::Box(0.0),
                    [(x0 + x1) * 0.5, y],
                    [(x1 - x0).abs() * 0.5, 0.28],
                    0.0,
                )
                .ink(Block::Sumi, ink * 0.8)
                .soft(self.len(0.5));
            self.put(LINES, Lay::Ink, l);
        }
    }
}
