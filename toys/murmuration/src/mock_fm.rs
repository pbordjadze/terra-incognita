//! Sound mockup "fm" (not for merging): the same simulation voiced the way a Japanese studio of the
//! early 1980s would have had to, on digital FM in the manner of Yamaha's DX7 (1983), the years and
//! country of Kawaguchi's Growth, the toy's picture style. Done with that instrument's own means and
//! limits: sine operators modulating each other's phase, one operator feeding back on itself (at high
//! feedback the DX7's only source of noise), envelopes, no filters at all, one mono output, and a 12-bit
//! floating-point converter. Not a sample of a DX7: its method.

use crate::wind::{get, Ears};
use std::f32::consts::TAU;
use std::sync::Arc;
use toy_kit::Synth;

/// One operator: a sine whose phase is pushed by `pm`; with `fb`, by its own last two outputs.
#[derive(Default, Clone, Copy)]
struct Op {
    ph: f32,
    y: [f32; 2],
}

impl Op {
    fn tick(&mut self, hz: f32, sr: f32, pm: f32, fb: f32) -> f32 {
        self.ph = (self.ph + hz / sr).fract();
        let y = (self.ph * TAU + pm + fb * 0.5 * (self.y[0] + self.y[1])).sin();
        self.y = [y, self.y[0]];
        y
    }
}

/// A struck pair (carrier and modulator) for each wingbeat: a short wooden FM pluck.
#[derive(Default, Clone, Copy)]
struct Pluck {
    c: Op,
    m: Op,
    t: f32,
    on: bool,
    hz: f32,
}

pub(crate) struct Fm {
    ears: Arc<Ears>,
    pad: [Op; 4],
    breath: [Op; 2],
    lv: [f32; 3],
    phase: f32,
    plucks: [Pluck; 4],
    next: usize,
    beats: u32,
}

impl Fm {
    pub(crate) fn new(ears: Arc<Ears>) -> Fm {
        Fm {
            ears,
            pad: [Op::default(); 4],
            breath: [Op::default(); 2],
            lv: [0.0; 3],
            phase: 0.0,
            plucks: [Pluck::default(); 4],
            next: 0,
            beats: 0,
        }
    }
}

/// The DX7's converter: 12 bits of value under a 3-bit gain, so quiet passages stay clean and loud ones
/// carry the grain.
fn dac(x: f32) -> f32 {
    let m = x.abs().max(1e-9);
    let e = (-m.log2()).floor().clamp(0.0, 7.0);
    let step = 2.0f32.powf(-e) / 2048.0;
    (x / step).round() * step
}

impl Synth for Fm {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let sr = rate as f32;
        let target = [
            get(&self.ears.murmur),
            get(&self.ears.pass).min(1.5),
            get(&self.ears.wings),
        ];
        let beat = get(&self.ears.rate).max(1.0);
        // A and E, a low open fifth, and a modulator at 3.5 times: inharmonic, a shimmer not a chord.
        let roots = [110.0f32, 164.81];
        for frame in out.chunks_mut(channels) {
            for k in 0..3 {
                self.lv[k] += (target[k] - self.lv[k]) * 0.0004;
            }
            let [murmur, pass, wings] = self.lv;
            // The whole flock: two carrier/modulator pairs, the index rising with the murmur (more
            // birds, brighter and rougher), detuned a little against each other (the DX7's detune).
            let mut pad = 0.0;
            for (i, root) in roots.iter().enumerate() {
                let (m, c) = (2 * i, 2 * i + 1);
                let hz = root * (1.0 + 0.0021 * i as f32);
                let mo = self.pad[m].tick(hz * 3.5, sr, 0.0, 0.3);
                pad += self.pad[c].tick(hz, sr, mo * (0.6 + 3.2 * murmur), 0.0);
            }
            pad *= 0.10 * murmur;
            // The rush of the near birds: an operator fed back hard on itself is noise; it modulates a
            // high carrier, more so the more birds go by.
            let n = self.breath[0].tick(523.25, sr, 0.0, 1.6 + 0.5 * pass);
            let rush = self.breath[1].tick(1046.5, sr, n * (2.0 + 4.0 * pass), 0.0) * 0.07 * pass;
            // Your bird: a pluck at each stroke, carrier 1 : modulator 1.41 (wood), its index falling fast.
            let before = self.phase;
            self.phase = (self.phase + beat / sr) % 1.0;
            if self.phase < before && wings > 0.05 {
                let p = &mut self.plucks[self.next];
                self.beats += 1;
                *p = Pluck {
                    on: true,
                    hz: [659.25, 587.33, 659.25, 783.99][self.beats as usize % 4],
                    ..Pluck::default()
                };
                self.next = (self.next + 1) % self.plucks.len();
            }
            let mut wing = 0.0;
            for p in self.plucks.iter_mut().filter(|p| p.on) {
                let env = (-p.t * 28.0).exp();
                let ix = 3.0 * (-p.t * 60.0).exp();
                let mo = p.m.tick(p.hz * 1.41, sr, 0.0, 0.0);
                wing += p.c.tick(p.hz, sr, mo * ix, 0.0) * env;
                p.t += 1.0 / sr;
                p.on = p.t < 0.4;
            }
            wing *= 0.12 * wings;
            let s = dac((pad + rush + wing).clamp(-1.0, 1.0));
            for c in frame.iter_mut() {
                *c = s;
            }
        }
    }
}
