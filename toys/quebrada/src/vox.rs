//! The crowd's voice on the rocks: many throats at once, as a buzz through two vowel formants gliding
//! from one vowel to the next. A rising "o-le" for a dive into white water, an "ah" for clean water, a
//! falling "oof" for the shallows: the beat each entry lands on, heard the moment he goes in.

use toy_kit::voice::Svf;

/// A vowel's first two formants (Hz).
pub type Vowel = (f32, f32);
pub const O: Vowel = (450.0, 800.0);
pub const E: Vowel = (480.0, 1900.0);
pub const A: Vowel = (750.0, 1200.0);
pub const U: Vowel = (330.0, 700.0);
pub const I: Vowel = (300.0, 2300.0);

/// One shout: (start s, pitch from, pitch to (Hz), vowel from, vowel to, length s).
#[derive(Clone, Copy, Default)]
pub struct Shout {
    pub at: f32,
    pub hz: (f32, f32),
    pub from: Vowel,
    pub to: Vowel,
    pub len: f32,
    pub amp: f32,
}

#[derive(Clone, Copy, Default)]
pub struct Vox {
    shouts: [Shout; 3],
    n: usize,
    t: f32,
    /// the throats' phases, each a little out of tune with the others
    ph: [f32; 5],
    f1: Svf,
    f2: Svf,
}

const DETUNE: [f32; 5] = [1.0, 1.013, 0.988, 1.021, 0.979];

impl Vox {
    pub fn say(&mut self, shouts: &[Shout]) {
        self.n = shouts.len().min(3);
        self.shouts[..self.n].copy_from_slice(&shouts[..self.n]);
        self.t = 0.0;
    }

    pub fn tick(&mut self, sr: f32) -> f32 {
        if self.n == 0 {
            return 0.0;
        }
        self.t += 1.0 / sr;
        let mut live = None;
        for s in &self.shouts[..self.n] {
            if self.t >= s.at && self.t < s.at + s.len {
                live = Some(*s);
            }
        }
        let last = self.shouts[self.n - 1];
        if self.t > last.at + last.len + 0.3 {
            self.n = 0;
        }
        let Some(s) = live else {
            return 0.0;
        };
        let u = ((self.t - s.at) / s.len).clamp(0.0, 1.0);
        let hz = s.hz.0 + (s.hz.1 - s.hz.0) * u;
        let mut buzz = 0.0;
        for (p, d) in self.ph.iter_mut().zip(DETUNE) {
            *p = (*p + hz * d / sr).fract();
            // a sawtooth: the throat's pulse
            buzz += *p * 2.0 - 1.0;
        }
        let v = (
            s.from.0 + (s.to.0 - s.from.0) * u,
            s.from.1 + (s.to.1 - s.from.1) * u,
        );
        let a = self.f1.tick(buzz, v.0, 4.0, sr).band + 0.6 * self.f2.tick(buzz, v.1, 6.0, sr).band;
        // swells in and dies away, as a crowd's shout does
        let env = (u * 8.0).min(1.0) * (1.0 - u).powf(0.7);
        a * env * s.amp
    }
}

/// "O-le", rising, for a dive into white water.
pub const OLE: [Shout; 2] = [
    Shout {
        at: 0.0,
        hz: (190.0, 210.0),
        from: O,
        to: O,
        len: 0.32,
        amp: 0.14,
    },
    Shout {
        at: 0.3,
        hz: (240.0, 265.0),
        from: E,
        to: E,
        len: 0.75,
        amp: 0.16,
    },
];
/// "Ah", for clean water.
pub const AH: [Shout; 1] = [Shout {
    at: 0.0,
    hz: (200.0, 215.0),
    from: A,
    to: A,
    len: 0.6,
    amp: 0.1,
}];
/// "Ay!" and a long falling "aaaw" for the shallows: the crowd's wince, then its groan.
pub const OOF: [Shout; 2] = [
    Shout {
        at: 0.02,
        hz: (330.0, 300.0),
        from: A,
        to: I,
        len: 0.24,
        amp: 0.3,
    },
    Shout {
        at: 0.3,
        hz: (240.0, 130.0),
        from: A,
        to: U,
        len: 1.2,
        amp: 0.36,
    },
];
