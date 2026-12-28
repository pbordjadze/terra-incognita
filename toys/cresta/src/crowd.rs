//! The watchers' sound, for the sound illustration: the murmur of a crowd by the run (pink noise through a
//! voice's band, wavering as people talk), a call going up from many throats when a rider comes into
//! Shuttlecock too fast (a few voices on an "oh", rising), and clapping when a faller stands and waves or a
//! rider crosses the finish (claps, each a burst of noise struck by the palms, many at once).

use toy_kit::voice::{rest, Noise, Pink, Svf};

/// The voices calling out (Hz apart, a little each).
const VOICES: usize = 5;
const DETUNE: [f32; VOICES] = [1.0, 1.07, 0.94, 1.13, 1.21];

pub struct Crowd {
    pink: Pink,
    talk: Svf,
    sway: [f32; 2],
    ph: [f32; VOICES],
    vib: f32,
    f1: Svf,
    f2: Svf,
    clap: [f32; 2],
    clap_f: [Svf; 2],
}

impl Crowd {
    pub fn new() -> Crowd {
        Crowd {
            pink: Pink::default(),
            talk: Svf::default(),
            sway: [0.0; 2],
            ph: [0.0, 0.31, 0.57, 0.12, 0.83],
            vib: 0.0,
            f1: Svf::default(),
            f2: Svf::default(),
            clap: [0.0; 2],
            clap_f: [Svf::default(), Svf::default()],
        }
    }

    /// One sample: `near` (0..1, how close a crowd is), `warn` (calling out), `cheer` (clapping).
    pub fn tick(&mut self, n: &mut Noise, near: f32, warn: f32, cheer: f32, sr: f32) -> (f32, f32) {
        if near <= 1e-4 && warn <= 1e-4 && cheer <= 1e-4 {
            return (0.0, 0.0);
        }
        // the murmur, swaying as voices come and go
        let w = n.white();
        for s in self.sway.iter_mut() {
            *s = rest(*s + (n.uniform() - 0.5) * 0.004 - *s * 0.0004);
        }
        let p = self.pink.tick(w);
        let sway = 0.6 + self.sway[0].clamp(-0.4, 0.4);
        let talk = self
            .talk
            .tick(p, 520.0 + 140.0 * self.sway[1], 1.3, sr)
            .band
            * near
            * sway
            * 0.5;
        // the call: voices on an "oh", rising as it holds
        let mut call = 0.0;
        let up = warn.max(cheer * 0.5);
        if up > 1e-3 {
            self.vib = (self.vib + 5.3 / sr).fract();
            let base = 170.0 + 70.0 * warn + 90.0 * cheer;
            let vib = 1.0 + 0.012 * (self.vib * std::f32::consts::TAU).sin();
            for (i, ph) in self.ph.iter_mut().enumerate() {
                *ph = (*ph + base * DETUNE[i] * vib / sr).fract();
                // a voice: its buzz, rich in harmonics
                call += (*ph * 2.0 - 1.0) * 0.2;
            }
            let o1 = self.f1.tick(call, 480.0, 2.2, sr).band;
            let o2 = self.f2.tick(call, 830.0, 3.0, sr).band;
            call = (o1 + o2 * 0.6) * up * 0.55;
        }
        // the claps, left and right
        let mut claps = [0.0; 2];
        for (c, out) in claps.iter_mut().enumerate() {
            if n.uniform() < cheer * 0.0018 {
                self.clap[c] = 1.0;
            }
            self.clap[c] = rest(self.clap[c] * (1.0 - 160.0 / sr));
            let x = n.white() * self.clap[c];
            *out = self.clap_f[c]
                .tick(x, 1350.0 + 300.0 * c as f32, 0.9, sr)
                .band
                * 1.4;
        }
        (talk + call + claps[0], talk + call + claps[1])
    }
}

impl Default for Crowd {
    fn default() -> Self {
        Crowd::new()
    }
}
