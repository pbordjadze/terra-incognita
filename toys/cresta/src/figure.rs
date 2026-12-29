//! The rider and the toboggan, in black sand and tinted sand: lying head first on it down the run, the
//! run-up and the dive at Top, the rakes on the boots dragging a spray of ice, and the flight out over
//! Shuttlecock's lip into the hay, where a rider who has fallen stands and waves both hands (so the next
//! rider knows the run is clear).

use crate::eye::{add, mul, Eye};
use crate::run::{Course, Ride, RUNUP};
use crate::scene::{grey, rider_frame, tint, Rng, DARK, HAY};
use toy_kit::paint::Painter;

/// A grain of spray: where (world m), how fast, how old (s), and whether it's hay.
#[derive(Clone, Copy)]
pub struct Grain {
    p: [f64; 3],
    v: [f64; 3],
    age: f64,
    hay: bool,
}

pub struct Spray {
    grains: Vec<Grain>,
    rng: Rng,
}

const GRAINS: usize = 320;
/// The flight out is shown at half speed until the rider lands in the hay, this long after the lip (s).
pub const LANDS: f64 = 1.6;

/// The flight's own time at `t` s after the lip: half speed until the landing.
pub fn slowed(t: f64) -> f64 {
    if t < LANDS {
        t * 0.5
    } else {
        t - LANDS * 0.5
    }
}

impl Spray {
    pub fn new() -> Spray {
        Spray {
            grains: Vec::with_capacity(GRAINS),
            rng: Rng::new(77),
        }
    }

    pub fn clear(&mut self) {
        self.grains.clear();
    }

    /// Throws `n` grains from `at` with about this velocity.
    pub fn throw(&mut self, at: [f64; 3], v: [f64; 3], n: usize, hay: bool) {
        for _ in 0..n {
            if self.grains.len() >= GRAINS {
                self.grains.remove(0);
            }
            let j = [
                (self.rng.unit() - 0.5) * 2.2,
                (self.rng.unit() - 0.5) * 2.2,
                self.rng.unit() * 1.8,
            ];
            self.grains.push(Grain {
                p: at,
                v: add(v, j),
                age: 0.0,
                hay,
            });
        }
    }

    pub fn step(&mut self, dt: f64) {
        for g in self.grains.iter_mut() {
            g.v[2] -= 9.8 * dt * if g.hay { 0.35 } else { 1.0 };
            let drag = (-dt * if g.hay { 2.5 } else { 1.2 }).exp();
            g.v = mul(g.v, drag);
            g.p = add(g.p, mul(g.v, dt));
            g.age += dt;
        }
        self.grains.retain(|g| g.age < 0.9);
    }

    pub fn draw(&self, p: &mut Painter, eye: &Eye) {
        for g in &self.grains {
            if let Some((q, z)) = eye.see(g.p) {
                let r = (eye.px(z) * if g.hay { 0.05 } else { 0.022 }).clamp(0.5, 4.0);
                let col = if g.hay { tint(HAY, 0.7) } else { grey(0.35) };
                if g.hay {
                    let v = eye.see(add(g.p, mul(g.v, 0.03))).map_or(q, |(e, _)| e);
                    p.line(q, v, r * 0.5, 0.6, col);
                } else {
                    p.disc(q, r, 0.6, col);
                }
            }
        }
    }
}

impl Default for Spray {
    fn default() -> Self {
        Spray::new()
    }
}

/// A body drawn from points in the rider's own frame: (along, across, up) m from the toboggan's middle.
struct Body<'a> {
    p: &'a mut Painter,
    eye: &'a Eye,
    base: [f64; 3],
    along: [f64; 3],
    across: [f64; 3],
    normal: [f64; 3],
}

impl Body<'_> {
    fn at(&self, l: [f64; 3]) -> [f64; 3] {
        add(
            add(
                add(self.base, mul(self.along, l[0])),
                mul(self.across, l[1]),
            ),
            mul(self.normal, l[2]),
        )
    }
    fn limb(&mut self, a: [f64; 3], b: [f64; 3], r: f64, col: [f32; 4]) {
        let (Some((pa, za)), Some((pb, _))) = (self.eye.see(self.at(a)), self.eye.see(self.at(b)))
        else {
            return;
        };
        let rr = (self.eye.px(za) * r as f32).max(0.6);
        self.p.line(pa, pb, rr, 1.0, col);
    }
    fn blob(&mut self, a: [f64; 3], r: f64, col: [f32; 4]) {
        if let Some((q, z)) = self.eye.see(self.at(a)) {
            self.p
                .disc(q, (self.eye.px(z) * r as f32).max(0.6), 1.0, col);
        }
    }
}

/// The toboggan: a long flat seat in tinted sand on its two black runners, which run on past it at both
/// ends, and its shadow on the ice.
fn toboggan(b: &mut Body, col: [f32; 4]) {
    b.limb([-0.6, 0.0, -0.02], [0.66, 0.0, -0.02], 0.2, grey(0.66));
    for y in [-0.16, 0.16] {
        b.limb([-0.66, y, 0.02], [0.72, y, 0.02], 0.022, grey(DARK));
        b.limb([0.72, y, 0.02], [0.8, y * 0.8, 0.1], 0.022, grey(DARK));
    }
    b.limb([-0.5, 0.0, 0.08], [0.56, 0.0, 0.08], 0.17, col);
}

/// The rider on the ice: lying head first, or (`stand` 1) running behind the toboggan at the start;
/// `lean` shifts the shoulders, `rake` brings the boots down onto the ice.
#[allow(clippy::too_many_arguments)] // the pose is these few numbers, each its own
pub fn rider(
    p: &mut Painter,
    eye: &Eye,
    c: &Course,
    r: &Ride,
    col: [f32; 3],
    t: f64,
    spray: &mut Spray,
    dt: f64,
) {
    let stand = if r.age < RUNUP {
        1.0 - ((r.age - RUNUP + 0.3) / 0.3).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let (base, along, across, normal) = rider_frame(c, r.s, r.u, r.air, r.tilt);
    let mut b = Body {
        p,
        eye,
        base,
        along,
        across,
        normal,
    };
    toboggan(&mut b, tint(col, 0.85));
    let ink = grey(DARK);
    if stand > 0.0 {
        // running behind it, pushing on its handles, bent over; then the dive
        let back = -0.95 - 0.3 * stand;
        let hip = [back, 0.0, 0.35 + 0.55 * stand];
        let sh = [back + 0.55, 0.0, 0.45 + 0.75 * stand];
        let stride = (t * 11.0).sin() * 0.35 * stand;
        b.limb(hip, [back - 0.1 + stride, -0.12, 0.0], 0.07, ink);
        b.limb(hip, [back - 0.1 - stride, 0.12, 0.0], 0.07, ink);
        b.limb(hip, sh, 0.16, ink);
        b.limb(sh, [-0.45, -0.18, 0.15], 0.05, ink);
        b.limb(sh, [-0.45, 0.18, 0.15], 0.05, ink);
        b.blob([sh[0] + 0.2, 0.0, sh[2] + 0.12], 0.13, ink);
        return;
    }
    // lying flat and long on it, chin down near the ice, the arms tucked under: a lean rolls the
    // shoulders and head over to that side, and the inside boot trails; the rakes bring the toes down
    let lean = r.hands.lean * 0.1;
    let rake = r.hands.rake;
    let foot = 0.12 - 0.1 * rake;
    let trail = |side: f64| (r.hands.lean * side).max(0.0) * 0.12;
    for side in [-1.0f64, 1.0] {
        let toe = [-1.16, side * (0.06 + trail(side)), foot];
        b.limb([-0.3, side * 0.06, 0.19], toe, 0.05, ink);
        // the boot's sole, its rake's spikes under the toe
        b.limb(toe, [toe[0] - 0.04, toe[1], toe[2] + 0.09], 0.04, ink);
    }
    b.limb([-0.34, lean * 0.3, 0.2], [0.44, lean, 0.19], 0.115, ink);
    b.limb(
        [0.36, lean - 0.12, 0.17],
        [0.36, lean + 0.12, 0.17],
        0.06,
        ink,
    );
    // the head low at the toboggan's front, a helmet in the rider's sand
    b.blob([0.6, lean * 1.1, 0.15], 0.075, ink);
    b.blob([0.6, lean * 1.1, 0.18], 0.05, tint(col, 0.55));
    if rake > 0.15 && r.v > 2.0 && r.air <= 0.0 {
        let n = (rake * 110.0 * dt).ceil() as usize;
        let up = mul(normal, 1.0 + 1.2 * rake);
        let back = mul(along, r.v * (0.75 - 0.25 * rake));
        for y in [-0.08, 0.08] {
            spray.throw(b.at([-1.2, y, 0.0]), add(back, up), n, false);
        }
    }
}

/// Out at Shuttlecock, `t` s ago at `s` m: the toboggan slides on one way, the rider flops the other
/// into the hay, lies a moment, then stands and waves both hands.
pub fn flown(
    p: &mut Painter,
    eye: &Eye,
    c: &Course,
    out: (f64, f64, f64, f64),
    col: [f32; 3],
    spray: &mut Spray,
) {
    let (t, s, v, _) = out;
    let t = slowed(t);
    let fly = 1.0 - (-t * 2.6).exp();
    let lipu = crate::eye::lip(c, s, 1);
    let bank = c.banks(s)[1];
    // the toboggan: on along the bank's top and into the snow
    let ts = s + (v * 0.5).min(13.0) * (1.0 - (-t * 1.6).exp());
    let (tb, ta, tx, tn) = rider_frame(
        c,
        ts,
        lipu + 0.9 * fly,
        bank - crate::eye::ice(c, ts, lipu) + 0.05,
        0.4,
    );
    let mut b = Body {
        p,
        eye,
        base: tb,
        along: ta,
        across: tx,
        normal: tn,
    };
    toboggan(&mut b, tint(col, 0.85));
    // the rider: up over the lip, a turn in the air, down into the hay
    let rs = s + (v * 0.3).min(8.0) * fly;
    let ru = lipu + 2.2 * fly;
    let arc = if t < 0.8 {
        (t / 0.8 * std::f64::consts::PI).sin() * 2.4
    } else {
        0.0
    };
    let (base, along, across, normal) = rider_frame(
        c,
        rs,
        ru,
        bank - crate::eye::ice(c, rs, ru) + 0.3 + arc,
        0.0,
    );
    let spin = (t.min(0.8) / 0.8) * 3.6;
    let stand = ((t - 2.0) / 0.5).clamp(0.0, 1.0);
    let wave = ((t - 2.5) * 5.5).sin() * ((t - 2.5) / 0.2).clamp(0.0, 1.0);
    let (cs, sn) = (spin.cos(), spin.sin());
    // the body's own up: spun while it flies, then upright as it stands
    let bu = add(
        mul(normal, cs * (1.0 - stand) + stand),
        mul(along, sn * (1.0 - stand)),
    );
    let ba = add(
        mul(along, cs * (1.0 - stand)),
        mul(normal, -sn * (1.0 - stand)),
    );
    let mut b = Body {
        p: b.p,
        eye,
        base,
        along: ba,
        across,
        normal: bu,
    };
    let ink = grey(DARK);
    // lying: along the hay; standing: upright, arms up and waving
    let h = 0.9 * stand;
    let hip = [-0.2 * (1.0 - stand), 0.0, 0.15 + h];
    let sh = [0.35 * (1.0 - stand), 0.0, 0.25 + 1.35 * stand + 0.1];
    b.limb(
        hip,
        [-0.95 * (1.0 - stand), -0.14, 0.12 * (1.0 - stand)],
        0.075,
        ink,
    );
    b.limb(
        hip,
        [-0.95 * (1.0 - stand), 0.14, 0.12 * (1.0 - stand)],
        0.075,
        ink,
    );
    b.limb(hip, sh, 0.17, ink);
    for side in [-1.0, 1.0] {
        let hand = [
            sh[0] + 0.2 * (1.0 - stand),
            side * (0.3 + 0.25 * stand + 0.15 * wave * side),
            sh[2] + 0.62 * stand - 0.1,
        ];
        b.limb([sh[0], side * 0.18, sh[2]], hand, 0.05, ink);
    }
    b.blob(
        [sh[0] + 0.25 * (1.0 - stand), 0.0, sh[2] + 0.18],
        0.13,
        tint(col, 0.55),
    );
    if (0.76..0.84).contains(&t) {
        spray.throw(base, [0.0, 0.0, 3.2], 40, true);
    }
}
