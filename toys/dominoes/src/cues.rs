//! What the table says without words while a hand is played: whose turn it is (the lamp's pool, and a
//! band of its light along that player's own edge of the table), and where a tile can go (a bold chalk ring
//! on a pool of warm light just past each of the line's open ends), and that a person can't go (a fist
//! knocking on the table, ringing out in chalk).

use crate::cel::Brush;
use crate::game::{End, Laid, Tile, SEATS};
use crate::scene::{self, alpha, rgb};
use crate::table::{Phase, Sit};
use crate::Dominoes;

fn dist(a: [f64; 2], b: [f64; 2]) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

fn add(a: [f64; 2], b: [f64; 2], k: f64) -> [f64; 2] {
    [a[0] + b[0] * k, a[1] + b[1] * k]
}

impl Dominoes {
    /// The lamp's light along the edge of the table where the player whose turn it is sits.
    pub(crate) fn lamp_rim(&self, b: &mut Brush, a: f32) {
        let s = match self.play.phase {
            Phase::Turn { .. } => self.play.turn(),
            Phase::Slide { .. } => self.play.slid.map_or(self.play.turn(), |x| x.seat),
            _ => return,
        };
        let seat = self.layout.seat(s);
        let across = seat.size()[0];
        let u = self.layout.tile[s];
        let up = seat.edge.up();
        let along = [-up[1], up[0]];
        let c = seat.to_screen([across * 0.5, u * 0.18]);
        let half = (self.row_half(s) + 3.2 * u).min(across * 0.5);
        b.soft(
            c,
            [half, u * 0.5],
            along,
            u * 0.5,
            u * 0.45,
            alpha(rgb(255, 222, 140), 0.9 * a),
        );
    }

    /// A bold chalk ring on a pool of warm light just past each open end of the line, while a hand is played and
    /// no tile is being dragged (a dragged tile has its own lamps).
    pub(crate) fn open_ends(&self, b: &mut Brush) {
        if self.drag.is_some() || !matches!(self.play.phase, Phase::Turn { .. }) {
            return;
        }
        let h = &self.play.game.hand;
        let Some(ends) = h.ends else {
            return;
        };
        let s = self.play.turn();
        // a person who is choosing between ends sees the chosen tile's own ghosts instead
        if self.play.sit[s] == Sit::Person && self.chosen.is_some() {
            return;
        }
        // a person who can't go is shown the knock instead: nothing of theirs goes on the ends
        if self.play.sit[s] == Sit::Person && !h.can_go() {
            return;
        }
        for (i, end) in [End::A, End::B].into_iter().enumerate() {
            let n = ends[i];
            let laid = Laid {
                tile: Tile::new(n, if n == 0 { 1 } else { 0 }),
                arm: end,
                inner: n,
                outer: if n == 0 { 1 } else { 0 },
                by: s,
            };
            let g = self.layout.ghost(&h.line, laid);
            let w = g.w;
            let at = add(g.c, g.axis, -w * 0.45);
            let tw = (self.t * 2.2 + i as f64 * 2.1).sin() * 0.5 + 0.5;
            // a pool of the lamp's warm light on the wood, read from across the room
            b.soft(
                at,
                [w * 0.7, w * 0.7],
                [1.0, 0.0],
                w * 0.7,
                w * 0.4,
                alpha(scene::WARM, (0.55 + 0.25 * tw) as f32),
            );
            // a dark ring of shade, so the chalk stands off the lit wood
            ring(b, at, w * 0.56, w * 0.12, alpha(rgb(60, 30, 18), 0.45));
            // the chalk: a bold ring drawn round the place, as a player rings where the next one goes
            let r = w * (0.54 + 0.04 * tw);
            ring(b, at, r, w * 0.09, alpha(scene::CHALK, 0.95));
        }
    }

    /// A knock's lines, drawn as a cartoon draws a sound: three short strokes out from the knuckles.
    pub(crate) fn knock_lines(&self, b: &mut Brush) {
        for s in 0..SEATS {
            let since = self.t - self.knocked[s];
            if !(0.0..0.45).contains(&since) {
                continue;
            }
            let seat = self.layout.seat(s);
            let u = self.layout.tile[s];
            let across = seat.size()[0];
            let x = if self.play.sit[s] == Sit::Toy {
                across * 0.5 + self.toy_row_half(s) * 0.3
            } else {
                across * 0.5
            };
            let y = self.layout.base(s) + u * 2.9;
            let at = seat.to_screen([x, y]);
            let up = seat.edge.up();
            let k = 1.0 - since / 0.45;
            for a in [-0.9f64, 0.0, 0.9] {
                let d = [
                    up[0] * a.cos() - up[1] * a.sin(),
                    up[0] * a.sin() + up[1] * a.cos(),
                ];
                let r0 = u * (0.75 + 0.35 * (1.0 - k));
                let r1 = r0 + u * 0.45;
                b.stroke(
                    [at[0] + d[0] * r0, at[1] + d[1] * r0],
                    [at[0] + d[0] * r1, at[1] + d[1] * r1],
                    u * 0.07,
                    alpha(scene::CHALK, k as f32),
                    false,
                );
            }
        }
    }

    /// A person who can't go: a fist knocking twice on the table in front of their row, each knock
    /// ringing out across the wood in chalk, and a chalk ring left where it knocks: knock here.
    pub(crate) fn knock_cue(&self, b: &mut Brush, s: usize) {
        let seat = self.layout.seat(s);
        let u = self.layout.tile[s];
        let up = seat.edge.up();
        let along = [-up[1], up[0]];
        let spot = self.knock_spot(s);
        // knock, knock: two knocks a beat, the fist up between them
        let ph = (self.play.turn_for() + 0.6).rem_euclid(0.8);
        let since = [ph - 0.2, ph - 0.37]
            .into_iter()
            .filter(|&x| x >= 0.0)
            .fold(1.0f64, f64::min);
        let height = u * (0.12 + 0.6 * (since / 0.12).clamp(0.0, 1.0));
        // the ring where it knocks, chalked and held
        let ring = |b: &mut Brush, r: f64, t: f64, a: f32| {
            let n = 20;
            for k in 0..n {
                let p = |i: usize| {
                    let q = i as f64 / n as f64 * std::f64::consts::TAU;
                    [spot[0] + q.cos() * r, spot[1] + q.sin() * r * 0.8]
                };
                b.stroke(p(k), p(k + 1), t, alpha(scene::CHALK, a), false);
            }
        };
        ring(b, u * 0.95, u * 0.06, 0.85);
        // the knock heard across the table: a ring going out from the knuckles, fading as it goes
        for x in [ph - 0.2, ph - 0.37] {
            if (0.0..0.4).contains(&x) {
                let k = x / 0.4;
                ring(b, u * (0.6 + 1.3 * k), u * 0.05, (0.8 * (1.0 - k)) as f32);
            }
        }
        let shade = scene::SHADE;
        b.soft(spot, [u * 0.6, u * 0.45], along, u * 0.4, u * 0.3, shade);
        let at = [
            spot[0] + up[0] * height * 0.6 - up[0] * u * 0.2,
            spot[1] + up[1] * height * 0.6 - up[1] * u * 0.2,
        ];
        let skin = scene::rgb(186, 128, 90);
        b.rbox(at, [u * 0.62, u * 0.5], along, u * 0.4, skin, true);
        for k in [-1.5, -0.5, 0.5, 1.5] {
            let q = [
                at[0] + along[0] * k * u * 0.3 + up[0] * u * 0.42,
                at[1] + along[1] * k * u * 0.3 + up[1] * u * 0.42,
            ];
            b.disc(q, u * 0.17, skin, true);
        }
    }

    /// Where a person who can't go is shown to knock: on bare table in front of their row (along the
    /// bottom edge, beside the sleeping tiles rather than on them).
    fn knock_spot(&self, s: usize) -> [f64; 2] {
        let seat = self.layout.seat(s);
        let u = self.layout.tile[s];
        if seat.edge != toy_kit::seats::Edge::Bottom {
            return seat.to_screen([seat.size()[0] * 0.5, self.layout.inset[s] + u * 3.9]);
        }
        let [_, x, y, bw, bh] = self.layout.pile;
        let ns = self.play.game.hand.sleeping.len();
        let left = if ns == 0 {
            bw
        } else {
            self.layout.sleeping(ns - 1, ns).c[0].min(self.layout.sleeping(0, ns).c[0])
                - x
                - self.layout.pile[0] * 1.2
        };
        if left >= u * 2.3 {
            return [x + left * 0.5, y + bh * 0.5];
        }
        // else just above the sleeping tiles, where the line leaves bare table
        let line = self.layout.line(&self.play.game.hand.line);
        let cy = y - u * 1.05;
        [0.5, 0.3, 0.7, 0.15, 0.85]
            .into_iter()
            .map(|f| [x + bw * f, cy])
            .find(|&c| line.iter().all(|p| dist(p.c, c) > p.w + u * 1.1))
            .unwrap_or([x + bw * 0.5, cy])
    }
}

/// A chalk ring of radius `r`, `t` thick, drawn round `c` in short strokes (a hand's circle, not a lathe's).
fn ring(b: &mut Brush, c: [f64; 2], r: f64, t: f64, fill: scene::Rgba) {
    let n = 18;
    for k in 0..n {
        let a0 = k as f64 / n as f64 * std::f64::consts::TAU;
        let a1 = (k + 1) as f64 / n as f64 * std::f64::consts::TAU;
        // the hand's circle closes past where it began, and is a touch wider one way
        let p = |a: f64| [c[0] + a.cos() * r * 1.06, c[1] + a.sin() * r * 0.96];
        b.stroke(p(a0), p(a1), t, fill, false);
    }
}
