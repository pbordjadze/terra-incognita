//! The sea on the beach: waves that break offshore, run in as a white bore and rush up the sand as swash,
//! then drain back; the tide that sets how far they reach. Grunion spawn just after the high tide of the
//! nights after a full or new moon, so every later wave of the night falls a little shorter than the
//! eggs; ten days on, the next run of big tides reaches them again and they hatch (California Department of
//! Fish and Wildlife; SOURCES.md). Here a night's tide falls over about two minutes, and then the next
//! spring tide comes in a few seconds, high enough to wash out what was laid.

/// Samples of the swash across the shore (metres `-SPAN..SPAN`).
pub const N: usize = 48;
pub const SPAN: f32 = 3.2;

/// A night's falling tide and the next spring tide's rise, seconds.
pub const NIGHT_S: f32 = 150.0;
const RISE_S: f32 = 22.0;
/// How far up the beach the night's waves reach, metres up from the still-water line: at the high tide
/// and when the tide has fallen.
pub const REACH_HIGH: f32 = 5.3;
pub const REACH_LOW: f32 = 4.3;
/// The next spring tide reaches this much higher than the last night's high water.
const SPRING_OVER: f32 = 0.4;
/// The bore runs in from the break this far out, metres beyond the still-water line, at this speed (m/s).
const BREAK_OUT: f32 = 22.0;
const BORE_SPEED: f32 = 5.5;

/// One wave: offshore as a breaking line until it reaches the beach, then the swash.
#[derive(Clone, Debug)]
pub struct Wave {
    /// seconds since it broke (offshore) or, once ashore, since its swash began
    pub t: f32,
    pub ashore: bool,
    /// how far up its swash will reach at its middle, metres
    pub reach: f32,
    /// the lobes of its front along the shore
    lobes: [f32; 4],
    /// the fish it carries ashore, landed when its swash tops out
    pub fish: usize,
    pub landed: bool,
    /// whether a finger sent it (its swash rushes at once)
    pub sent: bool,
}

impl Wave {
    fn up_time(&self) -> f32 {
        1.4 + 0.22 * self.reach
    }
    fn down_time(&self) -> f32 {
        self.up_time() * 1.6
    }
    /// Its reach at `x` along the shore.
    pub fn reach_at(&self, x: f32) -> f32 {
        let l = &self.lobes;
        self.reach * (1.0 + 0.035 * (x * l[0] + l[1]).sin() + 0.02 * (x * l[2] + l[3]).sin())
    }
    /// The swash's edge at `x`, metres up the beach, and whether it is still rushing up.
    pub fn edge(&self, x: f32) -> (f32, bool) {
        if !self.ashore {
            return (0.0, false);
        }
        let (tu, td) = (self.up_time(), self.down_time());
        let r = self.reach_at(x);
        if self.t < tu {
            let u = 1.0 - self.t / tu;
            (r * (1.0 - u * u), true)
        } else {
            let u = ((self.t - tu) / td).min(1.0);
            (r * (1.0 - u * u), false)
        }
    }
    /// Seconds from the swash's top to its end.
    pub fn done(&self) -> bool {
        self.ashore && self.t > self.up_time() + self.down_time()
    }
    /// Its distance out beyond the still-water line while offshore, metres.
    pub fn out(&self) -> f32 {
        if self.ashore {
            0.0
        } else {
            (BREAK_OUT - self.t * BORE_SPEED).max(0.0)
        }
    }
    pub fn topped(&self) -> bool {
        self.ashore && self.t >= self.up_time()
    }
}

/// The rules the switches turn (lib.rs).
pub const RULES: [&str; 3] = ["Spawn after high tide", "Males curl round her", "Full moon"];

pub struct Beach {
    pub waves: Vec<Wave>,
    /// the tide's clock, seconds into the night
    pub tide_t: f32,
    /// what each sample of the shore holds now: the swash's edge, its foam, how wet the sand is (the
    /// highest recent reach), and the thin sheet of water (a rushing swash is deep)
    pub edge: [f32; N],
    pub foam: [f32; N],
    pub wet: [f32; N],
    pub sheet: [f32; N],
    /// the next wave of its own, seconds
    next: f32,
    seed: u32,
    /// the rules: spawning after the high tide; males curling round her; the full moon
    pub on: [bool; 3],
    /// a wave broke on the sand this step (its strength), and swash rushing up (its loudness)
    pub broke: Vec<(f32, f32)>,
}

impl Beach {
    pub fn new(seed: u32) -> Beach {
        Beach {
            waves: Vec::with_capacity(8),
            tide_t: 6.0,
            edge: [0.0; N],
            foam: [0.0; N],
            wet: [0.0; N],
            sheet: [0.0; N],
            next: 0.5,
            seed: seed.max(1),
            on: [true; 3],
            broke: Vec::with_capacity(4),
        }
    }

    pub fn rand(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        self.seed as f32 / u32::MAX as f32
    }

    /// x along the shore of sample `i`.
    pub fn x_of(i: usize) -> f32 {
        -SPAN + 2.0 * SPAN * i as f32 / (N - 1) as f32
    }

    /// The sample at `x` (clamped), and the fraction to the next.
    fn at(x: f32) -> (usize, f32) {
        let u = ((x + SPAN) / (2.0 * SPAN) * (N - 1) as f32).clamp(0.0, (N - 1) as f32 - 1e-3);
        (u as usize, u.fract())
    }

    fn sample(a: &[f32; N], x: f32) -> f32 {
        let (i, f) = Beach::at(x);
        a[i] * (1.0 - f) + a[(i + 1).min(N - 1)] * f
    }

    /// The water's edge at `x` now, metres up.
    pub fn edge_at(&self, x: f32) -> f32 {
        Beach::sample(&self.edge, x)
    }

    /// How far the night's waves reach now. After the high tide (the rule) it falls through the night; the
    /// next spring tide then rises over it. With the rule off, the fish spawn on a rising tide: every wave
    /// reaches a little higher than the last.
    pub fn tide_reach(&self) -> f32 {
        if !self.on[0] {
            let u = (self.tide_t / 40.0).fract();
            return REACH_LOW + 0.6 + (REACH_HIGH + SPRING_OVER - REACH_LOW - 0.6) * u;
        }
        let fall = NIGHT_S - RISE_S;
        let t = self.tide_t.rem_euclid(NIGHT_S);
        if t < fall {
            let u = t / fall;
            REACH_HIGH - (REACH_HIGH - REACH_LOW) * u.powf(0.8)
        } else {
            let u = (t - fall) / RISE_S;
            let s = u * u * (3.0 - 2.0 * u);
            REACH_LOW + (REACH_HIGH + SPRING_OVER - REACH_LOW) * s
        }
    }

    /// Whether the tide is the next spring tide's rise now (the eggs' hatching tide).
    pub fn spring_rising(&self) -> bool {
        self.on[0] && self.tide_t.rem_euclid(NIGHT_S) >= NIGHT_S - RISE_S
    }

    fn new_wave(&mut self, reach: f32, sent: bool) -> Wave {
        let lobes = [
            0.5 + 0.7 * self.rand(),
            std::f32::consts::TAU * self.rand(),
            1.4 + 1.0 * self.rand(),
            std::f32::consts::TAU * self.rand(),
        ];
        let fish = (8.0 + 10.0 * self.rand()) as usize;
        Wave {
            t: 0.0,
            ashore: sent,
            reach,
            lobes,
            fish,
            landed: false,
            sent,
        }
    }

    /// A finger sends a wave now, its swash rushing up as far as `up` (but no further than the tide lets
    /// the biggest of its waves go).
    pub fn send(&mut self, up: f32) {
        let cap = self.tide_reach() * 1.08;
        let reach = up.clamp(2.0, cap.max(2.0));
        let w = self.new_wave(reach, true);
        self.broke.push((0.9, 0.0));
        if self.waves.len() >= 6 {
            self.waves.remove(0);
        }
        self.waves.push(w);
    }

    pub fn step(&mut self, dt: f32) {
        // the night's tide (150 s) and the rise with the rule off (40 s) both come round every 600 s: kept
        // within it, the clock keeps a float's precision however long the beach is left running
        self.tide_t = (self.tide_t + dt).rem_euclid(NIGHT_S * 4.0);
        self.broke.clear();
        self.next -= dt;
        if self.next <= 0.0 {
            // a set every so often: two or three close together
            self.next = if self.rand() < 0.3 {
                2.5 + 1.5 * self.rand()
            } else {
                5.5 + 5.0 * self.rand()
            };
            let reach = self.tide_reach() * (0.78 + 0.26 * self.rand());
            let w = self.new_wave(reach, false);
            if self.waves.len() < 6 {
                self.waves.push(w);
            }
        }
        for w in &mut self.waves {
            w.t += dt;
            if !w.ashore && w.out() <= 0.0 {
                w.ashore = true;
                w.t = 0.0;
                self.broke.push((w.reach / REACH_HIGH, 0.0));
            }
        }
        self.waves.retain(|w| !w.done());
        self.shore(dt);
    }

    /// The swash's edge, foam, sheet and the sand's wetness at each sample.
    fn shore(&mut self, dt: f32) {
        for i in 0..N {
            let x = Beach::x_of(i);
            let (mut edge, mut foam, mut sheet) = (0.0f32, 0.0f32, 0.0f32);
            for w in &self.waves {
                let (e, rising) = w.edge(x);
                if e > edge {
                    edge = e;
                    let tu = w.up_time();
                    foam = if rising {
                        1.0
                    } else {
                        (1.0 - (w.t - tu) / (0.7 * tu)).max(0.0)
                    };
                    sheet = if rising { 1.0 } else { 0.5 };
                }
            }
            self.edge[i] = edge;
            self.foam[i] = foam;
            self.sheet[i] = sheet;
            // the sand a wave wet stays dark and glossy a while, drying from the top down
            self.wet[i] = (self.wet[i] - dt * 0.018).max(edge);
        }
    }

    /// Lines of foam still offshore: (metres out, strength) for each wave not yet ashore, nearest first.
    pub fn bores(&self) -> Vec<[f32; 2]> {
        let mut b: Vec<[f32; 2]> = self
            .waves
            .iter()
            .filter(|w| !w.ashore)
            .map(|w| [w.out(), (w.reach / REACH_HIGH).min(1.2)])
            .collect();
        b.sort_by(|a, c| a[0].total_cmp(&c[0]));
        b.truncate(3);
        b
    }

    /// Whether water covers the beach at (`x`, `up`) now.
    pub fn covered(&self, x: f32, up: f32) -> bool {
        self.edge_at(x) > up
    }

    /// The swash's speed up the beach at `x` (m/s, + up) from the wave covering it.
    pub fn flow(&self, x: f32, up: f32) -> f32 {
        let mut best = (0.0f32, 0.0f32);
        for w in &self.waves {
            let (e, _) = w.edge(x);
            if e > up && e > best.0 {
                let tu = w.up_time();
                let r = w.reach_at(x);
                let v = if w.t < tu {
                    2.0 * r * (1.0 - w.t / tu) / tu
                } else {
                    -2.0 * r * ((w.t - tu) / w.down_time()).min(1.0) / w.down_time()
                };
                best = (e, v);
            }
        }
        best.1
    }

    /// The tide's clock and the rules, as saved.
    pub fn save(&self) -> String {
        format!("{:.2}", self.tide_t)
    }

    pub fn restore(&mut self, s: &str) {
        if let Ok(t) = s.trim().parse::<f32>() {
            if t.is_finite() {
                self.tide_t = t.rem_euclid(NIGHT_S);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tide_falls_through_the_night_then_the_spring_tide_reaches_past_it() {
        let mut b = Beach::new(7);
        b.tide_t = 0.0;
        let high = b.tide_reach();
        b.tide_t = NIGHT_S - RISE_S - 1.0;
        let low = b.tide_reach();
        b.tide_t = NIGHT_S - 0.01;
        let spring = b.tide_reach();
        assert!(high > low + 0.8 && spring > high, "{high} {low} {spring}");
    }

    #[test]
    fn the_tide_still_moves_after_a_long_night() {
        let mut b = Beach::new(5);
        b.tide_t = 3.0e7;
        for _ in 0..60 {
            b.step(1.0 / 60.0);
        }
        // (the first step's sixtieth is lost to the big clock's rounding; the rest count)
        assert!(b.tide_t > 0.95 && b.tide_t <= 1.0, "{}", b.tide_t);
    }

    #[test]
    fn a_wave_rushes_up_then_drains() {
        let mut b = Beach::new(3);
        b.waves.clear();
        b.next = 100.0;
        b.send(4.0);
        let mut top = 0.0f32;
        for _ in 0..600 {
            b.step(1.0 / 60.0);
            top = top.max(b.edge_at(0.0));
        }
        assert!(top > 3.0 && top < 5.0, "top {top}");
        assert!(b.waves.is_empty());
    }
}
