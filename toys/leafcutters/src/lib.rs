//! Leafcutters (a working title): leafcutter ants (*Atta cephalotes*) at La Selva Biological Station,
//! Sarapiquí, Costa Rica, carrying cut leaf home along a cleared trail over the forest floor and up
//! fallen branches, a river of green sails, minims riding the pieces to fend off phorid flies; at home
//! the pieces go into the fungus garden. Seen from the side, cut from coloured paper and moved a little
//! each frame on the glass of an animation stand, as Wan Guchan's paper-cut films were (Shanghai
//! Animation Film Studio, *Pigsy Eats Watermelon*, 1958).
//!
//! A tap lets a leaf fall onto the trail below the finger: the ants that pass it stop and cut it, and
//! their stridulation calls more. A drag across the trail wipes its scent: the ants that reach the gap
//! stop and cast about until a few venture over and lay it again.

pub mod colony;
pub mod cut;
pub mod draw;
pub mod flies;
pub mod leaf;
pub mod pattern;
pub mod puppet;
pub mod scenery;
pub mod sound;
pub mod stage;
pub mod world;
pub mod xf;

#[cfg(all(test, not(target_arch = "wasm32")))]
mod layout_tests;

use colony::{Colony, Event, Job};
use cut::Atlas;
use draw::{Bins, Phorid, Scene};
use flies::{Buzz, Flies};
use leaf::Leaves;
use puppet::{Cast, Caste};
use scenery::{Cutter, Prop};
use sound::{Hit, Sound};
use stage::{Stage, Uniform};
use toy_kit::info::{Demo, Rules, Stroke, Style};
use toy_kit::switches::Switch;
use toy_kit::{Ctx, Phase, PointerEvent, Synth, Toy};
use world::World;
use xf::Inst;

/// La Selva Biological Station (lon, lat).
pub const PLACE: (f64, f64) = (-84.0067, 10.4306);
pub const SEED: u32 = 0x1eaf;
/// A day on the stage, seconds.
pub const DAY_S: f32 = 480.0;
/// The simulation's step, seconds.
const DT: f32 = 1.0 / 60.0;
/// Seconds run ahead before the first frame, so the trail is busy from the start.
const AHEAD_S: f32 = 24.0;
/// The run ahead's step (coarser than the toy's own: it is only settling).
const AHEAD_DT: f32 = 1.0 / 30.0;
/// A tap: quicker than this, moving less than this (points).
const TAP_S: f64 = 0.35;
const TAP_PT: f64 = 12.0;

struct Finger {
    id: u64,
    down: [f64; 2],
    down_t: f64,
    last: [f64; 2],
    travelled: f64,
}

/// The warm-up's stages.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Warm {
    /// The figures cut, one a slice (the three castes, then the fly), in this order: the atlas packs them so.
    Figures(u8),
    Set,
    /// The sapling's leaves cut, then the colony laid out: a slice each.
    Plant,
    Seed,
    Ahead(f32),
    Done,
}

pub struct Leafcutters {
    world: World,
    atlas: Atlas,
    stage: Stage,
    leaves: Leaves,
    colony: Colony,
    flies: Flies,
    cutter: Cutter,
    props: Vec<Prop>,
    casts: [Cast; 3],
    phorid: Phorid,
    warm: Warm,
    uploaded: bool,
    t: f64,
    owed: f32,
    frame: i64,
    bins: Bins,
    insts: Vec<Inst>,
    sound: Sound,
    hits: Vec<Hit>,
    finger: Option<Finger>,
    ppp: f32,
    px: [u32; 2],
    flicker: f32,
}

impl Leafcutters {
    fn points(&self) -> [f32; 2] {
        [self.px[0] as f32 / self.ppp, self.px[1] as f32 / self.ppp]
    }

    /// The stage laid out afresh for a new screen: the trail's scent and the colony carry over by
    /// distance along.
    fn relayout(&mut self) {
        let [w, h] = self.points();
        if (w - self.world.w).abs() < 0.5 && (h - self.world.h).abs() < 0.5 {
            return;
        }
        let old = self.world.len().max(1.0);
        self.world = World::new(w, h);
        let k = self.world.len() / old;
        for a in &mut self.colony.ants {
            a.s *= k;
        }
        self.colony.scent = vec![1.0; self.world.trail.len()];
        self.colony.breaks.clear();
        self.colony.debris.clear();
        let stem = self.world.stem;
        let dropped: Vec<usize> = (0..self.leaves.leaves.len())
            .filter(|&i| self.leaves.leaves[i].on_trail.is_some())
            .collect();
        for i in dropped.into_iter().rev() {
            self.leaves.leaves.remove(i);
        }
        for a in &mut self.colony.ants {
            if a.spot.is_some() {
                a.spot = None;
                a.job = Job::Walk;
                a.dir = -1.0;
            }
        }
        for l in &mut self.leaves.leaves {
            l.cutters = 0;
        }
        // the sapling's leaves move with its stem
        let n = self.leaves.leaves.len().max(1);
        for (i, l) in self.leaves.leaves.iter_mut().enumerate() {
            let u = i as f32 / (n.max(2) - 1) as f32;
            let f = 0.02 + u * 0.42;
            l.xf.o = [
                stem[1][0] + (stem[0][0] - stem[1][0]) * f,
                stem[1][1] + (stem[0][1] - stem[1][1]) * f,
            ];
        }
    }

    /// One step of everything.
    fn step(&mut self, dt: f32) {
        self.colony
            .step(&self.world, &mut self.leaves, &mut self.atlas, dt);
        self.flies.step(&mut self.colony, &self.world, dt);
        for _ in self.leaves.tick(&mut self.atlas, dt) {
            self.hits.push(Hit::SmallGong { vel: 1.0 });
        }
        for e in self.colony.events.drain(..) {
            self.hits.push(match e {
                Event::Click { big, .. } => Hit::Wood {
                    high: !big,
                    vel: 1.0,
                },
                Event::Bite { .. } => Hit::Clap,
                Event::Lost { .. } => Hit::Crash,
                Event::Found { .. } => Hit::Found,
                Event::Gone { .. } => Hit::Suona,
            });
        }
        for b in self.flies.buzz.drain(..) {
            self.hits.push(match b {
                Buzz::Snap { .. } => Hit::Drum { dry: true },
                Buzz::Struck { .. } => Hit::Drum { dry: false },
            });
        }
    }

    /// A leaf let go over `q` (points).
    fn drop_leaf(&mut self, q: [f32; 2]) {
        let s = self.world.landing(q);
        let st = self.world.at(s);
        let way = if st.t[0] < 0.0 {
            [-st.t[0], -st.t[1]]
        } else {
            st.t
        };
        let from = [st.p[0], q[1].min(st.p[1] - 20.0)];
        self.leaves.drop_leaf(&mut self.atlas, from, s, st.p, way);
        self.hits.push(Hit::SmallGong { vel: 0.5 });
    }

    /// A finger drawn from `a` to `b` (points): the trail's scent wiped where it passes.
    fn wipe(&mut self, a: [f32; 2], b: [f32; 2]) {
        let from = self.world.mouth_s();
        let mut hit: Vec<f32> = Vec::new();
        for st in self.world.trail.iter().filter(|st| st.s > from + 10.0) {
            if seg_dist(st.p, a, b) < 11.0 && !hit.iter().any(|&h| (h - st.s).abs() < 12.0) {
                hit.push(st.s);
            }
        }
        for s in hit {
            self.colony.wipe(s, colony::WIPE_HALF);
        }
    }

    fn uniform(&self) -> Uniform {
        let lamp = lamp(self.colony.hour);
        let t = &self.world;
        let p = self.ppp;
        let tun: Vec<[f32; 2]> = (0..5)
            .map(|k| {
                let s = t.mouth_s() * k as f32 / 4.0;
                let q = t.at(s).p;
                [q[0] * p, q[1] * p]
            })
            .collect();
        Uniform {
            size: [self.px[0] as f32, self.px[1] as f32],
            ppp: p,
            frame: (self.frame % 1000) as f32,
            lamp: [lamp[0], lamp[1], lamp[2], self.colony.night()],
            ground: [t.floor * p, 0.0, 0.14, 0.0],
            garden: [
                t.garden.0[0] * p,
                t.garden.0[1] * p,
                t.garden.1[0] * p * 1.02,
                t.garden.1[1] * p * 1.1,
            ],
            tunnel: [
                [tun[0][0], tun[0][1], tun[1][0], tun[1][1]],
                [tun[2][0], tun[2][1], tun[3][0], tun[3][1]],
                [tun[4][0], tun[4][1], self.flicker, 0.0],
            ],
        }
    }
}

/// The lamp over the stand through the day: white by day, warm at dusk and dawn, blue by night.
fn lamp(hour: f32) -> [f32; 3] {
    let day = [1.0, 1.0, 0.97];
    let dusk = [1.0, 0.84, 0.68];
    let night = [0.74, 0.79, 0.98];
    let mix = |a: [f32; 3], b: [f32; 3], u: f32| {
        [
            a[0] + (b[0] - a[0]) * u,
            a[1] + (b[1] - a[1]) * u,
            a[2] + (b[2] - a[2]) * u,
        ]
    };
    let ramp = |a: f32, b: f32| ((hour - a) / (b - a)).clamp(0.0, 1.0);
    if (12.0..24.0).contains(&hour) {
        let d = ramp(16.6, 18.0);
        let n = ramp(18.0, 19.2);
        mix(mix(day, dusk, d), night, n)
    } else {
        let d = 1.0 - ramp(5.2, 6.2);
        let n = 1.0 - ramp(6.2, 7.4);
        mix(mix(night, dusk, 1.0 - d), day, 1.0 - n)
    }
}

fn seg_dist(p: [f32; 2], a: [f32; 2], b: [f32; 2]) -> f32 {
    let ab = [b[0] - a[0], b[1] - a[1]];
    let l2 = (ab[0] * ab[0] + ab[1] * ab[1]).max(1e-6);
    let h = (((p[0] - a[0]) * ab[0] + (p[1] - a[1]) * ab[1]) / l2).clamp(0.0, 1.0);
    (p[0] - a[0] - ab[0] * h).hypot(p[1] - a[1] - ab[1] * h)
}

impl Toy for Leafcutters {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let ppp = ctx.ppp.max(0.5) as f32;
        let world = World::new(ctx.width as f32 / ppp, ctx.height as f32 / ppp);
        let colony = Colony::new(&world, SEED);
        let flies = Flies::new(&world, SEED);
        let mut atlas = Atlas::new();
        let leaves = Leaves::new(&mut atlas, SEED);
        Ok(Leafcutters {
            stage: Stage::new(&ctx.gpu),
            leaves,
            colony,
            flies,
            world,
            atlas,
            cutter: Cutter::new(SEED),
            props: Vec::new(),
            casts: Default::default(),
            phorid: Phorid::default(),
            warm: Warm::Figures(0),
            uploaded: false,
            t: 0.0,
            owed: 0.0,
            frame: -1,
            bins: Bins::default(),
            insts: Vec::with_capacity(stage::MAX_INST),
            sound: Sound::default(),
            hits: Vec::with_capacity(64),
            finger: None,
            ppp,
            px: [ctx.width.max(1), ctx.height.max(1)],
            flicker: 0.0,
        })
    }

    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        match self.warm {
            Warm::Figures(i) => {
                let caste = [Caste::Minim, Caste::Media, Caste::Major];
                if let Some(&c) = caste.get(usize::from(i)) {
                    self.casts[usize::from(i)] = Cast::cut(&mut self.atlas, c, SEED);
                    self.warm = Warm::Figures(i + 1);
                } else {
                    self.phorid = Phorid::cut(&mut self.atlas, SEED + 77);
                    self.warm = Warm::Set;
                }
            }
            Warm::Set => {
                if self.cutter.slice(&mut self.atlas, 1) {
                    self.props = std::mem::take(&mut self.cutter.props);
                    self.warm = Warm::Plant;
                }
            }
            Warm::Plant => {
                self.leaves.plant(&mut self.atlas, self.world.stem);
                self.warm = Warm::Seed;
            }
            Warm::Seed => {
                self.colony
                    .seed(&self.world, &mut self.leaves, &mut self.atlas);
                self.warm = Warm::Ahead(0.0);
            }
            Warm::Ahead(done) => {
                let mut t = done;
                // half a second of the colony a slice (a step can take 2 ms when leaves are being cut)
                for _ in 0..15 {
                    if t >= AHEAD_S {
                        break;
                    }
                    t += AHEAD_DT;
                    self.step(AHEAD_DT);
                }
                self.hits.clear();
                self.warm = if t >= AHEAD_S {
                    Warm::Done
                } else {
                    Warm::Ahead(t)
                };
                if self.warm == Warm::Done && std::env::var("LEAF_ATLAS").is_ok() {
                    eprintln!("atlas used {} of {}", self.atlas.used(), cut::SIDE);
                }
            }
            Warm::Done => {}
        }
        self.warm == Warm::Done
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.px = [ctx.width.max(1), ctx.height.max(1)];
        self.ppp = ctx.ppp.max(0.5) as f32;
        self.relayout();
        self.frame = -1;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        if !(e.x.is_finite() && e.y.is_finite()) {
            return;
        }
        let q = [e.x as f32, e.y as f32];
        match e.phase {
            Phase::Down => {
                if self.finger.is_none() {
                    self.finger = Some(Finger {
                        id: e.id,
                        down: [e.x, e.y],
                        down_t: e.t,
                        last: [e.x, e.y],
                        travelled: 0.0,
                    });
                }
            }
            Phase::Move => {
                let Some(f) = self.finger.as_mut().filter(|f| f.id == e.id) else {
                    return;
                };
                let a = [f.last[0] as f32, f.last[1] as f32];
                f.travelled += (e.x - f.last[0]).hypot(e.y - f.last[1]);
                f.last = [e.x, e.y];
                if f.travelled > TAP_PT {
                    let start =
                        if f.travelled - (e.x - a[0] as f64).hypot(e.y - a[1] as f64) <= TAP_PT {
                            [f.down[0] as f32, f.down[1] as f32]
                        } else {
                            a
                        };
                    self.wipe(start, q);
                }
            }
            Phase::Up | Phase::Cancel => {
                if self.finger.as_ref().is_none_or(|f| f.id != e.id) {
                    return;
                }
                let Some(f) = self.finger.take() else { return };
                if e.phase == Phase::Up
                    && e.t - f.down_t < TAP_S
                    && f.travelled < TAP_PT
                    && self.warm == Warm::Done
                {
                    self.drop_leaf([f.down[0] as f32, f.down[1] as f32]);
                    ctx.haptic();
                }
            }
        }
    }

    fn update(&mut self, ctx: &mut Ctx, _t: f64, dt: f64) {
        if self.warm != Warm::Done {
            return;
        }
        let dt = dt.clamp(0.0, 0.1) as f32;
        self.t += dt as f64;
        self.owed += dt;
        let before_landed = self.hits.len();
        while self.owed >= DT {
            self.owed -= DT;
            self.step(DT);
        }
        if self.hits[before_landed..]
            .iter()
            .any(|h| matches!(h, Hit::SmallGong { vel } if *vel >= 1.0))
        {
            ctx.haptic();
        }
        let lost = self
            .colony
            .ants
            .iter()
            .filter(|a| matches!(a.job, Job::Mill { .. }))
            .count() as f32;
        let walking = self.colony.ants.iter().filter(|a| a.v.abs() > 2.0).count() as f32;
        self.sound.send(&self.hits, self.flies.whine, lost, walking);
        self.hits.clear();
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        if self.warm == Warm::Done && !self.uploaded {
            self.stage.upload(&ctx.gpu, &mut self.atlas, true);
            self.uploaded = true;
        } else if self.uploaded && !self.atlas.dirty.is_empty() {
            self.stage.upload(&ctx.gpu, &mut self.atlas, false);
        }
        let due = (self.t * stage::FPS).floor() as i64;
        if self.warm == Warm::Done && due != self.frame {
            self.frame = due;
            // the lamp flickers a little, frame to frame
            self.flicker = cut::hash(due as i32, 7, SEED) * 0.03;
            let scene = Scene {
                world: &self.world,
                colony: &self.colony,
                leaves: &self.leaves,
                flies: &self.flies,
                props: &self.props,
                casts: &self.casts,
                phorid: &self.phorid,
                ppp: self.ppp,
                frame: due,
                t: due as f32 / stage::FPS as f32,
            };
            scene.lay(&mut self.bins, &mut self.insts);
            self.stage.lay(&ctx.gpu, &self.insts);
        }
        self.stage.render(&ctx.gpu, target, &self.uniform());
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let w = &self.world;
        let low = w.branches[0];
        let mid = [(low[0][0] + low[1][0]) * 0.5, (low[0][1] + low[1][1]) * 0.5];
        let floor_mid = [(w.mouth[0] + low[0][0]) * 0.5, w.floor];
        vec![
            (
                "above branch".to_string(),
                [mid[0] as f64, (mid[1] - 90.0) as f64],
            ),
            (
                "above floor".to_string(),
                [floor_mid[0] as f64, (floor_mid[1] - 120.0) as f64],
            ),
            (
                "over floor trail".to_string(),
                [floor_mid[0] as f64, (floor_mid[1] - 40.0) as f64],
            ),
            (
                "under floor trail".to_string(),
                [floor_mid[0] as f64, (floor_mid[1] + 30.0) as f64],
            ),
            (
                "over branch".to_string(),
                [mid[0] as f64, (mid[1] - 40.0) as f64],
            ),
            (
                "under branch".to_string(),
                [mid[0] as f64, (mid[1] + 40.0) as f64],
            ),
        ]
    }

    fn demo(&self, _ctx: &Ctx) -> Option<Demo> {
        let w = &self.world;
        let low = w.branches[1];
        let at = [
            (low[0][0] + (low[1][0] - low[0][0]) * 0.55) as f64,
            (low[0][1] + (low[1][1] - low[0][1]) * 0.55 - 80.0) as f64,
        ];
        Some(Demo::new(
            "Leafcutters at La Selva. Tap to drop a leaf.",
            vec![Stroke::tap(0.5, at)],
        ))
    }

    fn style(&self) -> Option<Style> {
        Some(Style {
            name: "Pigsy Eats Watermelon",
            maker: "Wan Guchan",
            place: "Shanghai Animation Film Studio",
            year: 1958,
        })
    }

    fn museum(&self) -> Vec<toy_kit::info::Exhibit> {
        crate::museum()
    }

    fn rules(&self) -> Option<Rules> {
        Some(Rules::lines(&[
            "Leafcutter ants don't eat leaves. They carry the pieces home to grow the fungus they eat.",
            "They follow the trail by its scent, and lay more as they go. The rules are above.",
            "Tap to drop a leaf. Drag across the trail to wipe its scent.",
        ]))
    }

    fn switches(&self) -> Vec<Switch> {
        Switch::all(&colony::RULES, &self.colony.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if i < colony::RULES.len() {
            self.colony.on[i] = on;
            if i == colony::RIDE && !on {
                for a in &mut self.colony.ants {
                    a.rider = None;
                }
            }
        }
    }

    fn save(&self) -> Option<String> {
        serde_json::to_string(&serde_json::json!({ "hour": self.colony.hour })).ok()
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        let Ok(v) = serde_json::from_str::<serde_json::Value>(saved) else {
            return;
        };
        if let Some(h) = v.get("hour").and_then(|h| h.as_f64()) {
            if h.is_finite() {
                // (in f64 first: a saved hour past f32's range would be infinite, its remainder NaN)
                self.colony.hour = (h.rem_euclid(24.0) as f32).rem_euclid(24.0);
            }
        }
    }
}

toy_kit::ios_shell!(Leafcutters);

/// The museum card (`Toy::museum`), and where each label comes from for its wing's globe in Terra.
pub fn museum() -> Vec<toy_kit::info::Exhibit> {
    use toy_kit::info::Exhibit;
    vec![
        Exhibit::look(
            "Pigsy Eats Watermelon",
            "Wan Guchan, Shanghai Animation Film Studio, 1958",
            "The first paper-cut film. Paper figures, moved a frame at a time on a stand the team built themselves.",
        ).at(121.47, 31.23)
        .see("Watch it at Chinese Film Classics", "https://chinesefilmclassics.org/pigsy-eats-a-watermelon-1958/"),
        Exhibit::sound(
            "Jingju percussion",
            "Beijing opera's band: clapper-drum, cymbals, big and small gongs",
            "The clapper-drum leads. The 1958 film made its sound effects on these same instruments.",
        ).at(116.40, 39.90)
        .see("Hear them at Universitat Pompeu Fabra", "https://compmusic.upf.edu/examples-percussion-bo"),
        Exhibit::real(
            "Leafcutter ants",
            "Atta cephalotes, in the lowland forest of Costa Rica",
            "They feed the leaves to a fungus, and eat the fungus. Small ants ride along to guard the carriers from flies.",
        ).here()
        .see("Read about them at McGill University", "https://www.mcgill.ca/oss/article/did-you-know/did-you-know-leafcutter-ants-are-farmers-who-grow-fungi"),
        Exhibit::place(
            "La Selva Biological Station, Costa Rica",
            "Bird tours from about 5:45 a.m., and night tours",
            "3 km south of Puerto Viejo de Sarapiquí, beside Braulio Carrillo National Park. It has rooms and a restaurant.",
        )
        .see("Plan a visit with Visit Costa Rica", "https://www.visitcostarica.com/blog/la-selva-biological-station"),
    ]
}
