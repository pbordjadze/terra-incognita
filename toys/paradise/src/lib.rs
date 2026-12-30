//! Paradise (a working title): a male Lawes's parotia on his display court in the forest of the Tari valley,
//! Hela, Papua New Guinea. He keeps a patch of earth swept bare under a sapling; when females come to sit on
//! the sapling he dances for them below, the skirt of flank plumes raised all round him, the six wires on
//! his head waggling and the breast shield flashing yellow and blue as he turns (`court.rs`, `dance.rs`).
//! The females watch, and in their time go on to other males' courts. A tap on the branch calls a female
//! down to it; a tap on the court drops a leaf, which he stops to clear.
//!
//! It is made as Dušan Marek made his first films in Sydney (1952), before he went to live in New Guinea:
//! puppets of plasticine on a tabletop set, moved by hand between exposures and shot a frame at a time on
//! 16 mm. Every figure is modelled in clay for each exposure (`rig.rs`, `stage.rs`, `clay.rs`), twelve a
//! second, each photographed for two frames; the lamps light the clay (`light.wgsl`) and the film and
//! projector show it (`camera.wgsl`). The sound is a 1950s field tape at the court's edge (`sound.rs`).

pub mod clay;
pub mod court;
pub mod dance;
pub mod rig;
pub mod sound;
pub mod stage;

use clay::Clay;
use court::{Court, Fly, MalePose};
use stage::{Hands, Rng, Stage, CAM, COURT, PERCH_X, PERCH_Y, PERCH_Z, PITCH};
use toy_kit::backdrop::{Backdrop, BackdropParams};
use toy_kit::layer::Layer;
use toy_kit::{info, Ctx, Phase, PointerEvent, Synth, Toy};

/// Where it is: Tari, Hela Province (lon, lat).
pub const PLACE: (f64, f64) = (142.95, -5.85);

/// Exposures a second (each projected for two frames of 24).
const DRAWINGS: f64 = 12.0;
const FRAMES: f64 = 24.0;
/// The clay is modelled and lit at this share of the screen's pixels: 16 mm's own resolution.
const GRAIN: f32 = 0.5;

const LIGHT: &str = include_str!("light.wgsl");
const CAMERA: &str = include_str!("camera.wgsl");

pub struct Paradise {
    court: Court,
    sound: sound::Sound,
    clay: Clay,
    exposure: Layer,
    light: Backdrop,
    camera: Backdrop,
    size: [u32; 2],
    gsize: [u32; 2],
    ppp: f64,
    still: bool,
    t: f64,
    drawing: i64,
    drawn: Option<i64>,
    /// the puppets as posed for the exposure now
    male: MalePose,
    male_touch: u32,
    /// the court's clock when they were posed
    posed_at: f32,
    females: Vec<court::Female>,
    leaves: Vec<court::Leaf>,
    /// a finger down: its id, where (pt) and when
    down: Option<(u64, [f64; 2], f64)>,
}

fn gsize_of(size: [u32; 2]) -> [u32; 2] {
    [
        ((size[0] as f32 * GRAIN).round() as u32).max(1),
        ((size[1] as f32 * GRAIN).round() as u32).max(1),
    ]
}

impl Paradise {
    fn stage(&self) -> Stage {
        Stage::new([self.gsize[0] as f32, self.gsize[1] as f32])
    }

    /// A point (pt) as the G-buffer's pixel.
    fn gpx(&self, pt: [f64; 2]) -> [f32; 2] {
        let k = self.gsize[0] as f64 / self.size[0].max(1) as f64 * self.ppp;
        [(pt[0] * k) as f32, (pt[1] * k) as f32]
    }

    /// A world point as a point on the screen (pt).
    fn pt_of(&self, p: [f32; 3]) -> [f64; 2] {
        let s = self.stage().project(p);
        let k = self.gsize[0] as f64 / self.size[0].max(1) as f64 * self.ppp;
        [s.px[0] as f64 / k, s.px[1] as f64 / k]
    }

    fn targets(&mut self, ctx: &Ctx) {
        self.gsize = gsize_of(self.size);
        self.clay = Clay::new(&ctx.gpu, self.gsize);
        self.exposure = Layer::new(&ctx.gpu, self.gsize);
        self.light = Backdrop::textured(&ctx.gpu, "paradise light", LIGHT, &self.clay.gbuf);
        self.camera = Backdrop::textured(&ctx.gpu, "paradise camera", CAMERA, &self.exposure.view);
        self.drawn = None;
    }

    /// The puppets posed for a new exposure: where they are now. The hand touches the male only if he moved.
    fn pose(&mut self) {
        let m = self.court.male.pose;
        let moved = (m.pos[0] - self.male.pos[0]).abs()
            + (m.pos[2] - self.male.pos[2]).abs()
            + (m.yaw - self.male.yaw).abs() * 0.1
            + (m.skirt - self.male.skirt).abs() * 0.1
            + (m.waggle - self.male.waggle).abs() * 0.05
            + (m.crouch - self.male.crouch).abs() * 0.1
            + (m.peck - self.male.peck).abs() * 0.1;
        if moved > 0.002 {
            self.male_touch = self.male_touch.wrapping_add(1);
        }
        self.male = m;
        self.posed_at = self.court.t;
        self.females.clone_from(&self.court.females);
        self.leaves.clone_from(&self.court.leaves);
    }

    /// The table as the lens sees it, modelled, lit and exposed for exposure `d`.
    fn expose(&mut self, ctx: &mut Ctx, d: i64) {
        let stage = self.stage();
        let now = self.posed_at;
        // the puppets never go back to quite the same place: a millimetre or two, a hair of a turn
        let mut j = Rng::new(d as u64 ^ 0x5EED);
        let mut jit = move |k: f32| (j.f() - 0.5) * k;
        self.clay.boil = (d.rem_euclid(1000)) as f32;
        {
            let mut h = Hands {
                stage: &stage,
                out: &mut self.clay.pieces,
            };
            stage::set(&mut h);
            for l in &self.leaves {
                rig::leaf(&mut h, l);
            }
            for f in &self.females {
                let mut f = *f;
                f.x += jit(0.003);
                rig::female(&mut h, &f, now);
            }
            let seed = 10.0 + (self.male_touch % 997) as f32 * 13.0;
            let mut m = self.male;
            m.pos[0] += jit(0.003);
            m.pos[2] += jit(0.003);
            m.yaw += jit(0.06);
            m.waggle += jit(0.05);
            rig::male(&mut h, &m, seed);
        }
        let mut r = Rng::new(d as u64 ^ 0x1A3);
        let flicker = if self.still {
            1.0
        } else {
            1.0 + 0.1 * (r.f() - 0.5)
        };
        let params = BackdropParams {
            time: self.t as f32,
            scale: 1.0,
            center: [0.0, 0.0],
            p: [
                stage.c[1],
                stage.f,
                CAM[1],
                PITCH,
                self.gsize[0] as f32 / 600.0,
                flicker,
                stage.c[0],
                CAM[2],
            ],
        };
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.clay.render(&ctx.gpu, &mut enc);
        self.light
            .render(&ctx.gpu, &mut enc, &self.exposure.view, self.gsize, &params);
        ctx.gpu.queue.submit([enc.finish()]);
    }

    /// Where a tap lands: on the branch (or above it) it calls a female; on the floor it drops a leaf.
    fn tap(&mut self, ctx: &mut Ctx, pt: [f64; 2]) {
        let stage = self.stage();
        let g = self.gpx(pt);
        let perch = stage.project([0.0, PERCH_Y, PERCH_Z]);
        let below = perch.px[1] + 0.09 * perch.ppm;
        if g[1] < below {
            let w = stage.on_wall(g, PERCH_Z);
            self.court
                .call_female(w[0].clamp(PERCH_X[0] + 0.05, PERCH_X[1] - 0.05));
            ctx.haptic();
        } else if let Some(w) = stage.on_plane(g, 0.0) {
            let x = w[0].clamp(-0.9, 0.9);
            let z = w[2].clamp(-0.6, 0.9);
            // a twig shaken loose overhead: a few leaves together
            for k in 0..3 {
                let o = k as f32 - 1.0;
                self.court
                    .drop_leaf(x + o * 0.05, z + o * 0.02, 0.12 + 0.05 * k as f32);
            }
            ctx.haptic();
        }
    }
}

impl Toy for Paradise {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let size = [ctx.width.max(1), ctx.height.max(1)];
        let gsize = gsize_of(size);
        let clay = Clay::new(&ctx.gpu, gsize);
        let exposure = Layer::new(&ctx.gpu, gsize);
        let light = Backdrop::textured(&ctx.gpu, "paradise light", LIGHT, &clay.gbuf);
        let camera = Backdrop::textured(&ctx.gpu, "paradise camera", CAMERA, &exposure.view);
        let court = Court::new();
        let male = court.male.pose;
        Ok(Paradise {
            females: court.females.clone(),
            leaves: court.leaves.clone(),
            court,
            sound: sound::Sound::default(),
            clay,
            exposure,
            light,
            camera,
            size,
            gsize,
            ppp: ctx.ppp,
            still: ctx.reduce_motion,
            t: 0.0,
            drawing: 0,
            drawn: None,
            male,
            male_touch: 0,
            posed_at: 0.0,
            down: None,
        })
    }

    // (its two passes' pipelines are made on threads of their own: toy_kit::backdrop)
    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        let a = self.light.ready();
        let b = self.camera.ready();
        a && b
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size = [ctx.width.max(1), ctx.height.max(1)];
        self.ppp = ctx.ppp;
        self.targets(ctx);
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.still = ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        let pt = [e.x, e.y];
        match e.phase {
            Phase::Down => {
                if self.down.is_none() {
                    self.down = Some((e.id, pt, e.t));
                }
            }
            Phase::Move => {}
            Phase::Up | Phase::Cancel => {
                if let Some((id, at, t0)) = self.down {
                    if id != e.id {
                        return;
                    }
                    self.down = None;
                    let moved = (pt[0] - at[0]).hypot(pt[1] - at[1]);
                    if e.phase == Phase::Up && moved < 30.0 && e.t - t0 < 0.8 {
                        self.tap(ctx, at);
                    }
                }
            }
        }
    }

    fn shaken(&mut self, ctx: &mut Ctx) {
        // a gust in the canopy: a shower of leaves
        let mut r = Rng::new((self.t * 1000.0) as u64);
        for _ in 0..6 {
            let x = r.range(-0.7, 0.7);
            let z = r.range(-0.3, 0.4);
            let from = r.range(0.9, 1.6);
            self.court.drop_leaf(x, z, from);
        }
        ctx.haptic();
    }

    fn update(&mut self, _ctx: &mut Ctx, t: f64, dt: f64) {
        self.t = t;
        self.court.run(dt as f32);
        self.sound.hear(&self.court.events);
        self.court.events.clear();
        let ballet = matches!(
            self.court.male.act,
            court::Act::Display(court::Phase::Ballet) | court::Act::Display(court::Phase::Bounce)
        );
        self.sound.waggle(if ballet { 1.0 } else { 0.0 });
        let rate = if self.still { DRAWINGS / 2.0 } else { DRAWINGS };
        let d = (t * rate).floor() as i64;
        if d != self.drawing || self.drawn.is_none() {
            self.drawing = d;
            self.pose();
        }
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        if self.drawn != Some(self.drawing) {
            let d = self.drawing;
            self.expose(ctx, d);
            self.drawn = Some(d);
        }
        let e = (self.t * FRAMES).floor();
        let mut r = Rng::new(e as u64 ^ 0xF11C);
        let k = if self.still { 0.0 } else { 1.0 };
        let weave = [
            (r.f() - 0.5) * 3.2 * self.ppp as f32 * k,
            (r.f() - 0.5) * 2.6 * self.ppp as f32 * k,
        ];
        let params = BackdropParams {
            time: self.t as f32,
            scale: 1.0,
            center: [0.0, 0.0],
            p: [
                weave[0],
                weave[1],
                self.ppp as f32,
                (e % 100_000.0) as f32,
                if self.still { 1.0 } else { 0.0 },
                0.0,
                0.0,
                0.0,
            ],
        };
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.camera
            .render(&ctx.gpu, &mut enc, target, [ctx.width, ctx.height], &params);
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn save(&self) -> Option<String> {
        let m = &self.court.male;
        let sitting = self
            .court
            .females
            .iter()
            .filter(|f| f.fly == Fly::Sit)
            .count();
        Some(format!("{} {} {}", m.x, m.z, sitting))
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        let v: Vec<f32> = saved
            .split_whitespace()
            .filter_map(|s| s.parse().ok())
            .filter(|x: &f32| x.is_finite())
            .collect();
        if v.len() == 3 {
            self.court.male.x = v[0].clamp(-COURT[0] * 0.9, COURT[0] * 0.9);
            self.court.male.z = v[1].clamp(-COURT[1] * 0.8, COURT[1] * 0.8);
        }
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let m = &self.court.male;
        vec![
            (
                "perch".into(),
                self.pt_of([0.0, stage::branch_y(0.0) + 0.05, PERCH_Z]),
            ),
            (
                "perch-left".into(),
                self.pt_of([-0.2, stage::branch_y(-0.2) + 0.05, PERCH_Z]),
            ),
            (
                "perch-right".into(),
                self.pt_of([0.24, stage::branch_y(0.24) + 0.05, PERCH_Z]),
            ),
            ("court".into(), self.pt_of([0.15, 0.0, 0.08])),
            ("court-left".into(), self.pt_of([-0.25, 0.0, 0.05])),
            ("male".into(), self.pt_of([m.x, 0.12, m.z])),
        ]
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let at = self.pt_of([0.24, stage::branch_y(0.24) + 0.05, PERCH_Z]);
        let leaf = self.pt_of([-0.22, 0.0, 0.06]);
        Some(info::Demo::new(
            "A parotia dancing. Tap the branch to call a watcher.",
            vec![info::Stroke::tap(0.5, at), info::Stroke::tap(3.2, leaf)],
        ))
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "In the Tari valley a male parotia sweeps a court bare under a branch, and dances there for the females on it.",
            "Who chooses the dancer? They do, watching one court and then the next.",
            "Tap the branch to call one. Tap the court to drop a leaf. The rules are above.",
        ]))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "Light of the Darkness",
            maker: "Dušan Marek",
            place: "Sydney",
            year: 1952,
        })
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        crate::museum()
    }

    fn switches(&self) -> Vec<toy_kit::switches::Switch> {
        toy_kit::switches::Switch::all(&court::RULES, &self.court.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(o) = self.court.on.get_mut(i) {
            *o = on;
        }
    }
}

toy_kit::ios_shell!(Paradise);

/// The museum card (`Toy::museum`), and where each label comes from for its wing's globe in Terra.
pub fn museum() -> Vec<toy_kit::info::Exhibit> {
    use toy_kit::info::Exhibit;
    vec![
        Exhibit::look(
            "Light of the Darkness",
            "Dušan Marek, Sydney, 1952",
            "Silent puppets of plasticine, moved by hand and shot a frame at a time on 16 mm. Two years later he went to live in New Guinea.",
        ).at(151.21, -33.87)
        .see(
            "Read about him at the Art Gallery of South Australia",
            "https://agsa.sa.gov.au/education/resources-educators/Du%C5%A1an-and-Voitre-Marek-Surrealists-at-sea/life-in-australia-surrealism-dreams-travel-and-the-ocean",
        ),
        Exhibit::sound(
            "Nagra II",
            "Kudelski, Switzerland, 1953",
            "A portable tape recorder with a clockwork motor and valves. Here, one track at the court's edge.",
        ).at(6.60, 46.58)
        .see("Read about it", "https://en.wikipedia.org/wiki/Nagra"),
        Exhibit::real(
            "Dramatic colour changes in a bird of paradise",
            "Stavenga, Leertouwer, Marshall and Osorio, 2011",
            "Each barbule of his breast is three mirrors: yellow-orange square on, blue tilted about 30 degrees.",
        ).at(6.57, 53.22)
        .see(
            "Read the paper",
            "https://pmc.ncbi.nlm.nih.gov/articles/PMC3107630/",
        ),
        Exhibit::place(
            "Tari, Hela, Papua New Guinea",
            "The centre of Huli country, 1,675 m up",
            "The courts are on the forest floor round the valley. Go with a local guide.",
        )
        .see(
            "Read about it",
            "https://en.wikipedia.org/wiki/Tari,_Papua_New_Guinea",
        ),
    ]
}
