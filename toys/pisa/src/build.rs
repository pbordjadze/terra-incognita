//! The tower cut from its papers and laid on the stand: the foundation, each storey on the one under it
//! with the wedge of extra courses under its taller side where it was bent back (`tower::chain`), the
//! storey coming down on its rope with the mason's level on it, the mason, and the storeys falling. The
//! players' towers on the ledge and at the curtain call are cut the same way, smaller or larger.

use crate::cut::{bar, ellipse, Ink, Look, Stand};
use crate::game::{Rubble, DROP};
use crate::stage::{mix3, Layout, Shot, COLOURS};
use crate::tower::{chain, Chain, Drawn, Kind, Placed, MAX_STOREYS, REAL, SHOW};

const MARBLE: [[f32; 3]; 3] = [[0.96, 0.9, 0.74], [0.97, 0.84, 0.76], [0.93, 0.9, 0.8]];
/// The storeys past the real eight, painted on another paper: what never was.
const DREAM: [f32; 3] = [0.74, 0.88, 0.9];

/// How a tower is cut: where its metres fall on the stand, and how finely it is painted.
#[derive(Clone, Copy)]
pub struct Cutting {
    /// the foot of the tower (pixels) and pixels a metre
    pub foot: [f32; 2],
    pub s: f32,
    pub ppp: f32,
    /// the player's colour, for the wedges (and the whole, if `tinted`)
    pub colour: [f32; 3],
    /// painted in the player's colour with rows of dots (a mark), or in marble with its arcades
    pub tinted: bool,
    pub seed: f32,
}

impl Cutting {
    pub fn px(&self, q: [f32; 2]) -> [f32; 2] {
        [self.foot[0] + q[0] * self.s, self.foot[1] - q[1] * self.s]
    }

    /// The wedge of courses under a storey's taller side: the stone of the storey, its courses ruled,
    /// edged in the colour of the player who bent it.
    pub fn wedge(&self, st: &mut Stand, w: &[[f32; 2]; 3], angle: f32, i: usize) {
        let q = w.map(|p| self.px(p));
        let paint = if self.tinted {
            mix3(self.colour, [0.1, 0.06, 0.1], 0.35)
        } else {
            mix3(MARBLE[i % MARBLE.len()], self.colour, 0.9)
        };
        let courses = (0.9 * self.s / self.ppp).max(2.0);
        st.piece(
            &q,
            q[0],
            angle,
            Look::inked(paint, Ink::Bands, courses, 0.0, self.seed + 30.0 + i as f32),
        );
    }

    /// One storey cut from its sheet: the ground storey's blind arcade, a loggia's open one, the
    /// belfry's; or, tinted, a mark's rows of dots.
    pub fn storey(&self, st: &mut Stand, p: &Placed, i: usize) {
        let corners = [
            p.at(-1.0, 1.0),
            p.at(1.0, 1.0),
            p.at(1.0, 0.0),
            p.at(-1.0, 0.0),
        ]
        .map(|q| self.px(q));
        let seed = self.seed + i as f32;
        let look = if self.tinted {
            let paint = mix3(MARBLE[i % 3], self.colour, 0.78);
            Look::inked(paint, Ink::Dots, 2.2, 0.0, seed)
        } else {
            let paint = storey_paint(i, p.kind);
            let wpt = 2.0 * p.kind.r() * self.s / self.ppp;
            let hpt = p.kind.h() * self.s / self.ppp;
            match p.kind {
                Kind::Ground => Look::inked(paint, Ink::Arcade, wpt / 5.0, -hpt, seed),
                Kind::Loggia => Look::inked(paint, Ink::Arcade, wpt / 6.0, hpt, seed),
                Kind::Chamber => Look::inked(paint, Ink::Belfry, wpt / 3.0, hpt, seed),
            }
        };
        st.piece(&corners, corners[0], p.angle, look);
    }

    /// A whole tower: each storey's wedge, then the storey over it; a pennant on its top if `flag`.
    pub fn tower(&self, st: &mut Stand, ch: &Chain, flag: bool) {
        for (i, d) in ch.storeys().iter().enumerate() {
            if let Some(w) = &d.wedge {
                self.wedge(st, w, d.p.angle, i);
            }
            self.storey(st, &d.p, i);
        }
        if !flag {
            return;
        }
        let tip = ch
            .storeys()
            .last()
            .map_or(self.foot, |d| self.px(d.p.at(0.0, 1.0)));
        let u = self.ppp * (self.s / self.ppp / 1.2).clamp(0.6, 3.0);
        let pole = [tip[0], tip[1] - 9.0 * u];
        st.flat(
            &bar(tip, pole, 0.9 * u),
            tip,
            0.0,
            Look::plain([0.2, 0.15, 0.15], self.seed + 20.0),
            1.0,
        );
        let flag = [
            pole,
            [pole[0] + 9.0 * u, pole[1] + 2.5 * u],
            [pole[0], pole[1] + 5.0 * u],
        ];
        st.piece(&flag, pole, 0.0, Look::plain(self.colour, self.seed + 21.0));
    }
}

impl Cutting {
    /// A heap: each storey lying where it came to rest, the line they fell along drawn together by
    /// `squeeze` (1 as they lay) so the stones pile, `hop` lifting one now and then (pixels up, by storey),
    /// as a heap takes its bow.
    pub fn heap(
        &self,
        st: &mut Stand,
        m: &crate::game::Mark,
        rubble: &[Rubble],
        squeeze: f32,
        hop: impl Fn(usize) -> f32,
    ) {
        for (i, ((kind, _), (mid, angle))) in m.storeys.iter().zip(rubble).enumerate() {
            let mid = [mid[0] * squeeze, mid[1]];
            let (s, c) = angle.sin_cos();
            let hh = 0.5 * kind.h();
            let lift = hop(i) / self.s.max(1e-3);
            let p = Placed {
                foot: [mid[0] - hh * s, mid[1] + lift - hh * c],
                angle: *angle,
                kind: *kind,
            };
            self.storey(st, &p, i);
        }
    }
}

/// How to fit a heap `wide` pixels across at `s` pixels a metre: the squeeze that draws its stones together
/// (`Cutting::heap`), and the middle of its reach (metres, squeezed) to centre on.
pub fn heap_fit(rubble: &[Rubble], s: f32, wide: f32) -> (f32, f32) {
    let (lo, hi) = rubble
        .iter()
        .fold((f32::MAX, f32::MIN), |(lo, hi), (mid, _)| {
            (lo.min(mid[0]), hi.max(mid[0]))
        });
    if lo > hi {
        return (1.0, 0.0);
    }
    // the stones' own size (about 15 m) stays; the spread between their middles is drawn in
    let spread = (hi - lo).max(1.0);
    let squeeze = ((wide / s.max(1e-3) - 15.0) / spread).clamp(0.05, 1.0);
    (squeeze, 0.5 * (lo + hi) * squeeze)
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

impl Shot<'_> {
    fn cutting(&self) -> Cutting {
        Cutting {
            foot: self.at.foot,
            s: self.at.s,
            ppp: self.at.ppp,
            colour: COLOURS[self.game.colour as usize % 4],
            tinted: false,
            seed: 100.0,
        }
    }

    /// The tower as it stands, the storey coming down, the mason and his level.
    pub(crate) fn tower(&self, st: &mut Stand) {
        let at = self.at;
        let tw = &self.game.tower;
        if tw.fall.is_some() {
            return;
        }
        if !tw.storeys.is_empty() {
            // the foundation, three metres down into the sand, turning with the ground
            let fnd = Placed {
                foot: [0.0, -tw.sink()],
                angle: tw.lean * SHOW,
                kind: Kind::Ground,
            };
            let q = [
                fnd.at(-1.05, -3.0 / 11.0),
                fnd.at(1.05, -3.0 / 11.0),
                fnd.at(1.05, 0.0),
                fnd.at(-1.05, 0.0),
            ];
            st.piece(
                &q.map(|p| at.px(p)),
                at.px(q[3]),
                fnd.angle,
                Look::inked([0.45, 0.42, 0.4], Ink::Sand, 0.0, 0.0, 90.0),
            );
        }
        self.cutting().tower(st, self.chain, false);
        if let Some(u) = self.game.laying() {
            self.coming_down(st, u);
        }
        self.mason(st);
    }

    /// The next storey on its rope, coming down onto the top, bent as the hand gives it (its wedge with
    /// it), its level on it.
    fn coming_down(&self, st: &mut Stand, u: f32) {
        let at = self.at;
        let tw = &self.game.tower;
        let n = tw.storeys.len();
        if n >= MAX_STOREYS {
            return;
        }
        // past eight the chamber is lifted and the new loggia goes in under it
        let k = if n >= REAL { n - 1 } else { n };
        let next = (tw.next_kind(), self.game.bend);
        let s = &tw.storeys;
        let with = chain(
            (0..=n).map(|j| match j {
                j if j < k => (s[j].kind, s[j].bend),
                j if j == k => next,
                j => (s[j - 1].kind, s[j - 1].bend),
            }),
            tw.lean,
            [0.0, -tw.sink()],
        );
        let Drawn { p: laid, wedge } = with.at[k];
        let fall = 1.0 - (u / DROP).min(1.0);
        let lift = fall * fall * 46.0;
        let swing = (self.t * 2.3).sin() * fall * 0.04;
        let p = Placed {
            foot: [laid.foot[0], laid.foot[1] + lift],
            angle: laid.angle + swing,
            kind: laid.kind,
        };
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
        let cut = self.cutting();
        if let Some(w) = wedge {
            let (sn, cs) = swing.sin_cos();
            let f = laid.foot;
            let w = w.map(|q| {
                let (dx, dy) = (q[0] - f[0], q[1] - f[1]);
                [f[0] + dx * cs + dy * sn, f[1] + lift - dx * sn + dy * cs]
            });
            cut.wedge(st, &w, p.angle, k);
        }
        cut.storey(st, &p, k);
        level(st, at, &p);
    }

    /// The mason on the top storey's high side, in this round's colour, mallet raised as it is set.
    fn mason(&self, st: &mut Stand) {
        let at = self.at;
        let Some(top) = self.chain.storeys().last().map(|d| d.p) else {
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

    /// The storeys falling, each its own piece with its wedge, coming to rest on the lawn.
    pub(crate) fn falling(&self, st: &mut Stand) {
        let Some(f) = &self.game.tower.fall else {
            return;
        };
        let cut = self.cutting();
        for (i, pc) in f.pieces.iter().enumerate() {
            let (s, c) = pc.angle.sin_cos();
            let hh = 0.5 * pc.kind.h();
            if let Some(w) = &pc.wedge {
                cut.wedge(st, &w.map(|q| pc.world(q)), pc.angle, i);
            }
            let p = Placed {
                foot: [pc.mid[0] - hh * s, pc.mid[1] - hh * c],
                angle: pc.angle,
                kind: pc.kind,
            };
            cut.storey(st, &p, i);
        }
    }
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
