//! The pigeons on the parapet: they sit through the caretaker's usual shaking, but a sway bigger than his
//! (a finger's, pumped up in time) puts the ones near that tower up into the sky, where they wheel round and
//! come back to their places. Invented, as a small surprise; pigeons live on most of Isfahan's monuments.

use crate::pencil::{Pencil, Rng};
use crate::scene::ROOF;

/// A sway (m, real) the birds won't sit through: more than the caretaker gives.
const SCARE: f64 = 0.055;

#[derive(Clone, Copy, Debug)]
pub struct Bird {
    /// where it sits (world m) and where it is now
    pub home: [f64; 2],
    pub at: [f64; 2],
    v: [f64; 2],
    /// seconds left aloft (0: perched), its wingbeat's phase, which way it faces
    aloft: f64,
    pub beat: f64,
    pub face: f64,
    /// its own wheel round the sky
    centre: [f64; 2],
    turn: f64,
}

impl Bird {
    pub fn flying(&self) -> bool {
        self.aloft > 0.0 || self.dist_home() > 0.05
    }
    fn dist_home(&self) -> f64 {
        ((self.at[0] - self.home[0]).powi(2) + (self.at[1] - self.home[1]).powi(2)).sqrt()
    }
}

pub struct Birds {
    pub b: Vec<Bird>,
    rng: Rng,
}

impl Birds {
    pub fn new() -> Birds {
        let homes = [
            [-6.2, ROOF + 0.06],
            [-5.7, ROOF + 0.06],
            [-2.9, ROOF + 0.06],
            [-1.1, ROOF + 0.06],
            [1.7, ROOF + 0.06],
            [3.0, ROOF + 0.06],
            [6.0, ROOF + 0.06],
        ];
        let mut rng = Rng::new(31);
        let b = homes
            .iter()
            .map(|&h| Bird {
                home: h,
                at: h,
                v: [0.0; 2],
                aloft: 0.0,
                beat: 0.0,
                face: if rng.unit() < 0.5 { -1.0 } else { 1.0 },
                centre: [0.0, 0.0],
                turn: 1.0,
            })
            .collect();
        Birds { b, rng }
    }

    /// Runs the birds on; `amp` is each tower's sway now. Returns how many took off this step (for the
    /// flutter of their wings).
    pub fn run(&mut self, dt: f64, amp: [f64; 2]) -> usize {
        let dt = dt.clamp(0.0, 0.1);
        let mut up = 0;
        for i in 0..self.b.len() {
            let side = if self.b[i].home[0] < 0.0 { 0 } else { 1 };
            let scared = amp[side] > SCARE || amp[1 - side] > SCARE * 1.4;
            if scared && !self.b[i].flying() {
                let r = (self.rng.unit(), self.rng.signed(), self.rng.unit());
                let b = &mut self.b[i];
                b.aloft = 6.0 + 5.0 * r.0;
                b.v = [r.1 * 3.0, 4.0 + 2.0 * r.2];
                b.centre = [r.1 * 3.0, ROOF + 8.5 + 2.0 * r.2];
                b.turn = if r.1 > 0.0 { 1.0 } else { -1.0 };
                up += 1;
            }
            fly(&mut self.b[i], dt);
        }
        up
    }
}

impl Default for Birds {
    fn default() -> Self {
        Birds::new()
    }
}

/// One step of a bird: aloft, it wheels round its centre; its time up, it glides home and settles.
fn fly(b: &mut Bird, dt: f64) {
    if b.aloft > 0.0 {
        b.aloft -= dt;
        let d = [b.at[0] - b.centre[0], b.at[1] - b.centre[1]];
        let r = (d[0] * d[0] + d[1] * d[1]).sqrt().max(0.1);
        // steer onto a circle of about 4 m round its centre, going round
        let tangent = [-d[1] / r * b.turn, d[0] / r * b.turn];
        let pull = (r - 4.0) * 0.8;
        let want = [
            tangent[0] * 6.0 - d[0] / r * pull,
            tangent[1] * 4.0 - d[1] / r * pull,
        ];
        b.v[0] += (want[0] - b.v[0]) * (dt * 1.5).min(1.0);
        b.v[1] += (want[1] - b.v[1]) * (dt * 1.5).min(1.0);
        b.beat += dt * 9.0;
    } else if b.dist_home() > 0.05 {
        let d = [b.home[0] - b.at[0], b.home[1] - b.at[1]];
        let r = (d[0] * d[0] + d[1] * d[1]).sqrt();
        let speed = (r * 1.2).clamp(0.4, 6.0);
        let want = [d[0] / r * speed, d[1] / r * speed];
        b.v[0] += (want[0] - b.v[0]) * (dt * 3.0).min(1.0);
        b.v[1] += (want[1] - b.v[1]) * (dt * 3.0).min(1.0);
        // gliding in, a beat now and then; settling, the wings flare
        b.beat += dt * if r < 1.5 { 12.0 } else { 3.0 };
        if r < 0.08 {
            b.at = b.home;
            b.v = [0.0; 2];
        }
    }
    b.at[0] += b.v[0] * dt;
    b.at[1] += b.v[1] * dt;
    if b.v[0].abs() > 0.3 {
        b.face = b.v[0].signum();
    }
    if !b.at[0].is_finite() || !b.at[1].is_finite() {
        b.at = b.home;
        b.v = [0.0; 2];
        b.aloft = 0.0;
    }
}

/// A pigeon drawn in pencil: sitting, a plump body, head and tail; flying, its wings in one of three
/// drawings (up, level, down), as an animator would keep a cycle of three.
pub fn draw(p: &mut Pencil, b: &Bird) {
    let [x, y] = b.at;
    let f = b.face;
    if !b.flying() {
        let body: Vec<[f64; 2]> = (0..=10)
            .map(|k| {
                let a = std::f64::consts::PI * k as f64 / 10.0;
                [x - f * 0.16 * a.cos(), y + 0.1 * a.sin()]
            })
            .collect();
        p.path(&body, 1.0, 0.8);
        p.circle([x + f * 0.15, y + 0.15], 0.055, 1.0, 0.85);
        p.line([x - f * 0.16, y + 0.02], [x - f * 0.3, y + 0.06], 1.0, 0.8);
        p.hatch(
            [x - 0.16, y],
            [x + 0.16, y + 0.1],
            1.2,
            1.6,
            0.8,
            &|q| ((q[0] - x) / 0.16).powi(2) + ((q[1] - y) / 0.1).powi(2) < 1.0 && q[1] < y + 0.06,
            &|_| 0.5,
        );
        return;
    }
    let pose = (b.beat.rem_euclid(3.0)).floor();
    let lift = [0.22, 0.0, -0.14][pose as usize % 3];
    p.line([x - f * 0.14, y], [x + f * 0.14, y], 1.6, 0.85);
    p.circle([x + f * 0.17, y + 0.02], 0.045, 1.0, 0.85);
    for s in [-1.0, 1.0] {
        let tip = [x + s * 0.34, y + lift];
        let elbow = [x + s * 0.15, y + lift * 0.6 + 0.04];
        p.path(&[[x, y], elbow, tip], 1.1, 0.8);
    }
}
