//! One exposure of the stand: the pieces laid from the table as it is, lowest first. The alley's
//! flagstones, the tub and the canvas tied over it are the background, drawn once and left on the stand (a
//! cut-out animator's background); the tops, the hands, their cords and the tops won are moved for every
//! exposure, and the sparks of a clash are drawn afresh (the drawn animation Kōuchi mixed in).

use crate::cut::{bar, ellipse, hash, Ink, Look, Stand};
use crate::figures;
use crate::keep;
use crate::physics::{Kind, State, Top};
use crate::table::Table;

/// The papers' greys.
pub mod tone {
    pub const GROUND: f32 = 0.66;
    pub const TUB: f32 = 0.4;
    pub const HOOP: f32 = 0.1;
    pub const ROPE: f32 = 0.33;
    pub const CANVAS: f32 = 0.9;
    /// Each seat's tops: white card, black card, then the greys between.
    pub const TOPS: [f32; 4] = [0.93, 0.16, 0.66, 0.42];
}

/// A spark struck where two tops met: where (m), when (the toy's clock), how hard.
#[derive(Clone, Copy, Debug)]
pub struct Spark {
    pub at: [f64; 2],
    pub t: f64,
    pub strength: f32,
    pub seed: f32,
    /// Dust off the stones where a top came down (else a clash's sparks).
    pub dust: bool,
    /// The two tops that struck and where they stood as they did (m), for the drawing of the blow.
    pub pair: Option<([usize; 2], [[f64; 2]; 2])>,
}

/// One exposure: the drawing of a hard blow stands this long (s), the tops drawn touching where they
/// struck.
const IMPACT: f64 = 1.0 / crate::camera::HZ;

/// What the scene needs beyond the table: pixels a point, the exposure's number, the sparks.
pub struct Shot<'a> {
    pub table: &'a Table,
    pub ppp: f32,
    pub drawing: i64,
    pub sparks: &'a [Spark],
}

impl Shot<'_> {
    /// A place on the canvas (m) on the stand (px).
    pub fn px(&self, p: [f64; 2]) -> [f32; 2] {
        let q = self.table.to_screen(p);
        [q[0] as f32 * self.ppp, q[1] as f32 * self.ppp]
    }

    /// Points on the screen to the stand's pixels.
    pub fn pt(&self, p: [f64; 2]) -> [f32; 2] {
        [p[0] as f32 * self.ppp, p[1] as f32 * self.ppp]
    }

    /// Metres on the canvas to pixels.
    pub fn k(&self) -> f32 {
        (self.table.scale() as f32) * self.ppp
    }

    pub fn lay(&self, stand: &mut Stand) {
        let t = self.table;
        let key = (t.size[0] as u64) << 40
            ^ (t.size[1] as u64) << 20
            ^ (self.ppp * 100.0) as u64
            ^ (t.seats.len() as u64) << 60
            ^ (0..t.hands.len())
                .map(|s| (t.to_throw(s) as u64) << (50 + s))
                .fold(0, |a, b| a ^ b);
        stand.still(key, |s| self.background(s));
        keep::piles(self, stand);
        for s in 0..t.hands.len() {
            crate::invite::seat(self, stand, s);
        }
        // the match won, the winner has picked up their own top and the canvas is bare
        let bare = keep::gathered(t).is_some();
        // what lies still first: tops fallen on the canvas or knocked off onto the ground
        for (i, top) in t.round.canvas.tops.iter().enumerate() {
            let flung = top.state == State::Off && top.hop[0] > 0.0;
            if matches!(top.state, State::Fallen | State::Off)
                && !flung
                && !keep::taken(self, i)
                && !bare
            {
                self.fallen(stand, top, i);
            }
        }
        keep::carried(self, stand);
        let impact = self.impact();
        for (i, top) in t.round.canvas.tops.iter().enumerate() {
            if top.state == State::Spinning && !bare {
                self.spinning(stand, top, i, impact);
            }
        }
        self.sparks(stand);
        // a top flung over the rim, in the air over the tub's staves
        for (i, top) in t.round.canvas.tops.iter().enumerate() {
            if top.state == State::Off && top.hop[0] > 0.0 {
                self.spinning(stand, top, i, None);
            }
        }
        for s in 0..t.hands.len() {
            figures::hand(self, stand, s);
        }
        for (i, top) in t.round.canvas.tops.iter().enumerate() {
            if let State::Flying { left, flight, .. } = top.state {
                self.flying(stand, top, i, (left / flight.max(1e-3)) as f32);
            }
        }
    }

    fn background(&self, s: &mut Stand) {
        let t = self.table;
        let (w, h) = (t.size[0] as f32 * self.ppp, t.size[1] as f32 * self.ppp);
        let m = 4.0 * self.ppp;
        let ground = [[-m, -m], [w + m, -m], [w + m, h + m], [-m, h + m]];
        s.flat(
            &ground,
            [0.0, 0.0],
            0.0,
            Look::inked(tone::GROUND, Ink::Stones, 0.45, 1.0),
            1.0,
        );
        for seat in 0..t.places.len() {
            self.mat(s, seat);
            self.geta(s, seat);
        }
        let c = self.pt(t.centre);
        let r = t.rim as f32 * self.ppp;
        let disc = |k: f32| ellipse(c, [r * k, r * k], 72, 0.0);
        s.convex(&disc(1.17), Look::plain(tone::HOOP, 2.0), true);
        s.convex(
            &disc(1.13),
            Look::inked(tone::TUB, Ink::Grain, 0.5, 3.0),
            false,
        );
        // the staves' joints
        for k in 0..28 {
            let a = k as f32 / 28.0 * std::f32::consts::TAU + 0.05;
            let (sn, cs) = a.sin_cos();
            let from = [c[0] + cs * r * 1.03, c[1] + sn * r * 1.03];
            let to = [c[0] + cs * r * 1.13, c[1] + sn * r * 1.13];
            s.flat(
                &bar(from, to, 1.1 * self.ppp),
                c,
                0.0,
                Look::plain(0.1, 4.0 + k as f32),
                0.8,
            );
        }
        // the rope that ties the sheet over the rim, and the sheet
        s.convex(
            &disc(1.045),
            Look::inked(tone::ROPE, Ink::Rope, 0.8, 5.0),
            true,
        );
        s.convex(
            &disc(1.0),
            Look::inked(tone::CANVAS, Ink::Weave, 1.0, 6.0),
            false,
        );
        // the sag, as an animator shades a bowl in cut paper: sheets a shade darker toward the middle
        for (k, (rr, tn)) in [(0.78, 0.86), (0.54, 0.82), (0.3, 0.78)].iter().enumerate() {
            let o = ellipse(c, [r * rr, r * rr], 56, k as f32);
            s.flat(
                &o,
                c,
                0.0,
                Look::inked(*tn, Ink::Weave, 1.0, 7.0 + k as f32),
                1.0,
            );
        }
        self.folds(s, c, r);
    }

    /// The straw mat a player kneels on: lit (a pale new mat under the lamp) while they are still to throw,
    /// in shadow once their top is in.
    fn mat(&self, s: &mut Stand, seat: usize) {
        let p = &self.table.places[seat];
        let lit = self.table.to_throw(seat);
        let q: Vec<[f32; 2]> = p.mat.iter().map(|&c| self.pt(c)).collect();
        let (tn, ink) = if lit { (0.93, 0.5) } else { (0.55, 0.8) };
        s.outlined(
            &q,
            Look::inked(tn, Ink::Weave, ink, 30.0 + seat as f32),
            1.6 * self.ppp,
        );
        // its cloth borders along the two sides
        let k = self.ppp;
        for (a, b) in [(0, 3), (1, 2)] {
            let (a, b) = (q[a], q[b]);
            let d = [b[0] - a[0], b[1] - a[1]];
            let l = d[0].hypot(d[1]).max(1.0);
            let n = [-d[1] / l, d[0] / l];
            let sgn = if (n[0] * (q[0][0] + q[1][0] - 2.0 * a[0])
                + n[1] * (q[0][1] + q[1][1] - 2.0 * a[1]))
                > 0.0
            {
                1.0
            } else {
                -1.0
            };
            let w = 7.0 * k * sgn;
            let band = [
                a,
                b,
                [b[0] + n[0] * w, b[1] + n[1] * w],
                [a[0] + n[0] * w, a[1] + n[1] * w],
            ];
            s.flat(
                &band,
                a,
                0.0,
                Look::inked(
                    if lit { 0.2 } else { 0.12 },
                    Ink::Kasuri,
                    0.6,
                    33.0 + seat as f32,
                ),
                1.0,
            );
        }
    }

    /// A player's geta, kicked off at their edge as they squat to play: two wooden clogs, their thongs.
    fn geta(&self, s: &mut Stand, seat: usize) {
        let p = &self.table.places[seat];
        let k = self.ppp;
        let up = [p.up[0] as f32, p.up[1] as f32];
        let right = [p.right[0] as f32, p.right[1] as f32];
        let e = self.pt(p.shoulder);
        for (j, side) in [-150.0f32, -118.0].iter().enumerate() {
            let c = [
                e[0] + right[0] * side * k + up[0] * 26.0 * k,
                e[1] + right[1] * side * k + up[1] * 26.0 * k,
            ];
            let tilt = 0.12 * (j as f32 - 0.5);
            let (sn, cs) = tilt.sin_cos();
            let d = [up[0] * cs + right[0] * sn, up[1] * cs + right[1] * sn];
            let n = [-d[1], d[0]];
            let q = |x: f32, y: f32| {
                [
                    c[0] + (n[0] * x + d[0] * y) * k,
                    c[1] + (n[1] * x + d[1] * y) * k,
                ]
            };
            let sole: Vec<[f32; 2]> = (0..20)
                .map(|i| {
                    let a = i as f32 / 20.0 * std::f32::consts::TAU;
                    let (x, y) = (a.cos(), a.sin());
                    // a rounded oblong
                    let sx = x.signum() * x.abs().powf(0.45) * 11.0;
                    let sy = y.signum() * y.abs().powf(0.45) * 25.0;
                    q(sx, sy)
                })
                .collect();
            s.inked(
                &sole,
                Look::inked(0.58, Ink::Grain, 0.6, 60.0 + j as f32),
                1.2 * k,
                true,
            );
            // the thong: from between the toes to the sole's two sides
            let toe = q(0.0, 14.0);
            for x in [-10.0, 10.0] {
                s.flat(
                    &bar(toe, q(x, -3.0), 3.2 * k),
                    c,
                    0.0,
                    Look::plain(0.12, 62.0),
                    1.0,
                );
            }
        }
    }

    /// The sheet's folds, gathered where it is tied and running down into the bowl.
    fn folds(&self, s: &mut Stand, c: [f32; 2], r: f32) {
        for k in 0..14 {
            let a0 = k as f32 / 14.0 * std::f32::consts::TAU + 0.3 * hash(k as f32, 1.0);
            let reach = 0.35 + 0.3 * hash(k as f32, 2.0);
            let bend = (hash(k as f32, 3.0) - 0.5) * 0.5;
            let mut last: Option<[f32; 2]> = None;
            for j in 0..=6 {
                let u = j as f32 / 6.0;
                let rr = r * (0.99 - u * reach);
                let a = a0 + bend * u * u;
                let p = [c[0] + a.cos() * rr, c[1] + a.sin() * rr];
                if let Some(q) = last {
                    let wdt = (1.6 - u * 1.2) * self.ppp;
                    s.flat(
                        &bar(q, p, wdt),
                        c,
                        0.0,
                        Look::plain(0.55, 20.0 + k as f32),
                        0.55 * (1.0 - u * 0.8),
                    );
                }
                last = Some(p);
            }
        }
    }

    fn top_tone(&self, top: &Top) -> f32 {
        tone::TOPS[top.owner % tone::TOPS.len()]
    }

    /// The hard blow being drawn this exposure, if one was struck since the last: which two tops and
    /// where they stood touching.
    fn impact(&self) -> Option<([usize; 2], [[f64; 2]; 2])> {
        let now = self.table.clock;
        self.sparks
            .iter()
            .rev()
            .find(|sp| !sp.dust && sp.strength > 0.5 && (0.0..IMPACT).contains(&(now - sp.t)))
            .and_then(|sp| sp.pair)
    }

    fn spinning(
        &self,
        s: &mut Stand,
        top: &Top,
        i: usize,
        impact: Option<([usize; 2], [[f64; 2]; 2])>,
    ) {
        let k = self.k();
        let sh = top.kind.shape();
        // the drawing of a blow: the two tops where they met, touching, the burst between them
        let struck = impact.and_then(|(ij, at)| ij.iter().position(|&j| j == i).map(|n| at[n]));
        let c = self.px(struck.unwrap_or(top.pos));
        let r = sh.radius as f32 * k;
        // the lean, made plain: the face slides and squashes toward where it leans (exaggerated three times
        // over, as an animator would to be seen); the nutation shivers it, and on every exposure the face
        // is drawn wobbling a step further round, more the more it leans
        let nut = top.nut as f32 * (top.nut_phase as f32 * std::f32::consts::TAU).sin();
        let lean = [
            top.tilt[0] as f32 * (1.0 + nut),
            top.tilt[1] as f32 * (1.0 + nut),
        ];
        let mut screen_lean = self.dir(lean);
        let lean_mag = screen_lean[0].hypot(screen_lean[1]);
        let fast = top.spin.abs() > 30.0;
        if top.state == State::Spinning && fast {
            let wob = (0.08 + 0.6 * lean_mag).min(0.22);
            let a = self.drawing as f32 * 1.9 * (top.spin.signum() as f32) + i as f32 * 2.1;
            screen_lean = [
                screen_lean[0] + wob * a.cos(),
                screen_lean[1] + wob * a.sin(),
            ];
        }
        // knocked up off the sheet (or flung over the rim), the piece is lifted toward the lamp: bigger, its
        // shadow further off; going over, it tumbles
        let lift = (top.hop[0] / 0.008).min(1.5) as f32;
        let r = r * (1.0 + 0.25 * lift);
        if top.state == State::Off {
            let a = top.age as f32 * 30.0 + i as f32;
            screen_lean = [0.5 * a.cos(), 0.5 * a.sin()];
        }
        let slide = if struck.is_some() { 0.0 } else { 3.0 };
        let face = [
            c[0] + screen_lean[0] * sh.rim as f32 * k * slide,
            c[1] + screen_lean[1] * sh.rim as f32 * k * slide,
        ];
        if struck.is_none() {
            self.smear(s, top, face, r);
        }
        figures::top(
            self,
            s,
            figures::TopLook {
                at: face,
                r,
                kind: top.kind,
                tone: self.top_tone(top),
                spin: top.spin as f32,
                turn: top.turn as f32,
                lean: screen_lean,
                seed: 100.0 + i as f32 * 7.0,
                lift,
                seat: top.owner,
            },
        );
    }

    /// A top sliding fast leaves its smear behind it, as the cartoonists cut it: two paler copies of its
    /// disc where it was over the last exposure.
    fn smear(&self, s: &mut Stand, top: &Top, at: [f32; 2], r: f32) {
        let v = self.dir([top.vel[0] as f32, top.vel[1] as f32]);
        let step = self.k() / crate::camera::HZ as f32;
        let d = [v[0] * step, v[1] * step];
        let len = d[0].hypot(d[1]);
        if len < r * 0.3 {
            return;
        }
        let d = if len > r * 1.6 {
            [d[0] * r * 1.6 / len, d[1] * r * 1.6 / len]
        } else {
            d
        };
        for (g, alpha) in [(1.0f32, 0.16f32), (0.5, 0.3)] {
            let c = [at[0] - d[0] * g, at[1] - d[1] * g];
            let disc = ellipse(c, [r * 0.97, r * 0.97], 20, 0.0);
            s.flat(
                &disc,
                c,
                0.0,
                Look::plain(self.top_tone(top), 260.0 + g),
                alpha,
            );
        }
    }

    /// A direction on the canvas as one on the screen (the table turns on its side).
    pub fn dir(&self, v: [f32; 2]) -> [f32; 2] {
        if self.table.size[0] > self.table.size[1] {
            [v[1], -v[0]]
        } else {
            v
        }
    }

    fn fallen(&self, s: &mut Stand, top: &Top, i: usize) {
        let k = self.k();
        let r = top.kind.shape().radius as f32 * k;
        // (one flung off the screen's side lies just inside it, where the eye can find it)
        let c = self.px(top.pos);
        let (w, h) = (
            self.table.size[0] as f32 * self.ppp,
            self.table.size[1] as f32 * self.ppp,
        );
        let m = 1.3 * r;
        let c = [c[0].clamp(m, (w - m).max(m)), c[1].clamp(m, (h - m).max(m))];
        let l = (top.tilt[0].hypot(top.tilt[1]) as f32).max(1e-4);
        let d = self.dir([top.tilt[0] as f32 / l, top.tilt[1] as f32 / l]);
        figures::tipped(
            self,
            s,
            figures::TopLook {
                at: c,
                r,
                kind: top.kind,
                tone: self.top_tone(top),
                spin: 0.0,
                turn: top.turn as f32,
                lean: d,
                seed: 300.0 + i as f32,
                lift: 0.0,
                seat: top.owner,
            },
        );
    }

    /// A top in the air, `left` of its flight still to go.
    fn flying(&self, s: &mut Stand, top: &Top, i: usize, left: f32) {
        let u = (1.0 - left).clamp(0.0, 1.0);
        // from the thrower's hand, as drawn
        let a = figures::hand_at(self, top.owner);
        let b = self.px(top.pos);
        let p = [a[0] + (b[0] - a[0]) * u, a[1] + (b[1] - a[1]) * u];
        // up in an arc: bigger toward the lamp, its shadow further off
        let lift = 4.0 * u * (1.0 - u);
        let r = top.kind.shape().radius as f32 * self.k() * (1.0 + 0.35 * lift);
        figures::top(
            self,
            s,
            figures::TopLook {
                at: p,
                r,
                kind: top.kind,
                tone: self.top_tone(top),
                spin: top.spin as f32,
                turn: top.turn as f32,
                lean: [0.0, 0.0],
                seed: 200.0 + i as f32,
                lift,
                seat: top.owner,
            },
        );
        figures::cord_to(self, s, top.owner, p);
    }

    fn sparks(&self, s: &mut Stand) {
        let now = self.table.clock;
        for sp in self.sparks {
            let age = (now - sp.t) as f32;
            if sp.dust {
                if (0.0..0.3).contains(&age) {
                    self.dust(s, sp, age);
                }
                continue;
            }
            if !(0.0..0.13).contains(&age) {
                continue;
            }
            let c = self.px(sp.at);
            // the burst only in the drawing of the blow itself, where the two tops touch
            if sp.strength > 0.5 && (age as f64) < IMPACT {
                self.burst(s, c, sp, age);
            }
            let n = 3 + (sp.strength * 6.0).min(6.0) as usize;
            let long = (6.0 + 22.0 * sp.strength.min(1.0)) * self.ppp * (1.0 - age * 3.0);
            // and the sparks fly off from where they struck, gone in two exposures
            let fly = age * 260.0 * self.ppp;
            for j in 0..n {
                let a = hash(sp.seed, j as f32) * std::f32::consts::TAU;
                let (sn, cs) = a.sin_cos();
                let l = long * (0.5 + hash(sp.seed, j as f32 + 9.0));
                let from = [c[0] + cs * (l * 0.25 + fly), c[1] + sn * (l * 0.25 + fly)];
                let to = [c[0] + cs * (l + fly), c[1] + sn * (l + fly)];
                s.flat(
                    &bar(from, to, 2.6 * self.ppp),
                    c,
                    0.0,
                    Look::plain(0.05, sp.seed),
                    1.0,
                );
                s.flat(
                    &bar(from, to, 1.2 * self.ppp),
                    c,
                    0.0,
                    Look::plain(0.97, sp.seed),
                    1.0,
                );
            }
        }
    }
}

impl Shot<'_> {
    /// A hard blow's burst: a jagged star cut from white paper and laid under the sparks for a drawing
    /// or two (the drawn impact the silent cartoons cut out and slipped in), bigger the harder the blow.
    fn burst(&self, s: &mut Stand, c: [f32; 2], sp: &Spark, age: f32) {
        let k = self.k() * 0.015;
        let size = k * (0.55 + 0.25 * sp.strength.min(2.0)) * (1.0 - age * 2.5).max(0.4);
        let n = 9;
        let star: Vec<[f32; 2]> = (0..2 * n)
            .map(|j| {
                let a = j as f32 / (2 * n) as f32 * std::f32::consts::TAU + sp.seed;
                let r = if j % 2 == 0 {
                    size * (0.85 + 0.4 * hash(sp.seed, j as f32))
                } else {
                    size * 0.38
                };
                [c[0] + a.cos() * r, c[1] + a.sin() * r]
            })
            .collect();
        s.outlined(&star, Look::plain(0.97, sp.seed + 3.0), 1.4 * self.ppp);
    }

    /// Dust thrown up off the stones: a few grey puffs cut round, spreading and thinning.
    fn dust(&self, s: &mut Stand, sp: &Spark, age: f32) {
        let c = self.px(sp.at);
        let k = self.k() * 0.015;
        let u = age / 0.3;
        for j in 0..6 {
            let a = hash(sp.seed, j as f32) * std::f32::consts::TAU;
            let d = k * (0.5 + 1.3 * u) * (0.6 + 0.5 * hash(sp.seed, j as f32 + 4.0));
            let p = [c[0] + a.cos() * d, c[1] + a.sin() * d];
            let r = k * (0.35 + 0.25 * hash(sp.seed, j as f32 + 8.0)) * (1.0 - 0.5 * u);
            let puff = ellipse(p, [r, r * 0.8], 10, a);
            s.flat(
                &puff,
                p,
                0.0,
                Look::inked(0.78, Ink::Stones, 0.3, sp.seed + j as f32),
                0.9 * (1.0 - u),
            );
        }
    }
}

/// The kinds' outlines' corners (0: round, cut with many).
pub fn corners(kind: Kind) -> usize {
    match kind.shape().sides {
        0 => 26,
        n => n as usize,
    }
}
