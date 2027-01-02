//! Fingers at the table. A finger in an empty seat's strip along its edge sits a person down there; a
//! finger on a tile of a person's hand picks it up, and let go over the board it goes on the open end
//! nearest (if it fits there); a tap on a tile that fits only one way lays it, one that fits both ends is
//! chosen and a tap on either end's glow lays it there. Who can't go knocks with a tap anywhere. With two or
//! more people at the table their tiles stand on edge facing them, and a touch on their own row turns
//! them up for a moment.

use crate::game::{End, Laid, Move, Tile};
use crate::layout::Place;
use crate::table::Sit;
use crate::{Dominoes, Drag};
use toy_kit::{Ctx, Phase, PointerEvent};

/// How long a touched row stands shown (s).
const PEEK: f64 = 2.5;

impl Dominoes {
    /// Whether a person's tiles are shown face up now.
    pub(crate) fn shown(&self, s: usize) -> bool {
        self.play.people() <= 1
            || self.peek[s] > self.t
            || self.drag.is_some_and(|d| d.seat == s)
            || self.play.counting().is_some()
    }

    /// The tile of seat `s`'s hand under a point.
    fn tile_at(&self, s: usize, p: [f64; 2]) -> Option<Tile> {
        let hand = &self.play.game.hand.hands[s];
        let n = hand.len();
        // the nearest whose box holds it, a little generously
        (0..n)
            .filter_map(|k| {
                let q = self.layout.in_hand(s, k, n, 0.0);
                let pad = q.w * 0.18;
                q.contains(p, pad)
                    .then(|| ((q.c[0] - p[0]).hypot(q.c[1] - p[1]), hand[k]))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|x| x.1)
    }

    /// The tile as it would lie on `end` now.
    pub(crate) fn laid(&self, s: usize, t: Tile, end: End) -> Laid {
        let (inner, outer) = match self.play.game.hand.ends {
            None => (t.0, t.1),
            Some(e) => {
                let n = e[end as usize];
                (n, t.other(n))
            }
        };
        Laid {
            tile: t,
            arm: end,
            inner,
            outer,
            by: s,
        }
    }

    /// Where `t` would lie on each end it fits.
    pub(crate) fn ghosts(&self, s: usize, t: Tile) -> Vec<(End, Place)> {
        let h = &self.play.game.hand;
        h.fits(t)
            .into_iter()
            .map(|e| (e, self.layout.ghost(&h.line, self.laid(s, t, e))))
            .collect()
    }

    fn lay(&mut self, ctx: &mut Ctx, s: usize, t: Tile, end: End, from: Option<Place>) {
        if self.play.person(s, Move::Play(t, end), from, &self.layout) {
            self.chosen = None;
            ctx.haptic();
        }
    }

    pub(crate) fn on_pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        let p = [e.x, e.y];
        if !(p[0].is_finite() && p[1].is_finite() && e.t.is_finite()) {
            return;
        }
        match e.phase {
            Phase::Down => {
                self.stir = self.stir.rotate_left(7)
                    ^ ((e.t * 1e4) as u64)
                    ^ ((p[0] * 7.0) as u64).wrapping_mul(31)
                    ^ ((p[1] * 13.0) as u64).wrapping_mul(131);
                self.down(ctx, &e, p)
            }
            Phase::Move => {
                if let Some(d) = self.drag.as_mut().filter(|d| d.id == e.id) {
                    d.at = p;
                    if (p[0] - d.from[0]).hypot(p[1] - d.from[1]) > 10.0 {
                        d.moved = true;
                    }
                }
            }
            Phase::Up | Phase::Cancel => {
                let Some(d) = self.drag.filter(|d| d.id == e.id) else {
                    return;
                };
                self.drag = None;
                if e.phase == Phase::Cancel {
                    return;
                }
                if d.moved {
                    self.drop_tile(ctx, d, p);
                } else if !d.hidden {
                    self.tap_tile(ctx, d.seat, d.tile);
                }
            }
        }
    }

    fn down(&mut self, ctx: &mut Ctx, e: &PointerEvent, p: [f64; 2]) {
        if self.match_touch(e) || !self.round.playing() {
            return;
        }
        let strip = self.layout.strip_at(p);
        if let Some(s) = strip {
            if self.play.sit[s] == Sit::Toy {
                self.sit(s);
                ctx.haptic();
            }
        }
        let person = |s: &usize| self.play.sit[*s] == Sit::Person;
        let only = (0..4).filter(person).collect::<Vec<_>>();
        let owner = strip
            .filter(person)
            .or_else(|| self.play.persons_turn())
            .or_else(|| (only.len() == 1).then(|| only[0]));
        let Some(o) = owner else {
            return;
        };
        let hidden = !self.shown(o);
        if hidden && strip == Some(o) {
            self.peek[o] = self.t + PEEK;
        }
        if self.play.persons_turn() != Some(o) || self.drag.is_some() {
            return;
        }
        if let Some(t) = self.tile_at(o, p) {
            self.drag = Some(Drag {
                id: e.id,
                seat: o,
                tile: t,
                at: p,
                from: p,
                moved: false,
                hidden,
            });
            return;
        }
        if let Some((cs, ct)) = self.chosen {
            if cs == o {
                let near = self
                    .ghosts(o, ct)
                    .into_iter()
                    .filter(|(_, g)| g.contains(p, g.w * 0.8))
                    .map(|(e, _)| e)
                    .next();
                if let Some(end) = near {
                    self.lay(ctx, o, ct, end, None);
                    return;
                }
            }
        }
        let h = &self.play.game.hand;
        if !h.can_go() {
            // knock (or, in the draw game, take a sleeping tile)
            let m = h.moves()[0];
            self.play.person(o, m, None, &self.layout);
        }
    }

    fn tap_tile(&mut self, ctx: &mut Ctx, s: usize, t: Tile) {
        let ends = self.play.game.hand.fits(t);
        match ends.len() {
            0 => {}
            1 => self.lay(ctx, s, t, ends[0], None),
            _ => {
                if self.chosen == Some((s, t)) {
                    self.lay(ctx, s, t, End::A, None);
                } else {
                    self.chosen = Some((s, t));
                }
            }
        }
    }

    fn drop_tile(&mut self, ctx: &mut Ctx, d: Drag, p: [f64; 2]) {
        // let go back among its own tiles: it goes back
        if let Some(s) = self.layout.strip_at(p) {
            let q = self.layout.seat(s).to_local(p);
            if s == d.seat && q[1] < self.layout.depth[s] * 0.8 {
                return;
            }
        }
        let best = self.ghosts(d.seat, d.tile).into_iter().min_by(|a, b| {
            let da = (a.1.c[0] - p[0]).hypot(a.1.c[1] - p[1]);
            let db = (b.1.c[0] - p[0]).hypot(b.1.c[1] - p[1]);
            da.total_cmp(&db)
        });
        if let Some((end, _)) = best {
            let w = self.layout.tile[d.seat];
            let from = Place {
                c: p,
                axis: self.layout.seat(d.seat).edge.up(),
                w,
                first: 0,
                second: 0,
            };
            self.lay(ctx, d.seat, d.tile, end, Some(from));
        }
    }

    /// The places a plan can touch by name.
    pub(crate) fn places(&self) -> Vec<(String, [f64; 2])> {
        let mut out = Vec::new();
        let b = self.layout.board;
        out.push(("board".to_string(), [b[0] + b[2] * 0.5, b[1] + b[3] * 0.5]));
        for s in 0..4 {
            let n = self.play.game.hand.hands[s].len();
            for k in 0..n {
                out.push((format!("tile{s}-{k}"), self.layout.in_hand(s, k, n, 0.0).c));
            }
            out.push((
                format!("seat{s}"),
                self.layout.seat(s).to_screen([
                    self.layout.seat(s).size()[0] * 0.5,
                    self.layout.inset[s] + self.layout.tile[s],
                ]),
            ));
        }
        // a tile of the bottom seat's that goes, and where it would go
        let s = 0;
        let hand = &self.play.game.hand;
        let n = hand.hands[s].len();
        // (none goes: its first tile and the board's middle, so a plan's drag still has somewhere to go)
        let goes = hand.hands[s]
            .iter()
            .enumerate()
            .find(|(_, t)| !hand.fits(**t).is_empty());
        let (from, to) = match goes {
            Some((k, t)) => (
                self.layout.in_hand(s, k, n, 0.0).c,
                self.ghosts(s, *t).first().map(|g| g.1.c),
            ),
            None => (self.layout.in_hand(s, 0, n.max(1), 0.0).c, None),
        };
        out.push(("goes".to_string(), from));
        out.push(("end".to_string(), to.unwrap_or(out[0].1)));
        out
    }
}
