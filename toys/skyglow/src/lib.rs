//! Dark Sky (a working title): Flagstaff, Arizona, on a summer night, from the fire lookout on Mount Elden's
//! summit, looking south-southwest down on the town with the Milky Way's core standing over it. Flagstaff has limited its outdoor
//! lights since 1958 and was named the world's first International Dark Sky City in 2001: its lamps are
//! shielded, so they light the ground and not the air, and amber, which the eye's night vision makes less of
//! when the air scatters it. A finger switches the town's lights, darkens whole streets, bares or shields a
//! lamp; the glow over the town follows (`glow.rs`), and the stars and the Milky Way drown or come back as
//! a human eye, adapting, would see them (`optics.rs`, `stars.rs`).
//!
//! Drawn as Anthony McCall's "Line Describing a Cone" (New York, 1973) is made: every light that goes up is a
//! projector throwing a film that is only a white line slowly drawing a circle, and the light stands in the
//! hazy air of a dark room as a blade, then a curved sheet, then a hollow cone (`beams.rs`); the room is the
//! night (`sky.rs`); the stars are pinholes. Its sound is that room's, in its time and city (`sound.rs`).

pub mod beams;
pub mod camera;
pub mod cars;
pub mod data;
pub mod glow;
pub mod optics;
pub mod scene;
pub mod sky;
pub mod sound;
pub mod stars;
mod touch;
pub mod town;

#[cfg(test)]
mod clock_tests;

use beams::{Beam, BeamPass};
use camera::Camera;
use cars::Traffic;
use data::{Data, Pictures};
use glow::Glow;
use sky::{SkyParams, SkyPass};
use sound::{Event, Mix, Sound, PARTIALS};
use stars::Sky;
use town::Town;
use toy_kit::later::Later;
use toy_kit::paint::Painter;
use toy_kit::switches::Switch;
use toy_kit::{info, Ctx, PointerEvent, Synth, Toy};

/// Where it is: Flagstaff, Arizona (lon, lat).
pub const PLACE: (f64, f64) = (-111.651, 35.198);

/// The rules, as switches (all on at first).
pub const RULES: [&str; 3] = ["Shielded lights", "Amber lamps", "Clear sky"];

/// The eye adapts to brighter light in about this long (s), and back to the dark in this long (minutes in
/// life, compressed).
const BRIGHTEN_S: f32 = 0.5;
const DARKEN_S: f32 = 4.5;
/// What the whole lit town in view adapts the eye to (cd/m², my reading: the lamps of a town spread below, and
/// the bare ones glaring, hold the eye in the mesopic, a limit near V 4.5: some fifty to a hundred stars in view).
const TOWN_EYE: f32 = 0.08;

pub struct Skyglow {
    cam: Camera,
    town: Town,
    traffic: Traffic,
    glow: Glow,
    sky: Sky,
    /// Made off the frame (its PNGs decoded, its pipeline compiled): `warm` waits for it.
    sky_pass: Later<SkyPass>,
    beam_pass: BeamPass,
    painter: Painter,
    beams: Vec<Beam>,
    places: Vec<([f32; 2], f32)>,
    flakes: Vec<[f32; 4]>,
    sound: Sound,
    touch: touch::Touch,
    on: [bool; 3],
    /// eased: the white light's share, cloud, snow on the ground, snow falling
    white: f32,
    cloud: f32,
    snow: f32,
    snowing: f32,
    /// the eye's adaptation luminance (cd/m²)
    adapt: f32,
    t: f64,
    /// the shell's time at the first update: the toy's own clock starts there, at 0, on any shell
    origin: Option<f64>,
    drift: [f32; 2],
    still: bool,
    size_pt: [f64; 2],
    seed: u32,
    /// The night's warm-up updates still to run (`warm`): the eye already adapted when the toy shows.
    warming: u32,
}

impl Skyglow {
    fn ppp(ctx: &Ctx) -> f32 {
        ctx.ppp as f32
    }

    /// Where an azimuth lies on the stereo stage (-1 left .. 1 right).
    fn pan(&self, az: f32) -> f32 {
        (camera::wrap(az - self.cam.az0) / self.cam.half_across()).clamp(-1.0, 1.0)
    }

    fn albedo(&self) -> f32 {
        town::ALBEDO_BARE + (town::ALBEDO_SNOW - town::ALBEDO_BARE) * self.snow
    }

    /// How much the eye makes of the lamps' scattered light: amber 1; white more, the more so to rods
    /// (Luginbuhl et al. 2014: a 4100 K LED's glow is 6.4 times low-pressure sodium's to the dark-adapted eye).
    fn weight(&self) -> f32 {
        let s = optics::scotopic(self.adapt);
        1.0 + self.white * (0.4 + 5.0 * s)
    }

    /// The haze's slow breathing: the glow's gain.
    fn breathe(&self) -> f32 {
        let t = self.t as f32;
        1.0 + 0.07 * (t * 0.31).sin() + 0.04 * (t * 0.83 + 1.3).sin()
    }

    fn chance(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        (self.seed >> 8) as f32 / (1u32 << 24) as f32
    }

    fn step_weather(&mut self, dt: f32) {
        let white = if self.on[1] { 0.0 } else { 1.0 };
        self.white += (white - self.white) * (1.0 - (-dt / 0.8).exp());
        let cloud = if self.on[2] { 0.0 } else { 1.0 };
        self.cloud += (cloud - self.cloud) * (1.0 - (-dt / 2.0).exp());
        if self.snowing > 0.0 {
            self.snowing -= dt;
            self.snow = (self.snow + dt / 3.5).min(1.0);
        } else {
            self.snow *= (-dt / 120.0).exp();
        }
        let wind = [3.0, 1.2];
        self.drift[0] += wind[0] * dt / 1000.0 * 6.0;
        self.drift[1] += wind[1] * dt / 1000.0 * 6.0;
        self.step_flakes(dt);
    }

    fn step_flakes(&mut self, dt: f32) {
        let want = if self.snowing > 0.0 { 160 } else { 0 };
        while self.flakes.len() < want {
            let (x, s, ph, y) = (self.chance(), self.chance(), self.chance(), self.chance());
            let w = self.size_pt[0] as f32;
            // the first fall fills the air at once, near and far, top to bottom
            let h = self.size_pt[1] as f32;
            self.flakes.push([x * w, y * h - 10.0, 0.6 + 1.6 * s, ph]);
        }
        let h = self.size_pt[1] as f32;
        let t = self.t as f32;
        for f in &mut self.flakes {
            f[1] += (50.0 + 70.0 * f[2]) * dt;
            f[0] += (t * 0.7 + f[3] * 6.0).sin() * 6.0 * dt + 4.0 * dt;
        }
        if want == 0 {
            self.flakes.retain(|f| f[1] < h + 10.0);
        } else {
            let w = self.size_pt[0] as f32;
            for f in &mut self.flakes {
                if f[1] > h + 10.0 {
                    f[1] = -10.0;
                    f[0] = f[0].rem_euclid(w);
                }
            }
        }
    }

    /// The eye's adaptation: to the sky in view, and to the glare of bare lamps in it.
    fn step_eye(&mut self, dt: f32) {
        let gain = self.breathe();
        let mut target = self.glow.mean_in(self.cam.half_across(), self.cam.top()) * gain
            + optics::natural(30.0)
            + self.cloud * 0.004;
        let glare: f32 = self
            .town
            .projectors
            .iter()
            .filter(|p| !p.shielded(self.on[0]))
            .map(|p| p.level * p.lumens * p.up_share / (p.dist * p.dist).max(1e5))
            .sum();
        target += glare * 0.01 * (1.0 + self.white);
        // and to the lit town it looks down on: its lamps in view keep the eye from the dark (mesopic) as they
        // would on the lookout; the brighter the town in view, the less the eye can open
        let half = self.cam.half_across();
        let (mut lit, mut all) = (0.0f32, 0.0f32);
        for p in &self.town.projectors {
            if camera::wrap(p.az - self.cam.az0).abs() < half {
                let w = p.lumens / (p.dist * p.dist).max(1e6);
                lit += p.level * w;
                all += w;
            }
        }
        target += TOWN_EYE * (lit / all.max(1e-9)).powi(2) * (1.0 + self.white);
        let tau = if target > self.adapt {
            BRIGHTEN_S
        } else {
            DARKEN_S
        };
        let k = 1.0 - (-dt / tau).exp();
        self.adapt = (self.adapt.ln() + (target.ln() - self.adapt.ln()) * k).exp();
    }

    /// `SKYGLOW_DEBUG=1`: the sky's numbers at the opening, on stderr.
    fn debug(&self) {
        let az = self.cam.az0;
        for alt in [0.5f32, 2.0, 5.0, 10.0, 20.0, 45.0] {
            let b = optics::natural(alt) + self.glow.at(alt, az);
            eprintln!(
                "alt {alt:5.1}: glow {:.2e} cd/m2, sky {:.2} mag/arcsec2, limit V {:.2}",
                self.glow.at(alt, az),
                optics::mu(b),
                optics::limiting_magnitude(optics::mu(b.max(self.adapt)))
            );
        }
        let seen = self.sky.seen.iter().filter(|&&s| s > 0.5).count();
        eprintln!("adapt {:.2e} cd/m2; {} stars seen", self.adapt, seen);
        for p in self.town.projectors.iter().filter(|p| !p.shield) {
            eprintln!(
                "bare: {:.0} m az {:.1} alt {:.2}, {:.0} lm up",
                p.dist,
                p.az,
                p.alt,
                p.lumens * p.up_share
            );
        }
    }

    fn step_sound(&mut self, regained: &[usize]) {
        // the warm-up's stars are not news: in Terra the synth is already playing while the card rises and
        // the warm-up runs, so none is sent until it ends
        let quiet = self.warming > 0;
        for &i in regained.iter().take(if quiet { 0 } else { 4 }) {
            let (v, [alt, az]) = self.sky.star(i);
            if alt < 0.0 || camera::wrap(az - self.cam.az0).abs() > self.cam.half_across() {
                continue;
            }
            // brighter stars on lower partials of 60 Hz: V 0 on the 8th, V 6 on the 26th (1,560 Hz, gentle on a
            // phone's speaker)
            let n = (8.0 + 3.0 * v.clamp(0.0, 6.0)).round();
            let amp = 0.03 + 0.05 * (6.0 - v).clamp(0.0, 6.0) / 6.0;
            self.sound.send(Event::Star {
                n,
                pan: self.pan(az),
                amp,
            });
        }
        let mut clatter = 0.0;
        let mut cpan = 0.0;
        let mut drone = [0.0f32; PARTIALS.len()];
        let mut pans = [0.0f32; PARTIALS.len()];
        let rule = self.on[0];
        let albedo = self.albedo();
        for (i, p) in self.town.projectors.iter().enumerate() {
            if p.arc > 0.0 && p.arc < 1.0 {
                clatter += 1.0;
                cpan += self.pan(p.az);
            } else if p.arc >= 1.0 {
                clatter += 0.12;
            }
            // each part of the town a partial: the nearer squares the lower partials
            let k = ((p.dist / 1500.0) as usize).min(PARTIALS.len() - 1);
            let u = self.town.sky_lumens(i, rule, albedo) / (1.0 + (p.dist / 1000.0).powi(2));
            drone[k] += u;
            pans[k] += u * self.pan(p.az);
        }
        let w = self.weight();
        for k in 0..PARTIALS.len() {
            if drone[k] > 0.0 {
                pans[k] /= drone[k];
            }
            drone[k] = (drone[k] * w / 4.0e4).sqrt().min(0.6) * 0.5;
        }
        let near = self
            .traffic
            .cars
            .iter()
            .map(|c| {
                (
                    c.at[0].hypot(c.at[1]),
                    self.pan(c.at[0].atan2(c.at[1]).to_degrees()),
                )
            })
            .fold((1e9f32, 0.0f32), |a, b| if b.0 < a.0 { b } else { a });
        self.sound.mix(&Mix {
            clatter,
            clatter_pan: if clatter > 0.5 { cpan / clatter } else { 0.0 },
            drone,
            pans,
            white: self.white,
            tyres: (1200.0 / near.0.max(1.0)).min(1.0) * 0.2,
            tyres_pan: near.1,
            snow: if self.snowing > 0.0 { 1.0 } else { 0.0 },
        });
    }
}

/// The warm-up: 90 updates of a fifteenth of a second (six seconds of night), ten to a slice.
const WARM_UPDATES: u32 = 90;
const WARM_SLICE: u32 = 10;

impl Toy for Skyglow {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        toy_kit::step("skyglow: data");
        let data = Data::load(ctx)?;
        let size_pt = ctx.points();
        let cam = Camera::new([size_pt[0] as f32, size_pt[1] as f32], data.view.az0);
        let town = Town::new(&data);
        let mut glow = Glow::new(data.view.az0);
        glow.calibrate(&town, town::ALBEDO_BARE);
        let traffic = Traffic::new(&data.roads);
        let places = scene::places(&town, &cam);
        toy_kit::step("skyglow: passes");
        let sky_pass = {
            let (gpu, view, sky) = (ctx.gpu.clone(), data.view.clone(), data.sky.clone());
            let bytes = Pictures::read(ctx)?;
            Later::new(move || SkyPass::new(&gpu, &Pictures::decode(view, sky, bytes)))
        };
        let beam_pass = BeamPass::new(&ctx.gpu);
        let painter = Painter::new(&ctx.gpu);
        let sky = Sky::new(data.stars.clone(), data.sky.lst_hours, data.sky.lat as f32);
        let toy = Skyglow {
            cam,
            town,
            traffic,
            glow,
            sky,
            sky_pass,
            beam_pass,
            painter,
            beams: Vec::with_capacity(beams::MAX),
            places,
            flakes: Vec::new(),
            sound: Sound::default(),
            touch: touch::Touch::default(),
            on: [true; 3],
            white: 0.0,
            cloud: 0.0,
            snow: 0.0,
            snowing: 0.0,
            adapt: 2.5e-4,
            t: 0.0,
            origin: None,
            drift: [0.0, 0.0],
            still: ctx.reduce_motion,
            size_pt,
            seed: 0x00F1_A657,
            warming: WARM_UPDATES,
        };
        if std::env::var("SKYGLOW_DEBUG").is_ok() {
            toy.debug();
        }
        Ok(toy)
    }

    // the eye has been out a while: the toy opens adapted to the night as it is, run ahead in slices
    fn warm(&mut self, ctx: &mut Ctx) -> bool {
        if self.warming == 0 {
            return self.sky_pass.ready();
        }
        for _ in 0..self.warming.min(WARM_SLICE) {
            self.update(ctx, 0.0, 1.0 / 15.0);
            self.warming -= 1;
        }
        if self.warming > 0 {
            return false;
        }
        self.sky.settle();
        // the stars the warm-up saw come back are not news: none is heard when the sound starts
        self.sound.clear();
        // the shell's first update, not the warm-up's, is the toy's time 0
        self.origin = None;
        // the old bare lamps: four throw their cones from the first frame, the rest start one after another, each
        // line drawing its cone
        for (k, p) in self
            .town
            .projectors
            .iter_mut()
            .filter(|p| !p.shield)
            .enumerate()
        {
            p.arc = if k < 4 { 1.0 } else { -0.3 * (k - 4) as f32 };
        }
        self.sky_pass.ready()
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size_pt = ctx.points();
        self.cam = Camera::new(
            [self.size_pt[0] as f32, self.size_pt[1] as f32],
            self.cam.az0,
        );
        self.places = scene::places(&self.town, &self.cam);
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        touch::pointer(self, ctx, e);
    }

    fn shaken(&mut self, ctx: &mut Ctx) {
        self.snowing = 7.0;
        ctx.feel(toy_kit::Haptic::Thud);
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.still = ctx.reduce_motion;
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        let dt = (dt as f32).clamp(0.0, 0.1);
        self.t = if t.is_finite() {
            t - *self.origin.get_or_insert(t)
        } else {
            self.t + dt as f64
        };
        let t = self.t;
        touch::hold(self, ctx);
        self.town.step(dt, self.on[0], self.white);
        if !self.still {
            self.traffic.step(dt);
        }
        self.step_weather(dt);
        let w = self.weight();
        self.glow
            .compute(&self.town, self.on[0], self.albedo(), w, self.cloud);
        self.step_eye(dt);
        let back = self.sky.step(t, dt, &self.glow, self.adapt, self.breathe());
        self.step_sound(&back);
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        let ppp = Self::ppp(ctx);
        let size = [ctx.width, ctx.height];
        let t = self.t as f32;
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.sky
            .paint(&mut self.painter, &self.cam, ppp, t, self.still);
        self.painter
            .render(&ctx.gpu, &mut enc, target, size, Some([0.0, 0.0, 0.0, 1.0]));
        let (lst, breathe) = (self.sky.lst(self.t), self.breathe());
        // (made by now: warm waits for it; a draw before warm is done waits here)
        self.sky_pass.wait();
        let sky_pass = self.sky_pass.get_mut().expect("the sky pass, made by wait");
        sky_pass.upload(&ctx.gpu, &self.glow);
        sky_pass.render(
            &ctx.gpu,
            &mut enc,
            target,
            &self.cam,
            self.glow.az0,
            &SkyParams {
                time: t,
                ppp,
                lst_rad: (lst * 15.0).to_radians() as f32,
                adapt: self.adapt,
                snow: self.snow,
                cloud: self.cloud,
                white: self.white,
                drift: self.drift,
                breathe,
            },
        );
        scene::beams(
            &self.town,
            &self.traffic,
            self.on[0],
            self.white,
            t,
            &mut self.beams,
        );
        let haze = self.breathe() * (1.0 + 0.8 * self.cloud) * (1.0 + 0.5 * self.snowing.min(1.0));
        let wind = if self.still { 0.0 } else { 1.0 };
        self.beam_pass.render(
            &ctx.gpu,
            &mut enc,
            target,
            &self.cam,
            [t, 2.5 * wind, 1.0 * wind, haze],
            &self.beams,
        );
        let look = scene::Look {
            cam: &self.cam,
            ppp,
            rule: self.on[0],
            white: self.white,
        };
        scene::lamps(
            &mut self.painter,
            &self.town,
            &self.traffic,
            &self.places,
            &look,
        );
        scene::marks(&mut self.painter, &self.touch.marks, ppp, self.t);
        // with Reduce Motion the snow lies on the ground (and throws the town back up) without falling
        if !self.still {
            scene::flakes(&mut self.painter, &self.flakes, ppp, 1.0);
        }
        self.painter.render(&ctx.gpu, &mut enc, target, size, None);
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        touch::anchors(self)
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let a = touch::town_line(self);
        Some(info::Demo::new(
            "Lamps light the sky. Drag to put the town out.",
            vec![info::Stroke::drag(0.4, 1.6, a[0], a[1])],
        ))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "Line Describing a Cone",
            maker: "Anthony McCall",
            place: "New York",
            year: 1973,
        })
    }

    fn museum(&self) -> Vec<toy_kit::info::Exhibit> {
        crate::museum()
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "A bare lamp throws light up into the haze; a shielded one lights only the ground.",
            "The air turns it into a glow that hides the faint stars. White glows more than amber; cloud and snow throw it back.",
            "Drag along the town to put its lights out or on. Tap a lamp to switch it, hold to shield it. Shake for snow.",
            "The rules are above. Wait in the dark: as your eyes adapt, the Milky Way comes back.",
        ]))
    }

    fn switches(&self) -> Vec<Switch> {
        Switch::all(&RULES, &self.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(r) = self.on.get_mut(i) {
            *r = on;
        }
    }
}

toy_kit::ios_shell!(Skyglow);

/// The museum card (`Toy::museum`), and where each label comes from for its wing's globe in Terra.
pub fn museum() -> Vec<toy_kit::info::Exhibit> {
    use toy_kit::info::Exhibit;
    vec![
        Exhibit::look(
            "Line Describing a Cone",
            "Anthony McCall, New York, 1973",
            "A 16 mm film of one white line drawing a circle, thrown through haze until the beam is a hollow cone.",
        ).at(-73.99, 40.73)
        .see("See it at the Whitney", "https://whitney.org/collection/works/15286"),
        Exhibit::sound(
            "The Dream House",
            "La Monte Young and Marian Zazeela, New York, from 1966",
            "Sine-wave drones tuned to whole-number ratios, heard from the city's 60-cycle hum.",
        ).at(-73.99, 40.73)
        .see("Visit the MELA Foundation", "https://www.melafoundation.org/"),
        Exhibit::real(
            "Skyglow, and snow and cloud throwing it back",
            "Andreas Jechow and Franz Hölker, Berlin, 2019",
            "Snow and clouds together made a suburb's night sky 188 times brighter at the zenith.",
        ).at(13.40, 52.52)
        .see("Read the study", "https://doi.org/10.3390/jimaging5080069"),
        Exhibit::place(
            "Flagstaff, Arizona",
            "Clear nights, best without the Moon",
            "The world's first International Dark Sky City, in 2001. Lowell Observatory opens its telescopes to the public.",
        )
        .see("Read the Flagstaff Dark Skies Coalition", "https://www.flagstaffdarkskies.org/"),
    ]
}
