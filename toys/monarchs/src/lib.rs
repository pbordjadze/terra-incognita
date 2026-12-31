//! The Monarchs (a working title): the eastern monarchs' winter on the oyamel firs at El Rosario,
//! Michoacán, about 3,000 m up, seen from among the trunks, drawn the way Frédéric Back drew *The Man Who
//! Planted Trees* (1987): coloured pencil on frosted cels laid one over another, every drawing made whole,
//! the line boiling (`pencil.rs`).
//!
//! Thousands of monarchs hang in clusters under the boughs (`swarm.rs`, `perch.rs`). Each has a body
//! temperature the sun raises and the air takes away, and what it does follows: where the beam falls they
//! open, bask and pour off into the light; when a cloud comes over they take off, then settle again among
//! the others in the shade; one the cold catches glides down and crawls back up a trunk; warm ones go
//! down to the stream to drink. A finger pushes the clouds and lays the sun where it likes; a shake is a
//! cold gust.

pub mod figures;
pub mod grove;
pub mod lay;
pub mod mark;
pub mod motion;
pub mod pencil;
pub mod perch;
pub mod rng;
pub mod sky;
pub mod sound;
pub mod swarm;
pub mod wings;

use grove::{Grove, H, W};
use sky::Sky;
use swarm::{Swarm, World, RULES};
use toy_kit::switches::Switch;
use toy_kit::{info, Ctx, Haptic, Phase, PointerEvent, Toy};

/// Where it is (lon, lat): El Rosario, in the Monarch Butterfly Biosphere Reserve.
pub const PLACE: (f64, f64) = (-100.27, 19.59);
/// How many monarchs (drawn: a near bough holds some hundreds; the real colony is millions).
const MONARCHS: usize = 10000;
/// Drawings a second: the scene on twos, the flying ones on ones (Back at 24 frames a second).
const SCENE_RATE: f64 = 12.0;
const FLY_RATE: f64 = 24.0;
/// Steps the opening runs ahead (`Toy::warm`), each a thirtieth of a second, and how many a slice.
const RUN_AHEAD: usize = 120;
const SLICE: usize = 3;
/// Monarchs placed a slice as it opens.
const SEED_SLICE: usize = 1500;
/// Marks sent to the GPU a slice.
const UPLOAD_SLICE: usize = 30_000;

pub struct Monarchs {
    grove: Grove,
    sky: Sky,
    swarm: Option<Swarm>,
    layer: Option<lay::Layer>,
    /// The laid marks still to send to the GPU, and how far it has got.
    laid_marks: Option<(Vec<mark::Mark>, usize)>,
    laid: usize,
    run_ahead: usize,
    figures: figures::Figures,
    pencil: pencil::Pencil,
    ears: std::sync::Arc<sound::Ears>,
    on: [bool; 3],
    drawn: (i64, i64),
    t: f64,
    size_pt: [f64; 2],
    ppp: f64,
    reduce_motion: bool,
}

impl Monarchs {
    /// Points a design point, and the design point at the screen's top left.
    fn view(&self) -> (f64, [f64; 2]) {
        let k = (self.size_pt[0] / W as f64).max(self.size_pt[1] / H as f64);
        let vis = [self.size_pt[0] / k, self.size_pt[1] / k];
        (k, [(W as f64 - vis[0]) * 0.5, (H as f64 - vis[1]) * 0.42])
    }

    fn design(&self, p: [f64; 2]) -> [f32; 2] {
        let (k, o) = self.view();
        [(o[0] + p[0] / k) as f32, (o[1] + p[1] / k) as f32]
    }

    fn screen(&self, p: [f32; 2]) -> [f64; 2] {
        let (k, o) = self.view();
        [(p[0] as f64 - o[0]) * k, (p[1] as f64 - o[1]) * k]
    }

    fn uniform(&self, ctx: &Ctx) -> pencil::Uniform {
        let (k, o) = self.view();
        let mut droop = [[0.0f32; 4]; 32];
        for (i, b) in self.grove.boughs.iter().enumerate().take(128) {
            droop[i / 4][i % 4] = b.droop;
        }
        let p = pencil::PAPER;
        pencil::Uniform {
            screen: [
                ctx.width as f32,
                ctx.height as f32,
                (k * ctx.ppp) as f32,
                ctx.ppp as f32,
            ],
            origin: [
                o[0] as f32,
                o[1] as f32,
                self.drawn.0.max(0) as f32,
                self.drawn.1.max(0) as f32,
            ],
            sun: [
                self.sky.gap,
                self.sky.sun(),
                sky::SHADE,
                if self.reduce_motion { 0.0 } else { 1.0 },
            ],
            veil: [0.34, 0.2, 0.94, 0.95],
            paper: [p[0], p[1], p[2], 1.0],
            cloud: self.sky.shadows(),
            air: [self.sky.gust, self.t as f32, self.sky.gust_dir, 0.0],
            droop,
        }
    }

    fn world(&mut self, dt: f32) -> Option<(&mut Swarm, World<'_>)> {
        let swarm = self.swarm.as_mut()?;
        Some((
            swarm,
            World {
                grove: &mut self.grove,
                sky: &self.sky,
                dt,
            },
        ))
    }

    fn step(&mut self, dt: f32) {
        self.sky.step(self.t, dt);
        if let Some((swarm, mut w)) = self.world(dt) {
            swarm.step(&mut w);
        }
        self.grove.settle_load(dt);
    }
}

impl Toy for Monarchs {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        Ok(Monarchs {
            grove: Grove::new(0x00A1_B1E5),
            sky: Sky::new(),
            swarm: None,
            layer: Some(lay::Layer::new(0x0BAC_1987)),
            laid_marks: None,
            laid: 0,
            run_ahead: RUN_AHEAD,
            figures: figures::Figures::default(),
            pencil: pencil::Pencil::new(&ctx.gpu),
            ears: Default::default(),
            on: [true; 3],
            drawn: (-1, -1),
            t: 0.0,
            size_pt: ctx.points(),
            ppp: ctx.ppp,
            reduce_motion: ctx.reduce_motion,
        })
    }

    fn warm(&mut self, ctx: &mut Ctx) -> bool {
        if let Some(layer) = self.layer.as_mut() {
            if self.laid < lay::PARTS {
                layer.part(&self.grove, self.laid);
                self.laid += 1;
            } else if let Some(layer) = self.layer.take() {
                let laid = layer.done();
                self.pencil
                    .still_room(&ctx.gpu, laid.marks.len(), laid.cels.clone());
                self.laid_marks = Some((laid.marks, 0));
            }
            return false;
        }
        if let Some((marks, at)) = self.laid_marks.as_mut() {
            // sent to the GPU a part at a time
            let end = (*at + UPLOAD_SLICE).min(marks.len());
            self.pencil.still_part(&ctx.gpu, *at, &marks[*at..end]);
            *at = end;
            if end >= marks.len() {
                self.laid_marks = None;
            }
            return false;
        }
        if self.swarm.is_none() {
            let mut s = Swarm::new(&mut self.grove, MONARCHS, 0x5EED_0B5E);
            s.on = self.on;
            self.swarm = Some(s);
        }
        if let Some(s) = self.swarm.as_mut() {
            if s.m.len() < MONARCHS {
                let n = SEED_SLICE.min(MONARCHS - s.m.len());
                s.seed(&mut self.grove, &self.sky, n);
                return false;
            }
        }
        for _ in 0..SLICE.min(self.run_ahead) {
            self.step(1.0 / 30.0);
            self.run_ahead -= 1;
        }
        if self.run_ahead == 0 {
            // the run-ahead was the forest's own time before the toy opened
            self.grove.settle_load(10.0);
        }
        self.run_ahead == 0
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size_pt = ctx.points();
        self.ppp = ctx.ppp;
        self.drawn = (-1, -1);
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.reduce_motion = ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        let p = self.design([e.x, e.y]);
        match e.phase {
            Phase::Down => {
                ctx.feel(Haptic::Tick);
                self.sky.push(p);
                self.ears.finger.set(p[0] / W);
                self.ears.touches.add(1.0);
            }
            Phase::Move => {
                self.sky.push(p);
                self.ears.finger.set(p[0] / W);
            }
            _ => {}
        }
    }

    fn shaken(&mut self, ctx: &mut Ctx) {
        ctx.feel(Haptic::Firm);
        self.sky.shake();
        if let Some((swarm, mut w)) = self.world(0.0) {
            swarm.gust(&mut w);
        }
    }

    fn update(&mut self, _ctx: &mut Ctx, _t: f64, dt: f64) {
        let dt = dt.clamp(0.0, 0.1) as f32;
        // its own clock, from when it opened: inside Terra the host's clock started long before
        self.t += dt as f64;
        self.step(dt);
        let flying = self.swarm.as_ref().map(|s| s.flying()).unwrap_or(0.0);
        self.ears.flying.set(flying);
        self.ears.gust.set(self.sky.gust);
        self.ears.gust_dir.set(self.sky.gust_dir);
        self.ears.sun.set(self.sky.sun());
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        let scene = (self.t * SCENE_RATE).floor() as i64;
        let fly = (self.t * FLY_RATE).floor() as i64;
        let redraw = scene != self.drawn.0;
        if let Some(swarm) = &self.swarm {
            if redraw {
                self.figures
                    .scene(swarm, &self.sky, &self.grove, scene as u32);
                self.pencil
                    .scene(&ctx.gpu, &self.figures.cels, &self.figures.haze);
            }
            if fly != self.drawn.1 {
                self.figures.flying(swarm);
                self.pencil.flying(&ctx.gpu, &self.figures.flying);
            }
        }
        self.drawn = (scene, fly);
        let u = self.uniform(ctx);
        self.pencil
            .draw(&ctx.gpu, target, [ctx.width, ctx.height], &u, redraw);
    }

    fn synth(&mut self) -> Option<Box<dyn toy_kit::Synth>> {
        Some(Box::new(sound::Sound::new(self.ears.clone())))
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        vec![
            ("left-boughs".into(), self.screen([95.0, 330.0])),
            ("right-boughs".into(), self.screen([355.0, 250.0])),
            ("stream".into(), self.screen([200.0, 778.0])),
        ]
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let a = self.screen([300.0, 230.0]);
        let b = self.screen([90.0, 380.0]);
        Some(info::Demo::new(
            "Monarchs wintering at El Rosario. Drag the sun.",
            vec![info::Stroke::drag(0.5, 1.6, a, b)],
        ))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "The Man Who Planted Trees",
            maker: "Frédéric Back",
            place: "Société Radio-Canada, Montreal",
            year: 1987,
        })
    }

    fn museum(&self) -> Vec<toy_kit::info::Exhibit> {
        crate::museum()
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::new(
            &[
                "Millions of monarchs winter on these firs. Below about 13 °C they cannot fly.",
                "In sun they warm in a minute and pour off into the light. A cloud sends them up, to cluster again in shade.",
                "Drag to move the sun; shake for a cold gust. The rules are above.",
            ],
            "",
        ))
    }

    fn origins(&self) -> Option<info::Rules> {
        Some(info::Rules::new(
            &[
                "Each autumn they come from the eastern United States and Canada to a few mountains in Mexico, and stay until March.",
                "In 1992 Calvert, Brower and Lawton counted them in the air as a cloud crossed Sierra Chincua: 13 flying in the sun, 881 under the cloud.",
                "A basking monarch moved into shade fell from 29 °C to below flying temperature in under seven minutes.",
            ],
            "",
        ))
    }

    fn switches(&self) -> Vec<Switch> {
        Switch::all(&RULES, &self.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(o) = self.on.get_mut(i) {
            *o = on;
        }
        if let Some(s) = self.swarm.as_mut() {
            s.set(i, on);
        }
    }
}

toy_kit::ios_shell!(Monarchs);

/// The museum card (`Toy::museum`), and where each label comes from for its wing's globe in Terra.
pub fn museum() -> Vec<toy_kit::info::Exhibit> {
    use toy_kit::info::Exhibit;
    vec![
        Exhibit::look(
            "The Man Who Planted Trees",
            "Frédéric Back, Radio-Canada, Montreal, 1987",
            "About 20,000 drawings, coloured pencil straight onto frosted cels, each fading into the next.",
        ).at(-73.57, 45.50)
        .see("See it at Radio-Canada", "https://ici.radio-canada.ca/recit-numerique/3815/frederic-back-biographie-film-animation-realisateur-illustrateur-archives"),
        Exhibit::sound(
            "The film's track",
            "Normand Roger, with Denis L. Chartrand, Radio-Canada, 1987",
            "A sparse score that melts into the wind; footsteps, insects and little bells tell the story. Heard here on a 1983 FM synthesizer.",
        ).at(-73.57, 45.50)
        .see("Read about Back's films at Radio-Canada", "https://ici.radio-canada.ca/recit-numerique/3815/frederic-back-biographie-film-animation-realisateur-illustrateur-archives"),
        Exhibit::real(
            "Counting the monarchs in their winter firs",
            "Wayne Thogmartin and others, 2017",
            "Counted on the oyamel firs: 6.9 to 60.9 million monarchs to a hectare.",
        ).at(-91.25, 43.80)
        .see("Read the study", "https://pmc.ncbi.nlm.nih.gov/articles/PMC5408724/"),
        Exhibit::place(
            "El Rosario sanctuary",
            "Ocampo, Michoacán, Mexico",
            "From November to March they fill the fir forests of El Rosario, Sierra Chincua and Senguio.",
        )
        .see("Plan a visit with Visit Mexico", "https://visitmexico.com/en/actividad/616/santuarios-de-la-mariposa-monarca"),
    ]
}
