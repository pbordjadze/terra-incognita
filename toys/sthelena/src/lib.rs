//! St Helena (a working title): whale sharks gathering in the lee of St Helena, off Jamestown, in the
//! southern summer. About a hundred are round the island at once from December to May, males and females,
//! most of them grown: most likely they come to mate, and the males follow the females close. Feeding is
//! rare there, but when skipjack tuna spawn at the surface the sharks come to the eggs and feed with their
//! mouths open at the top of the water (Perry et al. 2020; `sea.rs`). A tap spawns the tuna there; a
//! sideways drag cranks the cloth along the coast.
//!
//! Shown as a moving panorama of the 1840s, the way Benjamin Russell and Caleb Purrington showed their
//! Grand Panorama of a Whaling Voyage 'Round the World (New Bedford, 1848), whose St Helena section is
//! lost: water-based paint on cotton sheeting wound between spools and cranked past a proscenium, lit from
//! the footlights, with cut-out figures moved across it (`stage.rs`, `cloth.wgsl`, `pieces.wgsl`).

pub mod museum;
pub mod sea;
pub mod sound;
pub mod stage;

use sea::Sea;
use sound::Sound;
use stage::{Layout, Show, Stage};
use toy_kit::switches::Switch;
use toy_kit::{info, Ctx, Phase, PointerEvent, Synth, Toy};

/// Where it is: James Bay, Jamestown, St Helena (lon, lat).
pub const PLACE: (f64, f64) = (-5.7175, -15.9244);
/// Jamestown's place on the cloth (cloth heights from its left end).
const HOME: f32 = 0.95;
/// How far the cloth is cranked in at the opening, and how long that takes (s).
const CRANK_IN: f32 = 0.3;
const CRANK_IN_S: f32 = 4.0;
/// A touch that moves less than this (points) is a tap.
const STILL_PT: f64 = 10.0;

struct Finger {
    id: u64,
    start: [f64; 2],
    at: [f64; 2],
    moved: bool,
}

pub struct StHelena {
    layout: Layout,
    sea: Sea,
    stage: Stage,
    sound: Sound,
    fingers: Vec<Finger>,
    scroll: f32,
    /// the cloth's speed (cloth heights a second) as the spool runs on
    vel: f32,
    /// the opening's crank-in still to run (0..1)
    opening: f32,
    t: f64,
    motion: bool,
}

impl StHelena {
    fn clamp_scroll(&mut self) {
        let (a, b) = self.layout.ends();
        if self.scroll < a || self.scroll > b {
            self.vel = 0.0;
        }
        self.scroll = self.scroll.clamp(a, b);
    }
    fn home(&self) -> f32 {
        let (a, b) = self.layout.ends();
        HOME.clamp(a, b)
    }
    fn pan_of(&self, x: f32) -> f32 {
        ((x - self.scroll) * self.layout.hc / (self.layout.w * 0.5)).clamp(-1.0, 1.0)
    }
    fn tap(&mut self, ctx: &mut Ctx, p: [f64; 2]) {
        let k = ctx.ppp as f32;
        let (x, z) = self
            .layout
            .sea([p[0] as f32 * k, p[1] as f32 * k], self.scroll);
        self.sea.spawn(x, z);
        self.sound.spawned(self.pan_of(x));
        ctx.haptic();
    }
}

impl Toy for StHelena {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let layout = Layout::new(ctx.width, ctx.height, ctx.ppp);
        let stage = Stage::new(&ctx.gpu, &layout);
        let mut toy = StHelena {
            layout,
            sea: Sea::new(HOME),
            stage,
            sound: Sound::default(),
            fingers: Vec::new(),
            scroll: HOME,
            vel: 0.0,
            opening: if ctx.reduce_motion { 0.0 } else { 1.0 },
            t: 0.0,
            motion: !ctx.reduce_motion,
        };
        toy.scroll = toy.home() + CRANK_IN * toy.opening;
        toy.clamp_scroll();
        Ok(toy)
    }

    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.stage.ready()
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.layout = Layout::new(ctx.width, ctx.height, ctx.ppp);
        self.stage = Stage::new(&ctx.gpu, &self.layout);
        self.fingers.clear();
        self.clamp_scroll();
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.motion = !ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        let p = [e.x, e.y];
        if !p[0].is_finite() || !p[1].is_finite() {
            return;
        }
        match e.phase {
            Phase::Down => {
                self.fingers.retain(|f| f.id != e.id);
                if self.fingers.len() < 5 {
                    self.fingers.push(Finger {
                        id: e.id,
                        start: p,
                        at: p,
                        moved: false,
                    });
                }
            }
            Phase::Move => {
                let k = ctx.ppp as f32;
                let hc = self.layout.hc;
                if let Some(f) = self.fingers.iter_mut().find(|f| f.id == e.id) {
                    let dx = (p[0] - f.at[0]) as f32;
                    f.at = p;
                    if (p[0] - f.start[0]).hypot(p[1] - f.start[1]) > STILL_PT {
                        f.moved = true;
                    }
                    if f.moved {
                        let d = -dx * k / hc;
                        self.scroll += d;
                        self.vel = self.vel * 0.6 + 0.4 * d * 60.0;
                        self.opening = 0.0;
                        self.sound.cranked(d);
                    }
                }
                self.clamp_scroll();
            }
            Phase::Up => {
                if let Some(i) = self.fingers.iter().position(|f| f.id == e.id) {
                    let f = self.fingers.remove(i);
                    if !f.moved {
                        self.tap(ctx, f.start);
                    }
                }
            }
            _ => self.fingers.retain(|f| f.id != e.id),
        }
    }

    fn update(&mut self, _ctx: &mut Ctx, t: f64, dt: f64) {
        let dt = (dt as f32).clamp(0.0, 0.1);
        self.t = t;
        let held = self.fingers.iter().any(|f| f.moved);
        if self.opening > 0.0 {
            // the showman cranking the cloth in, slowing as Jamestown comes to the middle
            let before = self.scroll;
            self.opening = (self.opening - dt / CRANK_IN_S).max(0.0);
            let e = self.opening * self.opening * (3.0 - 2.0 * self.opening);
            self.scroll = self.home() + CRANK_IN * e;
            self.sound.cranked(self.scroll - before);
            self.vel = 0.0;
        } else if !held {
            let d = self.vel * dt;
            self.scroll += d;
            self.sound.cranked(d);
            self.vel *= (-dt * 2.2).exp();
            if self.vel.abs() < 1e-3 {
                self.vel = 0.0;
            }
        }
        self.clamp_scroll();
        self.sea.step(&self.layout, self.scroll, dt);
        let h = self.sea.heard;
        self.sound.gulped(h.gulps, self.pan_of(h.gulp_pan));
        let crank = if self.opening > 0.0 {
            0.6 * self.opening.min(0.5) * 2.0
        } else {
            (self.vel.abs() * 3.0).min(1.0)
        };
        self.sound.set(crank, h.boil, h.feeding, h.near);
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        let show = Show {
            t: (self.t % 3600.0) as f32,
            scroll: self.scroll,
            crank: self.vel,
            flicker: if self.motion { 1.0 } else { 0.0 },
            motion: if self.motion { 1.0 } else { 0.0 },
        };
        self.stage
            .draw(&ctx.gpu, &mut enc, target, &self.layout, &self.sea, &show);
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn save(&self) -> Option<String> {
        Some(format!("{} {:.3}", self.sea.save(), self.scroll))
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        let parts: Vec<&str> = saved.split_whitespace().collect();
        if parts.len() != 4 {
            return;
        }
        for (i, s) in parts.iter().take(3).enumerate() {
            if let Ok(v) = s.parse::<u8>() {
                self.sea.on[i] = v != 0;
            }
        }
        if let Ok(s) = parts[3].parse::<f32>() {
            if s.is_finite() {
                self.scroll = s;
                self.opening = 0.0;
                self.clamp_scroll();
            }
        }
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let l = &self.layout;
        let k = l.ppp as f64;
        let pt = |x: f32, y: f32| [x as f64 / k, y as f64 / k];
        let near = l.yh + (l.yf - l.yh) * 0.55;
        vec![
            ("sea".into(), pt(l.w * 0.5, l.yh + (l.yf - l.yh) * 0.4)),
            ("near".into(), pt(l.w * 0.4, near)),
            ("left".into(), pt(l.w * 0.15, l.yh + (l.yf - l.yh) * 0.3)),
            ("right".into(), pt(l.w * 0.85, l.yh + (l.yf - l.yh) * 0.3)),
            ("town".into(), pt(l.w * 0.5, l.yh - l.hc * 0.05)),
            ("sky".into(), pt(l.w * 0.5, l.yv + l.hc * 0.1)),
        ]
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let a = self.anchors();
        let at = |n: &str| {
            a.iter()
                .find(|x| x.0 == n)
                .map(|x| x.1)
                .unwrap_or([200.0, 500.0])
        };
        Some(info::Demo::new(
            "Whale sharks off St Helena. Tap the sea, drag to crank.",
            vec![
                info::Stroke::tap(0.4, at("near")),
                info::Stroke::drag(2.6, 1.2, at("right"), at("left")),
            ],
        ))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "Grand Panorama of a Whaling Voyage 'Round the World",
            maker: "Benjamin Russell and Caleb Purrington",
            place: "New Bedford",
            year: 1848,
        })
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "Each summer about a hundred whale sharks gather in the calm lee of St Helena, males and females, most of them grown.",
            "Why come so far? Most likely to mate: the males follow the females close. When skipjack tuna spawn, the sharks feed on the eggs at the surface.",
            "The rules are above. Tap the sea and the tuna spawn there. Drag sideways to crank the painted cloth along the coast.",
        ]))
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        museum::labels()
    }

    fn switches(&self) -> Vec<Switch> {
        Switch::all(&sea::RULES, &self.sea.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(r) = self.sea.on.get_mut(i) {
            *r = on;
        }
    }
}

toy_kit::ios_shell!(StHelena);
