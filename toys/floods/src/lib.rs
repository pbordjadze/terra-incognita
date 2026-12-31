//! The Floods (a working title): the Niger at Niamey, Niger, from the right bank across to the town, the
//! Kennedy bridge downstream. The river floods twice a year (`river.rs`): the red flood of the Sahel's own
//! rains in August and September, then the black flood from the rains on Guinea's highlands, held back for
//! months by the inland delta in Mali and arriving in winter. It opens in mid-July at low water, a moment
//! before the rains' first storm sends its red water in and the river rises, pirogues poling against it. A finger brings rain: on the near bank
//! a storm whose red runoff pours into the river at once, in the sky far upstream a rain whose dark water
//! you watch come down the river seconds later.
//!
//! Drawn as Moustapha Alassane drew Niger's and sub-Saharan Africa's first animated film, *La Mort de
//! Gandji* (1965): still drawings on paper photographed on an animation stand, with the moving lines (his
//! frogs' limbs) drawn in pen straight onto the film strip over them, frame by frame, and at the end
//! scratched through it (`camera.rs`, `pen.rs`, `figures.rs`, `weather.rs`). Its sound is a 1965 optical
//! track with Niger's calabash and goje fiddle on it (`sound.rs`).

pub mod camera;
pub mod figures;
pub mod pen;
pub mod river;
pub mod scene;
pub mod sky;
pub mod sound;
pub mod weather;

use camera::{Camera, Shot};
use figures::{Beat, Figures};
use pen::{Pen, Rng};
use river::{Event, River};
use scene::Layout;
use toy_kit::chrome::Haptic;
use toy_kit::info::{Demo, Rules, Stroke, Style};
use toy_kit::paint::Painter;
use toy_kit::switches::Switch;
use toy_kit::{Ctx, Phase, PointerEvent, Synth, Toy};

/// The river at Niamey by the Kennedy bridge (lon, lat).
pub const PLACE: (f64, f64) = (2.1105, 13.5059);
const SEED: u32 = 0x1965_0a1a;

/// Drawings a second (each shot twice: on twos), frames a second.
const DRAWINGS: f64 = 12.0;
const FRAMES: f64 = 24.0;
/// The most fingers raining at once.
const FINGERS: usize = 5;

struct Finger {
    id: u64,
    near: bool,
}

pub struct Floods {
    river: River,
    figs: Figures,
    camera: Camera,
    painter: Painter,
    sound: sound::Sound,
    fingers: Vec<Finger>,
    at: Layout,
    size: [u32; 2],
    ppp: f64,
    t: f64,
    still: bool,
    drawing: i64,
    drawn: Option<i64>,
    /// The dyes' texels, kept so a drawing allocates nothing.
    dyes: Vec<u8>,
}

impl Floods {
    fn layout(&self) -> Layout {
        Layout::of(
            self.size[0] as f32,
            self.size[1] as f32,
            self.ppp as f32,
            self.river.level,
        )
    }

    /// Whether a finger at `y` (px) rains near (the river and the near bank) or far upstream (the sky).
    fn near(&self, y: f32) -> bool {
        y > self.at.far_shore
    }

    fn tell(&mut self, ctx: &mut Ctx) {
        let mut strongest: Option<Haptic> = None;
        let mut feel = |h: Haptic| {
            if strongest.is_none_or(|s| (h as u8) > (s as u8)) {
                strongest = Some(h);
            }
        };
        for e in self.river.events.drain(..) {
            match e {
                Event::Rain { near, .. } => {
                    self.sound.hit(sound::Hit::Rain { near });
                }
                Event::Thunder(v) => {
                    self.sound.hit(sound::Hit::Thunder(v));
                    if v > 0.7 {
                        feel(Haptic::Soft);
                    }
                }
                Event::Dark => self.sound.hit(sound::Hit::Dark),
            }
        }
        for b in self.figs.beats.drain(..) {
            match b {
                Beat::Stroke { boat, near, .. } => {
                    self.sound.hit(sound::Hit::Stroke { boat, near })
                }
                Beat::Croak { frog, .. } => self.sound.hit(sound::Hit::Croak {
                    pitch: [0.2, 0.7, 0.45][frog % 3],
                }),
                Beat::Hop { .. } => self.sound.hit(sound::Hit::Hop),
                Beat::Splash { .. } => self.sound.hit(sound::Hit::Splash),
            }
        }
        if let Some(h) = strongest {
            ctx.feel(h);
        }
        let (red, dark) = self.river.at_gauge();
        let e = &self.sound.0;
        e.level.set(self.river.level);
        e.red.set(red);
        e.dark.set(dark);
        e.rain.set(self.river.rain_near());
        e.far.set(self.river.rain_far());
        e.coming.set(self.river.coming());
    }

    /// The river's dyes for the paper's cels, and the strip (the ink), for drawing `d`.
    fn draw_sheets(&mut self, ctx: &mut Ctx, d: i64) {
        let at = self.at;
        let k = at.k;
        let seed = if self.still { 7 } else { d as u64 };
        // the river's two dyes for the cels the camera paints
        self.dyes.clear();
        for j in 0..river::NY {
            for i in 0..river::NX {
                let (r, dk) = self.river.dye(i, j);
                self.dyes
                    .extend([(r * 255.0) as u8, (dk * 255.0) as u8, 0, 255]);
            }
        }
        self.camera.dye(&ctx.gpu, &self.dyes);
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        {
            // drawn on paper once and photographed: the same line every frame
            let mut pen = Pen::new(&mut self.painter, 0x7071, 0.35 * k, k);
            sky::sky(&mut pen, &at, self.t, &self.river);
            // the town's own sheet: its houses and trees the same whatever the sky held
            pen.rng = Rng::new(0x7072);
            scene::town(&mut pen, &at);
            scene::bridge(&mut pen, &at, self.river.level);
            sky::grass(&mut pen, &at);
            scene::beached(&mut pen, &at);
            // drawn on the strip, frame by frame: never twice the same
            let mut pen = Pen::new(&mut self.painter, seed.wrapping_mul(31) + 5, 0.9 * k, k);
            sky::egrets(&mut pen, &at, self.t);
            weather::coming(&mut pen, &at, &self.river);
            weather::gust(&mut pen, &at, self.t);
            self.figs.draw_ripples(&mut pen, &at, &self.river);
            self.figs.draw_boats(&mut pen, &at, &self.river);
            self.figs.draw_frogs(&mut pen, &at);
            weather::storms(&mut pen, &at, &self.river);
        }
        self.painter.render(
            &ctx.gpu,
            &mut enc,
            &self.camera.ink.view,
            self.camera.size,
            Some([0.0; 4]),
        );
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn anchor_points(&self) -> Vec<(String, [f64; 2])> {
        let k = self.ppp;
        if k <= 0.0 {
            return Vec::new();
        }
        let at = &self.at;
        let pt = |x: f32, y: f32| [x as f64 / k, y as f64 / k];
        let bank = at.near_shore + (at.h - at.near_shore) * 0.55;
        let f = &self.figs.frogs[0];
        vec![
            ("sky".into(), pt(at.w * 0.3, at.far_top * 0.45)),
            ("upstream".into(), pt(at.w * 0.12, at.far_top * 0.6)),
            ("bank".into(), pt(at.w * 0.5, bank)),
            ("left bank".into(), pt(at.w * 0.25, bank)),
            (
                "river".into(),
                pt(at.w * 0.6, (at.far_shore + at.near_shore) * 0.5),
            ),
            ("frog".into(), pt(f.x * at.w, f.y.max(0.0))),
        ]
    }
}

impl Toy for Floods {
    // (the print's pipeline is made on a thread of its own: camera.rs)
    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.camera.ready()
    }

    fn museum(&self) -> Vec<toy_kit::info::Exhibit> {
        crate::museum()
    }

    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let size = [ctx.width.max(1), ctx.height.max(1)];
        let mut river = River::new(SEED);
        let mut figs = Figures::new();
        let at = Layout::of(size[0] as f32, size[1] as f32, ctx.ppp as f32, river.level);
        // half a second for the boats and frogs to settle before the first frame
        for _ in 0..30 {
            river.step(1.0 / 60.0);
            figs.step(1.0 / 60.0, &river, &at);
        }
        river.events.clear();
        figs.beats.clear();
        Ok(Floods {
            camera: Camera::new(&ctx.gpu, size),
            painter: Painter::new(&ctx.gpu),
            river,
            figs,
            sound: sound::Sound::default(),
            fingers: Vec::with_capacity(FINGERS),
            at,
            size,
            ppp: ctx.ppp,
            t: 0.0,
            still: ctx.reduce_motion,
            drawing: 0,
            drawn: None,
            dyes: Vec::with_capacity(river::NX * river::NY * 4),
        })
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size = [ctx.width.max(1), ctx.height.max(1)];
        self.ppp = ctx.ppp;
        self.camera.resize(&ctx.gpu, self.size);
        self.at = self.layout();
        self.drawn = None;
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.still = ctx.reduce_motion;
    }

    fn pointer(&mut self, _ctx: &mut Ctx, e: PointerEvent) {
        let k = self.ppp as f32;
        let (x, y) = (e.x as f32 * k, e.y as f32 * k);
        if !(x.is_finite() && y.is_finite()) {
            return;
        }
        let fx = (x / self.at.w).clamp(0.0, 1.0);
        match e.phase {
            Phase::Down => {
                if self.fingers.len() >= FINGERS || self.fingers.iter().any(|f| f.id == e.id) {
                    return;
                }
                let near = self.near(y);
                self.figs.startle([x, y], &self.at);
                self.river.rain(fx, near, 1.0, Some(e.id));
                self.fingers.push(Finger { id: e.id, near });
            }
            Phase::Move => {
                // the storm follows the finger along
                if let Some(f) = self.fingers.iter().find(|f| f.id == e.id) {
                    let near = f.near;
                    for s in self.river.storms.iter_mut() {
                        if s.held == Some(e.id) && s.near == near {
                            s.x = fx;
                        }
                    }
                }
            }
            Phase::Up | Phase::Cancel => {
                if let Some(i) = self.fingers.iter().position(|f| f.id == e.id) {
                    self.fingers.swap_remove(i);
                }
                self.river.release(e.id);
            }
        }
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        let dt = if dt.is_finite() {
            dt.clamp(0.0, 0.1)
        } else {
            0.0
        };
        self.t = t;
        self.river.step(dt as f32);
        self.at = self.layout();
        self.figs.step(dt as f32, &self.river, &self.at);
        self.tell(ctx);
        let rate = if self.still { DRAWINGS / 2.0 } else { DRAWINGS };
        self.drawing = (t * rate).floor() as i64;
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        if self.drawn != Some(self.drawing) {
            let d = self.drawing;
            self.draw_sheets(ctx, d);
            self.drawn = Some(d);
        }
        let at = &self.at;
        let (storm, storm_x) = self
            .river
            .storms
            .iter()
            .filter(|s| s.near)
            .map(|s| (s.rain(self.river.t), s.x))
            .fold((0.0f32, 0.5f32), |a, b| if b.0 > a.0 { b } else { a });
        let shot = Shot {
            size: [self.size[0] as f32, self.size[1] as f32],
            frame: ((self.t * FRAMES).floor() % 100_000.0) as f32,
            drawing: (self.drawing % 10_000) as f32,
            far_top: at.far_top,
            far_shore: at.far_shore,
            near_shore: at.near_shore,
            season: self.river.season(),
            ppp: at.k,
            still: if self.still { 1.0 } else { 0.0 },
            storm: storm.min(1.0),
            storm_x,
            low: ((2.1 - self.river.level) / 1.1).clamp(0.0, 1.0),
            _pad: [0.0; 3],
        };
        self.camera.print(&ctx.gpu, target, &shot);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn save(&self) -> Option<String> {
        Some(self.river.save())
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        self.river.restore(saved);
        self.at = self.layout();
        self.drawn = None;
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        self.anchor_points()
    }

    fn demo(&self, _ctx: &Ctx) -> Option<Demo> {
        let a = self.anchor_points();
        let get = |n: &str| a.iter().find(|(k, _)| k == n).map(|(_, p)| *p);
        let (sky, bank) = (get("sky")?, get("bank")?);
        Some(Demo::new(
            "The Niger at Niamey. Touch the sky, then the bank.",
            vec![Stroke::hold(0.4, 1.6, sky), Stroke::tap(3.2, bank)],
        ))
    }

    fn rules(&self) -> Option<Rules> {
        Some(Rules::lines(&[
            "The Niger floods Niamey twice a year. Why twice?",
            "Rain nearby runs straight off the bare ground, red with laterite, and the river rises in days.",
            "Rain on Guinea's highlands waits months in Mali's inland delta, then comes down dark in winter.",
            "Touch the bank to rain here, the sky to rain far upstream. Rain on a frog and it dives.",
            "The rules are above.",
]))
    }

    fn style(&self) -> Option<Style> {
        Some(Style {
            name: "La Mort de Gandji",
            maker: "Moustapha Alassane",
            place: "Niger",
            year: 1965,
        })
    }

    fn switches(&self) -> Vec<Switch> {
        Switch::all(&river::RULES, &self.river.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        self.river.set(i, on);
    }
}

toy_kit::ios_shell!(Floods);

/// The museum card (`Toy::museum`), and where each label comes from for its wing's globe in Terra.
pub fn museum() -> Vec<toy_kit::info::Exhibit> {
    use toy_kit::info::Exhibit;
    vec![
        Exhibit::look(
            "La Mort de Gandji",
            "Moustapha Alassane, Niger, 1965",
            "Africa's first animated film. The frogs sit still on paper; their legs were drawn in pen straight onto the film.",
        ).here()
        .see(
            "Watch it on the Criterion Channel",
            "https://www.criterionchannel.com/directed-by-moustapha-alassane",
        ),
        Exhibit::sound(
            "The goje and the calabash",
            "Zarma and Songhai music, on a 1965 optical track",
            "One horsehair string over a gourd, and an upturned calabash struck in two rhythms.",
        ).here()
        .see("Read about the goje", "https://en.wikipedia.org/wiki/Goje"),
        Exhibit::real(
            "The Niger's red floods at Niamey",
            "Casse, Gosset, Vischel, Quantin and Tanimoun, Hydrology and Earth System Sciences, 2016",
            "Rain nearby makes the red flood in August and September. The flood from Guinea comes slowly, around January.",
        ).here()
        .see(
            "Read the study",
            "https://hess.copernicus.org/articles/20/2841/2016/",
        ),
        Exhibit::place(
            "The Niger at Niamey",
            "Red in August and September, dark in winter",
            "Stand by the Kennedy bridge, the town's crossing since 1970, and watch the pirogues.",
        )
        .see(
            "Read about the bridge",
            "https://en.wikipedia.org/wiki/Kennedy_Bridge_(Niamey)",
        ),
    ]
}
