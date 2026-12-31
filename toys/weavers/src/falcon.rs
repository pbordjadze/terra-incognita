//! The pygmy falcon that lodges in a chamber of the nest, and what it hunts. It sits up on the thatch's
//! top, looks about, and now and then swoops down onto a lizard running on the sand: "They hunt from a high
//! perch, swooping down and pouncing on their targeted prey" (SOURCES.md). Sometimes the lizard is quicker.
//! Caught, it is carried back up to the perch and eaten there. Drawn in the same pen as the weavers, on
//! their cel.

use crate::birds::arc;
use crate::cel::{self, Cel, Hand, Sketch};
use crate::ink::{Ink, Rng};

/// What the falcon is about.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Doing {
    Perched,
    /// down onto the sand, from where it was
    Stoop {
        from: [f64; 2],
        to: [f64; 2],
    },
    /// on the sand, wings mantled over what it pounced on
    Pounce,
    /// back up to its perch
    Back {
        from: [f64; 2],
    },
}

pub struct Falcon {
    pub pos: [f64; 2],
    pub perch: [f64; 2],
    pub face: f64,
    pub doing: Doing,
    u: f64,
    dur: f64,
    /// seconds until it next looks for something to hunt, and until it next looks the other way
    wait: f64,
    look: f64,
    /// what it caught, in its feet (seconds it still has it)
    pub prey: f64,
    /// it called this step (the sound's kik-kik)
    pub called: bool,
    rng: Rng,
}

/// A small lizard on the sand: a dash, a stop, a dash; under a tuft for a while when it got away or was
/// caught.
pub struct Lizard {
    pub pos: [f64; 2],
    pub face: f64,
    to: [f64; 2],
    pub moving: bool,
    stop: f64,
    /// seconds until it comes out again (0: it's out)
    pub hidden: f64,
    rng: Rng,
}

impl Lizard {
    pub fn new() -> Lizard {
        Lizard {
            pos: [1.9, -0.55],
            face: -1.0,
            to: [1.9, -0.55],
            moving: false,
            stop: 1.5,
            hidden: 0.0,
            rng: Rng::new(0x112A),
        }
    }

    pub fn run(&mut self, dt: f64) {
        if self.hidden > 0.0 {
            self.hidden = (self.hidden - dt).max(0.0);
            if self.hidden == 0.0 {
                // out from under a tuft
                let x = if self.rng.unit() < 0.5 { -2.3 } else { 2.0 };
                self.pos = [x, -0.4 - self.rng.unit()];
                self.to = self.pos;
                self.stop = 1.0;
            }
            return;
        }
        if self.moving {
            let d = [self.to[0] - self.pos[0], self.to[1] - self.pos[1]];
            let l = (d[0] * d[0] + d[1] * d[1]).sqrt();
            let step = 1.6 * dt;
            if l <= step {
                self.pos = self.to;
                self.moving = false;
                self.stop = 0.8 + 3.0 * self.rng.unit();
            } else {
                self.pos = [self.pos[0] + d[0] / l * step, self.pos[1] + d[1] / l * step];
            }
        } else {
            self.stop -= dt;
            if self.stop <= 0.0 {
                self.dash();
            }
        }
    }

    /// Off to somewhere else on the sand.
    pub fn dash(&mut self) {
        let x = (self.pos[0] + (self.rng.signed() * 1.4)).clamp(-2.8, 2.8);
        let y = (self.pos[1] + self.rng.signed() * 0.5).clamp(-1.5, 0.1);
        self.to = [x, y];
        if (x - self.pos[0]).abs() > 0.02 {
            self.face = (x - self.pos[0]).signum();
        }
        self.moving = true;
    }

    /// A shadow over it: it freezes where it is, or (`run`) dashes at once.
    pub fn startle(&mut self, run: bool) {
        if run {
            self.stop = self.stop.min(0.5);
        } else {
            self.moving = false;
            self.stop = self.stop.max(1.8);
        }
    }

    pub fn out(&self) -> bool {
        self.hidden <= 0.0
    }
}

impl Default for Lizard {
    fn default() -> Self {
        Lizard::new()
    }
}

impl Falcon {
    pub fn new() -> Falcon {
        let perch = [-1.75, 4.74];
        Falcon {
            pos: perch,
            perch,
            face: 1.0,
            doing: Doing::Perched,
            u: 0.0,
            dur: 0.0,
            wait: 9.0,
            look: 3.0,
            prey: 0.0,
            called: false,
            rng: Rng::new(0xFA1C),
        }
    }

    /// How far through what it's doing (0..1).
    pub fn progress(&self) -> f64 {
        self.u
    }

    /// How steeply it's diving (rad below the level, its nose down), on the stoop's path.
    pub fn dive(&self) -> f64 {
        match self.doing {
            Doing::Stoop { from, to } => {
                let dx = (to[0] - from[0]) * 2.0 * self.u;
                let dy = (to[1] - from[1]) * 2.0 * self.u + 0.5 * (1.0 - 2.0 * self.u);
                (-dy).atan2(dx.abs()).clamp(-0.4, 1.2)
            }
            _ => 0.0,
        }
    }

    pub fn flying(&self) -> bool {
        matches!(self.doing, Doing::Stoop { .. } | Doing::Back { .. })
    }

    fn go(&mut self, d: Doing, dur: f64) {
        self.doing = d;
        self.u = 0.0;
        self.dur = dur;
    }

    pub fn run(&mut self, dt: f64, lizard: &mut Lizard) {
        self.called = false;
        self.prey = (self.prey - dt).max(0.0);
        self.u = (self.u + dt / self.dur.max(0.05)).min(1.0);
        match self.doing {
            Doing::Perched => {
                self.pos = self.perch;
                self.look -= dt;
                if self.look <= 0.0 {
                    self.face = -self.face;
                    self.look = 2.0 + 4.0 * self.rng.unit();
                }
                self.wait -= dt;
                if self.wait <= 0.0 && self.prey <= 0.0 && lizard.out() {
                    // seen it: down onto where it is now
                    let to = [lizard.pos[0], lizard.pos[1] + 0.02];
                    self.face = (to[0] - self.pos[0]).signum();
                    self.called = true;
                    lizard.startle(self.rng.unit() < 0.45);
                    self.go(Doing::Stoop { from: self.pos, to }, 1.2);
                }
            }
            Doing::Stoop { from, to } => {
                // a swoop: straight and fast, no bounding
                let e = self.u * self.u;
                self.pos = [
                    from[0] + (to[0] - from[0]) * e,
                    from[1] + (to[1] - from[1]) * e + 0.5 * self.u * (1.0 - self.u),
                ];
                if self.u >= 1.0 {
                    let d = (lizard.pos[0] - to[0]).hypot(lizard.pos[1] - to[1]);
                    if lizard.out() && d < 0.3 {
                        lizard.hidden = 16.0;
                        self.prey = 12.0;
                    } else if lizard.out() {
                        // too slow: it's off
                        lizard.dash();
                    }
                    self.go(Doing::Pounce, 0.9);
                }
            }
            Doing::Pounce => {
                if self.u >= 1.0 {
                    self.face = (self.perch[0] - self.pos[0]).signum();
                    self.go(Doing::Back { from: self.pos }, 2.1);
                }
            }
            Doing::Back { from } => {
                self.pos = arc(from, self.perch, self.u);
                if self.u >= 1.0 {
                    self.pos = self.perch;
                    self.face = 1.0;
                    self.called = true;
                    self.wait = 16.0 + 16.0 * self.rng.unit();
                    self.go(Doing::Perched, 1.0);
                }
            }
        }
    }
}

impl Default for Falcon {
    fn default() -> Self {
        Falcon::new()
    }
}

/// The falcon's size on the sheet: a pygmy falcon is a third longer than a weaver (SOURCES.md), and drawn a
/// little bigger again so its stoop reads on a phone.
const FALCON: f64 = 2.75;

fn hand(k: f64) -> Hand {
    Hand {
        ink: Ink::Black,
        dark: 0.95,
        weight: 1.0,
        k,
    }
}

impl Cel<'_> {
    /// The falcon: a tiny falcon sitting up straight, white below, its back and crown hatched grey.
    pub fn falcon(&mut self, fl: &Falcon) {
        let flap = self.drawing % 2 == 0;
        let mut s = Sketch::new(self, fl.pos, fl.face, hand(FALCON), 0xFA1C);
        let u = fl.progress();
        match fl.doing {
            Doing::Stoop { .. } => {
                // wings half shut, nose down the line of the dive, and the drawtoon's speed lines behind
                s.lean = fl.dive();
                flying(&mut s, false, fl.prey > 0.0);
                let len = 0.08 + 0.22 * u;
                for (y, w) in [(0.06, 0.45), (0.03, 0.6), (0.0, 0.45)] {
                    let x0 = -0.19 - 0.02 * y / 0.03;
                    s.pen(&[[x0, y], [x0 - len, y]], w);
                }
            }
            Doing::Back { .. } => flying(&mut s, flap, fl.prey > 0.0),
            Doing::Pounce => {
                s.lean = 0.55;
                perched(&mut s, true);
                // the sand kicked up where it struck, settling
                s.lean = 0.0;
                let k = 1.0 - u;
                for side in [-1.0, 1.0] {
                    for (a, r) in [(0.25f64, 0.11), (0.6, 0.09), (1.0, 0.07)] {
                        let (sa, ca) = a.sin_cos();
                        let p0 = [side * 0.05 * ca, 0.05 * sa * 0.5];
                        let p1 = [side * (0.05 + r * k) * ca, (0.05 + r * k) * sa * 0.6];
                        s.pen(&[p0, p1], 0.4 + 0.3 * k);
                    }
                }
            }
            Doing::Perched => {
                perched(&mut s, false);
                if fl.prey > 0.0 {
                    lizard_at(&mut s, [0.03, 0.0], 0.55, false);
                }
            }
        }
    }

    pub fn lizard(&mut self, l: &Lizard) {
        if !l.out() {
            return;
        }
        let step = l.moving && self.drawing % 2 == 0;
        let mut s = Sketch::new(self, l.pos, l.face, hand(1.9), 0x112A);
        lizard_at(&mut s, [0.0, 0.0], 1.0, step);
    }
}

/// A lizard drawn at `o` (the sketch's units), `k` its size, its legs in one step or the other.
fn lizard_at(s: &mut Sketch, o: [f64; 2], k: f64, step: bool) {
    let p = |x: f64, y: f64| [o[0] + x * k, o[1] + y * k];
    s.pen(
        &[
            p(-0.14, 0.004),
            p(-0.1, -0.008),
            p(-0.06, 0.0),
            p(-0.03, 0.008),
            p(0.0, 0.006),
            p(0.03, 0.002),
        ],
        0.8,
    );
    s.pen(
        &[
            p(0.03, 0.002),
            p(0.05, 0.008),
            p(0.062, 0.004),
            p(0.05, -0.002),
            p(0.03, 0.0),
        ],
        0.8,
    );
    let (a, b) = if step {
        (0.012, -0.012)
    } else {
        (-0.012, 0.012)
    };
    for (x, d) in [(0.02, a), (-0.04, b)] {
        s.pen(&[p(x, 0.004), p(x + d, 0.022)], 0.6);
        s.pen(&[p(x, 0.002), p(x - d, -0.016)], 0.6);
    }
}

/// Sitting up: the body upright, the head round, the hooked bill; the wing folded and hatched.
fn perched(s: &mut Sketch, mantling: bool) {
    let (bc, ba, bb, th) = ([0.0, 0.075], 0.07, 0.042, 1.4);
    let hc = [0.02, 0.16];
    let hr = 0.034;
    s.fill([0.0, 0.03], [0.012, 0.12], bb * 0.96);
    s.fill(hc, hc, hr * 0.96);
    s.fill([-0.006, 0.0], [-0.022, -0.08], 0.012);
    let mut back: Vec<[f64; 2]> = (0..=8)
        .map(|i| {
            let a = 0.3 + 3.3 * i as f64 / 8.0;
            [hc[0] + hr * a.cos(), hc[1] + hr * a.sin()]
        })
        .collect();
    back.extend(cel::arc(bc, ba, bb, th, 0.6, 2.9, 8));
    s.pen(&back, 1.0);
    let mut front = vec![[hc[0] + hr * (-1.1f64).cos(), hc[1] + hr * (-1.1f64).sin()]];
    front.extend(cel::arc(bc, ba, bb, th, -0.4, -2.9, 9));
    s.pen(&front, 1.0);
    // the tail, long, with its pale bars
    s.pen(&[[-0.012, 0.012], [-0.03, -0.086]], 0.9);
    s.pen(&[[0.006, 0.01], [-0.012, -0.09]], 0.9);
    s.pen(&[[-0.03, -0.086], [-0.012, -0.09]], 0.7);
    for y in [-0.02, -0.045, -0.07] {
        s.pen(
            &[[-0.024 + y * 0.18, y], [-0.006 + y * 0.18, y - 0.002]],
            0.5,
        );
    }
    // the wing folded down the back, hatched grey; raised over its catch when it pounces
    let (w0, w1) = if mantling {
        ([-0.01, 0.135], [-0.11, 0.17])
    } else {
        ([-0.012, 0.135], [-0.034, 0.0])
    };
    s.pen(&[w0, [-0.04, 0.075], w1], 0.85);
    s.pen(&[[0.012, 0.12], [-0.006, 0.05], w1], 0.75);
    for i in 0..6 {
        let u = 0.12 + 0.14 * i as f64;
        let a = [w0[0] + (w1[0] - w0[0]) * u, w0[1] + (w1[1] - w0[1]) * u];
        s.pen(&[a, [a[0] + 0.024, a[1] + 0.012]], 0.45);
    }
    // the grey crown and nape
    for a in [1.5f64, 1.9, 2.3, 2.7] {
        let (sa, ca) = a.sin_cos();
        s.pen(
            &[
                [hc[0] + hr * 0.85 * ca, hc[1] + hr * 0.85 * sa],
                [hc[0] + hr * 0.35 * ca, hc[1] + hr * 0.5 * sa],
            ],
            0.45,
        );
    }
    // the eye in its ring, the hooked bill
    let e = [0.032, 0.166];
    let ring: Vec<[f64; 2]> = (0..=8)
        .map(|i| {
            let a = i as f64 / 8.0 * 6.3;
            [e[0] + 0.009 * a.cos(), e[1] + 0.009 * a.sin()]
        })
        .collect();
    s.pen(&ring, 0.5);
    s.eye(e, false);
    s.pen(&[[0.05, 0.176], [0.064, 0.168], [0.06, 0.152]], 0.9);
    s.pen(&[[0.052, 0.156], [0.06, 0.152]], 0.6);
    // legs and toes
    s.pen(&[[-0.004, 0.034], [-0.006, 0.0]], 0.7);
    s.pen(&[[0.012, 0.034], [0.014, 0.0]], 0.7);
    s.pen(&[[-0.02, 0.0], [0.03, 0.0]], 0.6);
}

/// In flight: long pointed wings, up on one drawing and down on the next; its catch in its feet.
fn flying(s: &mut Sketch, up: bool, prey: bool) {
    let (bc, ba, bb, th) = ([0.0, 0.03], 0.068, 0.03, 0.05);
    let hc = [0.078, 0.042];
    let hr = 0.028;
    s.fill([-0.03, 0.028], [0.03, 0.032], bb * 0.96);
    s.fill(hc, hc, hr * 0.96);
    let mut back: Vec<[f64; 2]> = (0..=8)
        .map(|i| {
            let a = 0.3 + 2.9 * i as f64 / 8.0;
            [hc[0] + hr * a.cos(), hc[1] + hr * a.sin()]
        })
        .collect();
    back.extend(cel::arc(bc, ba, bb, th, 1.3, 3.0, 8));
    s.pen(&back, 1.0);
    let mut belly = vec![[hc[0] + hr * (-1.2f64).cos(), hc[1] + hr * (-1.2f64).sin()]];
    belly.extend(cel::arc(bc, ba, bb, th, -0.3, -2.9, 9));
    s.pen(&belly, 1.0);
    s.pen(&[[-0.06, 0.038], [-0.15, 0.044]], 0.9);
    s.pen(&[[-0.06, 0.02], [-0.15, 0.016]], 0.9);
    s.pen(&[[-0.15, 0.044], [-0.15, 0.016]], 0.7);
    let (lead, trail) = if up {
        (
            [[0.005, 0.05], [-0.03, 0.12], [-0.1, 0.165]],
            [[-0.1, 0.165], [-0.06, 0.085], [-0.035, 0.048]],
        )
    } else {
        (
            [[0.005, 0.02], [-0.03, -0.06], [-0.1, -0.105]],
            [[-0.1, -0.105], [-0.06, -0.03], [-0.035, 0.012]],
        )
    };
    s.pen(&lead, 1.0);
    s.pen(&trail, 0.8);
    s.eye([0.088, 0.05], false);
    s.pen(&[[0.1, 0.054], [0.112, 0.046], [0.108, 0.032]], 0.9);
    if prey {
        lizard_at(s, [0.01, -0.03], 0.55, false);
    }
}
