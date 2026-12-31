//! Jellyfish Lake (a working title): Ongeim'l Tketau on Eil Malk, Palau, under water, from the side.
//! Millions of golden jellyfish carry algae that need the sun, and swim after it across the lake each
//! day, east in the morning and back west in the afternoon, stopping where the trees on the bank throw
//! their shade, because the anemones that eat them live there (`lake.rs`). A finger moves the sun.
//!
//! Drawn on Eadweard Muybridge's zoopraxiscope (San Francisco, 1880): every medusa is a figure on a
//! painted glass disc, one of a ring of drawings of a bell's beat, traced elongated from "photographs"
//! and coloured by hand (`disc.rs`), flashed one drawing at a time through a counter-rotating slotted
//! shutter under a limelight, over lantern slides of the lake (`slides.rs`, `lantern.rs`). The sound is a
//! disc music box of the same years plucked by the swarm (`sound.rs`).

pub mod disc;
pub mod lake;
pub mod lantern;
pub mod mips;
pub mod slides;
pub mod sound;
pub mod trace;

#[cfg(all(test, not(target_arch = "wasm32")))]
mod finger_tests;

use lake::{Events, Lake, State, CHEMOCLINE, RULES, SURFACE};
use lantern::{picture, Figure, Lantern, Uniform};
use sound::{chord_tooth, Note, Sound, TEETH};
use toy_kit::later::Later;
use toy_kit::switches::Switch;
use toy_kit::{info, Ctx, Phase, PointerEvent, Synth, Toy};

/// Where it is: Jellyfish Lake on Eil Malk, Palau (lon, lat).
pub const PLACE: (f64, f64) = (134.376, 7.161);

/// A day on the lake lasts this long on the glass (seconds; its night a quarter of it).
const DAY_S: f32 = 110.0;
/// The crank: flashes a second (twelve drawings a turn, about a turn a second).
const CRANK: f64 = 12.5;
/// The opening: twenty to nine in the morning, the swarm on its way east.
const OPENING: f32 = 0.22;
/// The steps the swarm swims before the opening, and how many in one warm slice (all 90 in one were 5 ms).
const AHEAD: u64 = 90;
const AHEAD_SLICE: u64 = 15;
/// A slide's rows painted in one warm slice (sixteen were up to 5.6 ms of the water's).
const SLIDE_ROWS: usize = 4;

pub struct JellyfishLake {
    lake: Lake,
    /// Its pipeline compiled off the frame (most of an 88 ms opening here): `warm` waits for it.
    lantern: Later<Lantern>,
    sound: Sound,
    disc: Option<disc::Painting>,
    /// The painted disc on its way to the GPU, a mip band a slice.
    disc_up: Option<mips::Mipping>,
    water: Option<slides::WaterPainting>,
    rays: Option<slides::RaysPainting>,
    /// A slide painted, on its way to the GPU the same way, and which one.
    slide_up: Option<(mips::Mipping, Slide)>,
    /// Of the swarm's `AHEAD` steps before the opening, how many are swum.
    ahead: u64,
    /// the shutter's flashes so far, and how far into the next
    flash: u64,
    flash_part: f64,
    figures: Vec<Figure>,
    finger: Option<(u64, f32)>,
    /// the day the finger has set, which the sun eases to
    sun_to: Option<f32>,
    last_run: f32,
    /// notes owed to the music box (it plays a few a second)
    notes_due: std::cell::Cell<f32>,
    t: f64,
    size_pt: [f32; 2],
    ppp: f32,
    reduce_motion: bool,
}

impl JellyfishLake {
    /// The time of day the sun stands over `x` points across: right is east, morning.
    fn day_at(&self, x: f32) -> f32 {
        let u = ((x / self.size_pt[0] - 0.5) / 0.45).clamp(-1.0, 1.0);
        (u.acos() / std::f32::consts::PI).clamp(0.03, 0.97)
    }

    /// Where the sun stands over the surface (points across) at the time of day.
    fn sun_x(&self) -> f32 {
        let d = self.lake.day.rem_euclid(1.0 + lake::NIGHT).min(1.0);
        self.size_pt[0] * (0.5 + 0.45 * (std::f32::consts::PI * d).cos())
    }

    fn pan(&self, xfrac: f32) -> f32 {
        (xfrac * 2.0 - 1.0).clamp(-1.0, 1.0) * 0.85
    }

    /// A run of teeth up or down the comb, at once: the sun moved.
    fn run(&mut self, up: bool, n: usize, at: f32) {
        let bar = self.bar();
        let start = if up { 8.0 } else { 22.0 };
        let notes: Vec<Note> = (0..n)
            .map(|i| {
                let want = start + if up { 1.0 } else { -1.0 } * 2.2 * i as f32;
                Note::Pluck(
                    chord_tooth(want.clamp(0.0, TEETH as f32 - 1.0), bar),
                    0.22 - 0.012 * i as f32,
                    self.pan(at),
                    0.045 * i as f32,
                )
            })
            .collect();
        self.sound.send(&notes);
    }

    fn bar(&self) -> usize {
        (self.t / 2.4) as usize
    }

    /// The sound of a flash: the shutter's tick, the strokes beginning near the glass as plucked teeth,
    /// the caught as hushed ones, the turned as high ones.
    fn sound_of(&self, ev: &mut Events, beat: bool) {
        let mut notes = Vec::with_capacity(8);
        if beat {
            notes.push(Note::Tick);
        }
        ev.strokes.sort_by(|a, b| b[3].total_cmp(&a[3]));
        let bar = self.bar();
        // a music box plays a few notes a second, more as more bells beat near the glass
        let near: f32 = ev.strokes.iter().map(|s| s[3]).sum();
        let mut due = self.notes_due.get() + near * 0.04;
        for s in ev.strokes.iter() {
            if due < 1.0 {
                break;
            }
            due -= 1.0;
            let height = 1.0 - ((s[1] - SURFACE) / (CHEMOCLINE - SURFACE)).clamp(0.0, 1.0);
            // big bells low on the comb, small ones high
            let shift = [-5.0, 2.0, 0.0, 7.0][s[2] as usize % 4];
            let want = (8.0 + height * 16.0 + shift).clamp(0.0, TEETH as f32 - 1.0);
            let amp = 0.08 + 0.22 * s[3] * self.lake.daylight().max(0.35);
            notes.push(Note::Pluck(
                chord_tooth(want, bar),
                amp,
                self.pan(s[0]),
                0.0,
            ));
        }
        self.notes_due.set(due.min(1.2));
        for &x in ev.caught.iter().take(2) {
            notes.push(Note::Hush(chord_tooth(4.0, bar), self.pan(x)));
        }
        for &x in ev.turned.iter().take(1) {
            notes.push(Note::Pluck(chord_tooth(25.0, bar), 0.07, self.pan(x), 0.02));
        }
        if !notes.is_empty() {
            self.sound.send(&notes);
        }
    }

    /// The figures in the gate this flash: every medusa as its ring's drawing for this flash.
    fn gate(&mut self) {
        self.figures.clear();
        let ppp = self.ppp;
        for m in &self.lake.jellies {
            let mut scale = m.size / m.z * ppp;
            if let State::Caught(t0) = m.state {
                scale *= (1.0 - (self.lake.t - t0) / 4.0).clamp(0.0, 1.0);
            }
            if scale < 0.3 {
                continue;
            }
            let slot = (self.flash as usize + m.offset) % disc::SLOTS;
            let haze = ((m.z - 1.0) / 3.0 * 0.78).clamp(0.0, 0.8);
            self.figures.push(Figure {
                at: [m.at[0] * ppp, m.at[1] * ppp],
                scale_lean: [scale, m.lean],
                ring_slot_haze: [m.ring as f32, slot as f32, haze],
            });
        }
        // nearest first: the depth test keeps each texel the nearest figure's paint
        self.figures
            .sort_by(|a, b| a.ring_slot_haze[2].total_cmp(&b.ring_slot_haze[2]));
    }
}

/// Which slide a `Mipping` is carrying up.
enum Slide {
    Rays,
    Water,
}

/// A painted slide's glass, read out, on its way up a mip band a slice (the kit's `from_pixels` boxes its
/// mips down the same way, so the picture is the same).
fn slide_up(gpu: &toy_kit::Gpu, label: &str, g: &trace::Glass, rgba: Vec<u8>) -> mips::Mipping {
    mips::Mipping::new(gpu, label, g.w, g.h, rgba)
}

/// The lantern, made by now (`warm` waits for it; anything before warm is done waits here).
fn made(lantern: &mut Later<Lantern>) -> &mut Lantern {
    lantern.wait();
    lantern.get_mut().expect("the lantern, made by wait")
}

impl Toy for JellyfishLake {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let size = ctx.points();
        let size_pt = [size[0] as f32, size[1] as f32];
        let mut lake = Lake::new(size_pt[0], size_pt[1], 0x0005_EA5E);
        lake.day = OPENING;
        Ok(JellyfishLake {
            lake,
            lantern: {
                let gpu = ctx.gpu.clone();
                Later::new(move || Lantern::new(&gpu))
            },
            sound: Sound::default(),
            disc: Some(disc::Painting::default()),
            disc_up: None,
            water: Some(slides::WaterPainting::new(size_pt[1] / size_pt[0])),
            rays: Some(slides::RaysPainting::new()),
            slide_up: None,
            ahead: 0,
            flash: 0,
            flash_part: 0.0,
            figures: Vec::with_capacity(lake::COUNT),
            finger: None,
            sun_to: None,
            last_run: 0.0,
            notes_due: std::cell::Cell::new(0.0),
            t: 0.0,
            size_pt,
            ppp: ctx.ppp as f32,
            reduce_motion: ctx.reduce_motion,
        })
    }

    fn warm(&mut self, ctx: &mut Ctx) -> bool {
        if !self.lantern.ready() {
            return false;
        }
        // each slide painted `SLIDE_ROWS` rows a slice, then sent to the GPU a mip band a slice
        if let Some((up, which)) = self.slide_up.as_mut() {
            if let Some(t) = up.step(&ctx.gpu) {
                let lantern = made(&mut self.lantern);
                match which {
                    Slide::Rays => lantern.set_rays(&ctx.gpu, t),
                    Slide::Water => lantern.set_water(&ctx.gpu, t),
                }
                self.slide_up = None;
            }
            return false;
        }
        if let Some(r) = self.rays.as_mut() {
            if r.step(SLIDE_ROWS) {
                let r = self.rays.take().expect("the rays slide");
                let up = slide_up(&ctx.gpu, "jellylake rays", &r.glass, r.rgba);
                self.slide_up = Some((up, Slide::Rays));
            }
            return false;
        }
        if let Some(w) = self.water.as_mut() {
            if w.step(SLIDE_ROWS) {
                let w = self.water.take().expect("the water slide");
                let up = slide_up(&ctx.gpu, "jellylake water", &w.glass, w.rgba);
                self.slide_up = Some((up, Slide::Water));
            }
            return false;
        }
        if let Some(d) = self.disc.as_mut() {
            if d.step() {
                let d = self.disc.take().expect("the disc");
                self.disc_up = Some(mips::Mipping::new(
                    &ctx.gpu,
                    "jellylake disc",
                    d.glass.w,
                    d.glass.h,
                    d.rgba,
                ));
            }
            return false;
        }
        if let Some(up) = self.disc_up.as_mut() {
            if let Some(t) = up.step(&ctx.gpu) {
                made(&mut self.lantern).set_disc(&ctx.gpu, t);
                self.disc_up = None;
            }
            return false;
        }
        if self.ahead < AHEAD {
            // the swarm has been swimming a while: let them find their lean and spacing, a few steps a slice
            let mut ev = Events::default();
            let end = (self.ahead + AHEAD_SLICE).min(AHEAD);
            for i in self.ahead..end {
                self.lake.step(1.0 / 30.0, i / 3, i % 3 == 0, &mut ev);
            }
            self.ahead = end;
            if end < AHEAD {
                return false;
            }
            self.lake.day = OPENING;
            self.gate();
            made(&mut self.lantern).figures(&ctx.gpu, &self.figures);
        }
        true
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        let size = ctx.points();
        let size_pt = [size[0] as f32, size[1] as f32];
        let old = self.size_pt[1] / self.size_pt[0].max(1.0);
        self.lake.resize(size_pt[0], size_pt[1]);
        self.size_pt = size_pt;
        self.ppp = ctx.ppp as f32;
        let aspect = size_pt[1] / size_pt[0].max(1.0);
        if (aspect / old - 1.0).abs() > 0.08 {
            // a screen of another shape: the slide is painted again for it, at once
            let mut w = slides::WaterPainting::new(aspect);
            while !w.step(4096) {}
            let t = picture(&ctx.gpu, "jellylake water", w.glass.w, w.glass.h, w.rgba);
            made(&mut self.lantern).set_water(&ctx.gpu, t);
            // a warm-up painting still under way, or still on its way up, is for the old shape: it would
            // overwrite this one
            self.water = None;
            if matches!(self.slide_up, Some((_, Slide::Water))) {
                self.slide_up = None;
            }
        }
        self.gate();
        made(&mut self.lantern).figures(&ctx.gpu, &self.figures);
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        if !e.x.is_finite() || !e.y.is_finite() {
            return;
        }
        let x = e.x as f32;
        match e.phase {
            // a second finger leaves the sun with the first
            Phase::Down if self.finger.is_some() => {}
            Phase::Down => {
                self.finger = Some((e.id, x));
                let to = self.day_at(x);
                let up = to < self.lake.day.rem_euclid(1.0 + lake::NIGHT).min(1.0);
                self.sun_to = Some(to);
                self.last_run = to;
                ctx.haptic();
                self.run(up, 4, x / self.size_pt[0]);
            }
            Phase::Move => {
                if self.finger.map(|f| f.0) == Some(e.id) {
                    self.finger = Some((e.id, x));
                    let to = self.day_at(x);
                    self.sun_to = Some(to);
                    if (to - self.last_run).abs() > 0.14 {
                        let up = to < self.last_run;
                        self.last_run = to;
                        self.run(up, 2, x / self.size_pt[0]);
                    }
                }
            }
            _ => {
                if self.finger.map(|f| f.0) == Some(e.id) {
                    self.finger = None;
                }
            }
        }
    }

    fn shaken(&mut self, ctx: &mut Ctx) {
        self.lake.cloud_over();
        ctx.haptic();
        self.run(false, 5, 0.5);
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.reduce_motion = ctx.reduce_motion;
    }

    fn update(&mut self, _ctx: &mut Ctx, t: f64, dt: f64) {
        let dt = dt.clamp(0.0, 0.1);
        self.t = t;
        // the crank, turned by hand: never quite steady
        let rate = CRANK * (1.0 + 0.035 * (t * 1.7).sin() + 0.02 * (t * 4.1).sin());
        self.flash_part += rate * dt;
        let beats = self.flash_part.floor();
        self.flash_part -= beats;
        self.flash += beats as u64;
        let beat = beats > 0.0;
        self.sound.crank(rate as f32);
        // the sun: where the finger put it, else on its course
        match self.sun_to {
            Some(to) => {
                let now = self.lake.day.rem_euclid(1.0 + lake::NIGHT).min(1.0);
                self.lake.day = now + (to - now) * (1.0 - (-dt as f32 * 16.0).exp());
                if self.finger.is_none() && (to - now).abs() < 0.002 {
                    self.sun_to = None;
                }
            }
            None => {
                self.lake.day = (self.lake.day + dt as f32 / DAY_S).rem_euclid(1.0 + lake::NIGHT)
            }
        }
        let mut ev = Events::default();
        self.lake.step(dt as f32, self.flash, beat, &mut ev);
        self.sound_of(&mut ev, beat);
        if beat {
            self.gate();
        }
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        if !self.figures.is_empty() {
            made(&mut self.lantern).figures(&ctx.gpu, &self.figures);
        }
        let (w, h) = (ctx.width as f32, ctx.height as f32);
        let ppp = self.ppp;
        let (_, side) = self.lake.sun();
        let lean = self.lake.refracted();
        let surface = h * SURFACE;
        let sx = self.sun_x() * ppp;
        let reach = h * 0.35;
        let pivot = [sx + side * lean.sin() * reach, surface - lean.cos() * reach];
        let (l, r) = self.lake.banks(self.size_pt[1] * SURFACE);
        let width = self.lake.shade_width();
        let edge = (if side > 0.0 { r - width } else { l + width }) * ppp;
        let light = self.lake.daylight();
        // each flash: bright as the slot opens, dimming a little as it closes
        let flicker = if self.reduce_motion {
            1.0
        } else {
            1.0 - 0.08 * (self.flash_part as f32).powi(2)
        };
        let u = Uniform {
            screen: [w, h, ppp, self.t as f32],
            sun: [pivot[0], pivot[1], side * lean, light],
            shade: [edge, side, self.lake.slant(), self.lake.cloud],
            field: [w * 0.5, h * 0.5, w.max(h) * 0.5, flicker],
            misc: [surface, (1.0 - light) * 0.9, self.flash as f32, sx],
            ..Uniform::default()
        };
        made(&mut self.lantern).draw(&ctx.gpu, target, u);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let s = self.size_pt;
        vec![
            ("east".into(), [(s[0] * 0.88) as f64, (s[1] * 0.5) as f64]),
            ("west".into(), [(s[0] * 0.12) as f64, (s[1] * 0.5) as f64]),
            ("middle".into(), [(s[0] * 0.5) as f64, (s[1] * 0.5) as f64]),
        ]
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let s = self.size_pt;
        Some(info::Demo::new(
            "Golden jellyfish follow the sun. Drag it across.",
            vec![info::Stroke::drag(
                0.4,
                1.6,
                // from the sun, along the surface where it rides
                [self.sun_x() as f64, (s[1] * SURFACE * 0.55) as f64],
                [(s[0] * 0.15) as f64, (s[1] * SURFACE * 0.55) as f64],
            )],
        ))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "the zoopraxiscope",
            maker: "Eadweard Muybridge",
            place: "San Francisco",
            year: 1880,
        })
    }

    fn museum(&self) -> Vec<toy_kit::info::Exhibit> {
        crate::museum()
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "Golden jellyfish in Palau's Jellyfish Lake carry algae that need sunlight, so each day they follow the sun across.",
            "They turn back at the trees' shade, where anemones on the banks eat them. The rules are above.",
            "Pale moon jellies just drift. The pink layer below caps water with no oxygen.",
            "Drag the sun across. Shake for a cloud.",
        ]))
    }

    fn switches(&self) -> Vec<Switch> {
        Switch::all(&RULES, &self.lake.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(r) = self.lake.on.get_mut(i) {
            *r = on;
        }
    }

    fn save(&self) -> Option<String> {
        serde_json::to_string(&(self.lake.day, self.lake.on)).ok()
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        if let Ok((day, on)) = serde_json::from_str::<(f32, [bool; 2])>(saved) {
            if day.is_finite() {
                self.lake.day = day.rem_euclid(1.0 + lake::NIGHT);
            }
            self.lake.on = on;
        }
    }
}

toy_kit::ios_shell!(JellyfishLake);

/// The museum card (`Toy::museum`), and where each label comes from for its wing's globe in Terra.
pub fn museum() -> Vec<toy_kit::info::Exhibit> {
    use toy_kit::info::Exhibit;
    vec![
        Exhibit::look(
            "The zoopraxiscope's discs",
            "Eadweard Muybridge, San Francisco, 1880",
            "Figures stretched long and painted as black silhouettes round a 16-inch glass disc, spun in a projector to move on a screen.",
        ).at(-122.42, 37.77)
        .see("See the zoopraxiscope at Kingston Museum", "https://muybridgeinkingston.co.uk/highlights/"),
        Exhibit::sound(
            "The Symphonion",
            "The Symphonion company, Leipzig, 1885",
            "The first musical box to play a disc. A turning steel disc plucks a tuned steel comb.",
        ).at(12.37, 51.34)
        .see("See one at the Science Museum Group", "https://collection.sciencemuseumgroup.org.uk/objects/co5909"),
        Exhibit::real(
            "The golden jellyfish's migration",
            "Mastigias in Ongeim'l Tketau, Palau, studied by Dawson and Hamner",
            "At dawn they swim east toward the rising sun. They stop where the shore trees' shadows begin.",
        ).here()
        .see("Read about it at UC Merced", "https://marinelakes.ucmerced.edu/Lakes/OTMigrate.html"),
        Exhibit::place(
            "Jellyfish Lake, Mecherchar, Palau",
            "A 45-minute boat ride from Koror, on a tour",
            "You need a Koror State permit ($100). Snorkel only, no scuba: the deep water has no oxygen.",
        )
        .see("Plan a visit with Koror State", "https://kororstategov.com/tourist.html"),
    ]
}
