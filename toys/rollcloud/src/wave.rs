//! The Morning Glory itself: an undular bore, a train of solitary waves running southwest on the shallow
//! cool layer over the Gulf country at dawn, and the glider soaring the lift on its front.
//!
//! Everything is in the wave's own frame: `u` metres across the rolls, positive ahead (toward the
//! southwest, where the wave is going), `v` metres along them (toward the northwest), `z` metres up. The
//! ground runs under the wave at its speed. Each roll lifts the air by a solitary wave's displacement
//! `a sech²((u - u_k)/L)`; moving at `c`, that lifts the air ahead of the crest and lets it down behind it
//! (`lift`), which is why the cloud forms on the front, clears at the back and seems to roll backward
//! while it marches on. Numbers and their sources: SOURCES.md.

/// The wave's speed over the ground (m/s): "10-15 m s-1" (R. K. Smith).
pub const C: f64 = 12.0;
/// From one roll to the next (m): a second jump in pressure about 15 min after the first, at ~10 m/s.
pub const SPACING: f64 = 9000.0;
/// A solitary wave's half-width (m) and the leading wave's lift of the air (m).
pub const L: f64 = 1200.0;
pub const LIFT_M: f64 = 420.0;
/// The depth of air the wave lifts (m): the waveguide; the lift fades to nothing at its top.
pub const GUIDE_M: f64 = 1900.0;
/// The rolls of the train: each one's share of the leading wave's lift (an undular bore's leading
/// wave is its largest).
pub const TRAIN: [f64; 4] = [1.0, 0.8, 0.62, 0.48];
/// Cloud base and the middle of the leading roll (m): bases "often no more than 100 or 200 m".
pub const BASE_M: f64 = 160.0;
pub const AXIS_M: f64 = 640.0;
/// How fast the leading roll's air turns about its axis (rad/s): the front's rise over the roll's
/// radius; `SPIN_GAIN` quickens it so that a minute shows it (SOURCES.md, drawn).
pub const SPIN_GAIN: f64 = 14.0;
/// The along-roll coordinate wraps after this (m): every level of the cloud's detail repeats in it.
pub const WRAP_V: f64 = 96_000.0;

/// The rules, as the sheet's switches: the moist layer (the cloud), the train of rolls, the spin.
pub const RULES: [&str; 3] = [
    "Damp air makes cloud",
    "More waves follow the first",
    "Air rolls through the cloud",
];

/// Where the k-th roll's crest is (u, m).
pub fn crest(k: usize) -> f64 {
    -(k as f64) * SPACING
}

/// The air's rise (m/s) at (u, z) from the rolls that are on (`train` false: only the first).
pub fn lift(u: f64, z: f64, train: bool) -> f64 {
    if !(0.0..GUIDE_M).contains(&z) {
        return 0.0;
    }
    let shape = (std::f64::consts::PI * z / GUIDE_M).sin();
    let n = if train { TRAIN.len() } else { 1 };
    let mut w = 0.0;
    for (k, share) in TRAIN.iter().enumerate().take(n) {
        let s = (u - crest(k)) / L;
        if s.abs() > 8.0 {
            continue;
        }
        let ch = s.cosh();
        // d/dt of a sech²(s) moving at C: 2 C a / L · sech² s · tanh s
        w += 2.0 * C * LIFT_M * share / L * s.tanh() / (ch * ch);
    }
    w * shape
}

/// The leading roll's turning rate (rad/s): its front's strongest rise over its half-depth.
pub fn spin_rate() -> f64 {
    0.77 * C * LIFT_M / L / (AXIS_M - BASE_M) * SPIN_GAIN
}

/// The glider: a motor glider of the kind flown at Burketown, soaring the front.
#[derive(Clone, Copy, Debug)]
pub struct Glider {
    pub u: f64,
    pub v: f64,
    pub z: f64,
    /// Heading: 0 along +v (northwest), positive turned toward +u (ahead of the wave) (rad).
    pub psi: f64,
    /// Bank, positive right wing down (rad), and airspeed (m/s).
    pub bank: f64,
    pub speed: f64,
    /// The rate of climb the variometer reads (m/s), smoothed as a vane is.
    pub vario: f64,
    /// The engine is running (out low, it motors back up, as pilots there do).
    pub motor: bool,
    /// The pilot's weave: seconds flown, which sets where on the face it wants to be.
    pub flown: f64,
}

/// What the stick says: bank (-1 left .. 1 right) and pitch (-1 nose down .. 1 nose up).
#[derive(Clone, Copy, Debug, Default)]
pub struct Stick {
    pub bank: f64,
    pub pitch: f64,
}

pub const TRIM_SPEED: f64 = 25.0;
const G: f64 = 9.81;
/// The steepest bank (rad): about 52 degrees, a steep turn.
pub const MAX_BANK: f64 = 0.9;
/// Where the pilot likes to be (u, m): just ahead of the face, in its strongest rise; and how high.
pub const FACE_U: f64 = 1250.0;
pub const LIKES_Z: f64 = 1050.0;
/// The pilot's weave on the face: how far in and out (m), and how long one takes (s).
const WEAVE_M: f64 = 260.0;
const WEAVE_S: f64 = 16.0;

impl Glider {
    pub fn start() -> Glider {
        Glider {
            u: FACE_U + 120.0,
            v: 0.0,
            z: 1050.0,
            psi: std::f64::consts::PI - (C / TRIM_SPEED).asin(),
            bank: 0.0,
            speed: TRIM_SPEED,
            vario: 1.5,
            motor: false,
            flown: 0.0,
        }
    }

    /// The glider's own sink in still air (m/s) at its speed and bank.
    fn sink(&self) -> f64 {
        let dv = self.speed - 23.0;
        (0.58 + 0.0016 * dv * dv) / self.bank.cos().max(0.5).powf(1.5)
    }

    /// The pilot's own hands, when no finger is on the stick: hold station on the face at a height.
    pub fn pilot(&self, train: bool) -> Stick {
        // it works the face, weaving in toward the cloud and out again as glider pilots do on a ridge
        let weave = WEAVE_M * (self.flown * std::f64::consts::TAU / WEAVE_S).sin();
        let mut want_u = FACE_U + weave + ((self.z - LIKES_Z) * 1.6).clamp(0.0, 1600.0);
        if self.z < 350.0 {
            want_u = FACE_U - 60.0;
        }
        let _ = train;
        // caught inside the roll, the pilot turns out of its front and dives for speed: the roll
        // overtakes anything flown along it
        if crate::cloud::inside(self.u, self.z) > 0.02 {
            let err = wrap_angle(std::f64::consts::FRAC_PI_2 - self.psi);
            return Stick {
                bank: (-err * 2.2).clamp(-1.0, 1.0),
                pitch: -1.0,
            };
        }
        let du = (-(self.u - want_u) * 0.04).clamp(-8.0, 8.0);
        let mut want_psi = ((C + du) / self.speed).clamp(-0.95, 0.95).asin();
        // whichever way along the roll it is going, it keeps going
        if self.psi.cos() < 0.0 {
            want_psi = std::f64::consts::PI - want_psi;
        }
        let err = wrap_angle(want_psi - self.psi);
        // banking right turns toward the cloud (psi falls)
        Stick {
            bank: (-err * 2.2).clamp(-0.7, 0.7),
            pitch: 0.0,
        }
    }

    /// One step of `dt` seconds under the stick.
    pub fn step(&mut self, stick: Stick, train: bool, dt: f64) {
        let dt = dt.clamp(0.0, 0.1);
        self.flown = (self.flown + dt) % (WEAVE_S * 1000.0);
        let want_bank = stick.bank.clamp(-1.0, 1.0) * MAX_BANK;
        self.bank += (want_bank - self.bank) * (1.0 - (-dt / 0.7).exp());
        let want_speed = TRIM_SPEED - 7.0 * stick.pitch.clamp(-1.0, 1.0);
        let old = self.speed;
        self.speed += (want_speed - self.speed) * (1.0 - (-dt / 1.6).exp());
        // speed traded for height and back
        let zoom = (old * old - self.speed * self.speed) / (2.0 * G);
        self.psi = wrap_angle(self.psi - G * self.bank.tan() / self.speed * dt);
        self.u += (self.speed * self.psi.sin() - C) * dt;
        self.v = (self.v + self.speed * self.psi.cos() * dt).rem_euclid(WRAP_V);
        if self.z < 200.0 {
            self.motor = true;
        } else if self.z > 450.0 {
            self.motor = false;
        }
        let engine = if self.motor { 2.6 } else { 0.0 };
        let climb = lift(self.u, self.z, train) - self.sink() + engine;
        self.z = (self.z + climb * dt + zoom).clamp(60.0, 3000.0);
        self.vario += (climb + zoom / dt.max(1e-3) - self.vario) * (1.0 - (-dt / 0.9).exp());
        self.u = self.u.clamp(-40_000.0, 12_000.0);
        if !self.vario.is_finite() {
            *self = Glider::start();
        }
    }
}

pub fn wrap_angle(a: f64) -> f64 {
    let t = std::f64::consts::TAU;
    (a + std::f64::consts::PI).rem_euclid(t) - std::f64::consts::PI
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rises_ahead_sinks_behind() {
        assert!(lift(FACE_U, 800.0, true) > 2.0);
        assert!(lift(-FACE_U, 800.0, true) < -2.0);
        assert_eq!(lift(FACE_U, 2500.0, true), 0.0);
    }

    #[test]
    fn the_pilot_holds_the_face() {
        let mut g = Glider::start();
        for _ in 0..(60 * 600) {
            let s = g.pilot(true);
            g.step(s, true, 1.0 / 60.0);
        }
        assert!((g.u - FACE_U).abs() < 1800.0, "u {}", g.u);
        assert!(g.z > 500.0, "z {}", g.z);
    }
}

#[cfg(test)]
mod trace {
    use super::*;
    #[test]
    #[ignore]
    fn print_path() {
        let mut g = Glider::start();
        for i in 0..(60 * 120) {
            let s = g.pilot(true);
            g.step(s, true, 1.0 / 60.0);
            if i % 120 == 0 {
                println!(
                    "t {:5.1} u {:7.0} z {:6.0} psi {:5.2} bank {:5.2} vario {:5.2}",
                    i as f64 / 60.0,
                    g.u,
                    g.z,
                    g.psi,
                    g.bank,
                    g.vario
                );
            }
        }
    }
}
