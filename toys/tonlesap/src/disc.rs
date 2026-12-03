//! Everything heard as off a 78 rpm shellac disc of 1931, the year Khmer musicians were recorded in Paris
//! for the Musée de la parole et du geste with Pathé: one channel; an electrical recording's band, its
//! lows rolled off by the cutter and its highs gone by about five kilohertz; the turntable's wow once a turn
//! (78 turns a minute); the shellac's hiss and crackle, and a scratch that ticks once a turn. Our reading
//! of what such a disc sounds like, not a measured one (SOURCES.md).

use toy_kit::voice::{rest, settled, soft, Noise, OnePole, Svf};

/// Turns a second at 78 rpm.
const TURN: f32 = 78.0 / 60.0;
/// The wow's delay line (samples; long enough for 48 kHz and a little more).
const LINE: usize = 1024;

pub struct Disc {
    hp: Svf,
    lp1: Svf,
    lp2: Svf,
    horn: Svf,
    hiss: OnePole,
    crackle: Svf,
    noise: Noise,
    line: [f32; LINE],
    at: usize,
    turn: f32,
    pop: f32,
}

impl Disc {
    pub fn new() -> Disc {
        Disc {
            hp: Svf::default(),
            lp1: Svf::default(),
            lp2: Svf::default(),
            horn: Svf::default(),
            hiss: OnePole::default(),
            crackle: Svf::default(),
            noise: Noise::new(0x78_1931),
            line: [0.0; LINE],
            at: 0,
            turn: 0.0,
            pop: 0.0,
        }
    }

    /// One sample of what was played (`x`) as the disc gives it back.
    pub fn tick(&mut self, x: f32, sr: f32) -> f32 {
        // the band an electrical recording of 1931 held
        let x = self.hp.tick(x, 110.0, 1.2, sr).high;
        let x = self.lp1.tick(x, 4_800.0, 1.3, sr).low;
        let x = self.lp2.tick(x, 5_200.0, 1.3, sr).low;
        // a soft bump where the horn and the pickup ring
        let x = x + 0.35 * self.horn.tick(x, 1_900.0, 0.9, sr).band;
        // wow: the hole a little off centre, the pitch rising and falling once a turn
        self.turn = settled((self.turn + TURN / sr).fract());
        let wobble = 0.5 + 0.5 * toy_kit::voice::sine(self.turn);
        self.line[self.at] = x;
        let delay = 6.0 + 0.00035 * sr * wobble;
        let pos = self.at as f32 + LINE as f32 - delay;
        let i = pos.floor() as usize;
        let f = pos - pos.floor();
        let a = self.line[i % LINE];
        let b = self.line[(i + 1) % LINE];
        self.at = (self.at + 1) % LINE;
        let played = a + (b - a) * f;
        // the surface: hiss, crackle, and the scratch's tick once a turn
        let w = self.noise.white();
        let hiss = self.hiss.low(w, 3_000.0, sr) * 0.012;
        let r = self.noise.uniform();
        if r < 7.0 / sr {
            self.pop = 0.08 + 0.25 * self.noise.uniform() * self.noise.uniform();
        }
        if self.turn < 1.0 / sr * TURN * 2.0 {
            self.pop = self.pop.max(0.05);
        }
        let click = self.crackle.tick(self.pop, 2_400.0, 0.6, sr).band;
        self.pop = rest(self.pop * 0.6);
        soft(1.25 * (played + hiss + click)) * 0.9
    }
}

impl Default for Disc {
    fn default() -> Self {
        Disc::new()
    }
}
