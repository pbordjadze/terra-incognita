//! The wind: air chilled on the ice sheet is denser than the air around it and drains down the slope to the
//! sea under its own weight (a katabatic wind), squeezed and sped up where Commonwealth Bay's ice funnels it
//! onto Cape Denison. Mawson's expedition measured a mean of about 19 m/s there through 1912–13 (Parish 1981,
//! re-reading the records); it blows steadily for hours, and can stop dead and start again without warning.
//!
//! The model is one line of cells along the fall line (`s`, board units, upslope negative): the plateau feeds
//! the first cell, and each cell takes its upstream neighbour's speed at the speed the air moves, so a calm or
//! a surge runs down the picture as a front. A finger is a dam across the fall line: below it the air runs
//! out and the wind dies; above it the cold air piles up; let go and it pours down as a surge.

/// The rules a switch can turn off.
pub const RULES: [&str; 3] = [
    "Cold air sinks",
    "The bay funnels it",
    "Wind lifts the snow",
];
pub const SINKS: usize = 0;
pub const FUNNEL: usize = 1;
pub const LIFTS: usize = 2;

/// The fall line's cells: from `S0` to `-S0`, board units.
pub const N: usize = 64;
pub const S0: f64 = -16.0;
const DX: f64 = -2.0 * S0 / N as f64;

/// Board units a second that air at 1 m/s carries a thing (the picture's scale in time).
pub const CARRY: f64 = 0.25;
/// The least speed a change runs down the slope at (board units a second): the air below a calm runs out
/// at its own speed, it does not wait for the air above.
const FRONT: f64 = 5.0;

/// The plateau's steady drive (m/s before the bay funnels it) and how much the funnel adds at its crest.
const DRIVE: f64 = 16.0;
const FUNNEL_GAIN: f64 = 0.5;
/// Where along the fall line the funnel squeezes hardest (the cape), and how wide it is (board units).
pub const CAPE_S: f64 = 0.5;
const FUNNEL_W: f64 = 7.0;

/// The surge a released dam sends: the most (m/s), how much of the held-back air turns to speed, and the
/// least a tap sends.
const SURGE_MAX: f64 = 30.0;
const SURGE_PER: f64 = 0.85;
const SURGE_MIN: f64 = 9.0;
/// What leaks through a finger's dam (a share of the speed above it).
const LEAK: f64 = 0.08;

/// How long the wind blows between calms, and how long a calm lasts (s): the real ones last hours; the
/// toy's are compressed so one comes round while you watch.
const BLOW: (f64, f64) = (26.0, 42.0);
const CALM: (f64, f64) = (5.0, 7.5);

/// A small seeded random source.
#[derive(Clone, Debug)]
pub struct Rng(pub u64);

impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }
    pub fn unit(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    /// −1..1
    pub fn signed(&mut self) -> f64 {
        self.unit() * 2.0 - 1.0
    }
    pub fn range(&mut self, r: (f64, f64)) -> f64 {
        r.0 + (r.1 - r.0) * self.unit()
    }
}

/// What the wind did in a step, for the sound and the picture.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    /// the plateau stopped feeding the wind (a calm begins)
    Calm,
    /// the wind came back after a calm
    Return,
    /// a finger let a dam go: how hard the surge is (m/s)
    Surge(f64),
}

/// A finger's dam: where it stands on the fall line, and the air held behind it (m/s · s).
#[derive(Clone, Copy, Debug)]
pub struct Dam {
    pub s: f64,
    pub held: f64,
    /// where across the fall line the finger is (board units)
    pub a: f64,
}

pub struct Wind {
    /// the speed in each cell, before the funnel (m/s)
    pub u: [f64; N],
    pub on: [bool; 3],
    pub dam: Option<Dam>,
    /// a surge on its way in at a cell: its speed now (m/s), and where it enters
    surge: f64,
    surge_s: f64,
    /// seconds left in this blow (positive) or calm (negative)
    spell: f64,
    /// the drive's slow wander, and its clock
    wander: f64,
    clock: f64,
    rng: Rng,
    pub events: Vec<Event>,
}

impl Default for Wind {
    fn default() -> Wind {
        Wind::new()
    }
}

/// The cell holding fall-line position `s`.
pub fn cell(s: f64) -> usize {
    (((s - S0) / DX).floor().max(0.0) as usize).min(N - 1)
}

impl Wind {
    pub fn new() -> Wind {
        let mut w = Wind {
            u: [0.0; N],
            on: [true; 3],
            dam: None,
            surge: 0.0,
            surge_s: 0.0,
            spell: 13.0,
            wander: 0.0,
            clock: 0.0,
            rng: Rng::new(1912),
            events: Vec::new(),
        };
        // it opens in full blow: the whole slope already running
        let d = w.drive();
        w.u = [d; N];
        w
    }

    /// Whether the plateau is in a calm now.
    pub fn calm(&self) -> bool {
        self.spell < 0.0
    }

    /// The plateau's drive now (m/s).
    fn drive(&self) -> f64 {
        if !self.on[SINKS] || self.calm() {
            return 0.0;
        }
        let c = self.clock;
        let steady = 2.2 * (0.21 * c).sin() + 1.3 * (0.53 * c + 1.0).sin();
        (DRIVE + steady + self.wander).max(0.0)
    }

    /// The funnel's factor at fall-line position `s`.
    pub fn funnel(&self, s: f64) -> f64 {
        if !self.on[FUNNEL] {
            return 1.0;
        }
        let k = (s - CAPE_S) / FUNNEL_W;
        1.0 + FUNNEL_GAIN * (-k * k).exp()
    }

    /// The wind's speed at fall-line position `s` (m/s), the funnel included.
    pub fn at(&self, s: f64) -> f64 {
        let x = ((s - S0) / DX - 0.5).clamp(0.0, (N - 1) as f64);
        let i = (x.floor() as usize).min(N - 2);
        let f = x - i as f64;
        (self.u[i] * (1.0 - f) + self.u[i + 1] * f) * self.funnel(s)
    }

    /// A finger comes down: a dam at `s`.
    pub fn hold(&mut self, s: f64, a: f64) {
        self.dam = Some(Dam {
            s: s.clamp(S0 + DX, -S0 - DX),
            held: 0.0,
            a,
        });
    }

    /// The dam moves with the finger.
    pub fn move_dam(&mut self, s: f64, a: f64) {
        if let Some(d) = self.dam.as_mut() {
            d.s = s.clamp(S0 + DX, -S0 - DX);
            d.a = a;
        }
    }

    /// The finger lets go: what it held pours down as a surge (a tap sends a small one).
    pub fn release(&mut self) {
        if let Some(d) = self.dam.take() {
            let k = (d.held * SURGE_PER).clamp(SURGE_MIN, SURGE_MAX);
            // a held-back air needs the cold to have been there: with the rule off a tap still pushes a breath
            let k = if self.on[SINKS] { k } else { k * 0.5 };
            self.surge = self.surge.max(k);
            self.surge_s = d.s;
            self.events.push(Event::Surge(k));
        }
    }

    /// The spell's clock: blows and calms in turn.
    fn spells(&mut self, dt: f64) {
        let was = self.calm();
        if self.spell >= 0.0 {
            self.spell -= dt;
            if self.spell < 0.0 {
                self.spell = -self.rng.range(CALM);
            }
        } else {
            self.spell += dt;
            if self.spell >= 0.0 {
                self.spell = self.rng.range(BLOW);
            }
        }
        if self.on[SINKS] && was != self.calm() {
            self.events.push(if self.calm() {
                Event::Calm
            } else {
                Event::Return
            });
        }
        // the drive wanders a little, slowly (Madigan: "extraordinary steadiness")
        self.wander += (self.rng.signed() * 1.6 - self.wander * 0.4) * dt;
    }

    pub fn run(&mut self, dt: f64) {
        let dt = dt.clamp(0.0, 0.1);
        if dt == 0.0 {
            return;
        }
        self.clock += dt;
        self.spells(dt);
        // a calm comes quickly but not in an instant: the plateau's edge empties over a second or so
        let feed = self.drive();
        let k = if feed < self.u[0] { 7.0 } else { 1.5 };
        self.u[0] += (feed - self.u[0]) * (k * dt).min(1.0);
        let dam = self.dam.map(|d| cell(d.s));
        let surge_at = cell(self.surge_s);
        for i in (1..N).rev() {
            let up = self.u[i - 1];
            let c = ((up.max(self.u[i]) * CARRY).max(FRONT) * dt / DX).min(1.0);
            let mut v = self.u[i] + (up - self.u[i]) * c;
            if dam == Some(i) {
                let through = (up * LEAK).min(v);
                if let Some(d) = self.dam.as_mut() {
                    d.held = (d.held + (up - through).max(0.0) * dt).min(60.0);
                }
                v = through;
            }
            if i == surge_at && self.surge > 0.0 {
                v = v.max(up + self.surge);
            }
            self.u[i] = v.clamp(0.0, 60.0);
        }
        // the surge enters for about a second and a half, then the slope is back to what the plateau sends
        self.surge = (self.surge - dt * SURGE_MAX / 1.6).max(0.0);
    }

    /// The fall line's state for a save: the spell and the cells, coarsely.
    pub fn save(&self) -> String {
        format!("{:.3}", self.spell)
    }

    pub fn restore(&mut self, saved: &str) {
        if let Some(s) = saved.parse::<f64>().ok().filter(|s| s.is_finite()) {
            self.spell = s.clamp(-CALM.1, BLOW.1);
        }
    }
}

/// How far a man leans into the wind to stand (rad): his weight's moment against the wind's drag on him,
/// tan θ = F / mg, with F = ½ρ·CdA·u² (cold air, ρ ≈ 1.35 kg/m³; a man bundled in windproofs, CdA ≈ 0.85 m²,
/// 85 kg with his gear).
pub fn lean_for(u: f64) -> f64 {
    let f = 0.5 * 1.35 * 0.85 * u * u;
    (f / (85.0 * 9.81)).atan()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// In a steady blow the cape sees about the measured mean (19 m/s), a little more where it funnels.
    #[test]
    fn steady_mean() {
        let mut w = Wind::new();
        w.spell = 1e9;
        let mut sum = 0.0;
        let n = 6000;
        for _ in 0..n {
            w.run(0.01);
            sum += w.at(CAPE_S);
        }
        let mean = sum / n as f64;
        assert!(mean > 19.0 && mean < 28.0, "mean {mean:.1}");
    }

    /// A dam held two seconds stills the slope below it and sends a big surge when let go.
    #[test]
    fn dam_and_surge() {
        let mut w = Wind::new();
        w.spell = 1e9;
        w.hold(-6.0, 0.0);
        for _ in 0..300 {
            w.run(0.01);
        }
        assert!(w.at(4.0) < 6.0, "below the dam {:.1}", w.at(4.0));
        w.release();
        let mut peak: f64 = 0.0;
        for _ in 0..400 {
            w.run(0.01);
            peak = peak.max(w.at(4.0));
        }
        assert!(peak > 35.0, "surge peak {peak:.1}");
    }

    /// With the cold air's weight switched off the wind dies within a few seconds.
    #[test]
    fn no_sink_no_wind() {
        let mut w = Wind::new();
        w.on[SINKS] = false;
        for _ in 0..500 {
            w.run(0.01);
        }
        assert!(w.at(CAPE_S) < 2.0, "{:.1}", w.at(CAPE_S));
    }

    #[test]
    fn leaning() {
        let d = lean_for(20.0).to_degrees();
        assert!(d > 12.0 && d < 20.0, "{d}");
        let d = lean_for(40.0).to_degrees();
        assert!(d > 42.0 && d < 52.0, "{d}");
    }
}
