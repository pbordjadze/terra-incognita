//! The Brocken Spectre (a working title): the summit of the Brocken in the Harz, Germany (1,141 m, in
//! fog on some three hundred days a year), at sunset. With the low sun behind you and a sea of cloud
//! below, your shadow falls into the cloud and stands there, a giant, wavering as the cloud moves, its
//! head ringed with a glory whose size the droplets set (`stage.rs`). A finger walks you along the ridge
//! and lifts your arms; the banks roll in and drain away; the sun sinks.
//!
//! Shown as Étienne-Gaspard Robertson's Fantasmagorie (Paris, 1798): painted glass slides on opaque black
//! grounds (`glass.rs`, `slides.rs`), thrown by lanterns from behind a percale screen and into smoke, the
//! giant thrown by the fantascope rolled on its runners, its lens racked after it by hand
//! (`stage.rs`, `lantern.rs`, `project.wgsl`); the hall's armonica, rain, wind and tam-tam (`sound.rs`).

pub mod glass;
pub mod glory_table;
pub mod lantern;
pub mod mist;
pub mod slides;
pub mod sound;
pub mod stage;

use glass::Atlas;
use lantern::{Lanterns, Uniform};
use slides::{ATLAS, SLICE_PX};
use sound::{Cue, Sound};
use stage::{smooth, Stage, RULES, WALKER_M};
use toy_kit::switches::Switch;
use toy_kit::{info, Ctx, Phase, PointerEvent, Synth, Toy};

/// Where it is: the Brocken's summit (lon, lat).
pub const PLACE: (f64, f64) = (10.6157, 51.7991);

/// The shader's clock (its smoke's drift) wraps at this many seconds: a single step in the drift every
/// quarter hour, where an unwrapped f32 would jitter more and more.
const SHADER_PERIOD_S: f64 = 900.0;

/// The screen's height is this many degrees of view; the horizon is this far down it.
const VIEW_DEG: f32 = 50.0;
const HORIZON: f32 = 0.30;
/// The walker stands this tall, as a fraction of the screen's height.
const WALKER_H: f32 = 0.13;

struct Finger {
    id: u64,
    down: [f64; 2],
    at: [f64; 2],
    t: f64,
    moved: bool,
}

pub struct Brocken {
    stage: Stage,
    lanterns: Lanterns,
    atlas: Option<Atlas>,
    /// the painted atlas's mip chain, going up one level a slice
    mips: Option<(glass::Mips, u32)>,
    painting: Vec<(glass::Region, u8, usize)>,
    sound: Sound,
    finger: Option<Finger>,
    tick: bool,
    size_pt: [f64; 2],
    t: f64,
}

impl Brocken {
    fn walker_px_per_m(&self, h: f32) -> f32 {
        h * WALKER_H / WALKER_M
    }

    /// A finger at `p` (points): the arms reach for it; held off to a side, the walker walks that way.
    fn reach(&mut self, p: [f64; 2], walking: bool) {
        let (w, h) = (self.size_pt[0] as f32, self.size_pt[1] as f32);
        let feet = stage::ground(self.stage.x) * h;
        let up = ((feet - p[1] as f32) / (h * 0.62)).clamp(0.08, 1.0);
        let side = (p[0] as f32 / w).clamp(0.0, 1.0);
        self.stage.reach = Some([side, up]);
        if walking {
            let ppm = self.walker_px_per_m(h);
            let off = (p[0] as f32 - w * 0.5) / ppm;
            self.stage.goal = Some(self.stage.x + if off.abs() < 0.25 { 0.0 } else { off });
        }
    }

    fn uniform(&self, ctx: &Ctx) -> Uniform {
        let s = &self.stage;
        let (w, h) = (ctx.width as f32, ctx.height as f32);
        let ppp = ctx.ppp as f32;
        let ppd = h / VIEW_DEG;
        let horizon = h * HORIZON;
        // the shader's clock wraps (an f32 of a long session's seconds would step); the lamps' flicker
        // is reckoned in f64 and stays smooth
        let t = self.t.rem_euclid(SHADER_PERIOD_S) as f32;
        let lit = smooth(-0.6, 0.8, s.sun);
        let tint = sun_tint(s.sun);
        let house = s.house();
        let wave =
            |f: f64, k: f32| ((self.t * f).rem_euclid(std::f64::consts::TAU) as f32 + k).sin();
        let flick = |k: f32| {
            (1.0 + 0.025 * wave(7.3, k) * wave(2.9, k * 2.0) + 0.012 * wave(23.0, k)) * house
        };
        let walker_h = h * WALKER_H;
        let unit = s.spectre.z * 20.0 * ppd;
        let near = s.near_m;
        let ratio = near / (near + stage::CLOUD_DEPTH_M);
        // the carriage outrunning its operator's blades dims the beam a little
        let blades = 1.0 - 0.3 * (s.spectre.v.abs() / 0.9).min(1.0);
        let gppd = ppd * s.glory.z;
        let glory_blur = s.glory.blur() * gppd * 4.0 + s.droplets_mixed * 1.3 * gppd;
        [
            [w, h, ppp, t],
            [ppd, horizon, s.x * 0.15, s.x],
            [
                self.walker_px_per_m(h),
                slides::ROCK_TOP,
                mist::TOP,
                (0.35 + 0.65 * smooth(-1.0, 4.0, s.sun)) * house,
            ],
            [tint[0], tint[1], tint[2], 0.15 + 0.85 * lit],
            [flick(0.0), flick(1.3), flick(2.6) * blades, flick(3.9)],
            [
                w * 0.5,
                stage::ground(s.x) * h,
                walker_h,
                (512.0 / walker_h).log2().max(0.0) + 0.7,
            ],
            [s.pose.arm[0], s.pose.arm[1], s.pose.leg[0], s.pose.leg[1]],
            [w * 0.5, horizon + s.sun * ppd, unit, ratio],
            [s.spectre.blur() * unit * 0.12, lit, 3.2, 2.4],
            [gppd, glory_blur, 0.65 * lit, 6.0 * ppp],
        ]
    }
}

/// The low sun's light, as the operator's tinted glasses give it: gold, then orange, then red as the sun
/// touches the horizon; white when (switched) high.
fn sun_tint(e: f32) -> [f32; 3] {
    let stops: [(f32, [f32; 3]); 6] = [
        (-0.5, [0.55, 0.22, 0.18]),
        (0.6, [0.95, 0.42, 0.24]),
        (2.0, [1.0, 0.6, 0.36]),
        (5.0, [1.0, 0.78, 0.52]),
        (9.0, [1.0, 0.88, 0.7]),
        (20.0, [1.0, 0.96, 0.9]),
    ];
    if e <= stops[0].0 {
        return stops[0].1;
    }
    for k in 1..stops.len() {
        if e <= stops[k].0 {
            let (a, b) = (stops[k - 1], stops[k]);
            let f = (e - a.0) / (b.0 - a.0);
            return [
                a.1[0] + (b.1[0] - a.1[0]) * f,
                a.1[1] + (b.1[1] - a.1[1]) * f,
                a.1[2] + (b.1[2] - a.1[2]) * f,
            ];
        }
    }
    stops[stops.len() - 1].1
}

impl Toy for Brocken {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let painting = slides::jobs().into_iter().map(|(r, k)| (r, k, 0)).collect();
        Ok(Brocken {
            stage: Stage::cold(),
            lanterns: Lanterns::new(&ctx.gpu),
            atlas: Some(Atlas::new(ATLAS[0], ATLAS[1])),
            mips: None,
            painting,
            sound: Sound::default(),
            finger: None,
            tick: false,
            size_pt: ctx.points(),
            t: 0.0,
        })
    }

    /// The slides are painted a few rows at a time, then sent to the lanterns a mip level at a time.
    fn warm(&mut self, ctx: &mut Ctx) -> bool {
        if !self.stage.warm() {
            return false;
        }
        if let Some(atlas) = self.atlas.as_mut() {
            if let Some(job) = self.painting.iter_mut().find(|j| j.2 < j.0.h) {
                let n = (SLICE_PX / job.0.w).max(1);
                slides::paint(atlas, job.0, job.1, job.2..job.2 + n);
                job.2 += n;
                return false;
            }
            self.mips = self.atlas.take().map(|a| (glass::Mips::new(a), 0));
        }
        let Some((mips, level)) = self.mips.as_mut() else {
            return true;
        };
        self.lanterns
            .upload_level(&ctx.gpu, *level, mips.next_level());
        *level += 1;
        if *level < lantern::MIPS {
            return false;
        }
        self.mips = None;
        true
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size_pt = ctx.points();
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        let p = [e.x, e.y];
        match e.phase {
            // a second finger while one is held is ignored: the first keeps the walker
            Phase::Down if self.finger.is_some() => {}
            Phase::Down => {
                self.finger = Some(Finger {
                    id: e.id,
                    down: p,
                    at: p,
                    t: e.t,
                    moved: false,
                });
                self.tick = true;
                self.reach(p, false);
                ctx.haptic();
            }
            Phase::Move => {
                let Some(f) = self.finger.as_mut().filter(|f| f.id == e.id) else {
                    return;
                };
                f.at = p;
                if (p[0] - f.down[0]).hypot(p[1] - f.down[1]) > 10.0 {
                    f.moved = true;
                }
                let walking = f.moved;
                self.reach(p, walking);
            }
            _ => {
                // only the held finger lets go (another's lift or cancel changes nothing)
                if self.finger.as_ref().is_none_or(|f| f.id != e.id) {
                    return;
                }
                let f = self.finger.take().expect("held");
                // a quick touch lifted where it fell waves; a cancelled one does not
                if e.phase == Phase::Up && !f.moved && e.t - f.t < 0.3 {
                    self.stage.wave = 0.0;
                }
                self.stage.reach = None;
                self.stage.goal = None;
            }
        }
    }

    /// A shake: a gust over the summit, the cloud torn along and the wind drum cranked hard.
    fn shaken(&mut self, ctx: &mut Ctx) {
        self.stage.gust = 1.0;
        ctx.haptic();
    }

    fn update(&mut self, _ctx: &mut Ctx, t: f64, dt: f64) {
        self.t = t;
        // a finger held still off to one side keeps the walker walking that way
        if let Some(f) = &self.finger {
            if f.moved && t - f.t > 0.3 {
                let at = f.at;
                self.reach(at, true);
            }
        }
        self.stage.step(dt as f32);
        let s = &self.stage;
        let cue = Cue {
            seen: s.seen,
            size: s.spectre.z,
            arms: s.raise[0].max(s.raise[1]),
            touching: self.finger.is_some(),
            wind: s.wind(),
            roll: (s.spectre.v.abs() / 0.9).min(1.0),
            light: smooth(-0.5, 6.0, s.sun),
        };
        let steps = std::mem::take(&mut self.stage.steps);
        let gong = std::mem::take(&mut self.stage.gong);
        self.sound
            .cue(cue, &steps, gong, std::mem::take(&mut self.tick));
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        let u = self.uniform(ctx);
        self.lanterns.draw(&ctx.gpu, target, &u, &self.stage.mist);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let s = self.size_pt;
        let feet = stage::ground(self.stage.x) as f64 * s[1];
        vec![
            ("walker".into(), [s[0] * 0.5, feet - s[1] * 0.1]),
            ("left".into(), [s[0] * 0.12, s[1] * 0.6]),
            ("right".into(), [s[0] * 0.88, s[1] * 0.6]),
            ("high".into(), [s[0] * 0.5, s[1] * 0.25]),
        ]
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let s = self.size_pt;
        Some(info::Demo::new(
            "Your shadow, a giant in the mist. Drag to walk.",
            vec![info::Stroke::drag(
                0.4,
                1.6,
                [s[0] * 0.55, s[1] * 0.7],
                [s[0] * 0.85, s[1] * 0.35],
            )],
        ))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "the Fantasmagorie",
            maker: "Étienne-Gaspard Robertson",
            place: "Paris",
            year: 1798,
        })
    }

    fn museum(&self) -> Vec<toy_kit::info::Exhibit> {
        crate::museum()
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "Whose is the giant in the mist? Yours, cast by the low sun behind you. The rules are above.",
            "Round its head shines a glory, each ring red outside. The smaller the droplets, the wider the rings.",
            "Drag to walk the ridge. Hold a finger above him and he reaches for it; tap and he waves.",
        ]))
    }

    fn switches(&self) -> Vec<Switch> {
        Switch::all(&RULES, &self.stage.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(r) = self.stage.on.get_mut(i) {
            *r = on;
        }
    }
}

toy_kit::ios_shell!(Brocken);

/// The museum card (`Toy::museum`), and where each label comes from for its wing's globe in Terra.
pub fn museum() -> Vec<toy_kit::info::Exhibit> {
    use toy_kit::info::Exhibit;
    vec![
        Exhibit::look("A phantasmagoria slide: a skull", "Étienne-Gaspard Robertson, Paris, early 1800s", "Painted on glass, the ground blacked out. The lantern rolled on rails, so the ghost it threw on a screen or smoke grew and shrank.").at(2.35, 48.86)
            .see("See it at the Musée des arts et métiers", "https://artsandculture.google.com/asset/translucent-mask-for-phantasmagoria-skull-%C3%89tienne-gaspard-robert-known-as-robertson/XgF3PzZkVxz_Bw"),
        Exhibit::sound("The glass armonica", "Benjamin Franklin, London, 1761", "Nested glass bowls turned on a spindle, played with wet fingers. Robertson's shows used its eerie tone.").at(-0.13, 51.51)
            .see("See Franklin's own at the Franklin Institute", "https://fi.edu/en/science-and-education/collection/benjamin-franklins-glass-armonica"),
        Exhibit::real("The Brocken spectre and glory", "Low sun behind you, mist below", "Your shadow falls deep into the mist and looks giant. Droplets bend the light back into rings round its head.").at(10.62, 51.80)
            .see("Read how at Atmospheric Optics", "https://atoptics.co.uk/blog/brocken-glory/"),
        Exhibit::place("The Brocken", "Harz, Germany; fog about 300 days a year", "Walk or take the steam railway up. Look for your spectre in the morning or evening, with mist below.")
            .see("Visit the Brockenhaus, Harz National Park", "https://www.nationalpark-harz.de/de/besucherzentren/brockenhaus/"),
    ]
}
