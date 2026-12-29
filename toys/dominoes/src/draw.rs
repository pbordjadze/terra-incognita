//! What goes on which cel. The background is painted once for the screen. The held cel carries what lies
//! still (the line of play, the toy's tiles standing, the sleeping tiles, the chalk) and is drawn again
//! only when something on it changes, as a held cel was; the action cel carries what moves (the players,
//! a tile on its way, the people's own tiles, a turn's warm light) and is drawn anew every drawing.

use crate::cel::Brush;
use crate::game::SEATS;
use crate::layout::Place;
use crate::scene::{self, alpha, rgb, Pose};
use crate::table::{Phase, Sit, HINT};
use crate::Dominoes;
use std::hash::{Hash, Hasher};
use toy_kit::Ctx;

fn ease(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

impl Dominoes {
    fn brush<'a>(marks: &'a mut Vec<crate::cel::Mark>, ppp: f64, u: f64) -> Brush<'a> {
        Brush {
            marks,
            ppp: ppp as f32,
            line: (u * 0.075).clamp(0.9, 2.6) as f32,
            ink: scene::INK,
        }
    }

    pub(crate) fn paint_background(&mut self, ctx: &mut Ctx, enc: &mut wgpu::CommandEncoder) {
        let hw = self.layout.tile[0];
        let size = self.layout.size;
        let mut b = Dominoes::brush(&mut self.cels.marks, self.ppp, hw);
        scene::table(&mut b, size, hw);
        (self.cels.seed, self.cels.ppp) = (0.0, self.ppp as f32);
        self.cels
            .render(&ctx.gpu, enc, (&self.bg, 0), [0.0, 0.0, 0.0, 1.0]);
    }

    /// What the held cel shows, as a number: when it changes, the cel is drawn again.
    pub(crate) fn held_key(&self) -> u64 {
        let mut h = std::collections::hash_map::DefaultHasher::new();
        let hand = &self.play.game.hand;
        let sliding = self.play.slide() < 1.0;
        (hand.line.len(), sliding, hand.sleeping.len()).hash(&mut h);
        for x in &hand.hands {
            x.len().hash(&mut h);
        }
        for c in &self.chalked {
            ((c * 4.0) as i64).hash(&mut h);
        }
        (
            self.play.sit,
            self.play.counting().is_some(),
            self.play.mixing().is_some(),
        )
            .hash(&mut h);
        (self.layout.size[0] as i64, self.layout.size[1] as i64).hash(&mut h);
        let since = self.t - self.slammed;
        if (0.0..JUMP).contains(&since) {
            ((since * 24.0) as i64).hash(&mut h);
        }
        matches!(self.play.phase, Phase::Over { .. }).hash(&mut h);
        // the hands turned over one by one as they are counted; the chalk wiped at a game's end
        if let Some(c) = self.play.counting().filter(|&c| c < 0.7) {
            ((c * 30.0) as i64).hash(&mut h);
        }
        ((self.wiped() * 10.0) as i64).hash(&mut h);
        h.finish() | 1
    }

    /// The line's tiles (all but one on its way), the toy's rows, the sleeping tiles, the chalk.
    pub(crate) fn draw_held(&mut self, ctx: &mut Ctx, enc: &mut wgpu::CommandEncoder) {
        let hw = self.layout.tile[0];
        let mut marks = std::mem::take(&mut self.cels.marks);
        {
            let mut b = Dominoes::brush(&mut marks, self.ppp, hw);
            if self.play.mixing().is_none() {
                self.laid_tiles(&mut b);
                self.held_tiles(&mut b);
            }
            self.chalk_marks(&mut b);
        }
        self.cels.marks = marks;
        // a held cel is one drawing photographed again and again: it holds still until it is redrawn
        self.cels.seed = (self.held_key % 991) as f32;
        self.cels.ppp = self.ppp as f32;
        self.cels
            .render(&ctx.gpu, enc, (&self.held, 1), [0.0, 0.0, 0.0, 0.0]);
    }

    /// The line on the table (but a tile still sliding to it), jumping at the slam, and the sleeping tiles.
    fn laid_tiles(&self, b: &mut Brush) {
        let mut places = self.layout.line(&self.play.game.hand.line);
        let sliding = self.play.slide() < 1.0 && self.play.slid.is_some();
        jumped(&mut places, self.t - self.slammed);
        let n = places.len() - usize::from(sliding && !places.is_empty());
        for p in &places[..n] {
            scene::shadow(b, p, 0.0);
        }
        for p in &places[..n] {
            scene::face(b, p, p.first, p.second, 0.0);
        }
        // while the hands are counted the sleeping tiles are swept aside: they count for no one
        let over = matches!(self.play.phase, Phase::Over { .. });
        let ns = if self.play.counting().is_some() || over {
            0
        } else {
            self.play.game.hand.sleeping.len()
        };
        for k in 0..ns {
            let p = self.layout.sleeping(k, ns);
            scene::shadow(b, &p, 0.0);
            scene::back(b, &p);
        }
    }

    /// The toy's hands standing on edge, or every hand face up while a hand's pips are counted.
    fn held_tiles(&self, b: &mut Brush) {
        let hand = &self.play.game.hand;
        // counted, and at the game's end the beaten hands turned over for all to see
        let counting =
            self.play.counting().is_some() || matches!(self.play.phase, Phase::Over { .. });
        for s in 0..SEATS {
            if self.play.sit[s] == Sit::Person && !counting {
                continue;
            }
            let n = hand.hands[s].len();
            for k in 0..n {
                if counting && (self.play.sit[s] == Sit::Person || self.turned(s, k)) {
                    // laid face up in front of the player, out from under them
                    let p = self.layout.in_hand(s, k, n, self.layout.tile[s] * 1.25);
                    let t = hand.hands[s][k];
                    scene::shadow(b, &p, 0.0);
                    scene::face(b, &p, t.0, t.1, 0.0);
                } else {
                    let (c, across, w) = self.layout.standing(s, k, n);
                    scene::standing(b, c, across, w);
                }
            }
        }
    }

    /// Each side's score at each of its players' edges, ten points a mark; the winners' ringed.
    fn chalk_marks(&self, b: &mut Brush) {
        let v = self.play.game.variant;
        let won = self.over().map(|(_, w)| w);
        let left = 1.0 - self.wiped() as f32;
        for s in 0..SEATS {
            // the beaten side's chalk half rubbed out under a sleeve: the winners' stands
            let a = if won.is_some_and(|w| !v.partners(s, w)) {
                0.4 * left
            } else {
                left
            };
            let score = self.chalked.get(v.side(s)).copied().unwrap_or(0.0);
            let marks = self.layout.marks(s, 10);
            let len = self.layout.tile[s] * 0.75;
            for (k, m) in marks.iter().enumerate() {
                let fill = (score / 10.0 - k as f64).clamp(0.0, 1.0);
                // every fifth across the four before it, as a tally is kept
                let fifth = k % 5 == 4;
                if fifth && fill > 0.0 {
                    let g = &marks[k - 4];
                    let c = [(g.at[0] + m.at[0]) * 0.5, (g.at[1] + m.at[1]) * 0.5];
                    let span = (g.at[0] - m.at[0]).hypot(g.at[1] - m.at[1]);
                    scene::chalk(b, c, m.angle + 1.25, span * 1.25, fill, 0.0, a);
                } else {
                    scene::chalk(b, m.at, m.angle, len, fill, 0.08, a);
                }
            }
        }
        if let Some(w) = won {
            for s in (0..SEATS).filter(|&s| v.partners(s, w) && left > 0.5) {
                ring(b, &self.layout.marks(s, 10), self.layout.tile[s]);
            }
        }
    }

    /// The players, a tile on its way, the people's own tiles, a turn's light, the mixing.
    pub(crate) fn draw_action(&mut self, ctx: &mut Ctx, enc: &mut wgpu::CommandEncoder) {
        let hw = self.layout.tile[0];
        let marks = std::mem::take(&mut self.cels.marks);
        let mut marks = marks;
        {
            let mut b = Dominoes::brush(&mut marks, self.ppp, hw);
            self.turn_light(&mut b);
            if let Some(m) = self.play.mixing() {
                self.mixing(&mut b, m);
            }
            // a person's own shoulders and arms under their tiles; the toy's players over theirs
            for s in 0..SEATS {
                if self.play.sit[s] == Sit::Person {
                    self.player(&mut b, s);
                }
            }
            self.people(&mut b);
            for s in 0..SEATS {
                if self.play.sit[s] == Sit::Toy {
                    self.player(&mut b, s);
                }
            }
            self.on_its_way(&mut b);
            self.knock_lines(&mut b);
            self.open_ends(&mut b);
            self.big_tally(&mut b);
        }
        self.cels.marks = marks;
        // each drawing of what moves is inked anew: on twos, its line boils
        self.cels.seed = if self.still {
            0.0
        } else {
            self.drawing.rem_euclid(997) as f32
        };
        self.cels.ppp = self.ppp as f32;
        self.cels
            .render(&ctx.gpu, enc, (&self.act, 2), [0.0, 0.0, 0.0, 0.0]);
    }

    /// A warm light on the table at a seat's edge: whose turn it is, or who won the hand.
    fn light(&self, b: &mut Brush, s: usize, k: f32) {
        let seat = self.layout.seat(s);
        let across = seat.size()[0];
        let d = self.layout.depth[s];
        let c = seat.to_screen([across * 0.5, d * 0.45]);
        let up = seat.edge.up();
        let along = [-up[1], up[0]];
        b.soft(
            c,
            [across * 0.36, d * 0.42],
            along,
            d * 0.4,
            d * 0.35,
            alpha(scene::WARM, 0.22 * k),
        );
    }

    /// Where the lamp's pool should lie now (x, y and its half sizes): over the seat whose turn it is.
    fn lamp_target(&self) -> Option<[f64; 4]> {
        let s = match self.play.phase {
            Phase::Turn { .. } => self.play.turn(),
            Phase::Slide { .. } => self.play.slid.map_or(self.play.turn(), |x| x.seat),
            _ => return None,
        };
        let seat = self.layout.seat(s);
        let across = seat.size()[0];
        let d = self.layout.depth[s];
        let u = self.layout.tile[s];
        // reaching out past the tiles onto the table, where it can be seen
        let c = seat.to_screen([across * 0.5, d * 0.62]);
        let along = (self.row_half(s) + 2.6 * u).min(across * 0.5);
        let deep = d * 0.8;
        Some(if seat.edge.up()[1].abs() > 0.5 {
            [c[0], c[1], along, deep]
        } else {
            [c[0], c[1], deep, along]
        })
    }

    /// The lamp's pool glides round the table to whoever's turn it is, and goes out between hands.
    pub(crate) fn move_lamp(&mut self, dt: f64) {
        let k = 1.0 - (-dt * 9.0).exp();
        match self.lamp_target() {
            Some(t) => {
                if self.lamp[4] < 0.02 {
                    self.lamp[..4].copy_from_slice(&t);
                } else {
                    for (l, t) in self.lamp.iter_mut().zip(t) {
                        *l += (t - *l) * k;
                    }
                }
                self.lamp[4] += (1.0 - self.lamp[4]) * k;
            }
            None => self.lamp[4] -= self.lamp[4] * k * 0.6,
        }
    }

    fn turn_light(&self, b: &mut Brush) {
        let [x, y, hx, hy, a] = self.lamp;
        if a > 0.01 {
            let r = hx.min(hy);
            let a = a as f32;
            b.soft(
                [x, y],
                [hx, hy],
                [1.0, 0.0],
                r * 0.95,
                r * 0.4,
                alpha(scene::WARM, 0.72 * a),
            );
            b.soft(
                [x, y],
                [hx * 0.74, hy * 0.64],
                [1.0, 0.0],
                r * 0.6,
                r * 0.35,
                alpha(rgb(255, 238, 186), 0.38 * a),
            );
            self.lamp_rim(b, a);
        }
        let v = self.play.game.variant;
        if let Phase::Count { .. } | Phase::Over { .. } = self.play.phase {
            // the hand's (or the game's) winners: their edges warm, slowly
            let w = match self.cheer {
                Some((_, seat)) if matches!(self.play.phase, Phase::Over { .. }) => Some(seat),
                _ => self.play.shown.and_then(|r| r.winner()),
            };
            let k = ease(self.play.counting().unwrap_or(1.0) * 2.5) as f32;
            if let Some(w) = w {
                for s in (0..SEATS).filter(|&s| v.partners(s, w)) {
                    self.light(b, s, k * 1.8 * (1.0 - self.wiped() as f32));
                }
            }
        }
    }

    /// A knock's lines, drawn as a cartoon draws a sound: three short strokes out from the knuckles.
    fn knock_lines(&self, b: &mut Brush) {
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

    /// A person who can't go: a fist bobbing over their row, knocking the air: knock.
    fn knock_cue(&self, b: &mut Brush, s: usize) {
        let seat = self.layout.seat(s);
        let u = self.layout.tile[s];
        let across = seat.size()[0];
        let bob = (self.t * 6.0).sin().abs() * u * 0.35;
        let at = seat.to_screen([across * 0.5, self.layout.inset[s] + u * 3.0 + bob]);
        let up = seat.edge.up();
        let along = [-up[1], up[0]];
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

    pub(crate) fn toy_row_half(&self, s: usize) -> f64 {
        let n = self.play.game.hand.hands[s].len().max(1);
        let (first, _, bw) = self.layout.standing(s, 0, n);
        let (last, _, _) = self.layout.standing(s, n - 1, n);
        dist(first, last) * 0.5 + bw * 0.5
    }

    /// The tiles mixed face down in the middle, then drawn to the seats.
    fn mixing(&self, b: &mut Brush, m: f64) {
        let set = self.play.game.variant.set().len();
        let bd = self.layout.board;
        let mid = [bd[0] + bd[2] * 0.5, bd[1] + bd[3] * 0.5];
        let r = bd[2].min(bd[3]) * 0.34;
        let w = self.layout.tile[0] * 0.62;
        let n = self.variant.hand();
        let go = ease((m - 0.7) / 0.3);
        for i in 0..set {
            let fi = i as f64;
            let a = fi * 2.399
                + self.t * (0.9 + (i % 3) as f64 * 0.35) * if i % 2 == 0 { 1.0 } else { -1.0 };
            let rr = r * (0.25 + 0.75 * ((fi * 0.618).fract()));
            let mut c = [mid[0] + a.cos() * rr, mid[1] + a.sin() * rr];
            let mut axis = [(a * 1.7).cos(), (a * 1.7).sin()];
            let s = i / n;
            if go > 0.0 {
                let dest = if s < SEATS {
                    self.layout.in_hand(s, i % n, n, 0.0)
                } else {
                    let k = i - SEATS * n;
                    self.layout.sleeping(k, set - SEATS * n)
                };
                c = [
                    c[0] + (dest.c[0] - c[0]) * go,
                    c[1] + (dest.c[1] - c[1]) * go,
                ];
                axis = [
                    axis[0] + (dest.axis[0] - axis[0]) * go,
                    axis[1] + (dest.axis[1] - axis[1]) * go,
                ];
            }
            let p = Place {
                c,
                axis,
                w,
                first: 0,
                second: 0,
            };
            scene::shadow(b, &p, 2.0);
            scene::back(b, &p);
        }
    }

    /// The people's own tiles: face up for them (or standing, hidden, with others at the table), the
    /// tiles that go lifting when they have waited a while, one picked up under the finger.
    fn people(&self, b: &mut Brush) {
        let over = matches!(self.play.phase, Phase::Over { .. });
        if self.play.mixing().is_some() || self.play.counting().is_some() || over {
            return;
        }
        for s in 0..SEATS {
            if self.play.sit[s] == Sit::Person {
                self.persons_row(b, s);
            }
        }
        self.dragged(b);
    }

    /// One person's tiles: face up (or standing, while another person could see), the ones that go
    /// bobbing after a while, the chosen one lifted with its ghosts, the row shaded if nothing goes.
    fn persons_row(&self, b: &mut Brush, s: usize) {
        let hand = &self.play.game.hand;
        let wait = self.play.turn_for();
        let shown = self.shown(s);
        let n = hand.hands[s].len();
        let mine = self.play.persons_turn() == Some(s);
        let stuck = mine && !hand.can_go();
        for k in 0..n {
            let t = hand.hands[s][k];
            if self
                .drag
                .is_some_and(|d| d.seat == s && d.tile == t && d.moved)
            {
                continue;
            }
            if !shown {
                let (c, across, w) = self.layout.standing(s, k, n);
                scene::standing(b, c, across, w);
                continue;
            }
            let hint = mine && wait > HINT && !hand.fits(t).is_empty();
            let chosen = self.chosen == Some((s, t));
            let u = self.layout.tile[s];
            let bob = if hint {
                u * (0.12 + 0.12 * ((self.t * 3.0 + k as f64 * 0.6).sin() * 0.5 + 0.5))
            } else {
                0.0
            };
            let lift = bob + if chosen { u * 0.35 } else { 0.0 };
            let p = self.layout.in_hand(s, k, n, lift);
            scene::shadow(b, &p, lift);
            let tint = match (chosen, hint) {
                (true, _) => 0.6,
                (_, true) => 0.35,
                _ => 0.0,
            };
            scene::face(b, &p, t.0, t.1, tint);
            if stuck {
                // nothing goes: the row in shade
                let shade = [0.12, 0.08, 0.1, 0.28];
                b.rbox(p.c, [p.w, p.w * 0.5], p.axis, p.w * 0.14, shade, false);
            }
        }
        if stuck {
            self.knock_cue(b, s);
        }
        if let Some((cs, ct)) = self.chosen.filter(|c| c.0 == s && mine) {
            for (_, g) in self.ghosts(cs, ct) {
                ghost(b, &g, self.t);
            }
        }
    }

    /// The tile under a person's finger, with the places it could go.
    fn dragged(&self, b: &mut Brush) {
        let Some(d) = self.drag.filter(|d| d.moved) else {
            return;
        };
        let ghosts = self.ghosts(d.seat, d.tile);
        for (_, g) in &ghosts {
            ghost(b, g, self.t);
        }
        // under the finger, turned toward the end it would go on when it comes near
        let w = self.layout.tile[d.seat];
        let near = ghosts
            .iter()
            .min_by(|a, c| dist(a.1.c, d.at).total_cmp(&dist(c.1.c, d.at)));
        let up = self.layout.seat(d.seat).edge.up();
        let (axis, first, second) = match near {
            Some((_, g)) if dist(g.c, d.at) < w * 4.0 => (g.axis, g.first, g.second),
            _ => (up, d.tile.0, d.tile.1),
        };
        let p = Place {
            c: [d.at[0], d.at[1] - w * 0.6],
            axis,
            w,
            first,
            second,
        };
        scene::shadow(b, &p, w * 0.5);
        scene::face(b, &p, first, second, 0.2);
    }

    /// The last tile laid, sliding from its player's hand to its place.
    fn on_its_way(&self, b: &mut Brush) {
        let Some(sl) = self.play.slid else {
            return;
        };
        let k = self.play.slide();
        if k >= 1.0 {
            return;
        }
        let places = self.layout.line(&self.play.game.hand.line);
        let Some(to) = places.last() else {
            return;
        };
        let e = ease(k);
        let c = [
            sl.from[0] + (to.c[0] - sl.from[0]) * e,
            sl.from[1] + (to.c[1] - sl.from[1]) * e,
        ];
        let axis = [
            sl.axis[0] + (to.axis[0] - sl.axis[0]) * e,
            sl.axis[1] + (to.axis[1] - sl.axis[1]) * e,
        ];
        let lift = (1.0 - e) * to.w * 0.6;
        let p = Place {
            c,
            axis,
            w: to.w,
            first: to.first,
            second: to.second,
        };
        scene::shadow(b, &p, lift);
        scene::face(b, &p, to.first, to.second, 0.0);
    }

    /// Half a seat's row, standing or (a person's, shown) face up.
    pub(crate) fn row_half(&self, s: usize) -> f64 {
        if self.play.sit[s] == Sit::Person && self.shown(s) {
            let n = self.play.game.hand.hands[s].len().max(1);
            let a = self.layout.in_hand(s, 0, n, 0.0);
            let z = self.layout.in_hand(s, n - 1, n, 0.0);
            dist(a.c, z.c) * 0.5 + a.w * 0.5
        } else {
            self.toy_row_half(s)
        }
    }

    /// A player and what it is doing: one of the toy's, or a person's own shoulders and arms.
    fn player(&self, b: &mut Brush, s: usize) {
        let seat = self.layout.seat(s);
        let u = self.layout.tile[s];
        let own = self.play.sit[s] == Sit::Person;
        let mut pose = Pose {
            row: self.row_half(s),
            base: if own { -0.4 * u } else { self.layout.base(s) },
            own,
            ..Pose::default()
        };
        match self.play.phase {
            Phase::Turn { for_s } if self.play.turn() == s => {
                pose.lean = ease(for_s / 0.3);
                if !own && self.play.game.hand.can_go() {
                    pose.think = ease((for_s - 0.05) / 0.25);
                }
            }
            Phase::Slide { .. } => self.reaching(&mut pose, s),
            _ => {}
        }
        let since = self.t - self.knocked[s];
        if (0.0..0.5).contains(&since) {
            pose.knock = Some(since / 0.5);
        }
        if let Some(m) = self.play.mixing().filter(|_| !own) {
            let a0 = self.t * 2.2 + s as f64 * 1.57;
            let reach = 1.0 - ease((m - 0.8) / 0.2);
            if reach > 0.0 {
                // the hands push the tiles round near their own edge (the middle is beyond reach)
                let home = seat.to_screen([seat.size()[0] * 0.5, u * 3.2]);
                let hand = |a: f64| {
                    [
                        home[0] + a.cos() * u * 1.6 * reach,
                        home[1] + a.sin() * u * 1.1 * reach,
                    ]
                };
                pose.mix = Some([hand(a0), hand(a0 + 2.4)]);
            }
        }
        (pose.stand, pose.slump) = self.ending(s);
        if let Some((t0, seat_won)) = self.cheer {
            if self.play.game.variant.partners(s, seat_won) {
                let c = ((self.t - t0) / 0.5).clamp(0.0, 1.0);
                pose.cheer = c * (0.85 + 0.15 * (self.t * 5.0).sin().abs()) * (1.0 - self.wiped());
            }
        }
        let look = scene::look(s, self.play.game.variant.pairs);
        scene::player(b, seat, &look, &pose, u, self.t);
    }

    /// The player whose tile is sliding reaches after it (a person's tile slides from their finger alone).
    fn reaching(&self, pose: &mut Pose, s: usize) {
        let Some(sl) = self.play.slid.filter(|x| x.seat == s) else {
            return;
        };
        if pose.own {
            pose.lean = 1.0;
            return;
        }
        let k = self.play.slide();
        let places = self.layout.line(&self.play.game.hand.line);
        if let Some(to) = places.last() {
            let e = ease(k);
            let at = [
                sl.from[0] + (to.c[0] - sl.from[0]) * e,
                sl.from[1] + (to.c[1] - sl.from[1]) * e,
            ];
            let amount = (k * 3.0).min(1.0) * (1.0 - ((k - 0.8) / 0.2).clamp(0.0, 1.0) * 0.6);
            pose.reach = Some((at, amount, 1.0));
            pose.lean = 1.0;
        }
    }

    pub(crate) fn print(&self) -> crate::camera::U {
        let frame = (self.t * 24.0).floor();
        let mut r = crate::game::Rng(self.drawing as u64 ^ 0x9E3779B9);
        let k = if self.still { 0.0 } else { 1.0 };
        let jit = |r: &mut crate::game::Rng| {
            [
                ((r.unit() - 0.5) * 1.2 * self.ppp * k) as f32,
                ((r.unit() - 0.5) * 1.0 * self.ppp * k) as f32,
            ]
        };
        let jit_a = jit(&mut r);
        let mut rh = crate::game::Rng(self.held_key);
        let jit_h = jit(&mut rh);
        // the lights: a slow breath, and now and then a dip as the welding next door pulls the voltage down
        let mut f = crate::game::Rng(frame as u64 ^ 0xF11C);
        let breathe = 1.0 + 0.012 * (f.unit() - 0.5) * k;
        let dip_at = (self.t / 7.0).floor();
        let mut d = crate::game::Rng(dip_at as u64 ^ 0xD1);
        let dip = if d.unit() < 0.45 {
            let u = self.t / 7.0 - dip_at;
            let c = d.unit() * 0.7 + 0.1;
            let x = ((u - c) / 0.03).abs();
            0.05 * (1.0 - x).max(0.0) * k
        } else {
            0.0
        };
        crate::camera::U {
            size: [self.px[0] as f32, self.px[1] as f32],
            ppp: self.ppp as f32,
            srgb: if self.camera.srgb { 1.0 } else { 0.0 },
            jit_h,
            jit_a,
            print: [
                (breathe - dip) as f32,
                (frame % 10_000.0) as f32,
                (self.drawing.rem_euclid(9973)) as f32,
                1.0 - k as f32,
            ],
        }
    }
}

/// How long the line's tiles jump after the slam (s).
const JUMP: f64 = 0.3;

/// The line's tiles jumping and falling back, `since` seconds after the slam.
fn jumped(places: &mut [Place], since: f64) {
    if !(0.0..JUMP).contains(&since) {
        return;
    }
    let jump = (1.0 - since / JUMP).powi(2);
    let mut r = crate::game::Rng(17);
    for p in places.iter_mut() {
        let a = r.unit() * std::f64::consts::TAU;
        let d = p.w * 0.14 * jump * (0.4 + r.unit());
        p.c = [p.c[0] + a.cos() * d, p.c[1] + a.sin() * d];
        let turn = (r.unit() - 0.5) * 0.25 * jump;
        let (sn, cs) = turn.sin_cos();
        p.axis = [
            p.axis[0] * cs - p.axis[1] * sn,
            p.axis[0] * sn + p.axis[1] * cs,
        ];
    }
}

/// A chalk ring round a winning side's marks.
fn ring(b: &mut Brush, marks: &[toy_kit::rounds::Tally], u: f64) {
    let (Some(a), Some(z)) = (marks.first(), marks.last()) else {
        return;
    };
    let c = [(a.at[0] + z.at[0]) * 0.5, (a.at[1] + z.at[1]) * 0.5];
    let half = dist(a.at, z.at) * 0.5 + u * 0.7;
    let along = [
        (z.at[0] - a.at[0]) / (2.0 * half).max(1e-6) * 2.0,
        (z.at[1] - a.at[1]) / (2.0 * half).max(1e-6) * 2.0,
    ];
    let n = [-along[1], along[0]];
    let pt = |t: f64| {
        let (x, y) = (t.cos() * half, t.sin() * u * 0.6);
        [
            c[0] + along[0] * x + n[0] * y,
            c[1] + along[1] * x + n[1] * y,
        ]
    };
    let steps = 28;
    for i in 0..steps {
        let t0 = i as f64 / steps as f64 * std::f64::consts::TAU * 1.06;
        let t1 = (i + 1) as f64 / steps as f64 * std::f64::consts::TAU * 1.06;
        b.stroke(pt(t0), pt(t1), u * 0.06, alpha(scene::CHALK, 0.9), false);
    }
}

fn dist(a: [f64; 2], b: [f64; 2]) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

/// Where a tile would go: a chalked outline, breathing.
fn ghost(b: &mut Brush, g: &Place, t: f64) {
    let k = 0.75 + 0.25 * (t * 4.0).sin() as f32;
    let n = [-g.axis[1], g.axis[0]];
    let (l, s) = (g.w, g.w * 0.5);
    let corner = |a: f64, c: f64| {
        [
            g.c[0] + g.axis[0] * a * l + n[0] * c * s,
            g.c[1] + g.axis[1] * a * l + n[1] * c * s,
        ]
    };
    let pts = [
        corner(-1.0, -1.0),
        corner(1.0, -1.0),
        corner(1.0, 1.0),
        corner(-1.0, 1.0),
    ];
    // the open end it would go on, glowing like a lamp held over it
    b.soft(
        g.c,
        [g.w * 1.6, g.w * 1.1],
        g.axis,
        g.w * 0.9,
        g.w * 0.8,
        alpha(scene::WARM, 0.5 * k),
    );
    b.soft(
        g.c,
        [g.w * 1.05, g.w * 0.55],
        g.axis,
        g.w * 0.3,
        g.w * 0.25,
        alpha(rgb(255, 232, 160), 0.8 * k),
    );
    for i in 0..4 {
        b.stroke(
            pts[i],
            pts[(i + 1) % 4],
            g.w * 0.09,
            alpha(rgb(255, 250, 236), k),
            false,
        );
    }
}
