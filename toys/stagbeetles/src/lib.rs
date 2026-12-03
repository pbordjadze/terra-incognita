//! Stag Beetles (a working title): male stag beetles at a sap flow on an oak branch on a June evening by
//! Kaunas, in 1910. They fly in at dusk and walk to the sap; two that meet size each other up, and either
//! the smaller backs off or they lock jaws and wrestle, until the winner lifts the loser off the bark and
//! lets it fall (`wood.rs`, after the studies in `SOURCES.md`). A finger sets a beetle down on the branch,
//! lifts one off, or flicks it away.
//!
//! It is made as Władysław Starewicz made *Lucanus Cervus* in Kaunas that year: real beetles, dried, their
//! legs and jaws put back on wire with sealing wax (`puppet.rs`), posed by hand on a lit set (`set.wgsl`)
//! and photographed a frame at a time, sixteen a second (`prims.wgsl`, `camera.rs`), printed in black and
//! white on a film that hardly sees red, tinted, and projected (`projector.wgsl`). A pianist in the hall
//! plays to it (`pianist.rs`, `piano.rs`, `sound.rs`).

pub mod beetle;
pub mod camera;
pub mod pianist;
pub mod piano;
pub mod pieces;
pub mod puppet;
pub mod sound;
pub mod specimen;
pub mod view;
pub mod wood;

use beetle::Act;
use camera::{Camera, Uniforms};
use pianist::{Cue, Seen};
use puppet::Stage;
use toy_kit::{info, Ctx, Haptic, Phase, PointerEvent, Synth, Toy};
use view::View;
use wood::{Event, Rng, Wood};

/// Where it is: Ąžuolynas, the oak grove in Kaunas (lon, lat).
pub const PLACE: (f64, f64) = (23.9395, 54.9045);

/// Exposures a second: the camera cranked a frame at a time, projected at the same speed.
const EXPOSURES: f64 = 16.0;
/// How far in front of the branch's middle a carried beetle is held (cm).
const CARRY_Y: f64 = -3.0;

/// A finger: which beetle it holds (if any), where and when it came down, and how fast it moves.
struct Hold {
    id: u64,
    beetle: Option<usize>,
    from: [f64; 2],
    at: f64,
    moved: bool,
    last: [f64; 2],
    last_t: f64,
    /// the finger's velocity in the wood (cm/s, along x and up)
    v: [f64; 2],
}

pub struct StagBeetles {
    wood: Wood,
    sound: sound::Sound,
    camera: Camera,
    stage: Stage,
    view: View,
    hold: Option<Hold>,
    t: f64,
    /// the exposure on the film now, and whether it's been made
    exposure: i64,
    due: bool,
    still: bool,
}

impl StagBeetles {
    fn uniforms(&self) -> Uniforms {
        let v = &self.view;
        let l = puppet::light();
        let mut r = Rng::new(self.exposure as u64 ^ 0xF11C);
        let k = if self.still { 0.0 } else { 1.0 };
        let gain = 1.0 + 0.07 * r.signed() * k;
        let weave = [r.signed() * 1.1 * v.ppp * k, r.signed() * 1.4 * v.ppp * k];
        Uniforms([
            v.size[0] as f32,
            v.size[1] as f32,
            v.s as f32,
            v.ppp as f32,
            v.o[0] as f32,
            v.o[1] as f32,
            v.ce as f32,
            v.se as f32,
            l[0] as f32,
            l[1] as f32,
            l[2] as f32,
            0.0,
            (self.exposure.rem_euclid(100_000)) as f32,
            gain as f32,
            weave[0] as f32,
            weave[1] as f32,
            if self.still { 1.0 } else { 0.0 },
            (self.t % 10_000.0) as f32,
            wood::SAP_X as f32,
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
        ])
    }

    /// Poses the puppets for the exposure now.
    fn pose(&mut self) {
        self.stage.begin(self.view);
        let frame = if self.still {
            self.exposure / 4
        } else {
            self.exposure
        };
        self.stage.froth(frame as f64 / EXPOSURES);
        for b in &self.wood.beetles {
            self.stage.beetle(b, frame, self.still);
        }
        self.stage.prims.truncate(camera::MAX_PRIMS);
        self.stage.sprites.truncate(camera::MAX_SPRITES);
    }

    /// The beetle under a finger at `p` (points), if any.
    fn beetle_at(&self, p: [f64; 2]) -> Option<usize> {
        let ppp = self.view.ppp;
        let mut best: Option<(usize, f64)> = None;
        for (i, b) in self.wood.beetles.iter().enumerate() {
            if matches!(b.act, Act::Away { .. }) {
                continue;
            }
            let f = b.frame();
            let c = self.view.px(f.at([0.6 * b.size, 0.0, 0.9 * b.size]));
            let d = ((c[0] / ppp - p[0]).powi(2) + (c[1] / ppp - p[1]).powi(2)).sqrt();
            let reach = 22.0 + 22.0 * b.size;
            if d < reach && best.is_none_or(|(_, bd)| d < bd) {
                best = Some((i, d));
            }
        }
        best.map(|(i, _)| i)
    }

    /// Whether a point (points) is on the branch, and where along it (cm).
    fn on_branch(&self, p: [f64; 2]) -> Option<f64> {
        let px = [p[0] * self.view.ppp, p[1] * self.view.ppp];
        let w = self.view.at(px, 0.0);
        let (zc, r) = wood::branch(w[0]);
        let mid = self.view.px([w[0], 0.0, zc]);
        let half = r * self.view.s;
        ((px[1] - mid[1]).abs() < half * 1.15).then_some(w[0])
    }

    fn hear(&mut self, ctx: &mut Ctx) {
        for i in 0..self.wood.events.len() {
            let (cue, feel) = match self.wood.events[i] {
                Event::Land { .. } => (Cue::Land, None),
                Event::Clash { force } => (Cue::Clash(force as f32), Some(Haptic::Tick)),
                Event::Tear => (Cue::Tear, None),
                Event::Throw => (Cue::Throw, Some(Haptic::Firm)),
                Event::Thud => (Cue::Thud, None),
                Event::Retreat => (Cue::Retreat, None),
                Event::Square => (Cue::Square, None),
            };
            self.sound.cue(cue);
            if let (Some(h), true) = (feel, self.hold.is_some()) {
                ctx.feel(h);
            }
        }
        self.wood.events.clear();
        let m = self.wood.mood();
        self.sound.see(Seen {
            flying: m.flying as f32,
            squaring: m.squaring as f32,
            wrestling: m.wrestling as f32,
            lifting: m.lifting as f32,
        });
    }

    fn finger_up(&mut self, ctx: &mut Ctx, h: Hold, e: &PointerEvent) {
        if let Some(i) = h.beetle {
            let v = if e.t - h.last_t < 0.08 {
                h.v
            } else {
                [0.0, 0.0]
            };
            self.wood.let_go(i, [v[0], 0.0, v[1]]);
            return;
        }
        if h.moved || e.phase != Phase::Up || e.t - h.at > 0.6 {
            return;
        }
        if let Some(x) = self.on_branch(h.from) {
            if self.wood.set_down(x).is_some() {
                self.wood
                    .events
                    .retain(|e| !matches!(e, Event::Land { .. }));
                self.sound.cue(Cue::Set);
                ctx.feel(Haptic::Soft);
            }
        } else {
            // a tap in the air: one comes flying to the branch below it
            let x = self.view.at([h.from[0] * self.view.ppp, 0.0], 0.0)[0];
            if let Some(i) = self
                .wood
                .beetles
                .iter()
                .position(|b| matches!(b.act, Act::Away { .. }))
            {
                self.wood.fly_in(i, x);
            }
        }
    }
}

impl Toy for StagBeetles {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let size = [ctx.width.max(1), ctx.height.max(1)];
        let view = View::new(size[0] as f64, size[1] as f64, ctx.ppp);
        let mut wood = Wood::new();
        // it opens a moment into the evening: the fight already on
        for _ in 0..30 {
            wood.run(1.0 / 60.0);
        }
        wood.events.clear();
        let mut toy = StagBeetles {
            wood,
            sound: sound::Sound::default(),
            camera: Camera::new(&ctx.gpu, size, ctx.assets.read("specimen.png")?),
            stage: Stage::new(view),
            view,
            hold: None,
            t: 0.0,
            exposure: 0,
            due: true,
            still: ctx.reduce_motion,
        };
        toy.pose();
        Ok(toy)
    }

    fn warm(&mut self, ctx: &mut Ctx) -> bool {
        if self.camera.built() {
            return true;
        }
        match self.camera.ready(&ctx.gpu) {
            Ok(true) => {}
            Ok(false) => return false,
            Err(e) => {
                // a sheet that won't load leaves the cut pieces out (the next slice goes on without
                // them), never the film
                eprintln!("stagbeetles: the cut pieces did not load: {e}");
                return false;
            }
        }
        if !self.camera.idle(&ctx.gpu) {
            return false;
        }
        let u = self.uniforms();
        self.camera.write(&ctx.gpu, &u);
        self.camera.build(&ctx.gpu)
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        let size = [ctx.width.max(1), ctx.height.max(1)];
        self.view = View::new(size[0] as f64, size[1] as f64, ctx.ppp);
        self.camera.resize(&ctx.gpu, size);
        self.pose();
        self.due = true;
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.still = ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        let p = [e.x, e.y];
        match e.phase {
            Phase::Down => {
                if self.hold.is_some() {
                    return;
                }
                let beetle = self.beetle_at(p);
                if let Some(i) = beetle {
                    self.wood.pick(i);
                    self.sound.cue(Cue::Pick);
                    ctx.feel(Haptic::Tick);
                }
                self.hold = Some(Hold {
                    id: e.id,
                    beetle,
                    from: p,
                    at: e.t,
                    moved: false,
                    last: p,
                    last_t: e.t,
                    v: [0.0, 0.0],
                });
            }
            Phase::Move => {
                let view = self.view;
                let Some(h) = self.hold.as_mut().filter(|h| h.id == e.id) else {
                    return;
                };
                if (p[0] - h.from[0]).hypot(p[1] - h.from[1]) > 8.0 {
                    h.moved = true;
                }
                let dt = (e.t - h.last_t).max(1e-3);
                let k = view.ppp / view.s;
                let v = [(p[0] - h.last[0]) * k / dt, -(p[1] - h.last[1]) * k / dt];
                if v.iter().all(|x| x.is_finite()) {
                    h.v = [h.v[0] * 0.4 + v[0] * 0.6, h.v[1] * 0.4 + v[1] * 0.6];
                }
                h.last = p;
                h.last_t = e.t;
                if let Some(i) = h.beetle {
                    let w = view.at([p[0] * view.ppp, p[1] * view.ppp], CARRY_Y);
                    self.wood.carry(i, w);
                }
            }
            Phase::Up | Phase::Cancel => {
                let Some(h) = self.hold.take() else { return };
                if h.id != e.id {
                    self.hold = Some(h);
                    return;
                }
                self.finger_up(ctx, h, &e);
            }
        }
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        self.t = t;
        self.wood.run(dt);
        self.hear(ctx);
        let rate = if self.still {
            EXPOSURES / 4.0
        } else {
            EXPOSURES
        };
        let e = (t * rate).floor() as i64;
        if e != self.exposure {
            self.exposure = e;
            self.pose();
            self.due = true;
        }
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        let u = self.uniforms();
        self.camera.write(&ctx.gpu, &u);
        if !self.camera.built() {
            self.camera.build(&ctx.gpu);
        } else if self.due || !self.camera.exposed() {
            self.camera
                .expose(&ctx.gpu, &self.stage.prims, &self.stage.sprites);
            self.due = false;
        }
        self.camera.project(&ctx.gpu, target);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn save(&self) -> Option<String> {
        let xs: Vec<String> = self
            .wood
            .beetles
            .iter()
            .map(|b| format!("{:.3}", b.x))
            .collect();
        Some(xs.join(" "))
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        let xs: Vec<f64> = saved
            .split_whitespace()
            .take(8)
            .filter_map(|s| s.parse().ok())
            .collect();
        self.wood.restore(&xs);
        self.hold = None;
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let v = &self.view;
        let pt = |p: [f64; 3]| {
            let q = v.px(p);
            [q[0] / v.ppp, q[1] / v.ppp]
        };
        let mut out = vec![
            (
                "branch".to_string(),
                pt([-7.5, -2.0, wood::top(-7.5) - 0.8]),
            ),
            (
                "branch-right".to_string(),
                pt([8.0, -2.0, wood::top(8.0) - 0.8]),
            ),
            ("sky".to_string(), pt([4.0, 0.0, wood::top(4.0) + 16.0])),
            ("below".to_string(), pt([6.0, -8.0, wood::top(6.0) - 18.0])),
        ];
        for (i, b) in self.wood.beetles.iter().enumerate() {
            if !matches!(b.act, Act::Away { .. }) {
                let f = b.frame();
                out.push((
                    format!("beetle{i}"),
                    pt(f.at([0.6 * b.size, 0.0, 0.9 * b.size])),
                ));
            }
        }
        out
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let v = &self.view;
        let q = v.px([-8.0, -2.0, wood::top(-8.0) - 0.8]);
        Some(info::Demo::new(
            "Stag beetles at the sap. Tap the branch for another.",
            vec![info::Stroke::tap(0.6, [q[0] / v.ppp, q[1] / v.ppp])],
        ))
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "At dusk in June, male stag beetles fly to the sap weeping from an oak, and fight there.",
            "Who wins? Most often the bigger. They size each other up, lock jaws, and the winner lifts the loser off the bark and lets it fall.",
            "Tap the branch to set one down. Hold one to lift it off; flick it to throw it.",
        ]))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "Lucanus Cervus",
            maker: "Władysław Starewicz",
            place: "Kaunas",
            year: 1910,
        })
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        museum()
    }

    fn switches(&self) -> Vec<toy_kit::switches::Switch> {
        toy_kit::switches::Switch::all(&wood::RULES, &self.wood.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(o) = self.wood.on.get_mut(i) {
            *o = on;
        }
    }
}

/// The museum card: the film the look follows (and one that survives to watch), the pianist's trade, the
/// study of the fights, and the oak grove.
fn museum() -> Vec<info::Exhibit> {
    use info::Exhibit;
    vec![
        Exhibit::look(
            "Lucanus Cervus",
            "Władysław Starewicz, Kaunas, 1910",
            "Live beetles froze under the lamps, so he used dried ones, their legs on wire fixed with sealing wax, moved a frame at a time.",
        )
        .see("Read about it", "https://en.wikipedia.org/wiki/Lucanus_Cervus_(film)"),
        Exhibit::look(
            "The Cameraman's Revenge",
            "Władysław Starewicz, Moscow, 1912",
            "His beetle puppets again, two years on. This one survives.",
        )
        .see(
            "Watch it at the Public Domain Review",
            "https://publicdomainreview.org/collection/cameramans-revenge/",
        ),
        Exhibit::sound(
            "The picture-house pianist",
            "Cinemas of the Russian Empire, from about 1907",
            "A pianist played each film by ear, and was asked for its noises too: footsteps, a body falling.",
        )
        .see(
            "Read B. Borodin's study (in Russian)",
            "https://gitr.ru/data/events/2020/borodin_16.2.pdf",
        ),
        Exhibit::real(
            "Know your enemy and know yourself",
            "Redolfi De Zan, Carpaneto and Romiti, 2023",
            "Males from an Umbrian oak wood, paired on a log and filmed. The bigger mostly won, lifting its rival and letting it go in the air.",
        )
        .see(
            "Read the study",
            "https://www.researchsquare.com/article/rs-3047542/v1",
        ),
        Exhibit::place(
            "Ąžuolynas, Kaunas, Lithuania",
            "The city's oak grove",
            "Europe's largest town stand of old oaks. Stag beetles are thought gone from Lithuania now; look for them on June evenings farther south.",
        )
        .see("Read about it", "https://en.wikipedia.org/wiki/%C4%84%C5%BEuolynas"),
    ]
}

toy_kit::ios_shell!(StagBeetles);
