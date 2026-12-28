//! The stage, laid out on the stand for one exposure: the sky and its sun, the cathedral, the lawn of the
//! Piazza, the ground cut open under it (its sands and its clay), the tower and the storey coming down,
//! the mason and his level, the drills, the marks on the stage's ledge and the curtain, in the order
//! they lie on the glass (first lowest). Luzzati built his films as theatre: a proscenium, wings and a
//! curtain that comes down between acts.

use crate::cut::{bar, ellipse, hash, Ink, Look, Stand};
use crate::game::{Game, Mark, Phase, DROP};
use crate::scenery::{cathedral, cloud, crescent, curtain, ground, ledge, sky, star, sun};
use crate::tower::{Kind, Placed, Tower, MAX_STOREYS, REAL};

/// Where things are on the screen, in pixels.
#[derive(Clone, Copy, Debug)]
pub struct Layout {
    pub w: f32,
    pub h: f32,
    pub ppp: f32,
    /// pixels a metre
    pub s: f32,
    /// the tower's foot (the foundation's middle at the lawn)
    pub foot: [f32; 2],
    /// the lawn's top, the section's foot, the ledge's top
    pub lawn: f32,
    pub deep: f32,
    pub ledge: f32,
    /// the valance's foot, and the side drapes' width
    pub top: f32,
    pub wing: f32,
}

impl Layout {
    pub fn of(w: f32, h: f32, ppp: f32) -> Layout {
        let lawn = h * 0.64;
        let top = h * 0.075;
        let s = ((lawn - top) / 86.0).min(w * 0.42 / 16.0);
        Layout {
            w,
            h,
            ppp,
            s,
            foot: [w * 0.42, lawn],
            lawn,
            deep: h * 0.885,
            ledge: h * 0.885,
            top,
            wing: w * 0.045,
        }
    }
    /// A point of the world (metres, x south, y up) on the screen.
    pub fn px(&self, p: [f32; 2]) -> [f32; 2] {
        [self.foot[0] + p[0] * self.s, self.foot[1] - p[1] * self.s]
    }
    /// A point on the screen in the world.
    pub fn world(&self, q: [f32; 2]) -> [f32; 2] {
        [
            (q[0] - self.foot[0]) / self.s,
            (self.foot[1] - q[1]) / self.s,
        ]
    }
}

/// The players' colours: vermilion, ochre, viridian, ultramarine, as Luzzati mixed them.
pub const COLOURS: [[f32; 3]; 4] = [
    [0.86, 0.24, 0.14],
    [0.93, 0.66, 0.12],
    [0.12, 0.55, 0.38],
    [0.17, 0.3, 0.75],
];

const MARBLE: [[f32; 3]; 3] = [[0.96, 0.9, 0.74], [0.97, 0.84, 0.76], [0.93, 0.9, 0.8]];
/// The storeys past the real eight, painted on another paper: what never was.
const DREAM: [f32; 3] = [0.74, 0.88, 0.9];

pub fn mix3(a: [f32; 3], b: [f32; 3], k: f32) -> [f32; 3] {
    [
        a[0] + (b[0] - a[0]) * k,
        a[1] + (b[1] - a[1]) * k,
        a[2] + (b[2] - a[2]) * k,
    ]
}

/// What the stand needs to lay an exposure.
pub struct Shot<'a> {
    pub game: &'a Game,
    pub at: Layout,
    /// the placement (exposures on twos): the hand's small differences from one to the next
    pub drawing: i64,
    pub placed: &'a [Placed],
    pub t: f32,
}

impl Shot<'_> {
    pub fn lay(&self, stand: &mut Stand) {
        let at = self.at;
        let night = self.night();
        let key = (night * 12.0).round() as u64 * 4
            + u64::from(self.game.tower.on[0]) * 2
            + (at.w as u64 + at.h as u64 * 7919) * 64;
        stand.still(key, |st| {
            sky(st, at, night);
            cathedral(st, at);
            ground(st, at, self.game.tower.on[0]);
            ledge(st, at);
        });
        self.heavens(stand, night);
        self.dish(stand);
        self.drills(stand);
        self.crowd(stand);
        self.tower(stand);
        self.falling(stand);
        self.marks(stand);
        curtain(stand, at, self.game.curtain(), self.t);
    }

    /// 0 day, 1 night: the sky turns through the century's pause.
    fn night(&self) -> f32 {
        let ph = self.game.days.rem_euclid(1.0);
        let d = (ph - 0.75).abs().min(1.0 - (ph - 0.75).abs());
        // the sun up from 0 to 0.5, the night from 0.5 to 1
        let k = 1.0 - ((d - 0.2) / 0.1).clamp(0.0, 1.0);
        k * k * (3.0 - 2.0 * k)
    }

    /// The sun by day, the moon and stars by night, the clouds drifting, a magpie now and then.
    fn heavens(&self, st: &mut Stand, night: f32) {
        let at = self.at;
        let ph = self.game.days.rem_euclid(1.0);
        let arc = |u: f32| {
            let x = at.w * (0.12 + 0.76 * u);
            let y = at.top + at.h * 0.07 + (1.0 - (std::f32::consts::PI * u).sin()) * at.h * 0.22;
            [x, y]
        };
        if ph < 0.5 {
            sun(st, at, arc(ph / 0.5), self.t);
        } else {
            let c = arc((ph - 0.5) / 0.5);
            let r = 16.0 * at.ppp;
            st.piece(
                &crescent(c, r),
                c,
                0.0,
                Look::inked([0.95, 0.93, 0.78], Ink::Dots, 5.0, 0.0, 41.0),
            );
        }
        if night > 0.3 {
            for k in 0..14 {
                let q = [
                    at.w * (0.06 + 0.88 * hash(k as f32, 3.0)),
                    at.top + at.h * 0.4 * hash(k as f32, 4.0),
                ];
                let r = (1.6 + 1.6 * hash(k as f32, 5.0)) * at.ppp;
                st.flat(
                    &star(q, r),
                    q,
                    0.0,
                    Look::plain([1.0, 0.92, 0.6], 50.0 + k as f32),
                    night,
                );
            }
        }
        for k in 0..3 {
            let kf = k as f32;
            let x = ((0.2 + 0.37 * kf + self.t * 0.004 * (1.0 + kf * 0.3)).rem_euclid(1.3) - 0.15)
                * at.w;
            let y = at.top + at.h * (0.08 + 0.09 * kf);
            cloud(st, at, [x, y], 1.0 - 0.25 * kf, 60.0 + kf);
        }
        self.magpie(st);
    }

    fn magpie(&self, st: &mut Stand) {
        let at = self.at;
        let cycle = 23.0;
        let u = (self.t / cycle).rem_euclid(1.0) * 2.0 - 0.5;
        if !(0.0..1.0).contains(&u) {
            return;
        }
        let k = (self.t / cycle).floor();
        let c = [
            at.w * (1.1 - 1.2 * u),
            at.top + at.h * (0.12 + 0.1 * hash(k, 7.0)) + (u * 9.0).sin() * 6.0 * at.ppp,
        ];
        let p = at.ppp * 1.6;
        let flap = ((self.drawing / 2) % 4) as f32 / 3.0 - 0.5;
        let body = ellipse(c, [9.0 * p, 4.0 * p], 12, 0.0);
        st.piece(&body, c, 0.0, Look::plain([0.08, 0.08, 0.12], 70.0));
        let belly = ellipse(
            [c[0] + 2.0 * p, c[1] + 1.0 * p],
            [4.0 * p, 2.4 * p],
            10,
            0.0,
        );
        st.flat(&belly, c, 0.0, Look::plain([0.95, 0.95, 0.92], 71.0), 1.0);
        let tail = [
            [c[0] + 7.0 * p, c[1]],
            [c[0] + 20.0 * p, c[1] - 3.0 * p],
            [c[0] + 19.0 * p, c[1] + 1.5 * p],
        ];
        st.piece(&tail, c, 0.0, Look::plain([0.1, 0.18, 0.35], 72.0));
        let wing = [
            [c[0] - 2.0 * p, c[1] - 1.0 * p],
            [c[0] + 5.0 * p, c[1] - 1.0 * p],
            [c[0] + 3.0 * p, c[1] - 12.0 * p * flap],
        ];
        st.piece(&wing, c, 0.0, Look::plain([0.06, 0.07, 0.1], 73.0));
    }

    /// The clay pressed down under the tower into a dish, deepest under the low side (drawn three times
    /// deeper than it is, to be seen): the sand above it follows it down.
    fn dish(&self, st: &mut Stand) {
        let at = self.at;
        let tw = &self.game.tower;
        if tw.storeys.is_empty() && tw.fall.is_none() {
            return;
        }
        let r = Kind::Ground.r();
        let n = 24;
        let mut q = Vec::with_capacity(n + 3);
        for i in 0..=n {
            let x = -3.0 * r + 6.0 * r * i as f32 / n as f32;
            let bell = (-(x / (1.3 * r)).powi(2)).exp();
            let down = 3.0 * bell * (tw.sink() + x.clamp(-r, r) * tw.lean.sin());
            q.push(at.px([x, -10.0 - down.max(0.0)]));
        }
        q.push(at.px([3.0 * r, -9.0]));
        q.push(at.px([-3.0 * r, -9.0]));
        st.flat(
            &q,
            at.px([0.0, -9.0]),
            0.0,
            Look::inked([0.9, 0.64, 0.32], Ink::Sand, 0.0, 0.0, 41.0),
            1.0,
        );
    }

    /// Townsfolk on the lawn watching it go up, in Luzzati's commedia colours: their arms go up as it
    /// nears falling, and they hop back when it falls.
    fn crowd(&self, st: &mut Stand) {
        let at = self.at;
        let tw = &self.game.tower;
        let fright = if tw.fall.is_some() {
            1.0
        } else {
            ((tw.danger() - 0.35) / 0.4).clamp(0.0, 1.0)
        };
        let p = at.ppp * 1.15;
        let folk: [(f32, [f32; 3], [f32; 3]); 4] = [
            (0.1, [0.85, 0.3, 0.45], [0.95, 0.85, 0.3]),
            (0.17, [0.2, 0.45, 0.8], [0.9, 0.4, 0.2]),
            (0.25, [0.95, 0.75, 0.2], [0.25, 0.55, 0.35]),
            (0.86, [0.3, 0.6, 0.4], [0.85, 0.25, 0.2]),
        ];
        let hop = ((self.drawing / 2) % 2) as f32;
        for (k, (u, coat, hat)) in folk.into_iter().enumerate() {
            let kf = k as f32;
            let jig = if fright > 0.5 { hop * 3.0 * p } else { 0.0 };
            let (x, y) = (at.w * u, at.lawn + (6.0 + 2.0 * (kf % 2.0)) * p - jig);
            let seed = 160.0 + 5.0 * kf;
            let body = [
                [x - 5.0 * p, y],
                [x - 3.0 * p, y - 15.0 * p],
                [x + 3.0 * p, y - 15.0 * p],
                [x + 5.0 * p, y],
            ];
            st.piece(
                &body,
                body[0],
                0.0,
                Look::inked(coat, Ink::Dots, 2.6, 0.0, seed),
            );
            let head = [x, y - 19.0 * p];
            st.piece(
                &ellipse(head, [3.3 * p, 3.7 * p], 10, 0.0),
                head,
                0.0,
                Look::plain([0.95, 0.76, 0.62], seed + 1.0),
            );
            let brim = [
                [x - 5.0 * p, y - 21.0 * p],
                [x + 5.0 * p, y - 21.0 * p],
                [x + 2.5 * p, y - 25.0 * p],
                [x - 2.5 * p, y - 25.0 * p],
            ];
            st.piece(&brim, brim[0], 0.0, Look::plain(hat, seed + 2.0));
            for side in [-1.0f32, 1.0] {
                let sh = [x + side * 3.0 * p, y - 13.0 * p];
                let rest = [sh[0] + side * 2.5 * p, sh[1] + 9.0 * p];
                let up = [sh[0] + side * 4.0 * p, sh[1] - 9.0 * p];
                let hand = [
                    rest[0] + (up[0] - rest[0]) * fright,
                    rest[1] + (up[1] - rest[1]) * fright,
                ];
                st.piece(
                    &bar(sh, hand, 2.0 * p),
                    sh,
                    0.0,
                    Look::plain(coat, seed + 3.0),
                );
            }
        }
    }

    /// The drills going in under a side, and the soil they drew out heaped beside it.
    fn drills(&self, st: &mut Stand) {
        let at = self.at;
        let tw = &self.game.tower;
        let r = Kind::Ground.r();
        for (i, side) in [-1.0f32, 1.0].into_iter().enumerate() {
            let heap = (tw.drawn[i] as f32).min(12.0);
            if heap > 0.0 {
                let c = at.px([side * (r + 9.0), 0.0]);
                let rr = [(3.0 + 0.9 * heap) * at.s, (1.0 + 0.35 * heap) * at.s];
                let mound: Vec<[f32; 2]> = ellipse(c, rr, 18, std::f32::consts::PI)
                    .into_iter()
                    .filter(|q| q[1] <= c[1] + 0.5)
                    .collect();
                st.piece(
                    &mound,
                    c,
                    0.0,
                    Look::inked([0.62, 0.44, 0.24], Ink::Sand, 0.0, 0.0, 80.0 + i as f32),
                );
            }
            let d = tw.drills[i];
            if d.left <= 0.0 {
                continue;
            }
            let p = 1.0 - d.left / crate::tower::DRILL_S;
            let go = (p * 2.0).min(1.0) - ((p - 0.6).max(0.0) * 2.5);
            let from = at.px([side * (r + 6.0), 0.4]);
            let to = at.px([side * (r - 2.5), -9.0]);
            let tip = [
                from[0] + (to[0] - from[0]) * go,
                from[1] + (to[1] - from[1]) * go,
            ];
            st.piece(
                &bar(from, tip, 1.1 * at.s),
                from,
                0.0,
                Look::inked([0.35, 0.33, 0.36], Ink::Bands, 3.0, 0.0, 84.0),
            );
            let turn = self.t * 9.0;
            let crank = [
                from[0] + turn.cos() * 2.4 * at.s,
                from[1] - 1.2 * at.s + turn.sin() * 0.6 * at.s,
            ];
            st.piece(
                &bar([from[0], from[1] - 1.2 * at.s], crank, 0.6 * at.s),
                from,
                0.0,
                Look::inked([0.55, 0.32, 0.16], Ink::Grain, 0.0, 0.0, 85.0),
            );
        }
    }

    /// The tower as it stands, the storey coming down, the mason and his level.
    fn tower(&self, st: &mut Stand) {
        let at = self.at;
        let tw = &self.game.tower;
        if tw.fall.is_some() {
            return;
        }
        if let Some(first) = self.placed.first() {
            // the foundation, three metres down into the sand, turning with the tower
            let fnd = Placed {
                foot: first.at(0.0, -3.0 / Kind::Ground.h()),
                angle: first.angle,
                kind: Kind::Ground,
            };
            let q = [
                fnd.at(-1.05, 0.0),
                fnd.at(1.05, 0.0),
                fnd.at(1.05, 3.0 / 11.0),
                fnd.at(-1.05, 3.0 / 11.0),
            ];
            st.piece(
                &q.map(|p| at.px(p)),
                at.px(q[3]),
                first.angle,
                Look::inked([0.45, 0.42, 0.4], Ink::Sand, 0.0, 0.0, 90.0),
            );
        }
        for (i, p) in self.placed.iter().enumerate() {
            storey(st, at, p, storey_paint(i, p.kind), 100.0 + i as f32);
        }
        if let Some(u) = self.game.laying() {
            self.coming_down(st, u);
        }
        self.mason(st);
    }

    /// The next storey on its rope, coming down onto the top, bent as the hand gives it, its level on it.
    fn coming_down(&self, st: &mut Stand, u: f32) {
        let at = self.at;
        let tw = &self.game.tower;
        if tw.storeys.len() >= MAX_STOREYS {
            return;
        }
        let kind = tw.next_kind();
        // past eight the chamber is lifted and the new loggia goes in under it: the loggia comes down to
        // where the chamber's foot was
        let top = match self.placed.len() {
            n if n >= REAL => self.placed[n - 1],
            0 => Placed {
                foot: [0.0, -tw.sink()],
                angle: tw.lean,
                kind,
            },
            n => {
                let p = self.placed[n - 1];
                Placed {
                    foot: p.at(0.0, 1.0),
                    angle: p.angle,
                    kind,
                }
            }
        };
        let angle = top.angle + self.game.bend;
        let fall = 1.0 - (u / DROP).min(1.0);
        let lift = fall * fall * 46.0;
        let swing = (self.t * 2.3).sin() * fall * 0.04;
        let p = Placed {
            foot: [top.foot[0], top.foot[1] + lift],
            angle: angle + swing,
            kind,
        };
        let n = self.placed.len();
        // the rope from above the valance to the storey's top
        let hook = at.px(p.at(0.0, 1.0));
        if lift > 0.05 || u < DROP + 0.05 {
            st.piece(
                &bar([hook[0], -10.0], hook, 0.9 * at.ppp),
                hook,
                0.0,
                Look::plain([0.42, 0.28, 0.14], 120.0),
            );
        }
        storey(st, at, &p, storey_paint(n, kind), 100.0 + n as f32);
        level(st, at, &p);
    }

    /// The mason on the top storey's high side, in this round's colour, mallet raised as it is set.
    fn mason(&self, st: &mut Stand) {
        let at = self.at;
        let Some(top) = self.placed.last() else {
            return;
        };
        let side = if self.game.tower.lean > 0.0 {
            -1.0
        } else {
            1.0
        };
        let stand_on = at.px(top.at(side * 0.75, 1.0));
        let p = at.ppp;
        let colour = COLOURS[self.game.colour as usize % 4];
        let tap = match self.game.laying() {
            Some(u) if u > DROP => ((u - DROP) / (1.0 - DROP) * 3.0).fract(),
            _ => 0.6,
        };
        let (x, y) = (stand_on[0], stand_on[1]);
        let legs = [
            [x - 3.5 * p, y],
            [x - 2.0 * p, y - 9.0 * p],
            [x + 2.0 * p, y - 9.0 * p],
            [x + 3.5 * p, y],
        ];
        st.piece(&legs, stand_on, 0.0, Look::plain([0.22, 0.16, 0.2], 130.0));
        let body = [
            [x - 4.5 * p, y - 8.0 * p],
            [x - 3.0 * p, y - 20.0 * p],
            [x + 3.0 * p, y - 20.0 * p],
            [x + 4.5 * p, y - 8.0 * p],
        ];
        st.piece(
            &body,
            stand_on,
            0.0,
            Look::inked(colour, Ink::Dots, 3.0, 0.0, 131.0),
        );
        let head = [x, y - 24.0 * p];
        st.piece(
            &ellipse(head, [3.6 * p, 4.0 * p], 12, 0.0),
            head,
            0.0,
            Look::plain([0.95, 0.74, 0.6], 132.0),
        );
        let hat = [
            [x - 5.0 * p, y - 26.0 * p],
            [x + 5.0 * p, y - 26.0 * p],
            [x + 1.0 * p, y - 32.0 * p],
        ];
        st.piece(&hat, head, 0.0, Look::plain([0.14, 0.1, 0.2], 133.0));
        // the mallet's arm: up, and down onto the stone
        let a = -side * (0.4 + 1.6 * (1.0 - (tap * 2.0 - 1.0).abs()));
        let sh = [x - side * 2.5 * p, y - 18.0 * p];
        let hand = [
            sh[0] - side * 9.0 * p * a.cos().abs(),
            sh[1] + 9.0 * p * a.sin() * -side,
        ];
        st.piece(
            &bar(sh, hand, 2.2 * p),
            sh,
            0.0,
            Look::inked(colour, Ink::None, 0.0, 0.0, 134.0),
        );
        st.piece(
            &ellipse(hand, [2.6 * p, 2.0 * p], 8, 0.0),
            hand,
            0.0,
            Look::inked([0.55, 0.32, 0.16], Ink::Grain, 0.0, 0.0, 135.0),
        );
    }

    /// The storeys falling, each its own piece, coming to rest on the lawn.
    fn falling(&self, st: &mut Stand) {
        let Some(f) = &self.game.tower.fall else {
            return;
        };
        for (i, pc) in f.pieces.iter().enumerate() {
            let (s, c) = pc.angle.sin_cos();
            let hh = 0.5 * pc.kind.h();
            let p = Placed {
                foot: [pc.mid[0] - hh * s, pc.mid[1] - hh * c],
                angle: pc.angle,
                kind: pc.kind,
            };
            storey(st, self.at, &p, storey_paint(i, pc.kind), 100.0 + i as f32);
        }
    }

    /// The players' towers kept on the ledge, each in its colour, a pennant on its top; a gold thread at
    /// the real tower's height.
    fn marks(&self, st: &mut Stand) {
        let at = self.at;
        let marks = &self.game.marks;
        if marks.is_empty() {
            return;
        }
        let ms = (at.h - at.ledge) * 1.25 / 80.0;
        let base_y = at.h - (at.h - at.ledge) * 0.2;
        let real_h = 56.0 * ms;
        let thread = [
            [at.wing * 1.5, base_y - real_h],
            [at.w - at.wing * 1.5, base_y - real_h],
        ];
        st.flat(
            &bar(thread[0], thread[1], 0.8 * at.ppp),
            thread[0],
            0.0,
            Look::plain([0.95, 0.75, 0.3], 140.0),
            0.8,
        );
        for (k, m) in marks.iter().enumerate() {
            let x = at.w * (0.2 + 0.2 * k as f32);
            mini(st, at, m, [x, base_y], ms, 150.0 + 10.0 * k as f32);
        }
    }
}

/// A storey's paper: the real ones marble (a different sheet each), the loggias past the real six another
/// paper (what never was).
fn storey_paint(i: usize, kind: Kind) -> [f32; 3] {
    if kind != Kind::Loggia || i < REAL - 1 {
        MARBLE[i % MARBLE.len()]
    } else {
        DREAM
    }
}

/// One storey cut from its sheet: the ground storey's blind arcade, a loggia's open one, the belfry's.
fn storey(st: &mut Stand, at: Layout, p: &Placed, paint: [f32; 3], seed: f32) {
    let corners = [
        p.at(-1.0, 1.0),
        p.at(1.0, 1.0),
        p.at(1.0, 0.0),
        p.at(-1.0, 0.0),
    ]
    .map(|q| at.px(q));
    let wpt = 2.0 * p.kind.r() * at.s / at.ppp;
    let hpt = p.kind.h() * at.s / at.ppp;
    let look = match p.kind {
        Kind::Ground => Look::inked(paint, Ink::Arcade, wpt / 5.0, -hpt, seed),
        Kind::Loggia => Look::inked(paint, Ink::Arcade, wpt / 6.0, hpt, seed),
        Kind::Chamber => Look::inked(paint, Ink::Belfry, wpt / 3.0, hpt, seed),
    };
    st.piece(&corners, corners[0], p.angle, look);
}

/// The mason's level on the storey coming down: an A-frame, a plumb line from its head, a mark at the
/// middle of its crossbar. The line hangs true; on the mark, the storey stands plumb.
fn level(st: &mut Stand, at: Layout, p: &Placed) {
    let feet = [p.at(-0.55, 1.0), p.at(0.55, 1.0)].map(|q| at.px(q));
    let up = 7.0 * at.s;
    let (s, c) = p.angle.sin_cos();
    let head = [
        (feet[0][0] + feet[1][0]) * 0.5 + s * up,
        (feet[0][1] + feet[1][1]) * 0.5 - c * up,
    ];
    let wood = Look::inked([0.6, 0.36, 0.17], Ink::Grain, 0.0, 0.0, 121.0);
    let w = 0.55 * at.s;
    st.piece(&bar(feet[0], head, w), head, p.angle, wood);
    st.piece(&bar(feet[1], head, w), head, p.angle, wood);
    let mid = |a: [f32; 2]| {
        [
            a[0] + (head[0] - a[0]) * 0.45,
            a[1] + (head[1] - a[1]) * 0.45,
        ]
    };
    let (l, r) = (mid(feet[0]), mid(feet[1]));
    st.piece(&bar(l, r, w), l, p.angle, wood);
    let notch = [(l[0] + r[0]) * 0.5, (l[1] + r[1]) * 0.5];
    st.flat(
        &ellipse(notch, [0.45 * at.s, 0.45 * at.s], 8, 0.0),
        notch,
        0.0,
        Look::plain([0.1, 0.1, 0.2], 122.0),
        1.0,
    );
    let bob = [head[0], head[1] + up * 0.62];
    st.flat(
        &bar(head, bob, 0.18 * at.s),
        head,
        0.0,
        Look::plain([0.15, 0.12, 0.12], 123.0),
        1.0,
    );
    let drop = [
        [bob[0] - 0.7 * at.s, bob[1]],
        [bob[0] + 0.7 * at.s, bob[1]],
        [bob[0], bob[1] + 1.6 * at.s],
    ];
    st.piece(&drop, bob, 0.0, Look::plain([0.85, 0.2, 0.15], 124.0));
}

fn mini(st: &mut Stand, at: Layout, m: &Mark, foot: [f32; 2], ms: f32, seed: f32) {
    let colour = COLOURS[m.colour as usize % 4];
    let mut tw = Tower::new(1);
    tw.lean = m.lean;
    let mut f = [0.0f32, 0.0];
    let mut a = m.lean;
    let mut tip = foot;
    for (i, (k, b)) in m.storeys.iter().enumerate() {
        a += b;
        let p = Placed {
            foot: f,
            angle: a,
            kind: *k,
        };
        let px = |q: [f32; 2]| [foot[0] + q[0] * ms, foot[1] - q[1] * ms];
        let corners = [
            p.at(-1.0, 1.0),
            p.at(1.0, 1.0),
            p.at(1.0, 0.0),
            p.at(-1.0, 0.0),
        ]
        .map(px);
        let paint = mix3(MARBLE[i % 3], colour, 0.78);
        st.piece(
            &corners,
            corners[0],
            a,
            Look::inked(paint, Ink::Dots, 2.2, 0.0, seed + i as f32),
        );
        f = p.at(0.0, 1.0);
        tip = px(f);
    }
    let pole = [tip[0], tip[1] - 9.0 * at.ppp];
    st.flat(
        &bar(tip, pole, 0.9 * at.ppp),
        tip,
        0.0,
        Look::plain([0.2, 0.15, 0.15], seed + 20.0),
        1.0,
    );
    let flag = [
        pole,
        [pole[0] + 9.0 * at.ppp, pole[1] + 2.5 * at.ppp],
        [pole[0], pole[1] + 5.0 * at.ppp],
    ];
    st.piece(&flag, pole, 0.0, Look::plain(colour, seed + 21.0));
}

/// Whether a point (pixels) is on the ground (the lawn and the section under it) rather than in the sky.
pub fn on_ground(at: &Layout, q: [f32; 2]) -> bool {
    q[1] > at.lawn - 6.0 * at.ppp && q[1] < at.ledge
}

/// The phase's name, for the check's anchors and logs.
pub fn phase_name(g: &Game) -> &'static str {
    match g.phase {
        Phase::Lay { .. } => "lay",
        Phase::Pause { .. } => "pause",
        Phase::Fall { .. } => "fall",
        Phase::Curtain { .. } => "curtain",
    }
}
