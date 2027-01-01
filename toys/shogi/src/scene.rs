//! The picture as blocks to carve, as a printer's designer drew it for the carver: the bare washi with an
//! indigo bokashi wiped in from each player's edge, a vermilion one rubbed round the stand of the side to
//! move, the board and the stands (`furniture.rs`), the lacquered lines raised, the boxwood pieces in flat
//! colour inside the key block's heavy line, their names in black and their promoted sides in red, and each
//! seat's figure in its cartouche (`actor.rs`), awake on its move. Brass dust goes only where an Osaka
//! printer glued it: the cartouches' frames, an actor's robe and fan, the rim of the stand of the side to
//! move. Everything is laid in the table's frame (`layout.rs`) and turned onto the screen.

use crate::actor::{Actor, Pose, PERSON};
use crate::carve::{Block, Carver, Cut, Lay, Shape};
use crate::game::{sq_at, xy, Color, Kind, Piece, HAND};
use crate::layout::{view, Layout};
use crate::table::{Place, Table};
use std::f64::consts::PI;

/// The faces sheet's cell for a piece's kind (`tools/toys/shogi/glyphs.py`'s FACES): the king's two
/// names go to the two sides as diagrams give them, 玉将 to Black, 王将 to White.
pub fn face(k: Kind, c: Color) -> u8 {
    match k {
        Kind::King => match c {
            Color::Black => 1,
            Color::White => 0,
        },
        Kind::Rook => 2,
        Kind::Bishop => 3,
        Kind::Gold => 4,
        Kind::Silver => 5,
        Kind::Knight => 6,
        Kind::Lance => 7,
        Kind::Pawn => 8,
        Kind::Dragon => 9,
        Kind::Horse => 10,
        Kind::ProSilver => 11,
        Kind::ProKnight => 12,
        Kind::ProLance => 13,
        Kind::ProPawn => 14,
    }
}

/// The layers, back to front.
pub(crate) const GROUND: usize = 0;
pub(crate) const LINES: usize = 1;
pub(crate) const PIECES: usize = 2;
pub(crate) const MARKS: usize = 3;
pub(crate) const MOVING: usize = 4;
pub(crate) const TOP: usize = 5;

/// Lays the picture into the carver's cuts, in pixels.
pub struct Scene<'a> {
    pub c: &'a mut Carver,
    pub l: Layout,
    pub ppp: f64,
}

impl Scene<'_> {
    pub(crate) fn px(&self, p: [f64; 2]) -> [f32; 2] {
        let s = self.l.to_screen(p);
        [(s[0] * self.ppp) as f32, (s[1] * self.ppp) as f32]
    }
    pub(crate) fn len(&self, v: f64) -> f32 {
        (v * self.ppp) as f32
    }
    fn angle(&self, a: f64) -> f32 {
        self.l.screen_angle(a) as f32
    }
    /// A shape in the table's frame: centre, half size (points), angle.
    pub(crate) fn shape(&self, s: Shape, at: [f64; 2], half: [f64; 2], a: f64) -> Cut {
        Cut::new(
            s,
            self.px(at),
            [self.len(half[0]), self.len(half[1])],
            self.angle(a),
        )
    }
    pub(crate) fn put(&mut self, layer: usize, lay: Lay, cut: Cut) {
        self.c.cut(layer, lay, cut);
    }

    /// Seat `seat`'s point for seat 0's.
    pub(crate) fn seat_point(&self, seat: usize, p: [f64; 2]) -> [f64; 2] {
        if seat == 0 {
            p
        } else {
            self.l.mirror(p)
        }
    }

    /// The ground: bare paper, and from each player's edge an indigo bokashi wiped in toward the board,
    /// the same for both (the table is the same from either side). Whose move it is is a small thing at
    /// that player's right hand: their stand (`stand`).
    pub fn ground(&mut self, lit: Option<usize>) {
        let [w, _] = self.l.table;
        let [_, sy, _, sh] = self.l.strip;
        for seat in 0..2 {
            // the band's full edge is its -y: turned to face the player's edge
            let mid = self.seat_point(seat, [w * 0.5, sy + sh * 0.5 + sh * 0.04]);
            let a = if seat == 0 { PI } else { 0.0 };
            let band = self.shape(Shape::Box(0.0), mid, [w * 0.6, sh * 0.54], a);
            self.put(
                GROUND,
                Lay::Ink,
                band.ink(Block::Ai, 1.0).fade(0.22).soft(0.5),
            );
        }
        self.board();
        for seat in 0..2 {
            self.stand(seat, lit == Some(seat));
        }
    }

    /// The board's lacquered lines (raised: the emboss block too) and its four stars.
    pub fn lines(&mut self) {
        let (g, sq) = (self.l.grid, self.l.sq);
        let gs = [sq[0] * 9.0, sq[1] * 9.0];
        for i in 0..10 {
            let thick = if i == 0 || i == 9 { 0.9 } else { 0.5 };
            let x = g[0] + sq[0] * i as f64;
            let v = self.shape(
                Shape::Box(0.0),
                [x, g[1] + gs[1] * 0.5],
                [thick, gs[1] * 0.5 + thick],
                0.0,
            );
            self.put(
                LINES,
                Lay::Ink,
                v.ink(Block::Sumi, 0.92).ink(Block::Emboss, 0.6),
            );
            let y = g[1] + sq[1] * i as f64;
            let hz = self.shape(
                Shape::Box(0.0),
                [g[0] + gs[0] * 0.5, y],
                [gs[0] * 0.5 + thick, thick],
                0.0,
            );
            self.put(
                LINES,
                Lay::Ink,
                hz.ink(Block::Sumi, 0.92).ink(Block::Emboss, 0.6),
            );
        }
        for (i, j) in [(3, 3), (6, 3), (3, 6), (6, 6)] {
            let at = [g[0] + sq[0] * i as f64, g[1] + sq[1] * j as f64];
            let star = self.shape(Shape::Oval, at, [sq[0] * 0.06, sq[0] * 0.06], 0.0);
            self.put(
                LINES,
                Lay::Ink,
                star.ink(Block::Sumi, 1.0).ink(Block::Emboss, 0.6),
            );
        }
    }

    /// A square tinted (the last move, a king in check), as seen from seat 0.
    pub fn tint(&mut self, t: &Table, sq: u8, v: f32, round: bool) {
        let (x, y) = xy(sq);
        let (vx, vy) = view(t.bottom, x, y);
        let at = self.l.cell(vx, vy);
        let s = self.l.sq;
        let cut = if round {
            self.shape(Shape::Oval, at, [s[0] * 0.62, s[1] * 0.62], 0.0)
                .soft(self.len(s[0] * 0.25))
        } else {
            self.shape(Shape::Box(0.0), at, [s[0] * 0.44, s[1] * 0.44], 0.0)
                .soft(self.len(1.0))
        };
        self.put(LINES, Lay::Ink, cut.ink(Block::Beni, v));
    }

    /// A move's mark on a square: a vermilion dot.
    pub fn mark(&mut self, t: &Table, sq: u8, take: bool) {
        let (x, y) = xy(sq);
        let (vx, vy) = view(t.bottom, x, y);
        let at = self.l.cell(vx, vy);
        let r = self.l.sq[0] * if take { 0.2 } else { 0.13 };
        let dot = self.shape(Shape::Oval, at, [r, r], 0.0).soft(self.len(0.9));
        self.put(MARKS, Lay::Ink, dot.ink(Block::Beni, 0.95));
    }

    /// One piece at a table point, pointing away from the seat that owns it (`up` the angle of its
    /// point), lifted `lift` (0 to 1).
    #[allow(clippy::too_many_arguments)] // a piece is all of these
    pub fn piece(
        &mut self,
        layer: usize,
        at: [f64; 2],
        p: Piece,
        up: f64,
        lift: f64,
        with_face: bool,
    ) {
        let size = self.l.piece_size(p.kind);
        let grow = 1.0 + 0.1 * lift;
        let half = [size[0] * 0.5 * grow, size[1] * 0.5 * grow];
        // the side seen below the face: the piece's thickness, toward the bottom of the screen
        let thick = size[1] * 0.09;
        let side_at = [at[0], at[1] + thick];
        let shadow_at = [
            at[0] + size[0] * (0.05 + 0.12 * lift),
            at[1] + thick + size[1] * 0.25 * lift,
        ];
        if lift > 0.0 {
            // lifted, it casts a flat shadow of pale ink, as a print draws one
            let shadow_layer = if layer == PIECES { LINES } else { MARKS };
            let sh = self
                .shape(Shape::Piece, shadow_at, half, up)
                .ink(Block::Usuzumi, 0.5)
                .soft(self.len(0.8));
            self.put(shadow_layer, Lay::Ink, sh);
        }
        let key = self.len(1.25);
        let wobble = self.len(0.3);
        let line = |s: &Self, c: [f64; 2]| {
            let mut cut = s
                .shape(Shape::Piece, c, half, up)
                .ink(Block::Sumi, 1.0)
                .knife(wobble);
            cut.half = [cut.half[0] + key, cut.half[1] + key];
            cut
        };
        let edge = line(self, side_at);
        self.put(layer, Lay::Over, edge);
        let edge = line(self, at);
        self.put(layer, Lay::Over, edge);
        // the side: the boxwood under a band of the board's yellow, flat (no shading: a print has none)
        let side = self
            .shape(Shape::Piece, side_at, half, up)
            .ink(Block::Tsuge, 1.0)
            .ink(Block::Kaya, 0.75);
        self.put(layer, Lay::Over, side);
        let top = self
            .shape(Shape::Piece, at, half, up)
            .ink(Block::Tsuge, 1.0);
        self.put(layer, Lay::Over, top);
        if !with_face {
            return;
        }
        // the name sits a little toward the base, as written on the wood
        let shift = size[1] * 0.07 * grow;
        let fc = [at[0] - up.sin() * shift, at[1] + up.cos() * shift];
        let fw = size[0] * 0.31 * grow;
        let ink = if p.kind.is_promoted() {
            Block::Beni
        } else {
            Block::Sumi
        };
        let name = self
            .shape(Shape::Face(face(p.kind, p.color)), fc, [fw, fw * 2.0], up)
            .ink(ink, 1.0)
            .soft(1.0);
        self.put(layer, Lay::Ink, name);
    }
}

/// The angle a colour's pieces point at (away from their player).
fn point_of(t: &Table, c: Color) -> f64 {
    if t.seat_of(c) == 0 {
        0.0
    } else {
        PI
    }
}

/// Where a place is on the table, now.
pub fn place_at(t: &Table, l: &Layout, p: Place, count_on_stand: usize) -> [f64; 2] {
    match p {
        Place::Square(sq) => {
            let (x, y) = xy(sq);
            let (vx, vy) = view(t.bottom, x, y);
            l.cell(vx, vy)
        }
        Place::Stand(c, i) => {
            let seat = t.seat_of(c);
            let n = count_on_stand.max(1);
            let q = l.stand_slot(i, n - 1, n);
            if seat == 0 {
                q
            } else {
                l.mirror(q)
            }
        }
        Place::Point(q) => q,
    }
}

/// The whole picture of the table at `now`.
pub fn lay(s: &mut Scene, t: &Table, now: f64) {
    let playing = t.end().is_none();
    let winner = t.end().and_then(|e| e.winner()).map(|w| t.seat_of(w));
    // the side to move is lit; when the game is over, none (the winner's actor says it)
    let lit = playing.then(|| t.seat_of(t.game.pos.side));
    s.ground(lit);
    s.lines();
    if let Some(m) = t.last {
        s.tint(t, m.to, 0.28, false);
    }
    let pos = &t.game.pos;
    if pos.in_check() {
        if let Some(k) = pos.king(pos.side) {
            s.tint(t, k, 0.75, true);
        }
    }
    board_pieces(s, t, now, playing);
    stands(s, t, now);
    held(s, t);
    moving(s, t, now);
    chosen(s, t);
    cartouches(s, t, now, winner);
}

/// The pieces lying on the board, but those moving, held or waiting on a promotion.
fn board_pieces(s: &mut Scene, t: &Table, now: f64, playing: bool) {
    let pos = &t.game.pos;
    let held_from = t.held.as_ref().map(|h| h.from);
    let choice_from = t.choice.map(|c| c.plain.from);
    for sq in 0..81u8 {
        let Some(p) = pos.at(sq) else { continue };
        if t.motions
            .iter()
            .any(|m| m.to == Place::Square(sq) && now < m.start + m.dur)
        {
            continue;
        }
        if held_from == Some(Place::Square(sq))
            && t.held.as_ref().is_some_and(|h| h.finger.is_some())
        {
            continue;
        }
        if choice_from == Some(crate::game::From::Board(sq)) {
            continue;
        }
        // the piece a promotion's choice would take lies under the hand that holds the mover over it
        if t.choice.is_some_and(|c| c.plain.to == sq) {
            continue;
        }
        let at = place_at(t, &s.l, Place::Square(sq), 0);
        let lifted = held_from == Some(Place::Square(sq));
        let mut up = point_of(t, p.color);
        // the mated king lies down
        if !playing
            && p.kind == Kind::King
            && t.end().and_then(|e| e.winner()) == Some(p.color.other())
            && matches!(t.end(), Some(crate::game::End::Mate { .. }))
        {
            up += PI * 0.42;
        }
        let layer = if lifted { MOVING } else { PIECES };
        s.piece(layer, at, p, up, if lifted { 0.6 } else { 0.0 }, true);
    }
}

/// A lifted piece's moves, and the piece under the finger.
fn held(s: &mut Scene, t: &Table) {
    let pos = &t.game.pos;
    if let Some(h) = &t.held {
        for m in &h.moves {
            s.mark(t, m.to, pos.at(m.to).is_some());
        }
        if h.finger.is_some() {
            let up = point_of(t, h.piece.color);
            s.piece(TOP, h.at, h.piece, up, 1.0, true);
        }
    }
}

fn moving(s: &mut Scene, t: &Table, now: f64) {
    for m in &t.motions {
        let from = place_at(t, &s.l, m.from, 1);
        let to = place_at(t, &s.l, m.to, stand_count(t, m.to));
        let u = m.along(now);
        let at = [
            from[0] + (to[0] - from[0]) * u,
            from[1] + (to[1] - from[1]) * u,
        ];
        let lift = m.lift * (u * PI).sin().max(0.0);
        let shown = if u > 0.5 { m.becomes } else { m.piece.kind };
        let piece = Piece::new(shown, m.piece.color);
        let owner = match m.to {
            Place::Stand(c, _) => c,
            _ => m.piece.color,
        };
        let up = point_of(t, owner);
        s.piece(MOVING, at, piece, up, lift, true);
    }
}

/// The promotion offered: the piece held over its square, and beside it a panel of its own holding both
/// its faces, the promoted one nearer the board's middle.
fn chosen(s: &mut Scene, t: &Table) {
    if let Some(c) = t.choice {
        let up = point_of(t, c.piece.color);
        let to = place_at(t, &s.l, Place::Square(c.plain.to), 0);
        s.piece(MOVING, to, c.piece, up, 0.3, true);
        let (mid, half) = t.choice_panel(&s.l, &c);
        let r = s.len(s.l.sq[0] * 0.12);
        let frame = s
            .shape(
                Shape::Box(r * 1.5),
                mid,
                [half[0] + 3.5, half[1] + 3.5],
                0.0,
            )
            .ink(Block::Brass, 1.0)
            .ink(Block::Kaya, 0.5);
        s.put(TOP, Lay::Over, frame);
        let edge = s.shape(Shape::Box(r), mid, [half[0] + 0.9, half[1] + 0.9], 0.0);
        s.put(TOP, Lay::Over, edge.ink(Block::Sumi, 1.0));
        let paper = s.shape(Shape::Box(r), mid, half, 0.0);
        s.put(TOP, Lay::Over, paper);
        let [pa, pb] = t.choice_points(&s.l, &c);
        let promoted = Piece::new(
            c.piece.kind.promoted().unwrap_or(c.piece.kind),
            c.piece.color,
        );
        s.piece(TOP, pa, promoted, up, 0.0, true);
        s.piece(TOP, pb, c.piece, up, 0.0, true);
    }
}

/// How many pieces of a hand kind lie on a stand now (the one arriving counted in).
fn stand_count(t: &Table, p: Place) -> usize {
    match p {
        Place::Stand(c, i) => t.game.pos.hands[c.index()][i] as usize,
        _ => 1,
    }
}

fn stands(s: &mut Scene, t: &Table, now: f64) {
    for c in [Color::Black, Color::White] {
        let seat = t.seat_of(c);
        for (i, &n) in t.game.pos.hands[c.index()].iter().enumerate() {
            let arriving = t
                .motions
                .iter()
                .filter(|m| m.to == Place::Stand(c, i) && now < m.start + m.dur)
                .count();
            let leaving = usize::from(
                t.held
                    .as_ref()
                    .is_some_and(|h| h.from == Place::Stand(c, i) && h.finger.is_some())
                    || t.choice
                        .is_some_and(|ch| ch.plain.from == crate::game::From::Hand(HAND[i])),
            );
            let lying = (n as usize).saturating_sub(arriving + leaving);
            for k in 0..lying {
                let q = s.l.stand_slot(i, k, n as usize);
                let at = if seat == 0 { q } else { s.l.mirror(q) };
                let lifted = leaving == 0
                    && k + 1 == lying
                    && t.held
                        .as_ref()
                        .is_some_and(|h| h.from == Place::Stand(c, i));
                let p = Piece::new(HAND[i], c);
                let layer = if lifted { MOVING } else { PIECES };
                // only the top of a fanned group shows its name; the rest are its edges beneath
                let top = k + 1 == lying;
                s.piece(
                    layer,
                    at,
                    p,
                    point_of(t, c),
                    if lifted { 0.6 } else { 0.0 },
                    top,
                );
            }
        }
    }
}

/// How the mie goes, `e` seconds after the mating move landed: the cartouche grows to fill the winner's
/// side (0 to 1), then the head snaps and the eyes cross on the tsuke's last blow (0 to 1).
pub fn mie_at(e: f64) -> (f64, f64) {
    let ease = |a: f64, b: f64| {
        let u = ((e - a) / (b - a)).clamp(0.0, 1.0);
        u * u * (3.0 - 2.0 * u)
    };
    let grow = ease(0.25, 0.75);
    // a little past, then back: the pose held
    let over = (grow * PI).sin() * 0.06;
    (grow + over, ease(1.05, 1.15))
}

/// Where the winner's actor strikes its mie (seat 0's side): the room left of their stand, from the board's
/// front to the seat's edge, never over the board or the stand (the pieces they took stay in sight); its
/// middle, half height and width for its height. The seat's edge keeps 50 points clear (the far seat's is
/// the screen's top, its buttons there; the near seat's the home bar).
pub fn mie_panel(l: &Layout) -> ([f64; 2], f64, f64) {
    let [_, h] = l.table;
    let [_, sy, _, _] = l.strip;
    let top = sy + l.sq[0] * 0.32 + l.sq[0] * 0.25;
    let bottom = (h - 50.0).max(top + 20.0);
    let k = (bottom - top) * 0.5;
    // the brass frame reaches 0.07 of the height past the ground on each side
    let left = l.sq[0] * 0.3 + 6.0 + k * 0.07;
    let right = l.stand[0] - l.sq[0] * 0.2 - k * 0.07;
    let half_w = ((right - left) * 0.5).max(1.0);
    (
        [(left + right) * 0.5, (top + bottom) * 0.5],
        k,
        (half_w / k.max(1.0)).min(2.6),
    )
}

/// How awake each seat's figure is (0 to 1): the side to move wakes over a moment from when the move
/// before it landed, the other settles to rest; at the end the winner stays awake, the beaten at rest.
fn awake(t: &Table, now: f64, seat: usize, winner: Option<usize>) -> f64 {
    if t.end().is_some() {
        return if winner == Some(seat) { 1.0 } else { 0.0 };
    }
    let u = ((now - t.turned_at) / 0.3).clamp(0.0, 1.0);
    let u = u * u * (3.0 - 2.0 * u);
    if t.seat_of(t.game.pos.side) == seat {
        u
    } else {
        1.0 - u
    }
}

/// Each seat's figure in its cartouche: the toy's an actor, its role the toy's strength; a person's a
/// townsman of the arcade, plainer. The one whose move it is is awake. When a game is won by mate, the
/// winner's figure strikes a mie across their side as the hero.
fn cartouches(s: &mut Scene, t: &Table, now: f64, winner: Option<usize>) {
    let mated = matches!(t.end(), Some(crate::game::End::Mate { .. }));
    let e = t.ended.map_or(0.0, |at| (now - at).max(0.0));
    let thinking = t.end().is_none() && t.toy_to_move() && t.held.is_none();
    for seat in 0..2 {
        let hero = mated && winner == Some(seat);
        let [x, y, w, h] = s.l.cartouche;
        let small = (
            s.seat_point(seat, [x + w * 0.5, y + h * 0.5]),
            h * 0.5,
            w / h,
        );
        let (mut mid, mut k, aspect) = small;
        let mut pose = Pose {
            role: if t.human[seat] {
                PERSON
            } else {
                t.strength[seat].min(2)
            },
            awake: awake(t, now, seat, winner),
            look: if thinking && t.seat_of(t.game.pos.side) == seat {
                [0.0, -1.0]
            } else if mated && winner != Some(seat) {
                // the beaten actor looks down, away from the board
                [0.0, 1.0]
            } else {
                [0.0, 0.0]
            },
            mie: 0.0,
            spread: 0.0,
            room: aspect,
        };
        let mut layer = LINES;
        let mut aspect = aspect;
        if hero {
            let (grow, snap) = mie_at(e);
            let (big, bk, wide) = mie_panel(&s.l);
            let big = s.seat_point(seat, big);
            mid = [
                mid[0] + (big[0] - mid[0]) * grow,
                mid[1] + (big[1] - mid[1]) * grow,
            ];
            k += (bk - k) * grow;
            aspect += (wide - aspect) * grow;
            pose = Pose {
                role: 2,
                awake: 1.0,
                look: [0.0, 0.0],
                mie: snap,
                spread: grow.min(1.0),
                room: aspect,
            };
            layer = TOP;
        }
        let up = if seat == 0 { 0.0 } else { PI };
        let mut a = Actor {
            s,
            layer,
            mid,
            k,
            up,
        };
        a.cartouche(aspect, pose.role);
        a.draw(pose);
    }
}

/// The table point of a square's middle (for plans and the demo), as seen from seat 0.
pub fn square_point(t: &Table, l: &Layout, file: i32, rank: i32) -> Option<[f64; 2]> {
    let sq = sq_at(9 - file, rank - 1)?;
    Some(place_at(t, l, Place::Square(sq), 0))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The winner's actor fills their side of the table beside their stand, never covering the board or the stand, on a phone, an iPad,
    /// a small phone and on its side.
    #[test]
    fn the_mie_keeps_off_the_board() {
        for size in [
            [390.0, 844.0],
            [1024.0, 1366.0],
            [375.0, 667.0],
            [844.0, 390.0],
        ] {
            let l = Layout::new(size);
            let (mid, k, aspect) = mie_panel(&l);
            // the cartouche's brass frame reaches 0.07 past its ground
            let top = mid[1] - k * 1.07;
            let board = l.grid[1] + l.sq[1] * 9.0 + l.border + l.sq[0] * 0.32;
            assert!(top > board, "{size:?}: {top} over the board's {board}");
            assert!(
                mid[1] + k * 1.07 < l.table[1] - 40.0,
                "{size:?}: off the edge"
            );
            let half_w = k * (aspect + 0.07);
            assert!(mid[0] - half_w > 0.0 && mid[0] + half_w < l.table[0]);
            // the stand and the pieces on it stay in sight
            assert!(mid[0] + half_w < l.stand[0], "{size:?}: over the stand");
            assert!(k > l.sq[1] * 1.3, "{size:?}: a mie that reads");
        }
    }

    /// The mie grows, holds and never shrinks back, and the eyes cross only once it has grown.
    #[test]
    fn the_mie_grows_then_holds() {
        let mut last = 0.0;
        for i in 0..60 {
            let (grow, snap) = mie_at(i as f64 * 0.05);
            assert!(grow + 0.07 >= last && (0.0..=1.07).contains(&grow));
            if snap > 0.0 {
                assert!(grow > 0.99);
            }
            last = grow;
        }
        assert_eq!(mie_at(3.0), (1.0, 1.0));
    }
}
