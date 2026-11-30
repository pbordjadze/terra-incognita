//! The air at the lip of the scarp (SOURCES.md › The wind). The south-west monsoon comes in off the Arabian
//! Sea across the Konkan and meets the Ghats' west face, steep and hundreds of metres high; it has nowhere to
//! go but up the face and over the top. Drawn here as ideal (potential) flow round the cliff's edge, a right
//! angle seen from the side: the air may fill three quarters of the turn round the edge, so its complex
//! potential is F = U·z^(2/3) (the face mapped onto a half-plane), which gives an updraft along the face and the
//! fastest air right at the lip, falling off as r^(-1/3) away from it. A little free stream crosses the view
//! from the valley side, and eddies (the curl of a drifting noise) shake it. The wind comes in gusts: a slow
//! random swell on the strength, now and then a lull, and the reader's drag sets how hard it blows.
//!
//! World units are metres; x runs out over the plateau (east), y up; the lip is the origin. The rock is
//! the quarter x > face(y), y < 0 and everything under the plateau (y < 0, x > 0).

/// Air speed (m/s) a strength of 1 means: a strong monsoon gust at the lip.
pub const U_REF: f32 = 15.0;
/// The length (m) the corner flow is scaled to: at this distance from the lip the speed is 2/3 of the gust.
const L: f32 = 8.0;
/// Closer than this (m), the corner's speed stops growing (the real flow separates at the edge).
const R_MIN: f32 = 1.6;
/// The share of the gust that blows straight across, from the valley side, everywhere.
const ACROSS: f32 = 0.15;
/// The share of the gust in the local turn round the edge, and in the whole scarp's rise (and the
/// distance, m, over the plateau in which that rise bends level).
const CORNER: f32 = 0.45;
const RISE: f32 = 0.85;
const RISE_FADE: f32 = 10.0;
/// The share of the gust blowing across the plateau high above the lip.
const ALOFT: f32 = 0.45;

/// The rules a switch turns (lib.rs `switches`).
pub const RULE_UPDRAFT: usize = 0;
pub const RULE_GUSTS: usize = 2;

/// A tiny deterministic generator (xorshift32), for the sim and the stand's hand.
#[derive(Clone)]
pub struct Rng(pub u32);

impl Rng {
    pub fn next(&mut self) -> u32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        x
    }
    /// 0..1
    pub fn f(&mut self) -> f32 {
        (self.next() >> 8) as f32 / (1u32 << 24) as f32
    }
    /// -1..1
    pub fn s(&mut self) -> f32 {
        self.f() * 2.0 - 1.0
    }
    /// A normal draw (Box–Muller, one of the pair).
    pub fn n(&mut self) -> f32 {
        let a = self.f().max(1e-6);
        let b = self.f();
        (-2.0 * a.ln()).sqrt() * (std::f32::consts::TAU * b).cos()
    }
}

/// Value noise in 2D (smooth, 0..1), for the eddies and the stand's paper.
pub fn noise(x: f32, y: f32) -> f32 {
    fn h(i: i32, j: i32) -> f32 {
        let mut n = (i as u32)
            .wrapping_mul(0x27d4_eb2d)
            .wrapping_add((j as u32).wrapping_mul(0x1656_67b1));
        n ^= n >> 15;
        n = n.wrapping_mul(0x85eb_ca6b);
        n ^= n >> 13;
        (n & 0xffff) as f32 / 65535.0
    }
    let (i, j) = (x.floor(), y.floor());
    let (fx, fy) = (x - i, y - j);
    let (i, j) = (i as i32, j as i32);
    let (wx, wy) = (fx * fx * (3.0 - 2.0 * fx), fy * fy * (3.0 - 2.0 * fy));
    let a = h(i, j) + (h(i + 1, j) - h(i, j)) * wx;
    let b = h(i, j + 1) + (h(i + 1, j + 1) - h(i, j + 1)) * wx;
    a + (b - a) * wy
}

/// The face's line: how far out (x, m) the rock is at height y (< 0): basalt flows stacked in steps, each
/// a little proud of the one under it, and a small overhang at the lip.
pub fn face(y: f32) -> f32 {
    if y >= 0.0 {
        return 0.0;
    }
    let step = 4.5;
    let k = (-y / step).floor();
    let within = (-y / step) - k;
    // each flow's top juts out a little, its foot tucks in
    let jut = 0.3 * (1.0 - within) - 0.08;
    let wander = (noise(k * 1.7, 3.1) - 0.5) * 1.6;
    // the face leans out slightly with depth (toward the valley), never past the lip's own line
    (jut + wander - 0.9 - (-y) * 0.05).min(0.0)
}

/// The plateau's top (y, m) at x > 0: nearly flat, rising gently away from the lip, with a shallow
/// channel the stream runs in just before the edge.
pub fn plateau(x: f32) -> f32 {
    if x <= 0.0 {
        return 0.0;
    }
    let rise = (x * 0.035).min(1.4) + (noise(x * 0.25, 7.0) - 0.5) * 0.5 * (x / 6.0).min(1.0);
    rise.max(0.0)
}

/// Whether a point is inside the rock.
pub fn solid(p: [f32; 2]) -> bool {
    if p[0] > 0.0 && p[1] < plateau(p[0]) {
        return true;
    }
    p[1] < 0.0 && p[0] > face(p[1])
}

/// The gusts: the wind's strength over time, around what the reader set.
#[derive(Clone)]
pub struct Gusts {
    /// The strength the reader set (1 = a strong monsoon wind); the drag moves it.
    pub base: f32,
    /// The slow swell (Ornstein–Uhlenbeck, unit variance).
    swell: f32,
    /// A lull under way: seconds left, and its depth.
    lull: f32,
    lull_depth: f32,
    /// Seconds until the next lull.
    next_lull: f32,
    pub on: bool,
    /// The strength now (base × swell × lull).
    pub now: f32,
    rng: Rng,
}

impl Gusts {
    pub fn new(seed: u32) -> Gusts {
        Gusts {
            base: 1.0,
            swell: 0.4,
            lull: 0.0,
            lull_depth: 0.0,
            next_lull: 9.0,
            on: true,
            now: 1.0,
            rng: Rng(seed | 1),
        }
    }

    pub fn step(&mut self, dt: f32) {
        // the swell: a few seconds' memory
        let tau = 2.6;
        self.swell += -self.swell * dt / tau + (2.0 * dt / tau).sqrt() * self.rng.n();
        self.next_lull -= dt;
        if self.next_lull <= 0.0 {
            self.lull = 3.2;
            self.lull_depth = 0.45 + 0.25 * self.rng.f();
            self.next_lull = 10.0 + 9.0 * self.rng.f();
        }
        let mut lull = 1.0;
        if self.lull > 0.0 {
            self.lull -= dt;
            // in and out, smoothly
            let u = (self.lull / 3.2).clamp(0.0, 1.0);
            let bell = (std::f32::consts::PI * u).sin();
            lull = 1.0 - self.lull_depth * bell;
        }
        let g = if self.on {
            (1.0 + 0.22 * self.swell).clamp(0.5, 1.6) * lull
        } else {
            1.0
        };
        // the strength follows in a fraction of a second, not at once
        let want = self.base * g;
        self.now += (want - self.now) * (dt / 0.35).min(1.0);
    }
}

/// The air's velocity (m/s) at p, at gust strength g (1 = U_REF), at time t (the eddies drift).
pub fn wind(p: [f32; 2], g: f32, t: f32, updraft: bool) -> [f32; 2] {
    let u = g * U_REF;
    let mut w = [u * ACROSS, 0.0];
    if updraft {
        let (x, y) = (p[0], p[1]);
        let r = (x * x + y * y).sqrt().max(R_MIN);
        let mut th = y.atan2(x);
        if th < -std::f32::consts::FRAC_PI_2 {
            th += std::f32::consts::TAU;
        }
        // inside the rock's quarter the flow is not defined: lean it along the nearer surface
        th = th.clamp(0.0, 1.5 * std::f32::consts::PI);
        let c = (u * (2.0 / 3.0) * (r / L).powf(-1.0 / 3.0)).min(1.7 * u) * CORNER;
        // the flow leaves the sharp lip upward and does not follow the plateau down (it separates): over the
        // top, the turn round the edge is soon gone, leaving the rising jet and the wind aloft
        let c = if x > 0.0 { c * (-x / 3.0).exp() } else { c };
        w[0] += c * (th / 3.0).cos();
        w[1] += c * (th / 3.0).sin();
        // the straight-across share fades out against the face, where the air can only go up
        let s4 = (th / 3.0).sin().max(0.0).powi(4);
        w[0] -= u * ACROSS * s4;
        // the whole scarp's rise: the face is hundreds of metres tall, far more than the view, so the air
        // that came up it is still rising over the top, and only slowly bends level over the plateau
        let over = if x > 0.0 { (-x / RISE_FADE).exp() } else { 1.0 };
        w[1] += u * RISE * over * (-y.max(0.0) / 45.0).exp();
        // higher up, the monsoon's own flow carries what rose away over the plateau
        let aloft = ((y - 8.0) / 18.0).clamp(0.0, 1.0);
        w[0] += u * ALOFT * aloft * aloft * (3.0 - 2.0 * aloft);
    } else {
        // without the cliff turning it, the monsoon blows straight across, a little stronger
        w[0] = u * 0.8;
    }
    // eddies: the curl of a noise drifting downwind, stronger near the lip where the flow tears
    let near = 1.0 / (1.0 + (p[0] * p[0] + p[1] * p[1]) / 400.0);
    let amp = u * (0.12 + 0.22 * near);
    let s = 0.16;
    let (qx, qy) = (p[0] * s - t * 0.9 * g, p[1] * s - t * 0.5 * g);
    let e = 0.05;
    let dndx = (noise(qx + e, qy) - noise(qx - e, qy)) / (2.0 * e);
    let dndy = (noise(qx, qy + e) - noise(qx, qy - e)) / (2.0 * e);
    w[0] += amp * dndy;
    w[1] -= amp * dndx;
    w
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn up_the_face_and_over_the_top() {
        let up = wind([-0.5, -8.0], 1.0, 0.0, true);
        assert!(up[1] > 6.0, "updraft on the face: {up:?}");
        let over = wind([6.0, 22.0], 1.0, 0.0, true);
        assert!(over[0] > 5.0, "over the plateau, high up: {over:?}");
        let flat = wind([-0.5, -8.0], 1.0, 0.0, false);
        assert!(flat[1].abs() < 4.0);
    }

    #[test]
    fn the_rock() {
        assert!(solid([3.0, -0.5]));
        assert!(solid([2.0, -10.0]));
        assert!(!solid([-2.0, -10.0]));
        assert!(!solid([3.0, 3.0]));
    }

    #[test]
    fn gusts_stay_in_bounds() {
        let mut g = Gusts::new(7);
        for _ in 0..20000 {
            g.step(1.0 / 60.0);
            assert!(g.now > 0.2 && g.now < 1.8, "{}", g.now);
        }
    }
}
