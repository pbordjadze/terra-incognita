//! The stage, laid out on the stand for one exposure: the sky and its sun, the cathedral, the lawn of the
//! Piazza, the ground cut open under it (its sands and its clay), the tower and the storey coming down,
//! the mason and his level, the drills, the marks on the stage's ledge and the curtain, in the order
//! they lie on the glass (first lowest). Luzzati built his films as theatre: a proscenium, wings and a
//! curtain that comes down between acts.

use crate::build::{heap_fit, Cutting};
use crate::cut::{bar, ellipse, hash, Ink, Look, Stand};
use crate::game::{Game, Phase};
use crate::scenery::{cathedral, cloud, crescent, curtain, ground, ledge, sky, star, sun};
use crate::tower::{chain, Chain};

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
    /// the tower as drawn (`tower::chain`)
    pub chain: &'a Chain,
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
        self.strata(stand);
        self.water(stand);
        self.hollows(stand);
        self.heave(stand);
        self.crowd(stand);
        self.drills(stand);
        self.tower(stand);
        self.falling(stand);
        self.marks(stand);
        curtain(stand, at, self.game.curtain(), self.t);
        self.call(stand);
    }

    /// 0 day, 1 night (`Game::dusk`).
    fn night(&self) -> f32 {
        let k = self.game.night.clamp(0.0, 1.0);
        k * k * (3.0 - 2.0 * k)
    }

    /// The sun by day, setting as the dusk comes on; the moon and stars by night; the clouds drifting,
    /// a magpie now and then.
    fn heavens(&self, st: &mut Stand, night: f32) {
        let at = self.at;
        let arc = |u: f32| {
            let x = at.w * (0.12 + 0.76 * u);
            let y = at.top + at.h * 0.07 + (1.0 - (std::f32::consts::PI * u).sin()) * at.h * 0.22;
            [x, y]
        };
        if night < 0.6 {
            // it sets only into the centuries' night (the pause's dimming leaves it where it is)
            let set = ((night - 0.4) / 0.2).clamp(0.0, 1.0);
            // after the night (the moon has crossed), the dawn's sun rises from the east
            let u = if self.game.moon > 0.0 {
                0.25 * (1.0 - set)
            } else {
                (0.22 + 0.01 * self.game.t).min(0.55) + 0.45 * set * set
            };
            sun(st, at, arc(u), self.t);
        }
        if night > 0.5 {
            let c = arc(0.08 + 0.6 * self.game.moon);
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
                    (night - 0.3) / 0.7,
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

    /// The players' towers kept on the ledge, each in its colour, a pennant on its top; a gold thread at
    /// the real tower's height.
    fn marks(&self, st: &mut Stand) {
        let at = self.at;
        let marks = &self.game.marks;
        if marks.is_empty() {
            return;
        }
        let ms = (at.h - at.ledge) * 1.0 / 80.0;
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
            let slot = at.w * (0.2 + 0.2 * k as f32);
            let mut cut = Cutting {
                foot: [slot, base_y],
                s: ms,
                ppp: at.ppp,
                colour: COLOURS[m.colour as usize % 4],
                tinted: true,
                seed: 150.0 + 10.0 * k as f32,
            };
            match &m.heap {
                // a tower whose ground gave way: the heap it fell to, fitted to its place on the ledge
                Some(h) => {
                    let (squeeze, mid) = heap_fit(h, ms, at.w * 0.17);
                    cut.foot[0] = slot - mid * ms;
                    cut.heap(st, m, h, squeeze, |_| 0.0);
                }
                // one that stood to the end, as it stood: its own lean, its own bends, its pennant
                None => {
                    let ch = chain(m.storeys.iter().copied(), m.lean, [0.0, 0.0]);
                    cut.tower(st, &ch, true);
                }
            }
        }
    }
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
        Phase::Ages { .. } => "ages",
        Phase::Fall { .. } => "fall",
        Phase::Curtain { .. } => "curtain",
    }
}
