//! The sound. Brakhage's painted films are silent (he said he saw no need for a film to be accompanied by
//! sound), so what is heard is what a painted print makes in the projector, and the crater as that print
//! might carry it (SOURCES.md, "The sound"): the projector's claw pulling down each frame 24 times a
//! second and its shutter; and the paint that runs over the edge where a sound print's optical track would
//! be, read by the sound head, so that every frame's paint is one step of loudness (the level held for a
//! twenty-fourth of a second, then the next frame's). Through it, Ijen: the fire's roar (pink noise, as deep
//! and loud as how much burns), the vents' jets hissing, a vent flaring with a low swell and a pop, the
//! burning sulfur popping, a vent opening with a low thump, set sulfur
//! crackling as it cools (sulfur cracks with the slightest change of heat), a tap breaking it, a flow
//! hissing into the lake, and the wind. All through the optical track's narrow band and grain.

use std::sync::Arc;
use toy_kit::voice::{
    optical::Track, pan, put, soft, Ear, Glide, Noise, OnePole, Pink, Strike, Svf,
};
use toy_kit::Synth;

#[derive(Default)]
pub struct Ears {
    /// how much burns, how hard the vents blow, the wind (0..1 each), young crust (crackles a second)
    pub burn: Ear,
    pub jets: Ear,
    pub wind: Ear,
    pub crackle: Ear,
    /// where the vents are, on average (-1 left .. 1 right)
    pub side: Ear,
    /// events: vents opened, vents flaring by themselves, sulfur broken, sulfur quenched in the lake
    pub opened: Ear,
    pub flared: Ear,
    pub broke: Ear,
    pub quench: Ear,
    /// where the last touch was (-1..1)
    pub at: Ear,
    /// how fast sulfur is setting now (0..1), and how far the wind is from where the finger set it
    pub setting: Ear,
    pub gust: Ear,
}

#[derive(Clone, Default)]
pub struct Sound(pub Arc<Ears>);

impl Sound {
    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Voice {
            ears: self.0.clone(),
            noise: Noise::new(0x1fe5_0b1e),
            pink: Pink::default(),
            pink2: Pink::default(),
            roar_lp: [OnePole::default(); 2],
            wind_lp: OnePole::default(),
            jet: Svf::default(),
            quench_hp: OnePole::default(),
            set_f: Svf::default(),
            gust_f: Svf::default(),
            setting: Glide::default(),
            gust: Glide::default(),
            gusts: 0.0,
            scrape: Strike::default(),
            claw: Svf::default(),
            thump: Strike::default(),
            thump_ph: 0.0,
            flare: Strike::default(),
            flare_lp: OnePole::default(),
            knock: Strike::default(),
            knock_f: Svf::default(),
            clicks: [Click::default(); 6],
            next_click: 0,
            burn: Glide::default(),
            jets: Glide::default(),
            wind: Glide::default(),
            crackle: Glide::default(),
            hiss: Glide::default(),
            quench: 0.0,
            frame: 0.0,
            held: 1.0,
            track: Track::new(7000.0, 0.004),
            breaks: 0,
            touch: 0.0,
        })
    }
}

/// One crackle: a ring of a filter struck by a spike.
#[derive(Clone, Copy, Default)]
struct Click {
    f: Svf,
    hz: f32,
    amp: f32,
    pan: f32,
}

struct Voice {
    ears: Arc<Ears>,
    noise: Noise,
    pink: Pink,
    pink2: Pink,
    roar_lp: [OnePole; 2],
    wind_lp: OnePole,
    jet: Svf,
    quench_hp: OnePole,
    set_f: Svf,
    gust_f: Svf,
    setting: Glide,
    gust: Glide,
    /// the night's own gusts, a slow wander
    gusts: f32,
    /// a break's pieces scraping as they fall
    scrape: Strike,
    claw: Svf,
    thump: Strike,
    thump_ph: f32,
    flare: Strike,
    flare_lp: OnePole,
    knock: Strike,
    knock_f: Svf,
    clicks: [Click; 6],
    next_click: usize,
    burn: Glide,
    jets: Glide,
    wind: Glide,
    crackle: Glide,
    hiss: Glide,
    quench: f32,
    /// where in the frame the projector is (0..1), and the level the sound head read for this frame
    frame: f32,
    held: f32,
    track: Track,
    /// crackles still due from a break
    breaks: u32,
    touch: f32,
}

impl Voice {
    fn click(&mut self, amp: f32, lo: f32, hi: f32, p: f32) {
        let u = self.noise.uniform();
        let c = &mut self.clicks[self.next_click];
        c.hz = lo + (hi - lo) * u;
        c.amp = amp;
        c.pan = p;
        self.next_click = (self.next_click + 1) % self.clicks.len();
    }

    fn events(&mut self) {
        if self.ears.opened.take() > 0.0 {
            // a new vent: the gas pops as it catches, a whoomp of flame and the thump under it
            self.thump.start(0.004, 0.9);
            self.thump_ph = 0.0;
            self.flare.start(0.02, 0.9);
            let at = self.ears.at.get().clamp(-1.0, 1.0);
            self.click(1.0, 180.0, 420.0, at);
            self.click(0.8, 1500.0, 2600.0, at);
        }
        if self.ears.flared.take() > 0.0 {
            // a surge of gas catching: a soft whoomp, and a pop as it takes
            self.flare.start(0.06, 1.1);
            let side = self.ears.side.get().clamp(-1.0, 1.0) * 0.5;
            self.click(0.9, 250.0, 700.0, side);
        }
        let b = self.ears.broke.take();
        if b > 0.0 {
            self.knock.start(0.001, 0.25);
            self.scrape.start(0.01, 0.6);
            self.breaks += 6 * b.min(3.0) as u32;
        }
        self.quench = (self.quench + self.ears.quench.take()).min(3.0);
        self.touch = self.ears.at.get().clamp(-1.0, 1.0);
    }

    fn sample(&mut self, sr: f32) -> (f32, f32) {
        let g = Glide::rate(0.15, sr);
        let burn = self.burn.to(self.ears.burn.get().clamp(0.0, 1.0), g);
        let jets = self.jets.to(self.ears.jets.get().clamp(0.0, 1.5), g);
        let wind = self
            .wind
            .to(self.ears.wind.get().clamp(0.0, 1.0), Glide::rate(0.5, sr));
        let crackle = self.crackle.to(
            self.ears.crackle.get().clamp(0.0, 1.0),
            Glide::rate(0.3, sr),
        );
        // the projector: a frame pulled down 24 times a second; the sound head reads each frame's paint
        self.frame += 24.0 / sr;
        let mut claw_in = 0.0;
        if self.frame >= 1.0 {
            self.frame -= 1.0;
            claw_in = 1.0;
            self.held = 0.72 + 0.56 * self.noise.uniform();
            // a crackle is likelier on a frame where new sulfur sets, or a break's pieces fall
            let p = 0.12 + crackle * 1.2;
            if self.noise.uniform() < p {
                let side = self.noise.white() * 0.7;
                let amp = 0.35 + 0.4 * self.noise.uniform();
                self.click(amp, 1800.0, 6500.0, side);
            }
            // the burning sulfur pops now and then
            if self.noise.uniform() < 0.03 + burn * 0.12 {
                let side = self.noise.white() * 0.8;
                let amp = 0.5 + 0.3 * self.noise.uniform();
                self.click(amp, 300.0, 1200.0, side);
            }
            if self.breaks > 0 {
                self.breaks -= 1;
                let side = self.touch + self.noise.white() * 0.2;
                self.click(0.7, 900.0, 4200.0, side);
            }
        }
        if self.frame > 0.5 && self.frame - 24.0 / sr <= 0.5 {
            claw_in = 0.4;
        }
        let w = self.noise.white();
        let claw = self.claw.tick(claw_in + w * 0.002, 2400.0, 0.25, sr).band * 0.05;
        // the roar: pink noise, its top opening and its level held a frame at a time
        let p = self.pink.tick(w);
        let top = 180.0 + 650.0 * burn + 300.0 * jets;
        let r = self.roar_lp[0].low(p, top, sr);
        let r = self.roar_lp[1].low(r, top * 1.3, sr);
        let roar = r * (0.9 * burn + 0.45 * jets) * self.held * 0.8;
        // a flare: the roar swelling low for a second
        let ef = self.flare.tick(sr);
        let swell = self.flare_lp.low(p, 420.0, sr) * ef * 2.2;
        // the jets' hiss
        let w2 = self.noise.white();
        let hiss = self.jet.tick(w2, 3400.0, 0.9, sr).band * 0.10 * jets * self.held;
        // the wind, low
        let pw = self.pink2.tick(self.noise.white());
        let windy = self.wind_lp.low(pw, 140.0, sr) * 0.9 * wind;
        // gusts: the night's own, and a rush when the finger turns the wind, higher and breathier
        self.gusts = (self.gusts + self.noise.white() * 0.002).clamp(-1.0, 1.0) * (1.0 - 0.05 / sr);
        let gust = self
            .gust
            .to(self.ears.gust.get().clamp(0.0, 1.0), Glide::rate(0.2, sr));
        // a drag sweeps the gust's band up as the wind turns
        let gw = self.gust_f.tick(pw, 300.0 + 1800.0 * gust, 0.6, sr).band;
        let gusty = gw * (0.06 * (0.5 + 0.5 * self.gusts) * (0.3 + wind) + 1.1 * gust);
        // sulfur setting: a fine high hiss as it goes solid; a break's pieces scraping
        let setting = self.setting.to(
            self.ears.setting.get().clamp(0.0, 1.0),
            Glide::rate(0.3, sr),
        );
        let es = self.scrape.tick(sr);
        let sz = self.set_f.tick(w2, 6200.0, 0.8, sr).band * (0.09 * setting + 0.35 * es);
        // a vent opening: a thump falling from 95 to 40 Hz, and a breath of noise in it
        let e = self.thump.tick(sr);
        let hz = 40.0 + 55.0 * (-self.thump.age().min(10.0) * 6.0).exp();
        self.thump_ph = (self.thump_ph + hz / sr).fract();
        let thump = (self.thump_ph * std::f32::consts::TAU).sin() * e * 0.9 + r * e * 1.5;
        // the knock of a break
        let ek = self.knock.tick(sr);
        let knock = self.knock_f.tick(w * ek, 700.0, 0.5, sr).band * 1.4;
        // sulfur hissing into the lake
        self.quench *= 1.0 - 1.2 / sr;
        let q = self.hiss.to(self.quench.min(1.0), Glide::rate(0.05, sr));
        let hp = w2 - self.quench_hp.low(w2, 4500.0, sr);
        let quench = hp * 0.24 * q;
        // the crackles
        let (mut cl, mut cr) = (0.0, 0.0);
        let spike = self.noise.white();
        for c in &mut self.clicks {
            if c.amp < 1e-4 {
                continue;
            }
            let o = c.f.tick(spike * c.amp, c.hz, 0.06, sr).band;
            c.amp *= 1.0 - 900.0 / sr;
            let (l, rr) = pan(c.pan);
            cl += o * l * 0.5;
            cr += o * rr * 0.5;
        }
        let side = self.ears.side.get().clamp(-1.0, 1.0);
        let (jl, jr) = pan(side * 0.6);
        let (tl, tr) = pan(self.touch * 0.7);
        // the fire roars up as the wind feeds it
        let mid = roar * (1.0 + 0.9 * gust) + swell + windy + gusty + sz + claw;
        let l = mid + hiss * jl + (thump + knock) * tl + quench + cl;
        let rr = mid + hiss * jr + (thump + knock) * tr + quench + cr;
        (l, rr)
    }
}

impl Synth for Voice {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let sr = rate as f32;
        let ch = channels.max(1);
        self.events();
        for frame in out.chunks_mut(ch) {
            let (l, r) = self.sample(sr);
            // the optical track: one band and its grain for both sides
            let m = self.track.tick(0.5 * (l + r), sr);
            let side = 0.5 * (l - r);
            put(frame, soft((m + side) * 0.41), soft((m - side) * 0.41));
        }
    }
}
