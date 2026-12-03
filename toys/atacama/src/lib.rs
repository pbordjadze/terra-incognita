//! Atacama (a working title): the desierto florido south of Copiapó, Chile. The driest desert holds
//! seeds and bulbs in its sand for years; after a rare rain (in an El Niño year) they wake, each kind on
//! its own clock, and the plain blooms in a wave over weeks, pink and purple and yellow, bees come, and it
//! dries back to sand, leaving seed for the next (`bloom.rs`). A finger on the plain brings a cloud over it
//! that rains where the finger is; a swipe across the sky is a gust that blows the seeds on.
//!
//! Cut from card as Quirino Cristiani cut his figures in Buenos Aires (El Apóstol, 1917; Peludópolis,
//! 1931): drawn in black line on white card, cut out, the moving parts sewn on with thread and the
//! changing ones cut several times and swapped (`figures.rs`, `cut.rs`); shot under the stand's camera on
//! orthochromatic film, printed toned and tinted (`camera.rs`, `print.wgsl`); its sound a disc of 1931
//! carrying the Norte Chico's chino flutes and drums (`sound.rs`).

pub mod bloom;
pub mod camera;
pub mod cut;
pub mod figures;
pub mod guanaco;
pub mod scene;
pub mod sound;

use bloom::{Desert, Event, NZ};
use camera::Camera;
use cut::Stand;
use scene::{Layout, Shot};
use toy_kit::chrome::Haptic;
use toy_kit::info::{Demo, Rules, Stroke, Style};
use toy_kit::switches::Switch;
use toy_kit::{Ctx, Phase, PointerEvent, Synth, Toy};

/// The Parque Nacional Desierto Florido, 30 km south of Copiapó (lon, lat; approximate).
pub const PLACE: (f64, f64) = (-70.36, -27.6);
pub const SEED: u32 = 0x1917_a7ac;

const FINGERS: usize = 5;

struct Finger {
    id: u64,
    sky: bool,
    last: [f64; 2],
    last_t: f64,
}

pub struct Atacama {
    desert: Desert,
    guanaco: guanaco::Guanaco,
    camera: Camera,
    stand: Stand,
    work: Vec<[f32; 2]>,
    sound: sound::Sound,
    fingers: Vec<Finger>,
    at: Layout,
    ppp: f64,
    t: f64,
    steady: bool,
    laid: Option<i64>,
}

impl Atacama {
    fn layout(ctx: &Ctx) -> Layout {
        Layout::of(ctx.width as f32, ctx.height as f32, ctx.ppp as f32)
    }

    /// The desert as it opens: a rain fell on the middle of the plain some days ago and the bloom is
    /// spreading out from it; an older patch nearer is going over.
    fn opening(seed: u32) -> Desert {
        let mut d = Desert::new(seed);
        // the season's first rain, a week ago, over the far and middle plain, unevenly: it is in
        // bloom in great patches
        d.soak_by(|u, row| {
            let patchy = 0.55 + 0.45 * ((u * 9.0 + row * 0.7).sin() * (row * 0.45 - u * 4.0).cos());
            let edge = ((row - 6.0) / 4.0 + 0.3 * (u * 11.0).sin()).clamp(0.0, 1.0);
            13.0 * patchy * edge
        });
        for _ in 0..200 {
            d.step(1.0 / 30.0);
        }
        // a second rain, days ago, on the near plain, heaviest on the left and thinning to nothing at
        // the right: the seeds wake first where it was wettest, so the bloom runs across the
        // foreground from left to right in the first seconds; the right is left bare for a finger
        d.soak_by(|u, row| {
            let wobble =
                1.0 + 0.18 * (u * 13.0 + row * 0.9).sin() + 0.1 * (row * 2.3 - u * 5.0).cos();
            let reach = ((u / 0.72).powi(2) + (row / 9.5).powi(2)).sqrt() * wobble;
            let k = (1.0 - reach).max(0.0);
            19.0 * k * k.sqrt()
        });
        for _ in 0..60 {
            d.step(1.0 / 30.0);
        }
        d.events.clear();
        d
    }

    fn tell(&mut self, ctx: &mut Ctx) {
        let ears = &self.sound.0;
        let mut opened = 0.0f32;
        let mut feel = None;
        for e in &self.desert.events {
            match e {
                Event::Opened { row, .. } => {
                    // the near ones are heard, the far carpet only as the drum's weight
                    if *row < 12.0 {
                        opened += 1.0;
                    }
                }
                Event::Visit { .. } => ears.visits.add(1.0),
                Event::Rain { .. } => {
                    ears.began.add(1.0);
                    feel = Some(Haptic::Tick);
                }
            }
        }
        if opened > 0.0 {
            ears.opened.add(opened.min(3.0));
        }
        if let Some(h) = feel {
            ctx.feel(h);
        }
        self.desert.events.clear();
        let rain = self
            .desert
            .clouds
            .iter()
            .map(|c| c.rain)
            .fold(0.0, f32::max);
        ears.rain.set(rain);
        ears.wind.set(self.desert.wind);
        ears.bees.set(self.desert.bees.len() as f32);
        ears.bloom
            .set((self.desert.open_count() as f32 / 900.0).min(1.0));
    }
}

impl Toy for Atacama {
    // (the film's print pipeline is made on a thread of its own: toy_kit::film)
    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.camera.ready()
    }

    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        Ok(Atacama {
            camera: Camera::new(&ctx.gpu, [ctx.width, ctx.height], ctx.ppp as f32),
            stand: Stand::new(ctx.ppp as f32),
            work: Vec::with_capacity(64),
            desert: Self::opening(SEED),
            guanaco: guanaco::Guanaco::default(),
            sound: sound::Sound::default(),
            fingers: Vec::with_capacity(FINGERS),
            at: Self::layout(ctx),
            ppp: ctx.ppp,
            t: 0.0,
            steady: ctx.reduce_motion,
            laid: None,
        })
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.at = Self::layout(ctx);
        self.ppp = ctx.ppp;
        self.stand = Stand::new(ctx.ppp as f32);
        self.camera
            .resize(&ctx.gpu, [ctx.width, ctx.height], ctx.ppp as f32);
        self.laid = None;
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.steady = ctx.reduce_motion;
    }

    fn pointer(&mut self, _ctx: &mut Ctx, e: PointerEvent) {
        let k = self.ppp as f32;
        let q = [e.x as f32 * k, e.y as f32 * k];
        if !(q[0].is_finite() && q[1].is_finite()) {
            return;
        }
        match e.phase {
            Phase::Down => {
                if self.fingers.len() >= FINGERS || self.fingers.iter().any(|f| f.id == e.id) {
                    return;
                }
                let sky = q[1] < self.at.hor;
                if !sky {
                    let (u, row) = self.at.unground(q);
                    self.desert.cloud(u, row, Some(e.id), 1.0);
                }
                self.fingers.push(Finger {
                    id: e.id,
                    sky,
                    last: [e.x, e.y],
                    last_t: e.t,
                });
            }
            Phase::Move => {
                let Some(f) = self.fingers.iter_mut().find(|f| f.id == e.id) else {
                    return;
                };
                if f.sky {
                    // a swipe across the sky: the wind, as hard as the swipe is fast
                    let dt = (e.t - f.last_t).max(1e-3);
                    let v = ((e.x - f.last[0]) / dt) as f32;
                    if v.is_finite() {
                        let gust = (v / 120.0).clamp(-4.0, 4.0);
                        self.desert.push += (gust - self.desert.push) * 0.3;
                    }
                } else {
                    let (u, row) = self.at.unground(q);
                    self.desert.move_cloud(e.id, u, row);
                }
                f.last = [e.x, e.y];
                f.last_t = e.t;
            }
            Phase::Up | Phase::Cancel => {
                if let Some(i) = self.fingers.iter().position(|f| f.id == e.id) {
                    self.fingers.swap_remove(i);
                }
                self.desert.let_go(e.id);
            }
        }
    }

    fn update(&mut self, ctx: &mut Ctx, _t: f64, dt: f64) {
        let dt = if dt.is_finite() {
            dt.clamp(0.0, 0.1)
        } else {
            0.0
        };
        self.t += dt;
        self.at = Self::layout(ctx);
        self.desert.step(dt as f32);
        self.guanaco.step(&self.desert, dt as f32);
        self.tell(ctx);
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        let Some(d) = self.camera.due(&ctx.gpu, target, self.t) else {
            return;
        };
        // the animator moves the pieces every second exposure
        if self.laid.is_none_or(|l| d / 2 != l / 2) {
            let shot = Shot {
                desert: &self.desert,
                guanaco: &self.guanaco,
                at: self.at,
                drawing: d,
            };
            shot.lay(&mut self.stand, &mut self.work);
            if std::env::var("ATACAMA_VERTS").is_ok() {
                eprintln!(
                    "verts {} idx {}",
                    self.stand.verts.len(),
                    self.stand.idx.len()
                );
            }
            self.camera.load(&ctx.gpu, &self.stand);
            self.laid = Some(d);
        }
        self.camera.expose(&ctx.gpu, target, d, self.steady);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn save(&self) -> Option<String> {
        None
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let k = self.ppp;
        if k <= 0.0 || !k.is_finite() {
            return Vec::new();
        }
        let pt = |q: [f32; 2]| [q[0] as f64 / k, q[1] as f64 / k];
        let a = &self.at;
        vec![
            ("near".into(), pt(a.ground(0.3, 2.0))),
            ("bare".into(), pt(a.ground(0.78, 3.5))),
            ("middle".into(), pt(a.ground(0.5, 8.0))),
            ("far".into(), pt(a.ground(0.2, 16.0))),
            ("sky".into(), pt([a.w * 0.2, a.hor * 0.6])),
            ("sky right".into(), pt([a.w * 0.8, a.hor * 0.6])),
        ]
    }

    fn demo(&self, _ctx: &Ctx) -> Option<Demo> {
        let a = self.anchors();
        let get = |n: &str| a.iter().find(|(k, _)| k == n).map(|(_, p)| *p);
        let (bare, sky, sky2) = (get("bare")?, get("sky")?, get("sky right")?);
        Some(Demo::new(
            "The Atacama in bloom. Hold to rain; swipe the sky.",
            vec![
                Stroke::hold(0.4, 2.4, bare),
                Stroke::drag(3.4, 0.6, sky, sky2),
            ],
        ))
    }

    fn rules(&self) -> Option<Rules> {
        Some(Rules::lines(&[
            "The driest desert, south of Copiapó. Where were these flowers last year?",
            "In the sand, as seeds, for years. A rare rain wakes them, each kind on its own clock. Bees carry pollen, and the wind blows the new seed on. The rules are above.",
            "Hold the ground to rain there. Swipe the sky for wind.",
        ]))
    }

    fn style(&self) -> Option<Style> {
        Some(Style {
            name: "Peludópolis",
            maker: "Quirino Cristiani",
            place: "Buenos Aires",
            year: 1931,
        })
    }

    fn switches(&self) -> Vec<Switch> {
        Switch::all(&bloom::RULES, &self.desert.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        self.desert.set(i, on);
    }

    fn museum(&self) -> Vec<toy_kit::info::Exhibit> {
        museum()
    }
}

/// The museum card's labels (every link fetched first: SOURCES.md).
fn museum() -> Vec<toy_kit::info::Exhibit> {
    use toy_kit::info::Exhibit;
    vec![
        Exhibit::look(
            "El Apóstol and Peludópolis",
            "Quirino Cristiani, Buenos Aires, 1917 and 1931",
            "Figures drawn on card, cut out, their joints sewn with thread, shot a frame at a time. Fire took both films.",
        )
        .see("Read about Peludópolis", "https://en.wikipedia.org/wiki/Pelud%C3%B3polis"),
        Exhibit::sound(
            "Baile chino",
            "The drums and flutes of Chile's Norte Chico, on a 1931 sound-on-disc",
            "Each flower that opens blows a flute, two rows answering. The rain is a roll on the drum.",
        )
        .see("Read about it at UNESCO", "https://ich.unesco.org/en/RL/baile-chino-00988"),
        Exhibit::real(
            "Flower colouring in the Atacama's massive blooms",
            "Martínez-Harms and others, Frontiers in Ecology and Evolution, 2022",
            "One flower, the pata de guanaco, in great purple patches and yellow ones. Where they meet, pink and white.",
        )
        .see(
            "Read the paper",
            "https://www.frontiersin.org/articles/10.3389/fevo.2022.957318/full",
        ),
        Exhibit::place(
            "Desierto Florido National Park",
            "September to November, in a rainy year",
            "30 km south of Copiapó. Keep to the tracks, and pick nothing.",
        )
        .see(
            "Plan a visit with Chile's tourism board",
            "https://chile.travel/en/blog/flowering-desert-the-driest-in-the-world-fills-with-flowers-in-spring/",
        ),
    ]
}

impl Atacama {
    /// The desert, for the tests.
    pub fn desert(&self) -> &Desert {
        &self.desert
    }
    /// How far the near rows reach (rows), for the plans.
    pub fn rows() -> usize {
        NZ
    }
}

toy_kit::ios_shell!(Atacama);
