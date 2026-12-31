//! Grunion Run (a working title): the California grunion spawning on Cabrillo Beach, San Pedro, on a
//! night after the full moon, just after the high tide. Waves run up the sand with silver fish in them;
//! a female with males beside her drills tail first into the wet sand and lays while they curl round
//! her; the next wave takes them back. The tide falls through the night, so later waves fall short of the
//! eggs; the next spring tide washes them out and they hatch (`beach.rs`, `fish.rs`). A touch on the sand
//! sends a wave up to it, carrying fish.
//!
//! Drawn as William Kentridge draws his films (*Felix in Exile*, 1994): one sheet of paper, in charcoal
//! with a little pastel, changed and photographed, changed and photographed, every change rubbing out
//! the last and leaving its ghost (`sheet.rs`). In Paint by Moonlight's paper, ink, midnight and gold.

pub mod beach;
pub mod draw;
pub mod fish;
pub mod sheet;
pub mod sound;
pub mod view;

use beach::{Beach, RULES};
use fish::{Event, School, State};
use sheet::{Pipes, Sheet, SCENE_FLOATS};
use sound::{Note, Sound};
use toy_kit::switches::Switch;
use toy_kit::{info, Ctx, Phase, PointerEvent, Synth, Toy};
use view::{View, SEA_D};

/// Where it is: Cabrillo Beach, San Pedro, California (lon, lat).
pub const PLACE: (f64, f64) = (-118.2810, 33.7077);

/// Two frames of 25 a change: a new exposure of the sheet 12.5 times a second.
const EXPOSURE_S: f64 = 2.0 / 25.0;
/// The moon over the sea: its altitude and bearing from straight out, degrees; drawn larger than it looks.
const MOON_ALT: f32 = 10.0;
const MOON_AZ: f32 = -9.0;
const MOON_R_PT: f32 = 11.0;
/// Angels Gate's light: one flash every fifteen seconds.
const FLASH_S: f64 = 15.0;

pub struct Grunion {
    beach: Beach,
    school: School,
    /// the sheet, once its pipelines are made (on their own thread, from `new`; `warm` takes them up)
    sheet: Option<Sheet>,
    #[cfg(not(target_arch = "wasm32"))]
    making: Option<std::thread::JoinHandle<Pipes>>,
    /// the screen's pixels
    px: [u32; 2],
    view: View,
    sound: Sound,
    t: f64,
    next_exposure: f64,
    moon: f32,
    size_pt: [f64; 2],
    reduce_motion: bool,
    /// how much moved since the last exposure (for the hand's sound)
    moved: f32,
    erased: f32,
}

impl Grunion {
    fn pan(&self, x: f32, up: f32) -> f32 {
        self.view
            .beach(x, up, 0.0)
            .map(|p| (p[0] / self.view.w * 2.0 - 1.0).clamp(-1.0, 1.0) * 0.7)
            .unwrap_or(0.0)
    }

    fn moon_pt(&self) -> [f32; 2] {
        let d = 2000.0;
        let lift = 1.0 - View::ground_z(d) + d * MOON_ALT.to_radians().tan();
        self.view
            .project(d * MOON_AZ.to_radians().tan(), d, lift)
            .unwrap_or([self.view.w * 0.35, self.view.h * 0.15])
    }

    fn scene(&self) -> [f32; SCENE_FLOATS] {
        let mut s = [0.0f32; SCENE_FLOATS];
        let k = self.sheet_k();
        let size = Sheet::size_for(self.px);
        s[0..4].copy_from_slice(&[size[0] as f32, size[1] as f32, k, self.t as f32]);
        s[4..8].copy_from_slice(&self.view.uniform());
        let since = self.t.rem_euclid(FLASH_S) as f32;
        let flash = if since < 0.5 { 1.0 - since / 0.5 } else { 0.0 };
        s[8..12].copy_from_slice(&[self.view.w, self.view.h, self.moon, flash]);
        let m = self.moon_pt();
        s[12..16].copy_from_slice(&[m[0], m[1], MOON_R_PT, 0.0]);
        for (i, b) in self.beach.bores().iter().enumerate() {
            s[16 + i * 4] = b[0];
            s[17 + i * 4] = b[1];
        }
        for i in 0..beach::N {
            let o = 28 + i * 4;
            s[o] = self.beach.edge[i];
            s[o + 1] = self.beach.foam[i];
            s[o + 2] = self.beach.wet[i];
            s[o + 3] = self.beach.sheet[i];
        }
        s
    }

    /// Sheet pixels a point.
    fn sheet_k(&self) -> f32 {
        Sheet::size_for(self.px)[0] as f32 / self.view.w
    }

    /// The sheet, made now if its pipelines are still being made (waiting for them).
    fn ready(&mut self, ctx: &mut Ctx) {
        if self.sheet.is_some() {
            return;
        }
        #[cfg(not(target_arch = "wasm32"))]
        let pipes = match self.making.take().map(|job| job.join()) {
            Some(Ok(pipes)) => pipes,
            _ => Pipes::new(&ctx.gpu),
        };
        #[cfg(target_arch = "wasm32")]
        let pipes = Pipes::new(&ctx.gpu);
        self.sheet = Some(Sheet::new(&ctx.gpu, pipes, self.px));
    }

    fn expose(&mut self, ctx: &mut Ctx) {
        self.ready(ctx);
        let scene = self.scene();
        let k = self.sheet_k();
        let Some(sheet) = self.sheet.as_mut() else {
            return;
        };
        {
            let mut hand = draw::Hand {
                p: &mut sheet.pipes.painter,
                v: &self.view,
                k,
                n: sheet.n,
            };
            hand.school(&self.school, &self.beach);
        }
        let seed = (sheet.n % 9973) as f32;
        // the first exposure of a sheet draws the whole scene at once; then the hand works toward it
        let accept = if sheet.n == 0 { 1.0 } else { 0.92 };
        sheet.expose(&ctx.gpu, &scene, [seed, 0.42, accept, 0.993]);
    }

    fn step(&mut self, dt: f32) {
        self.beach.step(dt);
        let half = self.view.half_width(SEA_D - 4.5).min(beach::SPAN);
        let mut land = Vec::new();
        for w in &mut self.beach.waves {
            if w.ashore && w.t > 0.35 && !w.landed {
                w.landed = true;
                land.push(w.fish);
            }
        }
        for n in land {
            self.school.land(&mut self.beach, n, half);
        }
        self.school.step(&mut self.beach, dt);
        let up = if self.beach.on[2] { 1.0 } else { 0.0 };
        self.moon += (up - self.moon) * (1.0 - (-dt / 0.6).exp());
    }

    fn sounds(&mut self) {
        for &(s, _) in &self.beach.broke {
            self.sound.send(Note::Break(s));
        }
        for e in self.school.events.clone() {
            match e {
                Event::Spawned { x, up } => self.sound.send(Note::Pluck(self.pan(x, up))),
                Event::Hatched { x, up } => self.sound.send(Note::Hatch(self.pan(x, up))),
                Event::Lost { x, up } => self.sound.send(Note::Lost(self.pan(x, up))),
                Event::Landed { .. } => {}
            }
        }
        let rushing = self
            .beach
            .waves
            .iter()
            .filter(|w| w.ashore && !w.topped())
            .count() as f32;
        let flips = self
            .school
            .fish
            .iter()
            .filter(|f| f.state == State::Flipping)
            .count() as f32;
        self.moved = (flips * 0.03 + rushing * 0.25).min(1.0);
        self.erased = (flips * 0.025 + rushing * 0.2).min(1.0);
        self.sound
            .levels(rushing.min(1.0), flips, self.moved, self.erased);
    }

    /// The night as it opens: mid-run, just after the high tide, fish on the sand and some already laying.
    fn run_ahead(&mut self) {
        for _ in 0..(22.0 * 30.0) as usize {
            self.step(1.0 / 30.0);
        }
        // a wave on its way in as the toy opens
        self.beach.send(4.9);
        self.school.events.clear();
    }
}

impl Toy for Grunion {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let size_pt = ctx.points();
        let view = View::new(size_pt);
        let px = [(size_pt[0] * ctx.ppp) as u32, (size_pt[1] * ctx.ppp) as u32];
        // the shaders compile on their own thread while the toy opens (on the web, at the first frame)
        #[cfg(not(target_arch = "wasm32"))]
        let making = {
            let gpu = ctx.gpu.clone();
            Some(std::thread::spawn(move || Pipes::new(&gpu)))
        };
        let mut g = Grunion {
            beach: Beach::new(0x6E0E_1A55),
            school: School::new(),
            sheet: None,
            #[cfg(not(target_arch = "wasm32"))]
            making,
            px,
            view,
            sound: Sound::default(),
            t: 0.0,
            next_exposure: 0.0,
            moon: 1.0,
            size_pt,
            reduce_motion: ctx.reduce_motion,
            moved: 0.0,
            erased: 0.0,
        };
        g.run_ahead();
        Ok(g)
    }

    fn warm(&mut self, ctx: &mut Ctx) -> bool {
        // ready once the pipelines are made: then a sheet of paper, cheap, and the first draw draws it up
        #[cfg(not(target_arch = "wasm32"))]
        if self.making.as_ref().is_some_and(|job| !job.is_finished()) {
            return false;
        }
        self.ready(ctx);
        true
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size_pt = ctx.points();
        self.view = View::new(self.size_pt);
        let px = [
            (self.size_pt[0] * ctx.ppp) as u32,
            (self.size_pt[1] * ctx.ppp) as u32,
        ];
        self.px = px;
        if let Some(sheet) = self.sheet.take() {
            // a new sheet of paper of the new size, drawn with the same pipelines; the next frame draws it up
            self.sheet = Some(if sheet.size == Sheet::size_for(px) {
                sheet
            } else {
                sheet.resized(&ctx.gpu, px)
            });
        }
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        if e.phase != Phase::Down {
            return;
        }
        // a touch sends a wave up the sand to it (above the sand, the night's biggest)
        let up = match self.view.unproject([e.x, e.y]) {
            Some((_, up)) => up,
            None => self.beach.tide_reach(),
        };
        self.beach.send(up);
        ctx.haptic();
        self.sound.send(Note::Break(1.0));
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        let dt = (dt as f32).clamp(0.0, 0.1);
        self.t = t;
        self.reduce_motion = ctx.reduce_motion;
        self.step(dt);
        self.sounds();
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        let every = if self.reduce_motion {
            EXPOSURE_S * 3.0
        } else {
            EXPOSURE_S
        };
        self.ready(ctx);
        let fresh = self.sheet.as_ref().is_none_or(|s| s.n == 0);
        if self.t >= self.next_exposure || fresh {
            self.expose(ctx);
            self.next_exposure = self.t.max(self.next_exposure) + every;
            if self.next_exposure < self.t {
                self.next_exposure = self.t + every;
            }
        }
        // the camera's lamps breathe a little from one exposure to the next
        let Some(sheet) = self.sheet.as_ref() else {
            return;
        };
        let n = sheet.n;
        let flicker = (((n.wrapping_mul(2_654_435_761)) % 1000) as f32 / 1000.0 - 0.5) * 0.02;
        let scale = ctx.width as f32 / sheet.size[0] as f32;
        sheet.show(&ctx.gpu, target, [flicker, scale, n as f32, 0.0]);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.reduce_motion = ctx.reduce_motion;
    }

    fn save(&self) -> Option<String> {
        Some(self.beach.save())
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        self.beach.restore(saved);
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let at = |x: f32, up: f32| {
            self.view
                .beach(x, up, 0.0)
                .map(|p| [p[0] as f64, p[1] as f64])
                .unwrap_or([self.size_pt[0] * 0.5, self.size_pt[1] * 0.7])
        };
        vec![
            ("high".into(), at(0.0, 5.0)),
            ("mid".into(), at(-0.3, 3.8)),
            ("low".into(), at(0.3, 2.2)),
            ("sea".into(), [self.size_pt[0] * 0.5, self.size_pt[1] * 0.4]),
        ]
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let a = self.anchors();
        Some(info::Demo::new(
            "Grunion spawning by moonlight. Tap the sand.",
            vec![
                info::Stroke::tap(0.5, a[0].1),
                info::Stroke::tap(3.2, a[1].1),
            ],
        ))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "Felix in Exile",
            maker: "William Kentridge",
            place: "Johannesburg",
            year: 1994,
        })
    }

    fn museum(&self) -> Vec<toy_kit::info::Exhibit> {
        crate::museum()
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "A few nights after each full or new moon, March to August, grunion ride waves up California beaches just after high tide.",
            "A female drills into the wet sand and lays as males curl round her. The next wave takes them back.",
            "The tide falls, so the eggs lie dry until the next big tides wash them out to hatch.",
            "The rules are above. Tap the sand: a wave runs up to your finger.",
        ]))
    }

    fn switches(&self) -> Vec<Switch> {
        Switch::all(&RULES, &self.beach.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(r) = self.beach.on.get_mut(i) {
            *r = on;
        }
    }
}

toy_kit::ios_shell!(Grunion);

/// The museum card (`Toy::museum`), and where each label comes from for its wing's globe in Terra.
pub fn museum() -> Vec<toy_kit::info::Exhibit> {
    use toy_kit::info::Exhibit;
    vec![
        Exhibit::look(
            "Felix in Exile",
            "William Kentridge, Johannesburg, 1994",
            "One charcoal drawing, changed and filmed a frame or two at a time; every erasure leaves its ghost.",
        ).at(28.05, -26.20)
        .see(
            "See the Drawings for Projection at the Kentridge studio",
            "https://www.kentridge.studio/william-kentridge-projects/drawings-for-projection/",
        ),
        Exhibit::sound(
            "Paper Music",
            "Philip Miller, Johannesburg, from 1994",
            "Miller's string scores for Kentridge's films, from the trio for Felix in Exile on.",
        ).at(28.05, -26.20)
        .see(
            "Hear about it from the composer",
            "https://www.philipmiller.co.za/projects/paper-music",
        ),
        Exhibit::real(
            "The Amazing Grunion",
            "California Department of Fish and Wildlife",
            "On a few nights after each full and new moon, grunion spawn on the sand just after high tide.",
        ).here()
        .see(
            "Read it at California Fish and Wildlife",
            "https://wildlife.ca.gov/Fishing/Ocean/Grunion/Amazing",
        ),
        Exhibit::place(
            "Cabrillo Beach, San Pedro",
            "March to August, nights after a full or new moon",
            "Cabrillo Marine Aquarium leads grunion nights on the beach. Check its predicted runs first.",
        )
        .see(
            "Meet the grunion at Cabrillo Marine Aquarium",
            "https://cma.recreation.parks.lacity.gov/events/meet-grunion",
        ),
    ]
}
