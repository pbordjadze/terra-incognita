//! Acqua Alta (a working title): the high water coming up in Piazza San Marco, Venice, on the night of
//! November 12, 2019 and the week after, shown as Émile Reynaud showed his Pantomimes lumineuses at the
//! Musée Grévin in 1892 with his Théâtre Optique: a painted glass of the Piazza thrown by one lantern
//! (`data/slide.png`), and over it a band of hand-painted squares thrown by a second through a mirror drum
//! (`band.rs`, `scene.rs`, `project.rs`), to a piano and to effects the band itself set off (`sound.rs`).
//!
//! The water is the real sea at the lagoon's mouth that week (`tide.rs`), passed on through the lagoon to
//! the Piazza, where it comes up through the drains before it comes over the quay (`water.rs`); the people
//! cross on the boards or wade, the pigeons go up (`crowd.rs`). A held finger blows the sirocco up the
//! Adriatic: the water chops, umbrellas turn inside out, and the sea piles up.

pub mod band;
pub mod crowd;
pub mod figure;
pub mod piano;
pub mod pigeon;
pub mod post;
pub mod project;
pub mod scene;
pub mod sound;
pub mod tide;
pub mod view;
pub mod water;

use band::Square;
use crowd::Crowd;
use project::{fit, Projector, Uniform};
use scene::{Decor, Scene};
use sound::{Cue, Sound};
use tide::{Record, Water};
use toy_kit::gpu::textures::{decode, Pixels};
use toy_kit::later::Later;
use toy_kit::{info, Ctx, Phase, PointerEvent, Synth, Toy};
use water::Ground;

/// Where it is: Piazza San Marco (lon, lat).
pub const PLACE: (f64, f64) = (12.3388, 45.4341);
/// Drawings a second on the band (Reynaud cranked by hand; about this).
const BAND_HZ: f64 = 12.0;

struct Finger {
    id: u64,
    last: [f64; 2],
    rush: f64,
}

pub struct Acqua {
    record: Record,
    water: Water,
    ground: Ground,
    crowd: Crowd,
    /// The slide and what is made from it, off the frame (`Slide`): `warm` waits for it.
    slide: Later<Slide>,
    square: Square,
    depth: Vec<f32>,
    rgba: Vec<u8>,
    /// the square before, and which band frame each slot holds on the GPU
    prev: Vec<u8>,
    /// the square being painted, in slices (`stage` the next), and whether to print their cost
    next: Vec<u8>,
    stage: usize,
    timing: bool,
    held: [u32; 2],
    /// The two squares painted before the first frame (in `warm`'s slices, not at the touch).
    primed: u8,
    /// which band slot is newest, and the band's frame count and when it last turned
    slot: usize,
    frame: u32,
    turned: f64,
    on: [bool; 3],
    finger: Option<Finger>,
    /// the finger's wind (0..1), and the wind that blows (with that night's own storm)
    push: f64,
    wind: f64,
    sound: Sound,
    t: f64,
    reduce: bool,
    size_pt: [f64; 2],
}

/// The lantern slide decoded and what is made from it: the décor's glass the water reflects, and the
/// projector (its pipeline). Made on a thread of its own while the card rises: at the touch they took about
/// 60 ms of the opening, now held to 80 ms by the monkey.
struct Slide {
    decor: Decor,
    projector: Projector,
}

impl Slide {
    fn make(gpu: &toy_kit::Gpu, png: &[u8]) -> Slide {
        // (a bundled picture that won't decode is a broken build: a black slide, logged, not an abort)
        let px = decode(png, 4).unwrap_or_else(|e| {
            toy_kit::log(&format!("acquaalta: slide.png won't decode: {e:#}"));
            Pixels {
                width: 2,
                height: 2,
                channels: 4,
                data: vec![0; 16],
            }
        });
        Slide {
            decor: Decor::from_slide(px.width, px.height, &px.data),
            projector: Projector::new(gpu, &px),
        }
    }
}

/// Seconds of work since `start`, on the clock that moves within a frame (`toy_kit::work_clock`; the
/// wall clock on the web is the frame's, so measured against it every stage looked free and a frame painted
/// a whole square: 26 ms typical frames there). None in the headless check, which paints all at once.
fn spent(start: Option<f64>) -> Option<f64> {
    Some(toy_kit::work_clock()? - start?)
}

impl Acqua {
    /// Paints the next slice of the coming square (`scene::STAGES` of them, then its finish); false once
    /// the square is ready.
    fn step(&mut self) -> bool {
        if self.stage > scene::STAGES {
            return false;
        }
        let next = self.frame.wrapping_add(1);
        let t0 = toy_kit::wall_clock();
        self.slide.wait();
        let scene = Scene {
            ground: &self.ground,
            crowd: &self.crowd,
            decor: &self.slide.get().expect("the slide, made by wait").decor,
            wind: self.wind as f32,
            drains: self.on[1],
            frame: next,
        };
        if self.stage < scene::STAGES {
            scene::paint(&mut self.square, &scene, &mut self.depth, self.stage);
        } else {
            self.square.finish(next, &mut self.next);
        }
        if self.timing {
            eprintln!(
                "stage {} {:.1} ms",
                self.stage,
                // wall-ok: ACQUA_TIME's print, read by hand natively (work_clock is None in the headless check)
                (toy_kit::wall_clock() - t0) * 1e3
            );
        }
        self.stage += 1;
        true
    }

    /// The painted square goes up on the drum, the one before it stays in the other slot.
    fn swap(&mut self) {
        self.frame = self.frame.wrapping_add(1);
        std::mem::swap(&mut self.prev, &mut self.rgba);
        std::mem::swap(&mut self.rgba, &mut self.next);
        self.slot = 1 - self.slot;
        self.stage = 0;
    }

    fn cue(&self) -> Cue {
        let deep = self.ground.depth(0.0, 9.0);
        Cue {
            wind: self.wind as f32,
            push: self.push as f32,
            held: self.finger.is_some(),
            level: self.water.level as f32,
            deep: deep / 100.0,
            bubbling: self.ground.bubbling(),
            walkers: self.crowd.people.len() as f32,
        }
    }
}

impl Toy for Acqua {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let record = Record::read(&ctx.assets.read("tide.bin")?)?;
        let slide = {
            let (gpu, png) = (ctx.gpu.clone(), ctx.assets.read("slide.png")?);
            Later::new(move || Slide::make(&gpu, &png))
        };
        let water = Water::new(&record);
        let mut ground = Ground::new();
        ground.settle(water.level);
        Ok(Acqua {
            record,
            water,
            ground,
            crowd: Crowd::new(),
            slide,
            square: Square::new(),
            depth: Vec::new(),
            rgba: vec![0; band::N * band::N * 4],
            prev: vec![0; band::N * band::N * 4],
            next: vec![0; band::N * band::N * 4],
            stage: 0,
            timing: std::env::var("ACQUA_TIME").is_ok(),
            held: [u32::MAX; 2],
            primed: 0,
            slot: 0,
            frame: 0,
            turned: 0.0,
            on: [true; 3],
            finger: None,
            push: 0.0,
            wind: 0.0,
            sound: Sound::default(),
            t: 0.0,
            reduce: ctx.reduce_motion,
            size_pt: ctx.points(),
        })
    }

    // both slots hold a drawing before the first frame: the slide made, then two squares painted, a few
    // milliseconds of stages a slice
    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        if !self.slide.ready() {
            return false;
        }
        let t0 = toy_kit::work_clock();
        while self.primed < 2 {
            while self.step() {
                if spent(t0).is_some_and(|s| s > 0.006) {
                    return false;
                }
            }
            self.swap();
            self.primed += 1;
        }
        true
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size_pt = ctx.points();
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.reduce = ctx.reduce_motion;
    }

    fn pointer(&mut self, _ctx: &mut Ctx, e: PointerEvent) {
        match e.phase {
            Phase::Down => {
                if self.finger.is_none() {
                    self.finger = Some(Finger {
                        id: e.id,
                        last: [e.x, e.y],
                        rush: 0.0,
                    });
                }
            }
            Phase::Move => {
                if let Some(f) = self.finger.as_mut().filter(|f| f.id == e.id) {
                    let d = ((e.x - f.last[0]).powi(2) + (e.y - f.last[1]).powi(2)).sqrt();
                    f.rush = (f.rush + d / self.size_pt[0].max(1.0) * 2.0).min(1.0);
                    f.last = [e.x, e.y];
                }
            }
            _ => {
                if self.finger.as_ref().is_some_and(|f| f.id == e.id) {
                    self.finger = None;
                }
            }
        }
    }

    fn update(&mut self, _ctx: &mut Ctx, t: f64, dt: f64) {
        self.t = t;
        let dt = dt.min(0.1);
        // the finger's sirocco: rises while held (faster when it sweeps), dies away after
        let want = match self.finger.as_mut() {
            Some(f) => {
                f.rush *= (-dt * 2.0).exp();
                0.75 + 0.25 * f.rush
            }
            None => 0.0,
        };
        let rate = if want > self.push { 2.6 } else { 0.9 };
        self.push += (want - self.push) * (dt * rate).min(1.0);
        let story = tide::storm(self.record.fold(self.water.m));
        self.wind = self.push.max(story * 0.95);
        let dm = dt * self.water.pace(self.finger.is_some());
        self.water.run(&self.record, dm, self.push, self.on, t);
        self.ground.run(dm, self.water.level, self.on[1]);
        self.crowd.update(
            dt as f32,
            &self.ground,
            self.water.level as f32,
            self.wind as f32,
        );
        if let Some(n) = self.water.sound.take() {
            self.sound.sirens(n);
        }
        if let Some(up) = self.water.gates_moved.take() {
            self.sound.gates(up);
        }
        if self.crowd.flushed {
            self.sound.flush();
        }
        if self.crowd.laid {
            self.sound.thump();
        }
        self.sound.set(self.cue());
        if std::env::var("ACQUA_LOG").is_ok() && (t * 2.0).floor() != ((t - dt) * 2.0).floor() {
            let (d, h, m) = self.water.story_clock(&self.record);
            eprintln!(
                "t {t:5.1} nov {d} {h:02}:{m:02} level {:5.1} forecast {:5.1} wind {:.2} gates {} people {} near {:.1}",
                self.water.level,
                self.water.forecast,
                self.wind,
                self.water.gates,
                self.crowd.people.len(),
                self.ground.depth(0.0, 7.0)
            );
        }
        // the band turns on at its own pace (Reduce Motion: slower, and no cross-fade flicker), once the
        // next square is painted: on a slow phone the drum waits for it, and the band runs slower
        let hz = if self.reduce { BAND_HZ * 0.5 } else { BAND_HZ };
        if t - self.turned >= 1.0 / hz && self.stage > scene::STAGES {
            self.turned = t - (t - self.turned) % (1.0 / hz);
            self.swap();
        }
        // then as many slices of the next as fit in a quarter of the frame (never past 4 ms)
        let budget = (dt * 0.25).clamp(0.002, 0.004);
        let t0 = toy_kit::work_clock();
        let mut n = 0.0;
        while self.step() {
            n += 1.0;
            if spent(t0).is_some_and(|spent| spent + spent / n > budget) {
                break;
            }
        }
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        // the newest square in its slot and the one before in the other, whatever drew in between
        let (new, old) = (self.slot, 1 - self.slot);
        self.slide.wait();
        let projector = &self.slide.get().expect("the slide, made by wait").projector;
        if self.held[new] != self.frame {
            projector.upload(&ctx.gpu, new, &self.rgba);
            self.held[new] = self.frame;
        }
        if self.held[old] != self.frame.wrapping_sub(1) {
            projector.upload(&ctx.gpu, old, &self.prev);
            self.held[old] = self.frame.wrapping_sub(1);
        }
        let size = [ctx.width as f32, ctx.height as f32];
        let (scale, off) = fit(size);
        let hz = if self.reduce { BAND_HZ * 0.5 } else { BAND_HZ };
        let k = ((self.t - self.turned) * hz).clamp(0.0, 1.0) as f32;
        // the drum passes from one mirror to the next: the old drawing gives way in the first moment
        let mix_ab = if self.reduce {
            1.0
        } else {
            (k / 0.12).min(1.0)
        };
        let between = if self.reduce {
            1.0
        } else {
            1.0 - 0.07 * (1.0 - (k * 2.0 - 1.0).abs()).powi(4)
        };
        let jit = |f: u32| {
            let h = |n: u32| (band::hash(f, n) - 0.5) * 0.0014;
            [h(1), h(2)]
        };
        let flick = |n: u32| {
            let s = self.t * 7.3 + n as f64;
            1.0 + 0.018 * ((s.sin() * (s * 2.7).sin()) as f32)
                + 0.01 * (band::hash(self.frame, n) - 0.5)
        };
        let u = Uniform {
            size,
            scale,
            time: self.t as f32,
            off,
            mix_ab,
            reduce: self.reduce as u8 as f32,
            jit_a: jit(self.frame.wrapping_sub(1)),
            jit_b: jit(self.frame),
            lamp_bg: [1.0, 0.9, 0.74, 1.0],
            lamp_fig: [1.06, 0.98, 0.86, 1.0],
            sq: [view::SQ0[0], view::SQ0[1], view::SQ, view::SW],
            misc: [view::SH, flick(3), flick(5), between],
        };
        projector.draw(&ctx.gpu, target, self.slot, &u);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let s = self.size_pt;
        Some(info::Demo::new(
            "Venice floods. Hold to blow the sirocco.",
            vec![info::Stroke::hold(0.4, 2.4, [s[0] * 0.62, s[1] * 0.3])],
        ))
    }

    fn museum(&self) -> Vec<toy_kit::info::Exhibit> {
        crate::museum()
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "At about 80 cm the lagoon comes up through the drains of Piazza San Marco, Venice's lowest ground.",
            "A sirocco up the Adriatic piles sea on the tide. At 110 cm the sirens sound one tone, then one higher for each 10 cm more.",
            "Hold anywhere to blow it. The rules are above.",
        ]))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "Théâtre Optique",
            maker: "Émile Reynaud",
            place: "Musée Grévin, Paris",
            year: 1892,
        })
    }

    fn switches(&self) -> Vec<toy_kit::switches::Switch> {
        toy_kit::switches::Switch::all(&tide::RULES, &self.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(o) = self.on.get_mut(i) {
            *o = on;
        }
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let s = self.size_pt;
        vec![
            ("sky".into(), [s[0] * 0.6, s[1] * 0.3]),
            ("water".into(), [s[0] * 0.5, s[1] * 0.8]),
        ]
    }
}

toy_kit::ios_shell!(Acqua);

/// The museum card (`Toy::museum`), and where each label comes from for its wing's globe in Terra.
pub fn museum() -> Vec<toy_kit::info::Exhibit> {
    use toy_kit::info::Exhibit;
    vec![
        Exhibit::look(
            "Pantomimes lumineuses",
            "Émile Reynaud, Théâtre Optique, Musée Grévin, Paris, 1892",
            "Figures painted on gelatine squares along a band, thrown by a mirror drum onto a painted background.",
        ).at(2.35, 48.86)
        .see("See Chéret's poster for the show", "https://collection.sciencemuseumgroup.org.uk/objects/co18589/poster-for-pantomimes-lumineuses"),
        Exhibit::sound(
            "Gaston Paulin at the piano",
            "Musée Grévin, Paris, 1892 to 1900",
            "Paulin wrote each show's music and played it live. Tabs on the band set off its effects.",
        ).at(2.35, 48.86)
        .see("Read about the Théâtre Optique", "https://en.wikipedia.org/wiki/Th%C3%A9%C3%A2tre_Optique"),
        Exhibit::real(
            "The high water of 12 November 2019",
            "Venice, 12 November 2019",
            "A spring tide, the sirocco and a storm's winds together brought the sea to 1.87 metres.",
        ).at(12.34, 45.44)
        .see("See the night in pictures", "https://www.aljazeera.com/gallery/2019/11/13/in-pictures-venice-flooded-by-record-high-tide"),
        Exhibit::place(
            "Piazza San Marco, Venice",
            "Mostly in autumn and winter",
            "The city's lowest ground. The sea comes up here first, through the drains.",
        )
        .see("Read about the Piazza", "https://en.wikipedia.org/wiki/Piazza_San_Marco"),
    ]
}
