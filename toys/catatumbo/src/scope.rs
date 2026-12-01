//! Catatumbo on an oscilloscope, the way Mary Ellen Bute and Ted Nemeth made *Abstronic* (New York, 1952):
//! a beam on a cathode-ray tube (her Precision Series ES-500A) steered by electrical signals, "by turning
//! knobs and switches on a control board" (intensity, focus, centering, gain, sweep and its sync),
//! photographed on motion-picture film, and the recordings "optically printed with other images and color
//! filters" (CVM; Bute, *Films in Review*, 1954). The beam draws lines, not a raster: "calligraphic".
//!
//! So nothing here is a picture traced. Each part of the storm is a recording of its own, made by a beam
//! driven by its own signals, printed through its own filter:
//! - **the lake**: the tube in its sweep mode, the beam crossing left to right at a steady rate while the
//!   vertical input is the storm's own sound: the rain, and each crack of thunder as it arrives (`Echo`,
//!   the same cracks `sound.rs` plays). One sweep a recording, each recorded with its own vertical centering
//!   and gain (nearer water lower and larger), so the printed rows lie on the water in perspective. The
//!   sweep is slow, so the film catches the beam's head crossing and the phosphor's fading tail behind it.
//! - **the cloud deck**: two oscillators on the two plates, a Lissajous figure, the ovoid mesh of the
//!   Bute–Nemeth negatives; their phase drifting turns it. One figure a cell of cloud, its intensity
//!   turned up by the flashes inside the deck.
//! - **the bolts** (`lib.rs`): the beam led down the channel, as before.
//!
//! A beam moving slowly leaves more light than one moving fast (the brightness of every stroke here is
//! the beam's dwell). A new frame twenty-four times a second, as the camera filmed it; between frames
//! the last one shows.

use crate::sound::Pulse;
use std::f32::consts::TAU;
use std::f64::consts::TAU as TAU64;
use toy_kit::paint::Painter;

/// Frames a second: the film's.
pub const FRAMES_HZ: f64 = 24.0;

/// The lake's recordings: how many sweeps, how long one sweep takes to cross the screen, and how long the
/// phosphor keeps a trace (seconds, the time the tail behind the head takes to fade to nothing).
const SWEEPS: usize = 13;
const SWEEP_S: f64 = 1.1;
const PERSIST_S: f64 = 1.07;
/// Points a sweep is drawn through.
const SWEEP_POINTS: usize = 260;
/// The deck's figures, and the points each is drawn through (one whole period of the figure).
const FIGURES: usize = 8;
const FIGURE_POINTS: usize = 900;

/// One crack of thunder as the lake's trace takes it: when it arrives (the toy's clock), how loud, how
/// long it rings, and how bright (sharp cracks are quick wiggles, far rumbles slow swells).
#[derive(Clone, Copy)]
struct Echo {
    at: f64,
    amp: f32,
    tau: f32,
    bright: f32,
    seed: u32,
}

/// The filters the recordings were printed through: the lake a sea green into blue, the deck a violet and
/// a rose. (The colours are drawn; Bute's filters are not recorded.)
const LAKE_NEAR: [f32; 3] = [0.30, 0.95, 0.80];
const LAKE_FAR: [f32; 3] = [0.30, 0.50, 1.00];
const DECK: [[f32; 3]; 2] = [[0.72, 0.42, 1.00], [1.00, 0.45, 0.70]];

#[derive(Default)]
pub struct Scope {
    echoes: Vec<Echo>,
    /// the frame now on the film
    pub drawn: Option<i64>,
    n: u32,
}

/// Where the storm is, for one frame: the horizon (px), the screen (px), the storm cell's x (px), the
/// brightest flash (strength, x, y px) and the flicker inside the deck (strength, x, y px), and the
/// pixels a point.
pub struct Storm {
    pub horizon: f32,
    pub size: [f32; 2],
    pub cell_x: f32,
    pub flash: [f32; 3],
    pub flicker: [f32; 3],
    pub ppp: f32,
}

/// A small hash to 0..1.
fn h(x: u32) -> f32 {
    let mut v = x.wrapping_mul(0x9E37_79B9) ^ 0x85EB_CA6B;
    v ^= v >> 15;
    v = v.wrapping_mul(0x2C1B_3C6D);
    v ^= v >> 12;
    (v & 0xFF_FFFF) as f32 / 16_777_216.0
}

impl Scope {
    /// The drawing due at `t`, if it isn't the one on the film.
    pub fn due(&self, t: f64) -> Option<i64> {
        let d = (t * FRAMES_HZ).floor() as i64;
        (self.drawn != Some(d)).then_some(d)
    }

    /// Thunder sent to the speakers at `now`: the lake's trace takes the same cracks.
    pub fn hear(&mut self, now: f64, pulses: &[Pulse]) {
        self.echoes
            .retain(|e| now - e.at < 4.0 * e.tau as f64 + SWEEP_S + 1.0);
        for p in pulses.iter().filter(|p| p.amp > 0.02) {
            self.n = self.n.wrapping_add(1);
            self.echoes.push(Echo {
                at: now + p.delay,
                amp: p.amp,
                tau: p.tau.max(0.08) * 2.5,
                bright: p.bright,
                seed: self.n,
            });
        }
        // the trace can't tell a hundred cracks from forty either
        if self.echoes.len() > 160 {
            self.echoes.sort_by(|a, b| b.amp.total_cmp(&a.amp));
            self.echoes.truncate(160);
        }
    }

    /// The echoes a drawing at `t` can show, each with its tones worked out once: one that hasn't arrived by
    /// `t`, or has died under the trace's floor before the oldest moment the lake draws, is left out (each of
    /// the lake's 13 thousand samples would skip it anyway), and a tone's frequency and phase are the same at
    /// every sample. The lake is drawn from these as it was from the echoes, sample for sample: the same
    /// picture, without recomputing up to 160 echoes' hashes for every sample (a drawing took 36 ms on the
    /// web, the steam press's perf sweep, Nov 30).
    fn tones(&self, t: f64) -> Vec<Tone> {
        // (the oldest sample: a sweep's whole persistence back, the last sweep's lag, the widest window)
        let oldest = t - PERSIST_S - (SWEEPS - 1) as f64 * 0.04 - 0.25 - 0.01;
        self.echoes
            .iter()
            .filter(|e| {
                let a = (oldest - e.at).max(0.0);
                e.at <= t && e.amp * (-(a as f32) / e.tau).exp() >= 0.004
            })
            .map(|e| {
                let mut f = [0.0; 3];
                let mut ph = [0.0; 3];
                for i in 0..3u32 {
                    f[i as usize] =
                        (0.9 + 3.2 * e.bright) * (1.0 + 0.7 * i as f32 + h(e.seed * 7 + i));
                    ph[i as usize] = h(e.seed * 13 + i) * TAU;
                }
                Tone {
                    at: e.at,
                    amp: e.amp,
                    tau: e.tau,
                    bright: e.bright,
                    f,
                    ph,
                }
            })
            .collect()
    }
}

/// An echo as the lake draws it (`Scope::tones`).
struct Tone {
    at: f64,
    amp: f32,
    tau: f32,
    bright: f32,
    f: [f32; 3],
    ph: [f32; 3],
}

/// The vertical input at time `tau`: the rain's hiss, low, and every crack that has arrived, each a few
/// tones of its own (quick for a sharp crack, slow for a far rumble) dying away.
fn signal(tones: &[Tone], tau: f64, k: usize) -> f32 {
    let rain = ((tau * 37.0 + k as f64 * 1.7).sin() * 0.5
        + (tau * 61.0 + k as f64 * 0.3).sin() * 0.3) as f32
        * 0.16;
    let mut s = rain;
    for e in tones {
        let a = tau - e.at;
        if a < 0.0 {
            continue;
        }
        let env = e.amp * (-(a as f32) / e.tau).exp();
        if env < 0.004 {
            continue;
        }
        let mut v = 0.0;
        for i in 0..3 {
            v += (a as f32 * e.f[i] * TAU + e.ph[i]).sin() / (1.0 + i as f32);
        }
        // a crack's very start is a jolt
        let jolt = (-(a as f32) / 0.08).exp() * 0.6 * (1.0 + e.bright);
        s += env * (v * 0.6 + jolt);
    }
    // the amplifier saturates softly: a loud crack can't throw the trace off the tube
    1.4 * (s / 1.4).tanh()
}

impl Scope {
    /// The lake's sweeps, into `paint`.
    pub fn lake(&self, paint: &mut Painter, st: &Storm, t: f64) {
        let [w, hgt] = st.size;
        let below = hgt - st.horizon;
        let tones = self.tones(t);
        for k in 0..SWEEPS {
            // the k-th sweep's water: nearer ones lower on the screen and larger (perspective)
            let u = k as f32 / (SWEEPS - 1) as f32;
            let depth = 1.0 + 30.0 * u * u * u;
            let y0 = st.horizon + below * (0.97 / depth);
            let gain = below * 0.06 / depth;
            // each sweep its own recording, out of step with the others
            let phase = h(k as u32 * 31 + 5) as f64 * SWEEP_S;
            let head = ((t + phase) / SWEEP_S).fract();
            let filter = mix3(LAKE_FAR, LAKE_NEAR, 1.0 - u);
            let mut last: Option<[f32; 2]> = None;
            for i in 0..=SWEEP_POINTS {
                // from the tail to the head: the beam crossed x at `back` seconds ago
                let back = PERSIST_S * (1.0 - i as f64 / SWEEP_POINTS as f64);
                // behind the head's start, the last sweep's tail still glows on the right
                let mut x01 = head - back / SWEEP_S;
                if x01 < 0.0 {
                    x01 += 1.0;
                }
                let x = x01 as f32 * w;
                // the flash on the scope's input too: the sweeps jump where a bolt meets the water
                let kink = st.flash[0] * (-((x - st.flash[1]) / (w * 0.06)).powi(2)).exp() * 1.6;
                // the far rows recorded through a slower amplifier (their wiggles smoothed away), the near
                // ones riding a slow swell
                let when = t - back - k as f64 * 0.04;
                let win = 0.05 + 0.2 * u as f64;
                let sig = (0..4)
                    .map(|j| signal(&tones, when - win * j as f64 / 3.0, k))
                    .sum::<f32>()
                    * 0.25;
                let swell =
                    (1.0 - u) * 0.55 * (x01 as f32 * 9.0 - t as f32 * 0.9 + k as f32 * 1.3).sin();
                let y = y0 - gain * (sig + swell + kink);
                let p = [x, y];
                // the retrace (the beam flying back to the left) is blanked
                if last.is_some_and(|q| (q[0] - x).abs() > w * 0.5) {
                    last = None;
                }
                if let Some(q) = last {
                    // the phosphor fades behind the head; a flash nearby turns the trace up
                    let fade = 0.35 + 0.65 * (1.0 - back / PERSIST_S) as f32;
                    let near = (-((x - st.flash[1]) / (w * 0.35)).powi(2)).exp() * st.flash[0];
                    let z = (0.55 + 0.9 * near.min(1.5)) * fade * fade * (0.55 + 0.45 * (1.0 - u));
                    beam(
                        paint,
                        q,
                        p,
                        z,
                        filter,
                        st.ppp,
                        w / SWEEP_POINTS as f32 * 0.9,
                    );
                }
                last = Some(p);
            }
            // the head itself, where the beam is now
            if let Some(p) = last {
                paint.glow(
                    p,
                    p,
                    0.0,
                    3.5 * st.ppp,
                    [filter[0], filter[1], filter[2], 0.5],
                );
            }
        }
    }

    /// The cloud deck's figures, into `paint`.
    pub fn deck(&self, paint: &mut Painter, st: &Storm, t: f64) {
        let [w, _] = st.size;
        let hy = st.horizon;
        for f in 0..FIGURES {
            let s = f as u32 * 101 + 7;
            // the deck in perspective: overhead (high on the screen) near and wide, toward the horizon far
            // and flat; the storm cell's own figures follow it along the lake
            let row = [0.0, 0.0, 0.4, 0.4, 0.75, 0.75, 1.0, 1.0][f];
            let big = 1.0 - 0.55 * row;
            let off = [-0.22, 0.3, -0.05, 0.42, 0.15, -0.35, 0.0, 0.5][f] * w;
            let cx = (st.cell_x * (0.4 + 0.6 * row) + off).rem_euclid(w * 1.4) - w * 0.2;
            // the lowest row the cloud base, wide and flat, just over the farthest water
            let cy = hy * (0.18 + 0.74 * row) + hy * 0.03 * (h(s + 2) - 0.5);
            let (ax, ay) = (w * (0.42 * big + 0.12 * row), hy * 0.15 * big * big);
            // the two oscillators near a ratio of whole numbers, one detuned a hair so the figure turns as
            // the phase walks; a third, slow, swells both gains, so the figure is a mesh of shells
            let (fa, fb, fm) = [
                (9.0, 8.0, 1.0),
                (7.0, 6.0, 1.0),
                (11.0, 10.0, 1.0),
                (5.0, 4.0, 1.0),
                (6.0, 5.0, 1.0),
                (8.0, 7.0, 1.0),
                (13.0, 12.0, 1.0),
                (10.0, 9.0, 1.0),
            ][f];
            let walk = t * (0.10 + 0.07 * h(s + 3) as f64) + h(s + 4) as f64 * TAU64;
            let swell = t * 0.05 + h(s + 5) as f64 * TAU64;
            let lit = {
                let d = |x: f32, y: f32, a: [f32; 3]| {
                    a[0] * (-((x - a[1]) / (w * 0.3)).powi(2) - ((y - a[2]) / (hy * 0.6)).powi(2))
                        .exp()
                };
                d(cx, cy, st.flicker) + 0.6 * d(cx, cy, st.flash)
            };
            let z = (0.13 + 0.9 * lit.min(1.6)) * (0.5 + 0.5 * big);
            let filter = DECK[(f / 2 + f) % 2];
            let mut last: Option<[f32; 2]> = None;
            for i in 0..=FIGURE_POINTS {
                let u = i as f64 / FIGURE_POINTS as f64 * std::f64::consts::TAU;
                let r = (0.62 + 0.38 * (fm * u + swell).sin()) as f32;
                let x = cx + ax * r * (fa * u + walk).sin() as f32;
                let y = cy + ay * r * (fb * u).sin() as f32;
                let p = [x, y.min(hy - 2.0 * st.ppp)];
                if let Some(q) = last {
                    beam(
                        paint,
                        q,
                        p,
                        z,
                        filter,
                        st.ppp,
                        (ax + ay) * TAU * 2.5 / FIGURE_POINTS as f32,
                    );
                }
                last = Some(p);
            }
        }
    }
}

fn mix3(a: [f32; 3], b: [f32; 3], k: f32) -> [f32; 3] {
    [
        a[0] + (b[0] - a[0]) * k,
        a[1] + (b[1] - a[1]) * k,
        a[2] + (b[2] - a[2]) * k,
    ]
}

/// One step of the beam from `a` to `b` at intensity `z`: its light is its dwell, more where it moves
/// slowly (`even` is the step's length at an even pace); a thin core and the emulsion's halation round it.
pub fn beam(
    paint: &mut Painter,
    a: [f32; 2],
    b: [f32; 2],
    z: f32,
    c: [f32; 3],
    ppp: f32,
    even: f32,
) {
    let len = ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2)).sqrt();
    let dwell = (even / len.max(0.3)).clamp(0.2, 2.2);
    let k = (z * dwell).min(2.4);
    if k < 0.01 {
        return;
    }
    let core = (0.35 + 0.65 * k.min(1.0)).min(1.0);
    paint.glow(
        a,
        b,
        0.0,
        0.9 * ppp,
        [
            c[0] * 0.5 + 0.5 * core,
            c[1] * 0.5 + 0.5 * core * c[1],
            c[2],
            k * 0.9,
        ],
    );
    paint.glow(a, b, 0.0, 5.0 * ppp, [c[0], c[1], c[2], k.min(1.0) * 0.08]);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The lake's input as it was computed before `tones`: every echo, its tones worked out at each sample.
    fn signal_before(s: &Scope, tau: f64, k: usize) -> f32 {
        let rain = ((tau * 37.0 + k as f64 * 1.7).sin() * 0.5
            + (tau * 61.0 + k as f64 * 0.3).sin() * 0.3) as f32
            * 0.16;
        let mut v_sum = rain;
        for e in &s.echoes {
            let a = tau - e.at;
            if a < 0.0 {
                continue;
            }
            let env = e.amp * (-(a as f32) / e.tau).exp();
            if env < 0.004 {
                continue;
            }
            let mut v = 0.0;
            for i in 0..3u32 {
                let f = (0.9 + 3.2 * e.bright) * (1.0 + 0.7 * i as f32 + h(e.seed * 7 + i));
                let ph = h(e.seed * 13 + i) * TAU;
                v += (a as f32 * f * TAU + ph).sin() / (1.0 + i as f32);
            }
            let jolt = (-(a as f32) / 0.08).exp() * 0.6 * (1.0 + e.bright);
            v_sum += env * (v * 0.6 + jolt);
        }
        1.4 * (v_sum / 1.4).tanh()
    }

    /// A storm's worth of cracks (some still to arrive, some long faded): the lake's every sample is the
    /// same, bit for bit, from the echoes it can show as from all of them.
    #[test]
    fn the_lake_draws_the_same_from_its_tones() {
        let mut s = Scope::default();
        let mut n = 7u32;
        for step in 0..120 {
            let now = step as f64 * 0.1;
            let pulses: Vec<Pulse> = (0..6)
                .map(|i| {
                    n += 1;
                    Pulse {
                        delay: h(n) as f64 * 3.0,
                        amp: h(n + 101) * (if i % 2 == 0 { 1.0 } else { 0.03 }),
                        tau: 0.05 + h(n + 7) * 0.6,
                        bright: h(n + 13),
                        pan: 0.0,
                    }
                })
                .collect();
            s.hear(now, &pulses);
            let t = now + 0.05;
            let tones = s.tones(t);
            assert!(tones.len() <= s.echoes.len());
            for k in 0..SWEEPS {
                for i in 0..=40 {
                    let back = PERSIST_S * (1.0 - i as f64 / 40.0);
                    let win = 0.05 + 0.2 * (k as f64 / (SWEEPS - 1) as f64);
                    for j in 0..4 {
                        let tau = t - back - k as f64 * 0.04 - win * j as f64 / 3.0;
                        assert_eq!(
                            signal(&tones, tau, k).to_bits(),
                            signal_before(&s, tau, k).to_bits(),
                            "step {step}, sweep {k}, sample {i}"
                        );
                    }
                }
            }
        }
    }
}
