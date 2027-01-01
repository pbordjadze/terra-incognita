//! The kora of the film's score: the jalis' instrument, some 21 strings plucked with the fingers over a
//! gourd cut in half and covered with cow skin. Each string here is a plucked string as a delay line
//! (Karplus and Strong's way): a burst of noise, rounded by the fingertip, ringing round a loop that loses
//! a little of its top each time, with the skin's soft body resonance under it. The buffers are made once
//! (`Kora::new`, in `prepare`) and never again on the audio thread.

use toy_kit::voice::{pan, Noise, Svf};

/// The strings ringing at once.
const STRINGS: usize = 8;
/// The lowest note a string can take (Hz): its loop's longest.
const LOWEST: f32 = 70.0;

#[derive(Clone, Default)]
struct String1 {
    buf: Vec<f32>,
    len: usize,
    at: usize,
    last: f32,
    gain: f32,
    pan: f32,
    wait: f32,
    /// what is left of the pluck to put in once its wait is over
    pluck: usize,
}

pub struct Kora {
    strings: Vec<String1>,
    next: usize,
    body: [Svf; 2],
    sr: f32,
}

impl Kora {
    pub fn new(sr: f32) -> Kora {
        let most = (sr / LOWEST) as usize + 2;
        Kora {
            strings: (0..STRINGS)
                .map(|_| String1 {
                    buf: vec![0.0; most],
                    ..String1::default()
                })
                .collect(),
            next: 0,
            body: [Svf::default(), Svf::default()],
            sr,
        }
    }

    /// Plucks a string at `hz` after `delay` seconds, `gain` 0..1, from `side` (-1 left .. 1 right).
    pub fn pluck(&mut self, hz: f32, delay: f32, gain: f32, side: f32) {
        let i = self.next % STRINGS;
        self.next += 1;
        let s = &mut self.strings[i];
        let len = ((self.sr / hz.max(LOWEST)) as usize).clamp(2, s.buf.len());
        s.len = len;
        s.at = 0;
        s.last = 0.0;
        s.gain = gain;
        s.pan = side;
        s.wait = delay.max(0.0);
        s.pluck = len;
        for v in &mut s.buf[..len] {
            *v = 0.0;
        }
    }

    pub fn tick(&mut self, noise: &mut Noise) -> (f32, f32) {
        let mut l = 0.0;
        let mut r = 0.0;
        let dt = 1.0 / self.sr;
        for s in &mut self.strings {
            if s.len == 0 {
                continue;
            }
            if s.wait > 0.0 {
                s.wait -= dt;
                continue;
            }
            let i = s.at;
            if s.pluck > 0 {
                // the fingertip's burst, rounded
                let n = noise.white();
                s.buf[i] = 0.5 * (n + s.last);
                s.pluck -= 1;
            }
            let j = (i + 1) % s.len;
            let y = s.buf[i];
            // the loop's loss: the two neighbours averaged, a little less each time round
            s.buf[i] = 0.4985 * (s.buf[i] + s.buf[j]);
            s.last = y;
            s.at = j;
            let (a, b) = pan(s.pan);
            l += y * s.gain * a;
            r += y * s.gain * b;
        }
        // the calabash's body: a low, soft resonance under the strings
        let bl = self.body[0].tick(l, 210.0, 0.6, self.sr).band;
        let br = self.body[1].tick(r, 210.0, 0.6, self.sr).band;
        (l + bl * 0.35, r + br * 0.35)
    }
}

/// The kora's notes for the toy (Hz): a pentatonic over F, as the song's answer is.
pub const NOTES: [f32; 10] = [
    174.6, 196.0, 220.0, 261.6, 293.7, 349.2, 392.0, 440.0, 523.3, 587.3,
];
