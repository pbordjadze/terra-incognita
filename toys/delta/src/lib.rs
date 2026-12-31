//! The Delta (a working title): the Okavango Delta, Botswana, from the air in the flood season. Rain that
//! fell on the Angolan highlands months before comes down the Panhandle and fans out across land so flat
//! (about 1 m in 3,400) that a termite mound decides where it goes, and it never reaches the sea: it sinks
//! into the Kalahari sand (`land.rs`). The phone held flat is that land: its tilt (`Ctx::sensors`) leans
//! the fan, and the flood follows. The year runs as a time-lapse: the toy opens as the flood arrives at
//! the top, it spreads down the channels and out over the plain, then shrinks back for the dry season
//! and comes again. A finger pressed on the land leans it toward that side, as a hand pressing a tray's edge; with no
//! sense of tilt (a desktop browser) it is the only way to steer.

pub mod ip;
pub mod land;
mod sound;

#[cfg(test)]
mod clock_tests;

use land::{Land, RULES, TILT, TILT_MAX};
use toy_kit::backdrop::BackdropParams;
use toy_kit::field::Field;
use toy_kit::switches::Switch;
use toy_kit::{info, Ctx, Phase, PointerEvent, Toy};

/// Where it is: the Okavango Delta, Botswana (lon, lat).
pub const PLACE: (f64, f64) = (22.9, -19.3);
/// The land, cells: its width spans the screen.
pub const GRID: [usize; 2] = [72, 156];
pub const SEED: u64 = 0x0CA7_A460;
/// Flow substeps a second (the flow's speed and its stability both hang on it).
const RATE: f64 = 1440.0;
/// The year as a time-lapse: seconds of the toy's a year, and how many seconds of the flood's run each
/// second shows (the real pulse takes four months to cross the fan).
const YEAR_S: f64 = 50.0;
const SPEED: f64 = 3.0;
/// How quickly the land's lean follows the phone's (seconds): a hand trembles.
const EASE: f32 = 0.25;
/// The low sun's way across the screen (from the upper left).
const SUN: [f32; 2] = [-0.7, -0.7];

/// How far a finger at the screen's edge leans the land (the sine of a phone's tilt).
const FINGER: f64 = 0.3;

/// A lean held to the steepest that counts (`TILT_MAX`).
fn clamp(v: [f32; 2]) -> [f32; 2] {
    let m = (v[0] * v[0] + v[1] * v[1]).sqrt();
    let k = if m > TILT_MAX { TILT_MAX / m } else { 1.0 };
    [v[0] * k, v[1] * k]
}

pub struct Delta {
    land: Land,
    field: Field,
    /// The Image Processor the land is seen through.
    film: toy_kit::film::Film,
    cells: Vec<[f32; 4]>,
    /// The phone's lean, eased (screen directions, the sine of the tilt).
    lean: [f32; 2],
    fingers: Vec<(u64, [f64; 2])>,
    acc: f64,
    /// the toy's own clock, from 0 at its first update (the flood arriving), whatever the shell's reads
    t: f64,
    origin: Option<f64>,
    size_pt: [f64; 2],
    cell_pt: f64,
    ears: std::sync::Arc<sound::Ears>,
}

impl Delta {
    /// The phone's lean as the sensors give it, clamped: none without a sense of tilt.
    fn phone_lean(ctx: &Ctx) -> [f32; 2] {
        let Some(d) = ctx.sensors.downhill() else {
            return [0.0, 0.0];
        };
        clamp([d[0] as f32, d[1] as f32])
    }

    /// A finger pressing the land down on one side, as a hand presses the edge of a tray: the land
    /// leans toward it, more the farther it is from the middle.
    fn finger_lean(&self) -> [f32; 2] {
        let Some(f) = self.fingers.last() else {
            return [0.0, 0.0];
        };
        let s = self.size_pt;
        [
            ((f.1[0] / s[0] - 0.5) * 2.0 * FINGER) as f32,
            ((f.1[1] / s[1] - 0.5) * 2.0 * FINGER) as f32,
        ]
    }

    /// How much flood is coming down the Panhandle at `t` seconds in: the year's pulse arrives as the
    /// toy opens, swells, then falls away to a trickle for the dry season, and comes again.
    fn pulse(t: f64) -> f32 {
        let p = (t / YEAR_S).fract();
        let rise = smoothstep(0.0, 0.04, p);
        let fall = 1.0 - smoothstep(0.32, 0.55, p);
        (0.08 + 2.0 * rise * fall) as f32
    }

    /// The summer rains (0..1): they fall on the delta itself in the months the flood is low, and green
    /// the whole land; the flood arrives in the dry winter, long after, from Angola's rain.
    fn rains(t: f64) -> f32 {
        let p = (t / YEAR_S).fract();
        (smoothstep(0.55, 0.68, p) * (1.0 - smoothstep(0.9, 1.0, p))) as f32
    }

    /// Runs the flood `secs` seconds.
    fn run(&mut self, secs: f64) {
        self.land.tilt = [self.lean[0] * TILT, self.lean[1] * TILT];
        self.acc += secs * RATE;
        let n = self.acc.floor();
        self.acc -= n;
        if n > 0.0 {
            self.land.run(secs as f32, n as usize);
        }
    }
}

impl Toy for Delta {
    fn senses(&self) -> toy_kit::Senses {
        // the phone's lean decides where the flood spreads (`Sensors::downhill`)
        toy_kit::Senses {
            shake: false,
            gravity: true,
            field: false,
            heading: false,
        }
    }
    // (its field's and its film's pipelines are made on threads of their own: toy_kit::field, film)
    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.field.ready() & self.film.ready()
    }

    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let size_pt = ctx.points();
        let cell_pt = size_pt[0] / GRID[0] as f64;
        let field = Field::new(
            &ctx.gpu,
            "delta",
            [GRID[0] as u32, GRID[1] as u32],
            include_str!("land.wgsl"),
            None,
        );
        let d = Delta {
            land: Land::new(GRID[0], GRID[1], SEED),
            field,
            film: ip::new(&ctx.gpu, [ctx.width, ctx.height]),
            cells: vec![[0.0; 4]; GRID[0] * GRID[1]],
            lean: [0.0, 0.0],
            fingers: Vec::new(),
            acc: 0.0,
            t: 0.0,
            origin: None,
            size_pt,
            cell_pt,
            ears: Default::default(),
        };
        Ok(d)
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size_pt = ctx.points();
        self.cell_pt = self.size_pt[0] / GRID[0] as f64;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        let p = [e.x, e.y];
        match e.phase {
            Phase::Down => {
                self.fingers.push((e.id, p));
                ctx.haptic();
            }
            Phase::Move => {
                if let Some(f) = self.fingers.iter_mut().find(|f| f.0 == e.id) {
                    f.1 = p;
                }
            }
            _ => self.fingers.retain(|f| f.0 != e.id),
        }
    }

    fn synth(&mut self) -> Option<Box<dyn toy_kit::Synth>> {
        Some(Box::new(sound::Sound::new(self.ears.clone())))
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        self.t = t - *self.origin.get_or_insert(t);
        let (p, f) = (Self::phone_lean(ctx), self.finger_lean());
        let want = clamp([p[0] + f[0], p[1] + f[1]]);
        let k = 1.0 - (-(dt as f32) / EASE).exp();
        self.lean = [
            self.lean[0] + (want[0] - self.lean[0]) * k,
            self.lean[1] + (want[1] - self.lean[1]) * k,
        ];
        self.land.pulse = Self::pulse(self.t);
        self.run(dt.min(0.1) * SPEED);
        self.ears.hear(
            &self.land,
            Self::rains(self.t),
            self.lean[0] / TILT_MAX,
            dt as f32,
        );
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        self.film.resize(&ctx.gpu, [ctx.width, ctx.height]);
        // a video frame thirty times a second
        let Some(f) = self.film.next(&ctx.gpu, target, self.t) else {
            return;
        };
        let l = &self.land;
        for (i, c) in self.cells.iter_mut().enumerate() {
            let y = (i / l.w) as f32;
            *c = [
                l.water[i],
                l.height(i) + land::FALL * y,
                l.green[i],
                l.mound[i],
            ];
        }
        self.field.upload(&ctx.gpu, &self.cells);
        let s = (self.cell_pt * ctx.ppp) as f32;
        let params = BackdropParams {
            time: self.t as f32,
            scale: s,
            center: [
                (self.size_pt[0] / self.cell_pt * 0.5) as f32,
                (self.size_pt[1] / self.cell_pt * 0.5) as f32,
            ],
            p: [
                SUN[0],
                SUN[1],
                if l.on[1] { 1.0 } else { 0.0 },
                Self::rains(self.t),
                0.0,
                0.0,
                0.0,
                0.0,
            ],
        };
        let size = [ctx.width, ctx.height];
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        let scene = &self.film.scene.clone();
        self.field
            .render(&ctx.gpu, &mut enc, scene, size, &params, true);
        self.film
            .read(&ctx.gpu, &mut enc, f, ip::values(self.t, ctx.reduce_motion));
        self.film.film(&mut enc, target);
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let s = self.size_pt;
        Some(info::Demo::new(
            "The Okavango in flood. Tilt the phone, or press.",
            vec![info::Stroke::hold(0.4, 2.6, [s[0] * 0.8, s[1] * 0.55])],
        ))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "the Sandin Image Processor",
            maker: "Dan Sandin",
            place: "University of Illinois at Chicago",
            year: 1973,
        })
    }

    fn museum(&self) -> Vec<toy_kit::info::Exhibit> {
        crate::museum()
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::new(
            &[
                "Angola's rain reaches Botswana months later as a flood, onto land that falls 1 m in 3,400.",
                "Islands a metre high, many begun as termite mounds, steer it. It never reaches the sea; it sinks into the sand.",
                "The rules are above. Hold the phone flat and tilt it: the flood follows. Or press a side down.",
            ],
            "",
        ))
    }

    fn switches(&self) -> Vec<Switch> {
        Switch::all(&RULES, &self.land.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(o) = self.land.on.get_mut(i) {
            *o = on;
        }
    }
}

fn smoothstep(a: f64, b: f64, x: f64) -> f64 {
    let k = ((x - a) / (b - a)).clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

toy_kit::ios_shell!(Delta);

/// The museum card (`Toy::museum`), and where each label comes from for its wing's globe in Terra.
pub fn museum() -> Vec<toy_kit::info::Exhibit> {
    use toy_kit::info::Exhibit;
    vec![
        Exhibit::look(
            "The Sandin Image Processor",
            "Dan Sandin, University of Illinois at Chicago, 1973",
            "An analog video computer of Moog-like modules, patched by hand and played live.",
        ).at(-87.65, 41.87)
        .see("See it at the Video History Project", "https://www.videohistoryproject.org/sandin-image-processor-excerpts-description-analog-ip-modules-pioneers-electronic-art"),
        Exhibit::sound(
            "The Moog modular synthesizer",
            "Robert Moog, Trumansburg, New York, 1964",
            "Oscillators, filters and amplifiers in separate modules, patched by cords and steered by voltages.",
        ).at(-76.66, 42.54)
        .see("Read about it at the Moogseum", "https://artsandculture.google.com/story/agUh-zsKII1HOQ"),
        Exhibit::real(
            "The Okavango flood",
            "Okavango Delta, Botswana",
            "Angola's rain spreads over land falling 1 m in 3,400; plants and sun take nearly all.",
        ).here()
        .see("See it from space", "https://science.nasa.gov/earth/earth-observatory/okavango-delta-84078"),
        Exhibit::place(
            "Okavango Delta, Botswana",
            "June to August, in the dry season",
            "See it from a safari camp, or glide its flooded channels in a mokoro, a dug-out canoe.",
        )
        .see("Plan a visit with Botswana Tourism", "https://botswanatourism.co.bw/explore/okavango-delta"),
    ]
}
