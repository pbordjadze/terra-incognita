//! One exposure laid on the stand, lowest first: the tatami (painted ground), the kaya board with its
//! grid and star points, the bowls of slate and shell, the lids upside down with their prisoners, the
//! incense; then what moves: the stones on the board, a stone in a finger, stones flying to a lid, the
//! computer's arms, the smoke, the count's marks. Every piece is cut paper (`cut.rs`).

use crate::cut::{bar, hash, Ink, Look, Stand};
use crate::game::board::{BLACK, WHITE};
use crate::layout::Layout;
use crate::table::{Side, Stage, Table, AHEAD};

pub const BOARD: f32 = 0.66;
pub const SLATE: f32 = 0.1;
pub const SHELL: f32 = 0.93;
const WOOD: f32 = 0.3;

pub struct Shot<'a> {
    pub table: &'a Table,
    pub ppp: f32,
    /// The exposure (for the smoke's drift and a held stone's tremble).
    pub drawing: i64,
}

impl Shot<'_> {
    fn px(&self, p: [f64; 2]) -> [f32; 2] {
        [p[0] as f32 * self.ppp, p[1] as f32 * self.ppp]
    }

    /// Lays the exposure.
    pub fn lay(&self, stand: &mut Stand) {
        let at = &self.table.at;
        let key = (at.size[0] as u64) << 40
            ^ (at.size[1] as u64) << 20
            ^ (at.lines as u64) << 4
            ^ (self.ppp * 4.0) as u64;
        stand.still(key, |s| self.ground(s));
        self.bowls(stand);
        self.size_tiles(stand);
        self.lids(stand);
        self.komi(stand);
        self.passes(stand);
        self.stones(stand);
        self.ko(stand);
        self.count_marks(stand);
        self.tally(stand);
        self.incense(stand);
        self.flights(stand);
        self.turn_cue(stand);
        self.held(stand);
        self.arms(stand);
        self.seal(stand);
    }

    /// What stays put: the mat, the board and its lines, the bowls and their stones, the empty lids, the
    /// incense burners.
    fn ground(&self, s: &mut Stand) {
        let at = &self.table.at;
        let k = self.ppp;
        let (w, h) = (at.size[0] as f32 * k, at.size[1] as f32 * k);
        let m = 8.0 * k;
        let mat = [[-m, -m], [w + m, -m], [w + m, h + m], [-m, h + m]];
        s.piece(
            &mat,
            [0.0, 0.0],
            0.0,
            Look::inked(0.5, Ink::Tatami, 0.8, 1.0),
            0.0,
        );
        // the mat's bound edge, a band of cloth
        let band = 0.06 * w.min(h);
        let x = 0.9 * w;
        let heri = [[x, -m], [x + band, -m], [x + band, h + m], [x, h + m]];
        s.piece(
            &heri,
            [x, 0.0],
            0.0,
            Look::inked(0.24, Ink::Kasuri, 0.35, 2.0),
            0.0,
        );
        self.board(s);
        for (i, place) in at.seats.iter().enumerate() {
            let lid = self.px(place.lid);
            let r = place.r as f32 * k;
            s.disc(
                lid,
                [r, r],
                0.0,
                Look::inked(WOOD, Ink::Rings, 0.5, 30.0 + i as f32),
                2.5 * k,
            );
            s.disc(
                lid,
                [r * 0.86, r * 0.86],
                0.0,
                Look::inked(WOOD + 0.08, Ink::Rings, 0.4, 31.0),
                0.0,
            );
            let c = self.px(place.incense);
            let ir = r * 0.32;
            s.disc(
                c,
                [ir, ir],
                0.0,
                Look::inked(0.78, Ink::Hatch, 0.12, 40.0 + i as f32),
                1.6 * k,
            );
            s.disc(
                c,
                [ir * 0.72, ir * 0.72],
                0.0,
                Look::inked(0.6, Ink::None, 0.0, 41.0),
                0.0,
            );
        }
    }

    fn board(&self, s: &mut Stand) {
        let at = &self.table.at;
        let k = self.ppp;
        let c = self.px(at.centre);
        let hw = [at.half[0] as f32 * k, at.half[1] as f32 * k];
        let rect = [
            [c[0] - hw[0], c[1] - hw[1]],
            [c[0] + hw[0], c[1] - hw[1]],
            [c[0] + hw[0], c[1] + hw[1]],
            [c[0] - hw[0], c[1] + hw[1]],
        ];
        // the thick block's shadow on the mat, deep, then its top
        let turn = if at.sideways {
            0.0
        } else {
            std::f32::consts::FRAC_PI_2
        };
        s.piece(
            &rect,
            c,
            turn,
            Look::inked(BOARD, Ink::Grain, 0.55, 7.0),
            9.0 * k,
        );
        let n = at.lines;
        let lw = (0.9 * at.k as f32 * 0.9 * k).max(0.9 * k);
        let ink = Look::inked(0.1, Ink::Solid, 0.0, 9.0);
        for i in 0..n {
            let (a, b) = (self.px(at.point(i, 0)), self.px(at.point(i, n - 1)));
            s.strip(a, b, lw, ink, 0.92);
            let (a, b) = (self.px(at.point(0, i)), self.px(at.point(n - 1, i)));
            s.strip(a, b, lw, ink, 0.92);
        }
        let star = (3.6 * at.k as f32 * 0.5 * k).max(1.6 * k);
        for (x, y) in stars(n) {
            let p = self.px(at.point(x, y));
            s.disc(p, [star, star], 0.0, ink, 0.0);
        }
    }

    /// The bowls: the one whose player is to move lifted toward its player's hand, in the lamp's light
    /// (the winner's, at the end), so whose turn it is reads from either side of the table.
    fn bowls(&self, s: &mut Stand) {
        let t = self.table;
        let k = self.ppp;
        let lit = match &t.stage {
            Stage::Play => Some(t.to_play().index()),
            Stage::Agree { .. } => None,
            Stage::Count { .. } => t.result().and_then(|c| c.winner()).map(|w| w.index()),
        };
        let won = t.result().is_some();
        for (i, place) in t.at.seats.iter().enumerate() {
            let c = self.px(place.bowl);
            let r = place.r as f32 * k;
            let on = lit == Some(i);
            if on {
                // the lamp's pool on the mat round the bowl: a soft wash and a brighter heart
                let mut ring = Vec::with_capacity(40);
                crate::cut::ellipse(c, [r * 2.4, r * 2.15], 36, 3.0 + i as f32, &mut ring);
                s.flat(&ring, c, Look::inked(1.0, Ink::Wash, 0.0, 120.0), 1.0);
                ring.clear();
                crate::cut::ellipse(c, [r * 1.6, r * 1.45], 36, 5.0 + i as f32, &mut ring);
                s.flat(&ring, c, Look::plain(0.78, 121.0), 0.55);
            }
            let lift = if on {
                (if won { 22.0 } else { 14.0 }) * k
            } else {
                3.0 * k
            };
            self.bowl(s, c, r, i == 1, lift, on);
        }
    }

    /// A bowl seen from above, open, heaped with its stones.
    fn bowl(&self, s: &mut Stand, c: [f32; 2], r: f32, white: bool, lift: f32, on: bool) {
        let k = self.ppp;
        let tone = if on { WOOD + 0.12 } else { WOOD - 0.04 };
        // lifted, it comes up toward the lamp: a little larger and lighter
        let r = if on { r * 1.06 } else { r };
        s.disc(
            c,
            [r, r],
            0.0,
            Look::inked(tone, Ink::Rings, 0.5, 20.0 + white as u8 as f32),
            lift.max(4.0 * k),
        );
        s.disc(
            c,
            [r * 0.8, r * 0.8],
            0.0,
            Look::inked(if on { 0.26 } else { 0.16 }, Ink::Hatch, 0.3, 21.0),
            0.0,
        );
        let sr = (self.table.at.stone_r as f32 * k).min(r * 0.2);
        for i in 0..34 {
            let a = i as f32 * 2.399_963;
            let d = r * 0.66 * ((i as f32 + 0.5) / 34.0).sqrt();
            let p = [c[0] + d * a.cos(), c[1] + d * a.sin()];
            let seed = 50.0 + i as f32 + if white { 100.0 } else { 0.0 };
            s.disc(
                p,
                [sr, sr],
                hash(seed, 1.0) * 6.0,
                stone_look(white, seed),
                1.2 * k,
            );
        }
    }

    fn stone(&self, s: &mut Stand, p: [f32; 2], white: bool, seed: f32, lift: f32) {
        let k = self.ppp;
        let r = self.table.at.stone_r as f32 * k;
        if white {
            // the pen's outline round a white stone, the paper it was drawn on cut a hair outside it
            s.disc(
                p,
                [r + 0.6 * k, r + 0.6 * k],
                0.0,
                Look::plain(0.12, seed),
                lift + 1.0 * k,
            );
            s.disc(
                p,
                [r, r],
                hash(seed, 2.0) * 6.0,
                stone_look(true, seed),
                0.0,
            );
        } else {
            s.disc(
                p,
                [r, r],
                hash(seed, 2.0) * 6.0,
                stone_look(false, seed),
                lift + 1.0 * k,
            );
        }
    }

    fn stones(&self, s: &mut Stand) {
        let t = self.table;
        let b = &t.game.board;
        let counting = matches!(t.stage, Stage::Count { .. });
        let dead = t.dead();
        for p in b.points() {
            let v = b.get(p);
            if v != BLACK && v != WHITE {
                continue;
            }
            let is_dead = dead.is_some_and(|d| d[p as usize]);
            if counting && is_dead {
                continue;
            }
            let mut lift = 0.0;
            if let Some((q, when)) = t.last_set {
                if q == p {
                    let age = (t.t - when) as f32;
                    lift = (1.0 - age / 0.12).max(0.0) * 6.0 * self.ppp;
                }
            }
            let at = self.px(t.screen(p));
            self.stone(s, at, v == WHITE, p as f32, lift);
            if is_dead {
                // marked dead: a cross of paper laid on it
                let r = t.at.stone_r as f32 * self.ppp * 0.6;
                let tone = if v == WHITE { 0.12 } else { 0.86 };
                let look = Look::plain(tone, p as f32);
                s.strip(
                    [at[0] - r, at[1] - r],
                    [at[0] + r, at[1] + r],
                    1.6 * self.ppp,
                    look,
                    1.0,
                );
                s.strip(
                    [at[0] - r, at[1] + r],
                    [at[0] + r, at[1] - r],
                    1.6 * self.ppp,
                    look,
                    1.0,
                );
            }
        }
        for &(p, white) in t.filled() {
            let at = self.px(t.screen(p));
            self.stone(s, at, white, p as f32 + 500.0, 0.0);
        }
    }

    fn lids(&self, s: &mut Stand) {
        let t = self.table;
        for seat in 0..2 {
            let n = t.lid_count(seat).min(120);
            // Black's lid holds the White stones he took
            let white = seat == 0;
            for k in 0..n {
                let p = self.px(t.in_lid(seat, k));
                self.stone(s, p, white, 900.0 + k as f32 + seat as f32 * 300.0, 0.0);
            }
        }
    }

    /// The tally's shape for this game: komi's while playing, the count's once counting (both sides'
    /// rows laid alike, so their lengths compare).
    fn tally_n(&self) -> usize {
        let n = self.table.tally_n();
        n[0].max(n[1]).max(crate::layout::KOMI_TALLY)
    }

    /// White's komi: six and a half points, as six counters and a half at the head of his tally.
    fn komi(&self, s: &mut Stand) {
        let t = self.table;
        if !t.komi {
            return;
        }
        let place = &t.at.seats[1];
        let n = self.tally_n();
        let k = self.ppp;
        let r = place.tally_r(n) as f32 * k;
        for i in 0..7 {
            let p = self.px(place.tally(i, n));
            let look = Look::inked(0.86, Ink::Rings, 0.3, 60.0 + i as f32);
            if i == 6 {
                // the half: a counter cut in two
                let mut half = Vec::with_capacity(10);
                for j in 0..=8 {
                    let a = std::f32::consts::PI * j as f32 / 8.0 + place.angle as f32;
                    half.push([p[0] + r * a.cos(), p[1] + r * a.sin()]);
                }
                s.piece(&half, p, 0.0, look, 1.2 * k);
            } else {
                s.disc(p, [r, r], 0.0, look, 1.2 * k);
            }
        }
    }

    /// A square of a side's paper: a point of territory at the count, or a counter of its tally.
    fn square(&self, s: &mut Stand, at: [f32; 2], r: f32, seat: usize, seed: f32, lift: f32) {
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

    /// The tally: each side's counters taken up off the board (or out of its lid) and laid in rows of
    /// fives by its edge, the two rows growing together; White's begins after his komi.
    fn tally(&self, s: &mut Stand) {
        let t = self.table;
        let n = self.tally_n();
        let k = self.ppp;
        for (c, at) in t.tally() {
            if at <= 0.0 {
                continue;
            }
            let place = &t.at.seats[c.seat];
            let from = match c.from {
                crate::count::Source::Point(p) => t.screen(p),
                crate::count::Source::Lid(i) => t.in_lid(c.seat, i),
            };
            let to = place.tally(c.slot, n);
            let e = at * at * (3.0 - 2.0 * at);
            let p = [
                from[0] + (to[0] - from[0]) * e,
                from[1] + (to[1] - from[1]) * e,
            ];
            let r0 = t.at.stone_r * 0.34;
            let r1 = place.tally_r(n) * 0.8;
            let r = (r0 + (r1 - r0) * e) as f32 * k;
            let lift = (std::f64::consts::PI * at).sin() as f32 * 10.0 * k;
            self.square(s, self.px(p), r, c.seat, 300.0 + c.slot as f32, lift);
        }
    }

    /// Each pass, a stone handed onto the rim of the other player's lid (once it has landed there).
    fn passes(&self, s: &mut Stand) {
        let t = self.table;
        if matches!(t.stage, Stage::Count { .. }) {
            return;
        }
        for seat in 0..2 {
            let place = &t.at.seats[1 - seat];
            let landing = t
                .flights
                .iter()
                .any(|f| f.lid.is_none() && f.to == place.pass);
            let n = t.passes[seat].min(3) - u32::from(landing && t.passes[seat] > 0);
            for i in 0..n {
                let d = i as f64 * t.at.stone_r * 1.6;
                let (sa, ca) = place.angle.sin_cos();
                let p = [place.pass[0] + ca * d, place.pass[1] + sa * d];
                self.stone(s, self.px(p), seat == 1, 700.0 + i as f32, 1.5 * self.ppp);
            }
        }
    }

    /// The ko point while the rule forbids it: a small square of paper on the point.
    fn ko(&self, s: &mut Stand) {
        let t = self.table;
        let b = &t.game.board;
        if !b.rules.ko || !matches!(t.stage, Stage::Play) {
            return;
        }
        if let Some(p) = b.ko {
            let c = self.px(t.screen(p));
            let r = t.at.stone_r as f32 * self.ppp * 0.42;
            let sq = [
                [c[0] - r, c[1] - r],
                [c[0] + r, c[1] - r],
                [c[0] + r, c[1] + r],
                [c[0] - r, c[1] + r],
            ];
            s.piece(
                &sq,
                c,
                0.0,
                Look::inked(0.12, Ink::Hatch, 0.4, 77.0),
                1.0 * self.ppp,
            );
            let r2 = r * 0.55;
            let sq = [
                [c[0] - r2, c[1] - r2],
                [c[0] + r2, c[1] - r2],
                [c[0] + r2, c[1] + r2],
                [c[0] - r2, c[1] + r2],
            ];
            s.flat(&sq, c, Look::plain(BOARD, 78.0), 1.0);
        }
    }

    /// At the count, once the prisoners are filled in: what is left of each territory, a square of its
    /// owner's paper on each point, until the tally takes it up.
    fn count_marks(&self, s: &mut Stand) {
        let t = self.table;
        let r = t.at.stone_r as f32 * self.ppp * 0.34;
        for (c, at) in t.tally() {
            if let crate::count::Source::Point(p) = c.from {
                if at <= 0.0 && t.tally_begun() {
                    let q = self.px(t.screen(p));
                    self.square(s, q, r, c.seat, p as f32, 0.0);
                }
            }
        }
    }

    /// Each computer side's incense: a stick as long as its strength, smoke while it thinks.
    fn incense(&self, s: &mut Stand) {
        let t = self.table;
        let k = self.ppp;
        for seat in 0..2 {
            let place = &t.at.seats[seat];
            let Side::Engine(level) = t.sides[seat] else {
                continue;
            };
            let c = self.px(place.incense);
            let len = place.r as f32 * k * 0.85;
            let up = [place.up[0] as f32, place.up[1] as f32];
            let side = [-up[1], up[0]];
            let busy = seat == t.to_play().index() && matches!(t.stage, Stage::Play);
            let d = self.drawing as f32 / 2.0;
            // one stick for each step of strength, fanned in the burner's ash toward the board
            let sticks = level.min(2) as usize + 1;
            for j in 0..sticks {
                let fan = (j as f32 - (sticks - 1) as f32 * 0.5) * 0.32;
                let dir = [up[0] + side[0] * fan, up[1] + side[1] * fan];
                let tip = [c[0] + dir[0] * len, c[1] + dir[1] * len];
                s.strip(c, tip, 2.2 * k, Look::plain(0.2, 80.0 + j as f32), 1.0);
                let ember = 2.2 * k;
                s.disc(tip, [ember, ember], 0.0, Look::plain(0.97, 81.0), 0.0);
                let puffs = if busy { 4 } else { 2 };
                for i in 0..puffs {
                    let age = ((d * 0.04 + i as f32 / puffs as f32 + j as f32 * 0.37) % 1.0).abs();
                    let drift = [(age * 6.0 + i as f32).sin() * 6.0 * k, -age * 40.0 * k];
                    let p = [
                        tip[0] + drift[0] + up[0] * age * 20.0 * k,
                        tip[1] + drift[1] + up[1] * age * 20.0 * k,
                    ];
                    let r = (3.0 + 9.0 * age) * k;
                    s.disc(
                        p,
                        [r, r * 0.8],
                        0.0,
                        Look::inked(0.9, Ink::Wash, 0.0, 82.0 + i as f32),
                        0.0,
                    );
                }
            }
        }
    }

    fn flights(&self, s: &mut Stand) {
        for f in &self.table.flights {
            let k = (f.t / f.dur).clamp(0.0, 1.0);
            let e = k * k * (3.0 - 2.0 * k);
            let p = [
                f.from[0] + (f.to[0] - f.from[0]) * e,
                f.from[1] + (f.to[1] - f.from[1]) * e,
            ];
            let lift = (std::f64::consts::PI * k).sin() as f32 * 14.0 * self.ppp;
            self.stone(s, self.px(p), f.white, (f.from[0] + f.from[1]) as f32, lift);
        }
    }

    /// A person's turn: one stone of theirs set out at their bowl's rim, ready.
    fn turn_cue(&self, s: &mut Stand) {
        let t = self.table;
        if !matches!(t.stage, Stage::Play) || t.held.is_some() || t.demo {
            return;
        }
        let seat = t.to_play().index();
        if t.sides[seat] != Side::Person {
            return;
        }
        let place = &t.at.seats[seat];
        let p = [
            place.bowl[0] + place.up[0] * place.r * 1.15,
            place.bowl[1] + place.up[1] * place.r * 1.15,
        ];
        self.stone(s, self.px(p), seat == 1, 600.0, 2.0 * self.ppp);
    }

    fn held(&self, s: &mut Stand) {
        let t = self.table;
        let Some(h) = t.held else { return };
        let up = t.at.seats[h.white as usize].up;
        let p = match h.over {
            Some((x, y)) => t.at.point(x, y),
            None => [h.at[0] + up[0] * AHEAD, h.at[1] + up[1] * AHEAD],
        };
        self.stone(s, self.px(p), h.white, 650.0, 9.0 * self.ppp);
    }

    /// The computer's arms: a sleeve, a forearm and a hand, pinned at the elbow and the wrist.
    /// A computer's sleeve (kasuri, with a darker cuff) and its forearm: a tapered cut-out, its two
    /// edges drawn in pen, as a jointed paper figure's limb is.
    fn sleeve_and_forearm(
        &self,
        s: &mut Stand,
        seat: usize,
        joints: [[f32; 2]; 3],
        scale: f32,
        lift: f32,
    ) {
        let k = self.ppp;
        let [sh, el, wrist] = joints;
        // the forearm first, from inside the sleeve, so the cuff hides where it begins
        let dir = norm([wrist[0] - el[0], wrist[1] - el[1]]);
        let side = [-dir[1], dir[0]];
        let start = [el[0] - dir[0] * scale * 0.5, el[1] - dir[1] * scale * 0.5];
        let along = |t: f32, w: f32| {
            let c = lerp(start, wrist, t);
            (
                [c[0] + side[0] * w, c[1] + side[1] * w],
                [c[0] - side[0] * w, c[1] - side[1] * w],
            )
        };
        // wide at the elbow, a swell of muscle, narrow at the wrist
        let widths = [(0.0, 0.42), (0.18, 0.5), (0.55, 0.36), (1.0, 0.24)];
        let mut left = Vec::with_capacity(4);
        let mut right = Vec::with_capacity(4);
        for (t, w) in widths {
            let (a, b) = along(t, w * scale);
            left.push(a);
            right.push(b);
        }
        let mut outline = left.clone();
        outline.extend(right.iter().rev());
        s.piece(
            &outline,
            el,
            0.0,
            Look::inked(0.82, Ink::Hatch, 0.12, 92.0),
            lift + 2.0 * k,
        );
        for edge in [&left, &right] {
            for w in edge.windows(2) {
                s.strip(w[0], w[1], 1.7 * k, Look::plain(0.15, 96.0), 1.0);
            }
        }
        // the sleeve over it, kasuri, ending in a darker cuff just past the elbow
        let cuff_at = lerp(sh, el, 1.08);
        let sleeve = bar(sh, cuff_at, scale * 1.9);
        let tone = if seat == 0 { 0.2 } else { 0.42 };
        s.piece(
            &sleeve,
            sh,
            0.3,
            Look::inked(tone, Ink::Kasuri, 0.5, 90.0 + seat as f32),
            lift + 4.0 * k,
        );
        let cuff = bar(lerp(sh, el, 1.0), cuff_at, scale * 1.95);
        s.flat(
            &cuff,
            cuff_at,
            Look::plain(tone * 0.5, 95.0 + seat as f32),
            1.0,
        );
    }

    fn arms(&self, s: &mut Stand) {
        let t = self.table;
        let k = self.ppp;
        for seat in 0..2 {
            let a = &t.arms[seat];
            if a.away() {
                continue;
            }
            let place = &t.at.seats[seat];
            let sh = self.px(place.shoulder);
            let el = self.px(a.elbow);
            let hd = self.px(a.hand);
            let lift = (a.lift as f32 * 0.6 + 6.0) * k;
            let scale = (t.at.stone_r as f32 * 2.0 * k).max(14.0 * k);
            let wrist = lerp(el, hd, 0.86);
            self.sleeve_and_forearm(s, seat, [sh, el, wrist], scale, lift);
            let dir = norm([hd[0] - wrist[0], hd[1] - wrist[1]]);
            let side = [-dir[1], dir[0]];
            let pw = scale * 0.5;
            let palm = [
                [wrist[0] - side[0] * pw, wrist[1] - side[1] * pw],
                [wrist[0] + side[0] * pw * 1.1, wrist[1] + side[1] * pw * 1.1],
                [hd[0] + side[0] * pw * 0.5, hd[1] + side[1] * pw * 0.5],
                [
                    hd[0] + dir[0] * scale * 0.55 + side[0] * pw * 0.2,
                    hd[1] + dir[1] * scale * 0.55 + side[1] * pw * 0.2,
                ],
                [
                    hd[0] + dir[0] * scale * 0.5 - side[0] * pw * 0.25,
                    hd[1] + dir[1] * scale * 0.5 - side[1] * pw * 0.25,
                ],
                [hd[0] - side[0] * pw * 0.6, hd[1] - side[1] * pw * 0.6],
            ];
            if a.holding {
                let stone_at = [hd[0] + dir[0] * scale * 0.35, hd[1] + dir[1] * scale * 0.35];
                self.stone(s, stone_at, seat == 1, 640.0 + seat as f32, lift);
            }
            s.piece(
                &palm,
                hd,
                0.0,
                Look::inked(0.84, Ink::None, 0.0, 93.0 + seat as f32),
                lift,
            );
            // the knuckles' line, in pen
            let kn = lerp(wrist, hd, 0.55);
            s.strip(
                [kn[0] - side[0] * pw * 0.6, kn[1] - side[1] * pw * 0.6],
                [kn[0] + side[0] * pw * 0.7, kn[1] + side[1] * pw * 0.7],
                0.7 * k,
                Look::plain(0.2, 94.0),
                0.8,
            );
        }
    }

    /// At the end, the winner's seal stamped by their edge (a jigo stamps both).
    fn seal(&self, s: &mut Stand) {
        let t = self.table;
        let Some(c) = t.result() else { return };
        let k = self.ppp;
        for seat in 0..2 {
            let won = match c.winner() {
                Some(w) => w.index() == seat,
                None => true,
            };
            if !won {
                continue;
            }
            let place = &t.at.seats[seat];
            let mid = lerp(self.px(place.lid), self.px(place.bowl), 0.5);
            let r = place.r as f32 * k * 0.34;
            let (sa, ca) = (place.angle as f32).sin_cos();
            let rot = |x: f32, y: f32| [mid[0] + x * ca - y * sa, mid[1] + x * sa + y * ca];
            let sq = [rot(-r, -r), rot(r, -r), rot(r, r), rot(-r, r)];
            s.piece(
                &sq,
                mid,
                place.angle as f32,
                Look::inked(0.14, Ink::Hatch, 0.25, 95.0),
                2.0 * k,
            );
            let r2 = r * 0.7;
            let inner = [rot(-r2, -r2), rot(r2, -r2), rot(r2, r2), rot(-r2, r2)];
            s.flat(&inner, mid, Look::inked(0.8, Ink::None, 0.0, 96.0), 1.0);
            // the seal's cut: a stone's circle in the middle
            s.disc(mid, [r * 0.42, r * 0.42], 0.0, Look::plain(0.14, 97.0), 0.0);
        }
    }

    /// The three small boards that choose the size, the chosen one lifted.
    fn size_tiles(&self, s: &mut Stand) {
        let at: &Layout = &self.table.at;
        let k = self.ppp;
        if matches!(self.table.stage, Stage::Count { .. }) {
            // the tally lies where they were
            return;
        }
        for (i, c) in at.sizes.iter().enumerate() {
            let lines = [9usize, 13, 19][i];
            let c = self.px(*c);
            let r = at.size_r as f32 * k;
            let chosen = lines == at.lines;
            let sq = [
                [c[0] - r, c[1] - r],
                [c[0] + r, c[1] - r],
                [c[0] + r, c[1] + r],
                [c[0] - r, c[1] + r],
            ];
            let lift = if chosen { 5.0 * k } else { 1.2 * k };
            s.piece(
                &sq,
                c,
                1.57,
                Look::inked(BOARD, Ink::Grain, 0.4, 70.0 + i as f32),
                lift,
            );
            let inset = r * 0.8;
            let ink = Look::plain(0.15, 72.0);
            for j in 0..lines {
                let f = -inset + 2.0 * inset * j as f32 / (lines - 1) as f32;
                let w = (0.35 * k).max(0.5);
                s.strip(
                    [c[0] + f, c[1] - inset],
                    [c[0] + f, c[1] + inset],
                    w,
                    ink,
                    0.8,
                );
                s.strip(
                    [c[0] - inset, c[1] + f],
                    [c[0] + inset, c[1] + f],
                    w,
                    ink,
                    0.8,
                );
            }
        }
    }
}

fn stone_look(white: bool, seed: f32) -> Look {
    if white {
        Look::inked(SHELL, Ink::Shell, 1.0, seed)
    } else {
        Look::inked(SLATE, Ink::Slate, 1.0, seed)
    }
}

fn lerp(a: [f32; 2], b: [f32; 2], t: f32) -> [f32; 2] {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
}

fn norm(v: [f32; 2]) -> [f32; 2] {
    let l = v[0].hypot(v[1]).max(1e-4);
    [v[0] / l, v[1] / l]
}

/// The star points of a board of `n` lines.
pub fn stars(n: usize) -> Vec<(usize, usize)> {
    match n {
        19 => [3, 9, 15]
            .iter()
            .flat_map(|&x| [3, 9, 15].iter().map(move |&y| (x, y)))
            .collect(),
        13 => vec![(3, 3), (9, 3), (3, 9), (9, 9), (6, 6)],
        9 => vec![(2, 2), (6, 2), (2, 6), (6, 6), (4, 4)],
        _ => Vec::new(),
    }
}
