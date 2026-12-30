//! The camera and the orcas' poses: where the camera stands over the drawings, and how each orca is drawn
//! this frame.
//!
//! The water is seen in a cut, from a little above the waterline, looking down by `TILT`, with a long lens:
//! near enough an elevation, so the ring round the ball reads as a flat ellipse, the orcas in front a little
//! larger than those behind. The camera follows the ball, closer as it tightens (`Cam::follow`). A point's
//! view coordinates are `x` across, `up` on the screen and `d` into it; an orca is posed by its three axes
//! in those coordinates (`Pose::axes`), which `orca.wgsl` carves and draws.

use crate::sea::{self, Sea, RING};
use std::f64::consts::{FRAC_PI_2, PI};

/// The camera's look down (radians).
pub const TILT: f64 = 0.22;
/// The long lens: how far off the camera stands (m), so nearer is only a little bigger.
pub const LENS: f64 = 90.0;
/// The near edge of the water's cut (m toward the camera from the ring's centre).
pub const NEAR: f64 = -10.0;

#[derive(Clone, Copy, Debug)]
pub struct Cam {
    /// the scene's pixels
    pub w: f64,
    pub h: f64,
    /// pixels a metre at the ring's centre
    pub k: f64,
    pub cx: f64,
    pub cy: f64,
    /// the view height at the screen's centre
    pub yc: f64,
}

impl Cam {
    pub fn new(w: f64, h: f64) -> Cam {
        let k = (w / 26.0).min(h / 50.0).max(1e-3);
        let (cx, cy) = (w * 0.5, h * 0.5);
        // the water's near edge three tenths down the screen
        let near = Cam::view_of([0.0, 0.0, NEAR]);
        let s = LENS / (LENS + near[2]);
        let yc = near[1] - (0.5 - 0.3) * h / (k * s);
        Cam {
            w,
            h,
            k,
            cx,
            cy,
            yc,
        }
    }

    /// Frame the ball: the ring across most of the width, the ball's centre just above the middle, the
    /// waterline never lower than a quarter of the way down; eased, so the camera moves as a hand would
    /// move it on the stand. `ease` 1 sets it at once.
    pub fn follow(&mut self, ring: f64, ball_y: f64, boil: f64, ease: f64) {
        let span = (2.0 * ring + 3.0).max(13.0);
        let k_goal = (self.w / span).min(self.h / 30.0).max(1e-3) * (1.0 + 0.25 * boil);
        let e = ease.clamp(0.0, 1.0);
        self.k += (k_goal - self.k) * e;
        // the ball's centre seen at 46% down; then no more than this much water above it
        let (s, c) = TILT.sin_cos();
        let ball_v = ball_y * c;
        let sb = LENS / (LENS - ball_y * s).max(1.0);
        let yc_ball = ball_v - (0.5 - 0.44) * self.h / (self.k * sb);
        // the waterline as the background draws it: on the sheet, at the ring's distance
        let near = Cam::view_of([0.0, 0.0, NEAR]);
        let yc_surface = near[1] - (0.5 - 0.36) * self.h / self.k;
        let goal = yc_ball.min(yc_surface);
        self.yc += (goal - self.yc) * e;
    }

    /// The depth (m) seen at `frac` of the way down the screen, in the plane through the ball's centre.
    pub fn depth_at(&self, frac: f64) -> f64 {
        let up = self.yc - (frac * self.h - self.cy) / self.k;
        up / TILT.cos()
    }

    /// A world point (x across, y up, z away) in view coordinates (across, up, into).
    pub fn view_of(p: [f64; 3]) -> [f64; 3] {
        let (s, c) = TILT.sin_cos();
        [p[0], p[1] * c + p[2] * s, p[2] * c - p[1] * s]
    }

    pub fn view_dir(v: [f64; 3]) -> [f64; 3] {
        Cam::view_of(v)
    }

    /// Where a world point is on the scene, how many pixels a metre there, and its depth (0 near .. 1 far).
    pub fn screen(&self, p: [f64; 3]) -> ([f64; 2], f64, f64) {
        let v = Cam::view_of(p);
        let s = LENS / (LENS + v[2]).max(1.0);
        let sk = s * self.k;
        (
            [self.cx + v[0] * sk, self.cy - (v[1] - self.yc) * sk],
            sk,
            depth01(v[2]),
        )
    }

    /// The point on the plane through the ball's centre seen at pixel `px`: (angle round, distance out).
    pub fn ring_at(&self, px: [f64; 2], ball_y: f64) -> (f64, f64) {
        // the ring seen nearly edge on: across is x, up on the screen is mostly z times the tilt's sine
        let (s, c) = TILT.sin_cos();
        let x = (px[0] - self.cx) / self.k;
        let up = self.yc - (px[1] - self.cy) / self.k;
        // the ring's ellipse is flat; stretch the screen's up back into z, generously, so a finger above
        // the ball is behind it and below in front
        let z = ((up - ball_y * c) / s.max(0.05)).clamp(-60.0, 60.0) * 0.35;
        (z.atan2(x), (x * x + z * z).sqrt())
    }
}

/// View depth (m) into the depth buffer's 0..1.
pub fn depth01(d: f64) -> f64 {
    ((d + 100.0) / 260.0).clamp(0.0, 1.0)
}

/// One posed orca, as `orca.wgsl` takes it.
#[derive(Clone, Copy, Debug, Default)]
pub struct Pose {
    pub slot: usize,
    /// world position of its middle, and its length (m)
    pub at: [f64; 3],
    pub len: f64,
    /// its forward, up and right axes, in view coordinates
    pub axes: [[f64; 3]; 3],
    /// the tail's beat (amplitude, phase), its curve along the ring, the flukes' angle
    pub beat: f64,
    pub phase: f64,
    pub bend: f64,
    pub fluke: f64,
    pub flash: f64,
    pub here: f64,
}

/// Each orca's length and fin (0 a bull's tall straight fin, 1 a cow's curved one, 2 a nicked one, 3 a
/// young one's), by slot: the four people's are each their own; the pod's are plainer.
pub fn build(slot: usize) -> (f64, f64) {
    // drawn a third larger than life, as a cartoonist draws what the story is about
    let (len, fin) = match slot {
        0 => (7.2, 0.0),
        1 => (6.2, 1.0),
        2 => (6.0, 2.0),
        3 => (5.2, 3.0),
        _ => (5.9 + 0.2 * (slot % 2) as f64, 1.0),
    };
    (len * 1.3, fin)
}

/// How an orca's black is filled, by slot (the same on every phone): the first seat's solid ink, the
/// second's cross-hatched, the third's stippled, the fourth's ruled on the slant; the pod's own solid
/// but printed pale, as if laid in with the background's pass (`common.wgsl`'s `fill`).
pub fn fill_of(slot: usize) -> f32 {
    if slot < RING {
        slot as f32
    } else {
        4.0
    }
}

fn norm(v: [f64; 3]) -> [f64; 3] {
    let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt().max(1e-9);
    [v[0] / l, v[1] / l, v[2] / l]
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn rot(v: [f64; 3], axis: [f64; 3], ang: f64) -> [f64; 3] {
    // Rodrigues
    let (s, c) = ang.sin_cos();
    let d = v[0] * axis[0] + v[1] * axis[1] + v[2] * axis[2];
    let x = cross(axis, v);
    [
        v[0] * c + x[0] * s + axis[0] * d * (1.0 - c),
        v[1] * c + x[1] * s + axis[1] * d * (1.0 - c),
        v[2] * c + x[2] * s + axis[2] * d * (1.0 - c),
    ]
}

/// The slap's two phases (Domenici et al. 2000): the flukes drawn back, then struck through at up to 47°.
pub fn fluke_at(age: f64) -> f64 {
    if !(0.0..sea::SLAP_FOR).contains(&age) {
        return 0.0;
    }
    let prep = 0.38;
    if age < prep {
        -0.75 * sea::smooth(age / prep)
    } else if age < prep + 0.16 {
        let u = (age - prep) / 0.16;
        -0.75 + (0.82 + 0.75) * u * u
    } else {
        0.82 * (1.0 - sea::smooth((age - prep - 0.16) / 0.5))
    }
}

/// The orca in `slot` posed at `now`: on its ring, rolled to show its belly when it flashes, lunging and
/// rolled to the ball when it slaps, coming up from the deep as it arrives and going down as it leaves.
pub fn pose(sea: &Sea, slot: usize, now: f64, belly: bool) -> Pose {
    let o = sea.orcas[slot];
    let (len, _) = build(slot);
    let ball = sea.radius();
    let yb = sea.depth(now);
    let slap_age = now - o.slap;
    let lunge = if (0.0..sea::SLAP_FOR).contains(&slap_age) {
        let u = slap_age / sea::SLAP_FOR;
        (u * PI).sin().powf(0.7)
    } else {
        0.0
    };
    let r = o.r - (o.r - ball - 1.2).max(0.0) * 0.55 * lunge;
    let gone = 1.0 - o.here;
    let r = r + gone * 10.0;
    let at = [r * o.a.cos(), yb + o.y - gone * 18.0, r * o.a.sin()];
    let dir = if o.w >= 0.0 { 1.0 } else { -1.0 };
    // along the ring, turned a little in toward the ball as it lunges
    let tangent = [-o.a.sin() * dir, 0.0, o.a.cos() * dir];
    let inward = [-o.a.cos(), 0.0, -o.a.sin()];
    let lean = 0.5 * lunge;
    // turned to the camera, as a cartoonist draws a figure: never quite end on
    let side = if tangent[0] >= 0.0 { 1.0 } else { -1.0 };
    let mut f = norm([
        tangent[0] + inward[0] * lean + 0.55 * side,
        -0.5 * gone,
        tangent[2] + inward[2] * lean,
    ]);
    // porpoising a little as it goes
    f = norm([f[0], f[1] + 0.06 * (now * 0.8 + slot as f64).sin(), f[2]]);
    let mut up = norm(cross(cross(f, [0.0, 1.0, 0.0]), f));
    if up[1] < 0.0 {
        up = [-up[0], -up[1], -up[2]];
    }
    // the belly to the ball: which way round is "in" depends on which way it circles
    let flash = if belly { o.flashing(now) } else { 0.0 };
    let slap_roll = if (0.0..sea::SLAP_FOR).contains(&slap_age) {
        sea::smooth(slap_age / 0.25) * (1.0 - sea::smooth((slap_age - 0.75) / 0.35))
    } else {
        0.0
    };
    let roll = -dir * FRAC_PI_2 * (flash.min(1.0) * 0.7).max(slap_roll * 0.6) + dir * 0.18;
    up = rot(up, f, roll);
    let right = cross(f, up);
    let fluke = fluke_at(slap_age);
    let swim = 0.9 + 0.25 * o.w.abs() * o.r.max(1.0) / 3.4;
    Pose {
        slot,
        at,
        len,
        axes: [Cam::view_dir(f), Cam::view_dir(up), Cam::view_dir(right)],
        beat: if fluke != 0.0 { 0.01 } else { 0.035 },
        phase: now * swim * std::f64::consts::TAU + slot as f64 * 1.9,
        bend: dir * (len / o.r.max(len)) * 0.32,
        fluke,
        flash: flash.max(slap_roll * 0.4),
        here: o.here,
    }
}
