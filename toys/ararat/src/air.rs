//! The air over Ararat, in the plane of a west wind seen from Yerevan (the wind crosses the picture from
//! right to left). Linear mountain-wave theory, kept small: every streamline of the oncoming air is lifted
//! over the mountain and, where the air is stable, set bouncing at the Brunt–Väisälä frequency, so it trails
//! a standing train of waves downwind of each peak with wavelength 2πU/N (Stull, *Practical Meteorology*
//! §17.7). A parcel lifted further than the dew point allows condenses into cloud, and evaporates as it sinks
//! again: the clouds stand still at the crests while the wind blows through them. The air comes in moist and
//! dry layers, so the crests stack into plates.
//!
//! Units: distances in km, `s` downwind from Masis' summit (positive to the left on screen), heights above
//! sea level; the wind in m/s.

/// The Ararat plain (km above sea level).
pub const ZB: f32 = 0.85;
/// Masis (Greater Ararat) and Sis (Little Ararat): where they stand downwind of Masis (km) and their height.
pub const PEAKS: [(f32, f32); 2] = [(0.0, 5.137), (13.0, 3.896)];
/// The air's stability, the Brunt–Väisälä frequency (s⁻¹): a typical stable troposphere.
pub const N_BV: f32 = 0.011;
/// The lowest and highest streamline followed (km, their height upwind).
pub const Z0_LO: f32 = 1.2;
pub const Z0_HI: f32 = 12.6;
/// The streamlines' spacing upwind (km).
pub const DZ0: f32 = 0.05;
/// The grid of the sky the cels are painted from: its lowest and highest height (km).
pub const ZG_LO: f32 = 1.0;
pub const ZG_HI: f32 = 13.0;
/// How far the mountain's lift reaches above the plain (km, an e-folding height).
const HM: f32 = 2.4;
/// The picture stretches heights (`cel::View::vex`) so that Ararat stands as it does to the eye from
/// Yerevan; the waves' lift is drawn at this fraction of it, or the plates would bend into chevrons that
/// no one has seen. Only the drawing: whether a parcel condenses uses the whole lift.
pub const DRAW_LIFT: f32 = 0.5;
/// The peaks' half-widths as witches of Agnesi (km).
const HALF: [f32; 2] = [4.2, 2.6];
/// The lee waves' amplitude, a fraction of the peak's height above the plain at 15 m/s.
const GAIN: f32 = 0.115;
/// The trapped waves' top (km): their vertical shape is half a sine from the plain to here.
const ZTOP: f32 = 13.5;
/// How far downwind a lee train lasts (km, e-folding).
const DECAY: f32 = 22.0;
/// Lift needed to condense (km): in the moistest air and the driest.
const D_WET: f32 = 0.14;
const D_DRY: f32 = 1.7;
/// A cloud's forming edge is sharp, its evaporating edge a little drawn out (km of travel).
const FORM_KM: f32 = 0.25;
const EVAP_KM: f32 = 0.9;
/// The wind's range (m/s).
pub const U_MIN: f32 = 9.0;
pub const U_MAX: f32 = 32.0;
/// How long the waves take to settle to a new wind (s, a time constant).
const SETTLE_S: f32 = 1.6;
/// Moisture breathed in returns to the day's layers over about this long (s).
const DRY_S: f32 = 30.0;

/// The rules, as the sheet's switches.
pub const RULES: [&str; 3] = [
    "Lifted air bounces back in waves",
    "Rising air turns to cloud",
    "Moist and dry layers of air",
];

/// The day's moist layers: their height upwind (km), half-thickness (km) and how moist (0..1).
const LAYERS: [(f32, f32, f32); 7] = [
    (4.25, 0.34, 0.97),
    (5.2, 0.17, 0.96),
    (5.8, 0.17, 0.95),
    (6.4, 0.17, 0.95),
    (7.0, 0.17, 0.94),
    (7.6, 0.17, 0.92),
    (8.2, 0.16, 0.9),
];
/// The moist band the plates stack in: between the plates' layers the air is nearly as moist, so at a
/// strong crest the gaps condense too and the stack fuses into one body, and at its edges it splits.
const STACK: (f32, f32, f32) = (5.0, 8.4, 0.74);
/// The air between the layers (0..1 moist), and all of it when the layers are switched off.
const Q_DRY: f32 = 0.08;
const Q_EVEN: f32 = 0.58;

/// The day's moist layers at height `z0` upwind (0..1).
fn layers(z0: f32) -> f32 {
    let (lo, hi, m) = STACK;
    let inside = ((z0 - lo) / 0.25).clamp(0.0, 1.0) * ((hi - z0) / 0.25).clamp(0.0, 1.0);
    let mut q = Q_DRY.max(m * inside);
    for (zc, w, m) in LAYERS {
        let d = (z0 - zc) / w;
        q = q.max(m * (-d * d).exp());
    }
    q
}

/// The ground under the air at `s` km downwind of Masis (km above sea level): the two cones and the
/// Serdarbulak saddle between them (2.6 km).
pub fn ground(s: f32) -> f32 {
    let m = (PEAKS[0].1 - ZB) / (1.0 + (s / 6.2).abs().powf(1.55));
    let u = (s - PEAKS[1].0) / 3.4;
    let k = (PEAKS[1].1 - ZB) / (1.0 + u.abs().powf(1.7));
    ZB + m.max(k)
}

pub fn rows() -> usize {
    ((Z0_HI - Z0_LO) / DZ0) as usize + 1
}

pub fn row_z0(r: usize) -> f32 {
    Z0_LO + r as f32 * DZ0
}

/// The air: the wind, the waves it sets up, and how moist each layer is.
pub struct Air {
    /// the wind (m/s) and where the finger is taking it
    pub u: f32,
    pub u_aim: f32,
    /// the waves as they are now, settling toward the wind: wavenumber (rad/km) and amplitude factor
    pub k: f32,
    pub gain: f32,
    /// how moist each streamline is (0..1), by `row_z0`: the day's layers (`base`), eased toward even air
    /// as the layers' rule is switched (`layered`), with what a finger breathed in on top (`extra`)
    pub q: Vec<f32>,
    base: Vec<f32>,
    extra: Vec<f32>,
    layered: f32,
    /// the morning's moisture still gathering as the toy opens (0.7 → 1 in its first seconds), so the
    /// cap and the plates are seen swelling into being
    ripe: f32,
    /// the rules (`RULES`)
    pub on: [bool; 3],
    /// the springing-back of the waves, the condensing, as they ease in and out when a rule is switched
    pub spring: f32,
    pub wet: f32,
    t: f32,
}

impl Default for Air {
    fn default() -> Self {
        Air::new()
    }
}

impl Air {
    pub fn new() -> Air {
        let u = 16.0;
        let mut a = Air {
            u,
            u_aim: u,
            k: N_BV / u * 1000.0,
            gain: gain(u),
            q: vec![0.0; rows()],
            base: (0..rows()).map(|r| layers(row_z0(r))).collect(),
            extra: vec![0.0; rows()],
            layered: 1.0,
            ripe: 0.7,
            on: [true; 3],
            spring: 1.0,
            wet: 1.0,
            t: 0.0,
        };
        a.moisten();
        a
    }

    fn moisten(&mut self) {
        for r in 0..self.q.len() {
            let day = (Q_EVEN + (self.base[r] - Q_EVEN) * self.layered) * self.ripe;
            self.q[r] = day + self.extra[r] * (1.0 - day);
        }
    }

    /// Whether streamline `r` runs between two plates (the air there a little drier than above and below).
    pub fn gap(&self, r: usize) -> bool {
        r > 0
            && r + 1 < self.q.len()
            && self.q[r] < self.q[r - 1] - 1e-4
            && self.q[r] <= self.q[r + 1]
    }

    /// The wavelength now (km).
    pub fn wavelength(&self) -> f32 {
        std::f32::consts::TAU / self.k.max(1e-3)
    }

    pub fn step(&mut self, dt: f32) {
        self.t += dt;
        self.u_aim = self.u_aim.clamp(U_MIN, U_MAX);
        // the wind is never quite steady: a slow gusting of a few percent
        let gust = 1.0 + 0.035 * (self.t * 0.23).sin() + 0.02 * (self.t * 0.61 + 1.3).sin();
        let ease = 1.0 - (-dt / SETTLE_S).exp();
        self.u += (self.u_aim * gust - self.u) * ease;
        // λ = 2πU/N: N in s⁻¹ and U in m/s give metres; k here is per km
        let k = N_BV / self.u * 1000.0;
        self.k += (k - self.k) * ease;
        self.gain += (gain(self.u) - self.gain) * ease;
        // a switched rule eases in or out within a second or so
        let fade = 1.0 - (-dt / 0.7).exp();
        self.spring += (f32::from(u8::from(self.on[0])) - self.spring) * fade;
        self.wet += (f32::from(u8::from(self.on[1])) - self.wet) * fade;
        self.layered += (f32::from(u8::from(self.on[2])) - self.layered) * fade;
        self.ripe += (1.0 - self.ripe) * (1.0 - (-dt / 1.8).exp());
        // breathed-in moisture mixes away slowly
        let back = (-dt / DRY_S).exp();
        for e in &mut self.extra {
            *e *= back;
        }
        self.moisten();
    }

    /// Breathes moisture into the air at height `z0` upwind (km) for `dt` seconds.
    pub fn breathe(&mut self, z0: f32, dt: f32) {
        for r in 0..self.q.len() {
            let d = (row_z0(r) - z0) / 0.3;
            let add = 2.0 * dt * (-d * d).exp();
            // the air takes up less the nearer it is to saturated
            self.extra[r] += add * (1.0 - self.extra[r]);
        }
        self.moisten();
    }

    /// How far a streamline from height `z0` upwind is lifted at `s` (km): over the mountain, and in the
    /// waves trailing each peak.
    pub fn lift(&self, s: f32, z0: f32) -> f32 {
        // over the mountain: each peak a witch of Agnesi (the classic hill of mountain-wave theory), wider
        // and lower the higher the streamline, so aloft the lift is a lens over the summit, not the slope
        let above = (z0 - ZB).max(0.0);
        let mut over = 0.0;
        for (i, (sp, h)) in PEAKS.iter().enumerate() {
            let a = HALF[i] + 0.45 * above;
            let x = s - sp;
            over += (h - ZB) * (HALF[i] / a) * (a * a / (x * x + a * a));
        }
        let over = over * (-above / HM).exp();
        let shape = (std::f32::consts::PI * ((z0 - ZB) / (ZTOP - ZB)).clamp(0.0, 1.0)).sin();
        let lee = self.lee(s);
        over + self.spring * self.gain * shape * lee
    }

    /// The streamline's height at `s` (km): lifted, and never through the ground.
    pub fn height(&self, s: f32, z0: f32) -> f32 {
        above_ground(s, z0 + self.lift(s, z0) * DRAW_LIFT)
    }

    /// The lift a streamline needs to condense (km).
    pub fn deficit(&self, r: usize) -> f32 {
        // the plain's own air, below about 3.5 km, is warm and dry: it crosses the slopes clear
        let low = (3.5 - row_z0(r)).max(0.0) * 1.5;
        D_DRY - (D_DRY - D_WET) * self.q[r] + low
    }

    /// What every streamline shares at the columns `ss` (km downwind, increasing): computed once a
    /// drawing, so following each streamline is only arithmetic.
    pub fn columns(&self, ss: &[f32], c: &mut Columns) {
        c.g.clear();
        c.x.clear();
        c.lee.clear();
        c.form.clear();
        c.evap.clear();
        let mut last = ss.first().copied().unwrap_or(0.0);
        for &s in ss {
            c.g.push(ground(s) + 0.05);
            c.x.push([s - PEAKS[0].0, s - PEAKS[1].0]);
            c.lee.push(self.spring * self.gain * self.lee(s));
            let km = (s - last).max(0.0);
            last = s;
            c.form.push((-km / FORM_KM).exp());
            c.evap.push((-km / EVAP_KM).exp());
        }
    }

    /// The lee trains of both peaks at `s`, before their vertical shape.
    fn lee(&self, s: f32) -> f32 {
        let mut lee = 0.0;
        let lam = self.wavelength();
        for (sp, h) in PEAKS {
            let x = s - sp;
            if x > 0.0 {
                let env = (1.0 - (-x / (0.3 * lam)).exp()) * (-x / DECAY).exp();
                lee += GAIN * (h - ZB) * env * (self.k * x).sin();
            }
        }
        lee
    }

    /// The cloud along streamline `r`, followed downwind through the columns `c`: at each, the
    /// streamline's height and its cloud water (km of lift past condensing), into `z` and `l`.
    pub fn follow(&self, r: usize, c: &Columns, z: &mut [f32], l: &mut [f32]) {
        let z0 = row_z0(r);
        let d = self.deficit(r);
        let wet = self.wet * self.wet * self.wet;
        let above = (z0 - ZB).max(0.0);
        let fall = (-above / HM).exp();
        let shape = (std::f32::consts::PI * (above / (ZTOP - ZB)).min(1.0)).sin();
        let mut k = [[0.0f32; 2]; 2];
        for (i, (_, h)) in PEAKS.iter().enumerate() {
            let a = HALF[i] + 0.45 * above;
            k[i] = [(h - ZB) * HALF[i] / a * fall, a * a];
        }
        let mut w = 0.0f32;
        for i in 0..c.g.len() {
            let x = c.x[i];
            let over = k[0][0] * k[0][1] / (x[0] * x[0] + k[0][1])
                + k[1][0] * k[1][1] / (x[1] * x[1] + k[1][1]);
            let lift = over + shape * c.lee[i];
            let aim = (lift - d).max(0.0) * wet;
            let decay = if aim > w { c.form[i] } else { c.evap[i] };
            w = aim + (w - aim) * decay;
            z[i] = blanket(c.g[i], z0 + lift * DRAW_LIFT);
            l[i] = w;
        }
    }
}

/// The columns' shared values (`Air::columns`).
#[derive(Default)]
pub struct Columns {
    g: Vec<f32>,
    x: Vec<[f32; 2]>,
    lee: Vec<f32>,
    form: Vec<f32>,
    evap: Vec<f32>,
}

fn above_ground(s: f32, z: f32) -> f32 {
    blanket(ground(s) + 0.05, z)
}

/// A streamline drawn at `z` over the ground at `s`: the air that would run into the slope is laid over it
/// instead, the lower the closer, in a blanket a few hundred metres deep (a smooth maximum keeps the
/// streamlines in order), which is how a cap cloud wraps the summit.
fn blanket(g: f32, z: f32) -> f32 {
    let w = 0.26;
    let x = (z - g) / w;
    if x > 12.0 {
        z
    } else {
        g + w * x.exp().ln_1p()
    }
}

/// The waves' amplitude factor for a wind of `u` m/s: stronger with the wind, saturating.
fn gain(u: f32) -> f32 {
    let x = u / 15.0;
    (x / (0.35 + 0.65 * x)).min(1.6)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wavelength_is_two_pi_u_over_n() {
        let mut a = Air::new();
        a.u_aim = 20.0;
        for _ in 0..2000 {
            a.step(0.01);
        }
        let want = std::f32::consts::TAU * a.u / N_BV / 1000.0;
        assert!(
            (a.wavelength() - want).abs() < 0.2,
            "{} {}",
            a.wavelength(),
            want
        );
    }

    #[test]
    fn cap_forms_over_masis() {
        let a = Air::new();
        let ss: Vec<f32> = (0..200).map(|i| -15.0 + i as f32 * 0.2).collect();
        let (mut z, mut l) = (vec![0.0; 200], vec![0.0; 200]);
        let r = ((4.25 - Z0_LO) / DZ0).round() as usize;
        let mut c = Columns::default();
        a.columns(&ss, &mut c);
        a.follow(r, &c, &mut z, &mut l);
        let at_summit = l[75];
        assert!(at_summit > 0.05, "no cap: {at_summit}");
        // upwind it is clear
        assert!(l[0] < 1e-3);
    }

    #[test]
    fn ground_is_ararat() {
        assert!((ground(0.0) - 5.137).abs() < 1e-3);
        assert!((ground(13.0) - 3.896).abs() < 0.05);
        let saddle = (40..90)
            .map(|i| ground(i as f32 * 0.1 + 3.0))
            .fold(9.0f32, f32::min);
        assert!((2.3..3.0).contains(&saddle), "{saddle}");
    }
}
