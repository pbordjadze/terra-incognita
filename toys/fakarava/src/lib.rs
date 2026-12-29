//! Fakarava (a working title): Tumakohua, the south pass of Fakarava atoll in French Polynesia, in the
//! hour before dawn at June's full moon. Camouflage groupers in their thousands gather over the reef to
//! spawn; they boom, and a band of males chases one female up and lets go a cloud of eggs and milt that the
//! outgoing tide carries out to sea. Hundreds of grey reef sharks hunt them, in packs (`pass.rs`). A tap
//! on the water starts a band; a drag pushes the tide.
//!
//! It is made as Man Ray made the rayograph passages of *Le Retour à la raison* (Paris, 1923): no camera,
//! things laid on raw film and flashed with a lamp (`table.rs`), the film developed and projected
//! (`develop.wgsl`), sixteen exposures a second. The sound is Russolo's noise-intoners, as Paris heard
//! them in 1921 (`sound.rs`).

pub mod pass;
pub mod reef;
pub mod school;
pub mod sound;
pub mod steer;
pub mod table;

use pass::{Pass, Rng};
use table::Strip;
use toy_kit::backdrop::{Backdrop, BackdropParams};
use toy_kit::layer::Layer;
use toy_kit::paint::Painter;
use toy_kit::{info, Ctx, Phase, PointerEvent, Synth, Toy};

/// Where it is: Passe Tumakohua, the south pass of Fakarava (lon, lat).
pub const PLACE: (f64, f64) = (-145.4616, -16.5183);

/// Exposures a second, as a silent film was shown.
const RATE: f64 = 16.0;

const DEVELOP: &str = include_str!("develop.wgsl");

struct Touch {
    id: u64,
    at: [f64; 2],
    last: [f64; 2],
    t: f64,
    moved: bool,
}

pub struct Fakarava {
    pass: Pass,
    sound: sound::Sound,
    painter: Painter,
    film: Layer,
    develop: Backdrop,
    size: [u32; 2],
    ppp: f64,
    still: bool,
    t: f64,
    /// the exposure on the film now, and the one laid on the strip
    frame: i64,
    laid: Option<i64>,
    touch: Option<Touch>,
}

impl Fakarava {
    fn strip(&self) -> Strip {
        Strip::new([self.size[0] as f64, self.size[1] as f64], self.ppp)
    }

    fn world_of(&self, e: &PointerEvent) -> [f64; 2] {
        self.strip().world([e.x * self.ppp, e.y * self.ppp])
    }

    /// A place in the pass (m) in points, for the plans and the demo.
    fn point(&self, w: [f64; 2]) -> [f64; 2] {
        let q = self.strip().flat(w);
        [q[0] / self.ppp, q[1] / self.ppp]
    }

    fn lay(&mut self, ctx: &mut Ctx, e: i64) {
        let strip = self.strip();
        let seed = if self.still { 7 } else { e as u64 };
        table::lay(&mut self.painter, &self.pass, &strip, seed, self.still);
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.painter.render(
            &ctx.gpu,
            &mut enc,
            &self.film.view,
            self.film.size,
            Some([0.0, 0.0, 0.0, 0.0]),
        );
        ctx.gpu.queue.submit([enc.finish()]);
    }
}

impl Toy for Fakarava {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let size = [ctx.width.max(1), ctx.height.max(1)];
        let film = Layer::new(&ctx.gpu, size);
        let develop = Backdrop::textured(&ctx.gpu, "fakarava develop", DEVELOP, &film.view);
        let mut pass = Pass::new(1923);
        // it opens some seconds into the spawning: bands in the water, clouds drifting
        for _ in 0..7 * 30 {
            pass.run(1.0 / 30.0);
        }
        pass.events.clear();
        Ok(Fakarava {
            pass,
            sound: sound::Sound::default(),
            painter: Painter::new(&ctx.gpu),
            film,
            develop,
            size,
            ppp: ctx.ppp,
            still: ctx.reduce_motion,
            t: 0.0,
            frame: 0,
            laid: None,
            touch: None,
        })
    }

    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.develop.ready()
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size = [ctx.width.max(1), ctx.height.max(1)];
        self.ppp = ctx.ppp;
        self.film = Layer::new(&ctx.gpu, self.size);
        self.develop = Backdrop::textured(&ctx.gpu, "fakarava develop", DEVELOP, &self.film.view);
        self.laid = None;
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.still = ctx.reduce_motion;
        self.laid = None;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        let w = self.world_of(&e);
        match e.phase {
            Phase::Down => {
                if self.touch.is_none() {
                    self.touch = Some(Touch {
                        id: e.id,
                        at: w,
                        last: w,
                        t: e.t,
                        moved: false,
                    });
                }
            }
            Phase::Move => {
                if let Some(h) = self.touch.as_mut().filter(|h| h.id == e.id) {
                    let d = [w[0] - h.at[0], w[1] - h.at[1]];
                    if d[0].hypot(d[1]) > 0.5 {
                        h.moved = true;
                    }
                    if h.moved {
                        // the finger's sweep pushes the water: a metre across is about half a metre a second
                        let step = w[0] - h.last[0];
                        if step.is_finite() {
                            self.pass.push = (self.pass.push + step * 0.35).clamp(-1.5, 1.5);
                        }
                    }
                    h.last = w;
                }
            }
            Phase::Up | Phase::Cancel => {
                let Some(h) = self.touch.take() else { return };
                if h.id != e.id {
                    self.touch = Some(h);
                    return;
                }
                if !h.moved && e.phase == Phase::Up && e.t - h.t < 0.7 {
                    self.pass.tap(h.at);
                    ctx.haptic();
                }
            }
        }
    }

    fn update(&mut self, _ctx: &mut Ctx, t: f64, dt: f64) {
        self.t = t;
        self.pass.run(dt);
        self.sound.send(&self.pass.events);
        self.pass.events.clear();
        let ears = &self.sound.0;
        ears.hunt.set(self.pass.hunting as f32);
        let spawn: f64 = self
            .pass
            .clouds
            .iter()
            .map(|c| c.mass * (-c.age / 3.0).exp())
            .sum();
        ears.spawn.set(spawn.min(3.0) as f32);
        ears.tide.set(self.pass.u as f32);
        let rate = if self.still { RATE / 4.0 } else { RATE };
        self.frame = (t * rate).floor() as i64;
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        if self.laid != Some(self.frame) {
            let f = self.frame;
            self.lay(ctx, f);
            self.laid = Some(f);
        }
        let e = self.frame;
        let mut r = Rng((e as u64).wrapping_mul(0x5851_F42D_4C95_7F2D) | 1);
        let k = if self.still { 0.0 } else { 1.0 };
        // the lamp switched on by hand for each: never twice the same
        let exposure = 1.25 + 0.22 * r.signed() * k;
        // now and then the joined strips jump in the gate, a join running through
        let slip = 0.0;
        let join = if k > 0.0 && r.uniform() < 0.006 {
            r.uniform()
        } else {
            -1.0
        };
        let strip = self.strip();
        let ppp = if self.still { -self.ppp } else { self.ppp };
        let params = BackdropParams {
            time: self.t as f32,
            scale: 1.0,
            center: [0.0, 0.0],
            p: [
                0.0,
                slip as f32,
                exposure as f32,
                (e.rem_euclid(100_000)) as f32,
                strip.lamp[0] as f32,
                strip.lamp[1] as f32,
                ppp as f32,
                join as f32,
            ],
        };
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.develop
            .render(&ctx.gpu, &mut enc, target, [ctx.width, ctx.height], &params);
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn save(&self) -> Option<String> {
        Some(format!("{} {}", self.pass.u, self.pass.push))
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        let v: Vec<f64> = saved
            .split_whitespace()
            .filter_map(|s| s.parse().ok())
            .filter(|x: &f64| x.is_finite())
            .collect();
        if v.len() == 2 {
            self.pass.u = v[0].clamp(-1.6, 1.6);
            self.pass.push = v[1].clamp(-1.5, 1.5);
        }
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        vec![
            ("groupers".into(), self.point([0.6, 2.6])),
            ("groupers-left".into(), self.point([-2.2, 2.0])),
            ("groupers-right".into(), self.point([2.6, 3.2])),
            ("water-left".into(), self.point([-3.0, 12.0])),
            ("water-right".into(), self.point([3.0, 12.0])),
        ]
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        Some(info::Demo::new(
            "Groupers spawning, sharks hunting. Tap a grouper.",
            vec![
                info::Stroke::tap(0.5, self.point([0.6, 2.6])),
                info::Stroke::tap(2.6, self.point([-2.2, 2.0])),
            ],
        ))
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "Fakarava's south pass, before dawn at June's full moon: thousands of groupers spawning, hundreds of grey reef sharks hunting them.",
            "What sends a band up together? A low boom. Then males chase one female up, and the falling tide takes the cloud out to sea.",
            "The rules are above. Tap a grouper. Drag to push the tide.",
        ]))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "Le Retour à la raison",
            maker: "Man Ray",
            place: "Paris",
            year: 1923,
        })
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        museum()
    }

    fn switches(&self) -> Vec<toy_kit::switches::Switch> {
        toy_kit::switches::Switch::all(&pass::RULES, &self.pass.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(o) = self.pass.on.get_mut(i) {
            *o = on;
        }
    }
}

/// The museum card (`Toy::museum`), and where each label comes from for its wing's globe in Terra.
pub fn museum() -> Vec<info::Exhibit> {
    use info::Exhibit;
    vec![
        Exhibit::look(
            "Le Retour à la raison",
            "Man Ray, Paris, 1923",
            "No camera: salt, pepper, pins and tacks thrown on raw film, lit for a second or two, developed.",
        ).at(2.35, 48.86)
        .see(
            "Read about it",
            "https://en.wikipedia.org/wiki/Le_Retour_%C3%A0_la_raison",
        ),
        Exhibit::sound(
            "The intonarumori",
            "Luigi Russolo and Ugo Piatti, Paris concerts, 1921",
            "Boxes with a cranked wheel rubbing a string, a lever for its pitch, a horn: the boom, the howl, the crackle.",
        ).at(2.35, 48.86)
        .see("Read about them", "https://en.wikipedia.org/wiki/Intonarumori"),
        Exhibit::real(
            "The sound of the camouflage grouper",
            "Jublier et al., Aquatic Conservation, 2020",
            "Hydrophones in the pass heard booms peak just before dawn at the full moon, then the groupers rose and spawned.",
        ).here()
        .see("Read the paper", "https://doi.org/10.1002/aqc.3242"),
        Exhibit::real(
            "An inverted pyramid of reef sharks",
            "Mourier et al., Current Biology, 2016",
            "Up to 900 sharks in one pass, more than its own fish could feed, kept by the spawning groupers.",
        ).here()
        .see(
            "Read about it",
            "https://www.sciencedaily.com/releases/2016/07/160728143244.htm",
        ),
        Exhibit::place(
            "Tumakohua Pass, Fakarava, French Polynesia",
            "The south pass of a UNESCO biosphere reserve",
            "The groupers come in June and July, at the full moon; divers go from Tetamanu.",
        )
        .see(
            "Read about the pass",
            "https://sharkrayareas.org/wp-content/uploads/isra-factsheets/10NZPacificIslands/Tumakohua-Pass-10NZPacificIslands.pdf",
        ),
    ]
}

toy_kit::ios_shell!(Fakarava);
