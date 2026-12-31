//! Flamingos (a working title): Lake Bogoria in Kenya's Rift Valley, seen from its western shore at
//! Loburu, where the hot springs boil and spout on the beach and lesser flamingos crowd the soda lake. A
//! group of them marches: necks up, heads flagging as they call, stepping together, the group drifting
//! and wheeling as one (`flock.rs`), while the rest wade and feed. A finger on the water wades into the
//! flock (they part round it and close again); a tap on a spring makes it spout and its steam drifts out
//! over them (`springs.rs`).
//!
//! Drawn as Ryan Larkin drew *Walking* (National Film Board of Canada, 1968): figures on white paper,
//! each walker in its own manner, here a wash with a brush over it (`figure.rs`), every drawing made
//! anew and shot a frame at a time under the animation camera (`camera.wgsl`). The washes are pigment
//! pooled on the sheet and dried there (`wash.rs`, `paper.wgsl`); the brush and pen lie over them
//! (`hand.rs`). The setting is held, light, behind (`scene.rs`).

pub mod figure;
pub mod flock;
pub mod hand;
pub mod scene;
pub mod sound;
pub mod springs;
pub mod view;
pub mod wash;

use flock::{Bounds, Flock, Rng, RULES};
use hand::Hand;
use sound::Sound;
use springs::{Springs, SPRINGS};
use toy_kit::backdrop::{Backdrop, BackdropParams};
use toy_kit::paint::Painter;
use toy_kit::switches::Switch;
use toy_kit::{info, Ctx, Phase, PointerEvent, Synth, Toy};
use view::View;
use wash::Wash;

/// Where it is: the hot springs at Loburu, Lake Bogoria's western shore (lon, lat).
pub const PLACE: (f64, f64) = (36.0937, 0.2368);

/// Drawings a second (each shot for two frames of 24), and with Reduce Motion.
const DRAWINGS: f64 = 12.0;
const STILL: f64 = 3.0;
/// A finger within this of a spring (points) taps the spring.
const SPRING_PT: f32 = 46.0;
/// The water a finger can wade to (m).
const FAR: f32 = 26.0;

struct Finger {
    id: u64,
}

pub struct Flamingos {
    flock: Flock,
    springs: Springs,
    view: View,
    wash: Wash,
    ink: Painter,
    washes: wgpu::TextureView,
    sheet: wgpu::TextureView,
    paper: Backdrop,
    camera: Backdrop,
    sound: Sound,
    fingers: Vec<Finger>,
    /// the drawing on the sheet now (None: draw one) and whether its layers still need laying
    drawn: Option<i64>,
    composed: bool,
    order: Vec<(f32, usize)>,
    t: f64,
    motion: bool,
    size: [u32; 2],
}

fn texture(ctx: &Ctx, label: &str) -> wgpu::TextureView {
    ctx.gpu
        .texture(&wgpu::TextureDescriptor {
            label: Some(label),
            size: wgpu::Extent3d {
                width: ctx.width.max(1),
                height: ctx.height.max(1),
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: ctx.gpu.format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        })
        .create_view(&Default::default())
}

fn view_of(ctx: &Ctx) -> View {
    View::new(ctx.width as f32, ctx.height as f32, ctx.ppp as f32)
}

/// The near water the marching group keeps to, for this view.
fn bounds(v: &View) -> Bounds {
    Bounds {
        z0: 2.0,
        z1: 4.1,
        spread: (v.half_width(6.0) / 6.0 * 0.82).clamp(0.2, 1.6),
        half: [v.half_width(0.0), v.half_width(1.0) - v.half_width(0.0)],
    }
}

/// The layers a drawing is laid in, and the passes that lay them.
struct Passes {
    washes: wgpu::TextureView,
    sheet: wgpu::TextureView,
    paper: Backdrop,
    camera: Backdrop,
}

fn passes(ctx: &Ctx) -> Passes {
    let washes = texture(ctx, "flamingos-washes");
    let sheet = texture(ctx, "flamingos-sheet");
    let paper = Backdrop::textured(
        &ctx.gpu,
        "flamingos-paper",
        include_str!("paper.wgsl"),
        &washes,
    );
    let camera = Backdrop::textured(
        &ctx.gpu,
        "flamingos-camera",
        include_str!("camera.wgsl"),
        &sheet,
    );
    Passes {
        washes,
        sheet,
        paper,
        camera,
    }
}

impl Flamingos {
    fn spring_at(&self, p: [f32; 2]) -> Option<usize> {
        let r = SPRING_PT * self.view.ppp;
        SPRINGS.iter().position(|&(c, top)| {
            let foot = self.view.px([c[0], 0.0, c[1]]);
            let head = self.view.px([c[0], top * 0.5, c[1]]);
            [foot, head].iter().flatten().any(|q| {
                let d = (q[0] - p[0]).hypot(q[1] - p[1]);
                d < r
            })
        })
    }

    /// Draws drawing `d`: the held setting, then every bird far to near, then the springs on the shore.
    fn draw_sheet(&mut self, d: i64) {
        let seed = if self.motion { d as u64 } else { 7 };
        // a drawing not yet laid (frames skipped) is thrown away for the new one
        self.ink.shapes_over.clear();
        self.ink.shapes_add.clear();
        self.wash.shapes.clear();
        let mut h = Hand {
            ink: &mut self.ink,
            wash: &mut self.wash,
            rng: Rng::new(seed),
            view: self.view,
            veil: 0.0,
        };
        scene::setting(&mut h);
        self.order.clear();
        for (i, b) in self.flock.birds.iter().enumerate() {
            self.order.push((b.p[1], i));
        }
        self.order
            .sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
        let v = self.view;
        for &(_, i) in &self.order {
            let b = &self.flock.birds[i];
            let at = [b.p[0], 0.0, b.p[1]];
            let Some(px) = v.px(at) else {
                continue;
            };
            let k = v.scale(at);
            if px[0] < -k || px[0] > v.w + k || px[1] < 0.0 {
                continue;
            }
            h.veil = self.springs.veil(b.p);
            figure::draw(&mut h, b, px, k, b.heading.cos());
        }
        h.veil = 0.0;
        scene::springs(&mut h, &self.springs);
        self.drawn = Some(d);
        self.composed = false;
    }

    fn compose(&mut self, ctx: &Ctx, enc: &mut wgpu::CommandEncoder) {
        self.wash.render(&ctx.gpu, enc, &self.washes, self.size);
        let seed = self.drawn.unwrap_or(0) as f32 % 97.0;
        let params = BackdropParams {
            time: self.t as f32,
            scale: 1.0,
            center: [0.0, 0.0],
            p: [
                if self.motion { seed } else { 3.0 },
                ctx.ppp as f32,
                0.0,
                0.0,
                0.0,
                0.0,
                0.0,
                0.0,
            ],
        };
        self.paper
            .render(&ctx.gpu, enc, &self.sheet, self.size, &params);
        self.ink.render(&ctx.gpu, enc, &self.sheet, self.size, None);
        self.composed = true;
    }

    fn tell_sound(&self) {
        let e = &self.sound.0;
        let f = &self.flock;
        let flag = {
            let (s, n) = f
                .birds
                .iter()
                .filter(|b| b.mode == flock::Mode::March)
                .fold((0.0, 0.0), |(s, n), b| (s + b.flag, n + 1.0));
            if n > 0.0 {
                s / n
            } else {
                0.0
            }
        };
        e.flagging.set(flag);
        e.order.set(f.order);
        e.marching.set(f.marching as f32 / 15.0);
        e.going.set(f.going);
        e.wading.set(if f.wader.is_some() { 1.0 } else { 0.0 });
        e.roar.set(self.springs.roar);
        let across = f
            .centre()
            .map(|c| (c[0] / (f.bounds.spread * c[1]).max(0.5)).clamp(-1.0, 1.0))
            .unwrap_or(0.0);
        e.across.set(across);
    }
}

impl Toy for Flamingos {
    // (the paper's, the camera's and the wash's pipelines are made on threads of their own (toy_kit::backdrop,
    // wash.rs); `&`, not
    // `&&`, so both are polled, which in a browser makes both)
    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.paper.ready() & self.camera.ready() & self.wash.ready()
    }

    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let view = view_of(ctx);
        let mut flock = Flock::new(bounds(&view), 11);
        // the group is already marching when the toy opens
        for _ in 0..45 {
            flock.step(1.0 / 30.0);
        }
        flock.calls = 0;
        flock.stepped = 0;
        let p = passes(ctx);
        Ok(Flamingos {
            flock,
            springs: Springs::new(5),
            view,
            wash: Wash::new(&ctx.gpu),
            ink: Painter::new(&ctx.gpu),
            washes: p.washes,
            sheet: p.sheet,
            paper: p.paper,
            camera: p.camera,
            sound: Sound::default(),
            fingers: Vec::new(),
            drawn: None,
            composed: false,
            order: Vec::with_capacity(flock::BIRDS),
            t: 0.0,
            motion: !ctx.reduce_motion,
            size: [ctx.width, ctx.height],
        })
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size = [ctx.width, ctx.height];
        self.view = view_of(ctx);
        self.flock.bounds = bounds(&self.view);
        let p = passes(ctx);
        self.washes = p.washes;
        self.sheet = p.sheet;
        self.paper = p.paper;
        self.camera = p.camera;
        self.fingers.clear();
        self.flock.wader = None;
        self.drawn = None;
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.motion = !ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        if !(e.x.is_finite() && e.y.is_finite()) {
            return;
        }
        let k = ctx.ppp as f32;
        let p = [e.x as f32 * k, e.y as f32 * k];
        match e.phase {
            Phase::Down => {
                self.fingers.retain(|f| f.id != e.id);
                if self.fingers.len() >= 5 {
                    return;
                }
                if let Some(i) = self.spring_at(p) {
                    self.springs.spout(i);
                    ctx.haptic();
                    return;
                }
                if let Some(w) = self.view.ground(p, FAR) {
                    self.fingers.push(Finger { id: e.id });
                    self.flock.wader = Some(w);
                    self.flock.startle(w);
                    ctx.haptic();
                }
            }
            Phase::Move => {
                if self.fingers.iter().any(|f| f.id == e.id) {
                    if let Some(w) = self.view.ground(p, FAR) {
                        self.flock.wader = Some(w);
                    }
                }
            }
            _ => {
                self.fingers.retain(|f| f.id != e.id);
                if self.fingers.is_empty() {
                    self.flock.wader = None;
                }
            }
        }
    }

    fn update(&mut self, _ctx: &mut Ctx, t: f64, dt: f64) {
        let dt = (dt as f32).clamp(0.0, 0.1);
        self.t = t;
        // the flock in steps of at most a thirtieth (a long frame doesn't fling anyone)
        let n = (dt / (1.0 / 30.0)).ceil().clamp(1.0, 3.0) as usize;
        for _ in 0..n {
            self.flock.step(dt / n as f32);
        }
        self.flock.salutes(dt);
        self.springs.step(dt);
        let e = &self.sound.0;
        e.calls.add(std::mem::take(&mut self.flock.calls) as f32);
        e.steps.add(std::mem::take(&mut self.flock.stepped) as f32);
        e.startles
            .add(std::mem::take(&mut self.flock.startled) as f32);
        e.bubbles
            .add(std::mem::take(&mut self.springs.bubbles) as f32);
        e.spouts
            .add(std::mem::take(&mut self.springs.spouted) as f32);
        self.tell_sound();
        let hz = if self.motion { DRAWINGS } else { STILL };
        let d = (t * hz).floor() as i64;
        if self.drawn != Some(d) {
            self.draw_sheet(d);
        }
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        if !self.composed {
            self.compose(ctx, &mut enc);
        }
        let m = if self.motion { 1.0 } else { 0.0 };
        let params = BackdropParams {
            time: self.t as f32,
            scale: 1.0,
            center: [0.0, 0.0],
            p: [
                (self.drawn.unwrap_or(0) % 997) as f32 * m,
                ((self.t * 24.0).floor() % 1009.0) as f32 * m,
                ctx.ppp as f32,
                1.0 - m,
                0.0,
                0.0,
                0.0,
                0.0,
            ],
        };
        self.camera
            .render(&ctx.gpu, &mut enc, target, self.size, &params);
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn save(&self) -> Option<String> {
        let on: String = self
            .flock
            .on
            .iter()
            .map(|&b| if b { '1' } else { '0' })
            .collect();
        Some(on)
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        for (i, c) in saved.trim().chars().take(RULES.len()).enumerate() {
            match c {
                '1' => self.flock.set(i, true),
                '0' => self.flock.set(i, false),
                _ => {}
            }
        }
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let v = self.view;
        let k = v.ppp as f64;
        let pt = |p: [f32; 3]| {
            v.px(p)
                .map(|q| [q[0] as f64 / k, q[1] as f64 / k])
                .unwrap_or([v.w as f64 * 0.5 / k, v.h as f64 * 0.6 / k])
        };
        let c = self.flock.centre().unwrap_or([0.0, 6.0]);
        vec![
            ("flock".into(), pt([c[0], 0.3, c[1]])),
            ("flock-left".into(), pt([c[0] - 1.6, 0.0, c[1]])),
            ("flock-right".into(), pt([c[0] + 1.6, 0.0, c[1]])),
            (
                "spring".into(),
                pt([SPRINGS[0].0[0], 0.05, SPRINGS[0].0[1]]),
            ),
            (
                "spring2".into(),
                pt([SPRINGS[1].0[0], 0.05, SPRINGS[1].0[1]]),
            ),
            ("water".into(), pt([1.2, 0.0, 4.2])),
            ("far".into(), pt([-1.5, 0.0, 12.0])),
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
        let f = at("flock");
        Some(info::Demo::new(
            "Flamingos marching as one. Touch the water to wade in.",
            vec![
                info::Stroke::drag(0.4, 2.0, [f[0] - 130.0, f[1] + 20.0], [f[0] + 40.0, f[1]]),
                info::Stroke::tap(3.2, at("spring")),
            ],
        ))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "Walking",
            maker: "Ryan Larkin",
            place: "National Film Board of Canada, Montreal",
            year: 1968,
        })
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "Lesser flamingos on Lake Bogoria, in Kenya, march in tight groups: necks up, heads flagging, feet in step.",
            "Who turns them? Whoever is in front. The rest go as their neighbours go. The rules are above.",
            "Touch the water to wade in. Tap a hot spring.",
        ]))
    }

    fn switches(&self) -> Vec<Switch> {
        Switch::all(&RULES, &self.flock.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        self.flock.set(i, on);
    }

    fn museum(&self) -> Vec<toy_kit::info::Exhibit> {
        museum()
    }
}

toy_kit::ios_shell!(Flamingos);

/// The museum card's labels (`Toy::museum`), for Terra's wings too.
pub fn museum() -> Vec<toy_kit::info::Exhibit> {
    use toy_kit::info::Exhibit;
    vec![
        Exhibit::look(
            "Walking",
            "Ryan Larkin, National Film Board of Canada, Montreal, 1968",
            "People walking, each drawn its own way: pen line, colour wash, brush. Behind them, only white paper.",
        ).at(-73.57, 45.5)
        .see("Watch the film", "https://www.nfb.ca/film/walking/"),
        Exhibit::sound(
            "Walking's soundtrack",
            "David Fraser, Pat Patterson and Christopher Nutter, NFB, 1968",
            "Music on the print's sound track. Here the flock calls, feet slosh in the shallows, and a string walks with them.",
        ).at(-73.57, 45.5)
        .see("Hear it in the film", "https://www.nfb.ca/film/walking/"),
        Exhibit::real(
            "Flamingo group displays",
            "Lesser flamingos, Phoeniconaias minor",
            "They flag their heads, flash their wings and march. Lesser flamingos march best of all, legs moving as one.",
        ).here()
        .see(
            "Read the Wildfowl & Wetlands Trust's notes",
            "https://www.wwt.org.uk/news-and-stories/news/flamingo-breeding-activity-a-few-insights-1",
        ),
        Exhibit::place(
            "Lake Bogoria, Kenya",
            "Loburu hot springs, western shore, Baringo County",
            "A soda lake in the Rift Valley, some 200 hot springs on its shore, geysers among them. At times, up to two million flamingos.",
        )
        .see(
            "Read the factsheet",
            "https://www.keybiodiversityareas.org/site/factsheet/6435",
        ),
    ]
}
