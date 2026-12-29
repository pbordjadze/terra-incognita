//! The pagoda as it moves: five storeys stacked on loose joints round a central pillar that stands free of
//! them, on ground that the quake moves. Each storey is one mass, sliding on the storey below through its
//! joints (a spring with friction: wood bearing on wood, `JOINT_*`); the pillar is one more, a tall
//! cantilever rooted in its foundation stone. Where a storey swings far enough to meet the pillar it knocks
//! against it and is thrown back (`GAP`). The storeys' highest way of swinging is each against its
//! neighbours (the sway of the brief: the bottom left, the next right, the next left), and the knocks feed
//! it: what the pillar stops at one storey goes on into the next.
//!
//! Lengths are the drawing's metres: the pagoda is 32.5 m to the tip of its spire; the sways are drawn some
//! ten times what a real pagoda's are, so that a phone's screen shows them.

/// The storeys.
pub const STOREYS: usize = 5;
/// Where each storey's floor stands (m above the platform), and the roof's top (where the next begins).
pub const FLOOR: [f32; STOREYS + 1] = [0.0, 7.6, 11.9, 15.7, 19.2, 22.4];
/// The body's width (m), each storey narrower; the fifth half the first, as at Hōryū-ji.
pub const BODY: [f32; STOREYS] = [6.4, 5.6, 4.8, 4.0, 3.2];
/// The roof's span over the eaves (m): the eaves reach far past the walls.
pub const ROOF: [f32; STOREYS] = [15.2, 13.6, 12.2, 10.8, 9.4];
/// The spire's tip (m).
pub const TOP: f32 = 32.5;
/// Each storey's mass (the lowest 1), the wide roofs most of it.
const MASS: [f32; STOREYS] = [1.0, 0.86, 0.74, 0.62, 0.5];
/// How far a storey can swing from the pillar before it meets it (m, drawn).
pub const GAP: f32 = 0.42;
/// The joints, loose: their stiffness (per unit mass, s⁻²), their viscous give and the friction of wood on
/// wood (m/s² at the storey's own mass). Stiff: a pagoda pinned rigid, storey to storey.
const JOINT_K: f32 = 10.0;
const JOINT_C: f32 = 0.25;
const JOINT_F: f32 = 0.35;
const RIGID_K: f32 = 60.0;
const RIGID_C: f32 = 0.05;
/// The roofs' levers: a storey's roof beams rest on the walls of the storey below like a seesaw, so a
/// storey sliding one way presses the next the other way (our reading of the mechanism: the sources tell
/// the sway, not its levers). It is what makes each storey's own swing the alternating one.
const LEVER: f32 = 200.0;
const RIGID_LEVER: f32 = 300.0;
/// A joint's strain: its slide times this (m/s² a metre); rigid, the timber takes it all.
const STRAIN: f32 = 30.0;
const RIGID_STRAIN: f32 = 150.0;
/// The pillar: its own swing (about 0.9 Hz), its mass against the storeys', its give.
const PILLAR_K: f32 = 400.0;
const PILLAR_M: f32 = 1.6;
const PILLAR_C: f32 = 3.0;
/// Wood meeting wood: how hard the pillar pushes back a storey that has met it, and how much it takes out.
const KNOCK_K: f32 = 300.0;
const KNOCK_C: f32 = 9.0;

/// How high up the pillar each storey meets it: the pillar bends as a cantilever, little at its root.
pub fn reach(i: usize) -> f32 {
    let h = (FLOOR[i] + FLOOR[i + 1]) * 0.5 / FLOOR[STOREYS];
    h.powf(1.6)
}

/// A storey's knock against the pillar this step: which storey, from which side (+1 its right), how fast.
#[derive(Clone, Copy, Debug)]
pub struct Knock {
    pub storey: usize,
    pub side: f32,
    pub speed: f32,
}

#[derive(Clone, Debug)]
pub struct Building {
    /// each storey's sway from the ground under it (m) and its speed
    pub x: [f32; STOREYS],
    pub v: [f32; STOREYS],
    /// the pillar's tip, from the ground under it, and its speed
    pub q: f32,
    pub qv: f32,
    /// each storey's acceleration (m/s², for its bells) and the push through each joint
    pub a: [f32; STOREYS],
    pub strain: [f32; STOREYS],
    /// whether each storey was touching the pillar at the last step
    touching: [bool; STOREYS],
    pub knocks: Vec<Knock>,
}

impl Default for Building {
    fn default() -> Self {
        Building {
            x: [0.0; STOREYS],
            v: [0.0; STOREYS],
            q: 0.0,
            qv: 0.0,
            a: [0.0; STOREYS],
            strain: [0.0; STOREYS],
            touching: [false; STOREYS],
            knocks: Vec::with_capacity(16),
        }
    }
}

impl Building {
    /// One step `h` (s) with the ground accelerating at `ag` (m/s²). `pillar`: the pillar stands free in
    /// the middle (off: there is none); `loose`: the joints give (off: rigid); `weak` (0..1) how far the
    /// joints are already broken (they give more, and hold less).
    pub fn step(&mut self, h: f32, ag: f32, pillar: bool, loose: bool, weak: f32) {
        let (k, c, fr, lever, sf) = if loose {
            let w = 1.0 - 0.45 * weak;
            (JOINT_K * w, JOINT_C, JOINT_F * w, LEVER * w, STRAIN)
        } else {
            (RIGID_K, RIGID_C, 0.0, RIGID_LEVER, RIGID_STRAIN)
        };
        let mut f = [0.0f32; STOREYS];
        // the joints: each storey borne by the one below, which it pulls with it
        for i in 0..STOREYS {
            let (xb, vb) = if i == 0 {
                (0.0, 0.0)
            } else {
                (self.x[i - 1], self.v[i - 1])
            };
            let d = self.x[i] - xb;
            let dv = self.v[i] - vb;
            // wood on wood: the friction's sign smoothed over a slow slide
            let push = k * d + c * dv + fr * (dv * 12.0).tanh();
            self.strain[i] = d.abs() * sf;
            let m = MASS[i];
            f[i] -= push * m;
            if i > 0 {
                f[i - 1] += push * m;
                // the lever: the two pressed apart, each the other way
                let s = lever * (self.x[i] + xb) * m;
                f[i] -= s;
                f[i - 1] -= s;
            }
        }
        let mut fq = -PILLAR_K * PILLAR_M * self.q - PILLAR_C * PILLAR_M * self.qv;
        self.knocks.clear();
        if pillar {
            for (i, fi) in f.iter_mut().enumerate() {
                let r = reach(i);
                let e = self.x[i] - r * self.q;
                let ev = self.v[i] - r * self.qv;
                let over = e.abs() - GAP;
                if over > 0.0 {
                    let side = e.signum();
                    // only pressing in, never pulling: a knock pushes out of the gap
                    let push = (KNOCK_K * over + KNOCK_C * ev * side).max(0.0) * side * MASS[i];
                    *fi -= push;
                    fq += push * r;
                    if !self.touching[i] && ev.abs() > 0.05 {
                        self.knocks.push(Knock {
                            storey: i,
                            side,
                            speed: ev.abs(),
                        });
                    }
                    self.touching[i] = true;
                } else {
                    self.touching[i] = false;
                }
            }
        } else {
            self.touching = [false; STOREYS];
        }
        for i in 0..STOREYS {
            let acc = f[i] / MASS[i] - ag;
            self.a[i] = acc + ag;
            self.v[i] += acc * h;
            self.x[i] += self.v[i] * h;
        }
        if pillar {
            self.qv += (fq / PILLAR_M - ag) * h;
            self.q += self.qv * h;
        } else {
            self.q = 0.0;
            self.qv = 0.0;
        }
        self.guard();
    }

    /// A storey far beyond any drawn sway (a garbage restore, an absurd step) is set back at rest.
    fn guard(&mut self) {
        let ok = self
            .x
            .iter()
            .chain(self.v.iter())
            .chain([self.q, self.qv].iter())
            .all(|v| v.is_finite() && v.abs() < 50.0);
        if !ok {
            *self = Building::default();
        }
    }

    /// The most a joint strains now: its slide, and the storey's own acceleration (the push of its mass).
    pub fn worst(&self) -> f32 {
        let s = self.strain.iter().fold(0.0f32, |a, &b| a.max(b));
        let a = self.a.iter().fold(0.0f32, |a, &b| a.max(b.abs()));
        s + 0.25 * a
    }

    /// How alternately the storeys sway now: 1 when each is on the other side of the pillar from the next.
    pub fn alternation(&self) -> f32 {
        let mut n = 0;
        let mut tot = 0;
        for i in 1..STOREYS {
            let a = self.x[i - 1] - reach(i - 1) * self.q;
            let b = self.x[i] - reach(i) * self.q;
            if a.abs() > 0.05 && b.abs() > 0.05 {
                tot += 1;
                if a.signum() != b.signum() {
                    n += 1;
                }
            }
        }
        if tot == 0 {
            0.0
        } else {
            n as f32 / tot as f32
        }
    }

    /// The energy of the swing (per unit mass), for the round's settling.
    pub fn energy(&self) -> f32 {
        let mut e = 0.5 * PILLAR_M * (self.qv * self.qv + PILLAR_K * self.q * self.q);
        for i in 0..STOREYS {
            e += 0.5 * MASS[i] * self.v[i] * self.v[i];
            let xb = if i == 0 { 0.0 } else { self.x[i - 1] };
            e += 0.5 * MASS[i] * JOINT_K * (self.x[i] - xb).powi(2);
            if i > 0 {
                e += 0.5 * MASS[i] * LEVER * (self.x[i] + xb).powi(2);
            }
        }
        e
    }
}
