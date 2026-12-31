//! Brooks Falls (a working title): the falls on the Brooks River in Katmai, Alaska, in July, seen from the
//! platform downstream. Sockeye leap the 1.8 m falls again and again and most fall back; a big brown bear
//! stands on the lip snapping them out of the air, another sits in the plunge pool below and ducks for
//! them (`falls.rs`). A tap on the water sends a fish up; a bear dragged along takes another place.
//!
//! Painted as Joan C. Gratz paints in clay (Portland, Oregon; *Mona Lisa Descending a Staircase*, 1992):
//! one surface of modelling clay softened with mineral oil until it pushes like oil paint, changed by
//! hand and shot a frame at a time, never wiped clean (`canvas.rs`). The scene is laid once (`board.rs`);
//! every frame (twelve a second, shot on twos) the water is pressed again a little further on
//! (`water.rs`), the scene laid back over where each figure was, not quite all the way, and the figures
//! pressed fresh where they now are (`figures.rs`); the surface is lit by the lamp raking across its
//! ridges (`clay.wgsl`).

pub mod board;
pub mod canvas;
pub mod falls;
pub mod figures;
pub mod painter;
pub mod rework;
pub mod sockeye;
pub mod sound;
pub mod surface;
pub mod water;

use canvas::{NX, NY};
use falls::{Falls, Where};
use painter::Studio;
use sound::Sound;
use toy_kit::backdrop::BackdropParams;
use toy_kit::switches::Switch;
use toy_kit::{info, Ctx, Phase, PointerEvent, Synth, Toy};

/// Brooks Falls, Katmai National Park, Alaska (lon, lat).
pub const PLACE: (f64, f64) = (-155.7914, 58.5550);

/// Frames a second (shot on twos at 24), and with Reduce Motion.
const FRAMES_HZ: f64 = 12.0;
const STILL_HZ: f64 = 3.0;
/// The steps of a frame's work.
/// The steps of a frame painted here: the painter's, then the picture's second half sent.
const STEPS: u8 = painter::STEPS + 1;

/// Where the surface sits on the screen: its left and top (px) and px a cell.
#[derive(Clone, Copy)]
struct View {
    left: f32,
    top: f32,
    k: f32,
}

impl View {
    fn new(w: u32, h: u32) -> View {
        let (w, h) = (w.max(1) as f32, h.max(1) as f32);
        let k = (w / NX as f32).max(h / NY as f32);
        let left = (w - NX as f32 * k) * 0.5;
        // centred on the falls when the screen is wider than the painting
        let top = (h * 0.5 - 250.0 * k).clamp(h - NY as f32 * k, 0.0);
        View { left, top, k }
    }
    fn cell(&self, px: [f32; 2]) -> [f32; 2] {
        [(px[0] - self.left) / self.k, (px[1] - self.top) / self.k]
    }
    fn px(&self, c: [f32; 2]) -> [f32; 2] {
        [self.left + c[0] * self.k, self.top + c[1] * self.k]
    }
}

struct Finger {
    id: u64,
    bear: Option<usize>,
}

pub struct Brooks {
    /// the painter, here (before it goes to its own thread, and on the web), or away at work
    studio: Option<Box<Studio>>,
    #[cfg(not(target_arch = "wasm32"))]
    away: Option<painter::Away>,
    /// the picture's half floats, when the painter isn't filling them
    out: Option<Vec<u16>>,
    /// the next row of the painter's last frame to send to the GPU (the painter is off-thread, not on wasm)
    #[cfg(not(target_arch = "wasm32"))]
    band: Option<usize>,
    painted: usize,
    falls: Falls,
    surface: surface::Surface,
    sound: Sound,
    fingers: Vec<Finger>,
    view: View,
    size: [u32; 2],
    ppp: f32,
    t: f64,
    frame: Option<i64>,
    /// the step of the frame's work done next, and whether the surface has been shot once
    step: u8,
    shot: bool,
    motion: bool,
}

impl Brooks {
    fn paint_scene(&mut self) -> bool {
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(away) = self.away.as_ref() {
            return away.ready();
        }
        if let Some(studio) = self.studio.as_mut() {
            if self.painted < board::PARTS {
                board::paint(&mut studio.canvas, self.painted);
                self.painted += 1;
            }
        }
        self.painted >= board::PARTS
    }

    /// One frame by the painter here, a step at a time (one step an update, so the work is spread over
    /// the frames the drawing is shown for): the painter's four steps, the top half of the picture sent
    /// to the GPU with the last, then the bottom half and the new picture shown.
    fn work(&mut self, ctx: &Ctx) {
        if self.step == 0 {
            while !self.paint_scene() {}
        }
        let (Some(studio), Some(out)) = (self.studio.as_mut(), self.out.as_mut()) else {
            return;
        };
        let f = self.frame.unwrap_or(0);
        match self.step {
            0..=2 => studio.step(self.step, &self.falls, f),
            3 => {
                studio.step(3, &self.falls, f);
                self.falls.pushes.clear();
                studio.halves(out, 0, NY / 2);
                self.surface.write(&ctx.gpu, out, 0, NY / 2);
            }
            4 => {
                studio.halves(out, NY / 2, NY);
                self.surface.write(&ctx.gpu, out, NY / 2, NY);
                self.surface.flip();
                self.shot = true;
            }
            _ => return,
        }
        self.step += 1;
    }

    /// A new frame begins, once the last is finished: if it isn't (a slow or skipped update), one more of
    /// its steps now and the new frame waits, so no update ever does more than one step's work.
    fn shoot(&mut self, ctx: &Ctx, f: i64) {
        if self.step < STEPS {
            self.work(ctx);
            return;
        }
        self.frame = Some(f);
        self.step = 0;
        self.work(ctx);
    }

    /// With the painter away: its finished frame shown, and the next frame handed to it once one is due
    /// (`wait`: waiting for the frame in hand). False when the painter is here.
    #[cfg(not(target_arch = "wasm32"))]
    fn away(&mut self, ctx: &Ctx, f: i64, wait: bool) -> bool {
        let Some(away) = self.away.as_ref() else {
            return false;
        };
        // the painted frame taken back and sent to the GPU a quarter at a time, then shown
        if self.out.is_none() {
            self.out = away.take(wait);
            self.band = self.out.as_ref().map(|_| 0);
        }
        if let (Some(y), Some(out)) = (self.band, self.out.as_ref()) {
            let y1 = if wait { NY } else { (y + NY / 4).min(NY) };
            self.surface.write(&ctx.gpu, out, y, y1);
            self.band = (y1 < NY).then_some(y1);
            if y1 >= NY {
                self.surface.flip();
                self.shot = true;
            }
        }
        let due = self.frame != Some(f) || (wait && !self.shot);
        if due && self.band.is_none() {
            let sent = match self.out.take() {
                Some(out) => {
                    self.out = away.send(self.falls.clone(), f, out);
                    self.out.is_none()
                }
                None => false,
            };
            if sent {
                self.falls.pushes.clear();
                self.frame = Some(f);
                if wait {
                    // (once: the frame just sent is now in hand)
                    return self.away(ctx, f, true);
                }
            }
        }
        true
    }

    #[cfg(target_arch = "wasm32")]
    fn away(&mut self, _ctx: &Ctx, _f: i64, _wait: bool) -> bool {
        false
    }

    fn bear_at(&self, c: [f32; 2]) -> Option<usize> {
        self.falls.bears.iter().position(|b| {
            let s = b.size;
            let (cx, cy, r) = match b.place {
                Where::Lip => (b.x + 6.0 * s, board::LIP - 20.0 * s, 32.0 * s),
                Where::Pool => (b.x, board::CHURN - 22.0 * s, 28.0 * s),
            };
            (c[0] - cx).hypot(c[1] - cy) < r
        })
    }
}

impl Toy for Brooks {
    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        let done = self.paint_scene();
        self.surface.ready() & done
    }

    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let surface = surface::Surface::new(&ctx.gpu);
        Ok(Brooks {
            // natively the painter works on its own thread from the start, the scene painted there
            #[cfg(not(target_arch = "wasm32"))]
            studio: None,
            #[cfg(target_arch = "wasm32")]
            studio: Some(Box::default()),
            #[cfg(not(target_arch = "wasm32"))]
            away: Some(painter::Away::start(Studio::new())),
            out: Some(vec![0; NX * NY * 4]),
            #[cfg(not(target_arch = "wasm32"))]
            band: None,
            painted: 0,
            falls: Falls::new(),
            surface,
            sound: Sound::default(),
            fingers: Vec::with_capacity(5),
            view: View::new(ctx.width, ctx.height),
            size: [ctx.width.max(1), ctx.height.max(1)],
            ppp: ctx.ppp as f32,
            t: 0.0,
            frame: None,
            step: STEPS,
            shot: false,
            motion: !ctx.reduce_motion,
        })
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size = [ctx.width.max(1), ctx.height.max(1)];
        self.view = View::new(ctx.width, ctx.height);
        self.ppp = ctx.ppp as f32;
        self.fingers.clear();
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.motion = !ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        let ppp = ctx.ppp as f32;
        let c = self.view.cell([e.x as f32 * ppp, e.y as f32 * ppp]);
        if !(c[0].is_finite() && c[1].is_finite()) {
            return;
        }
        match e.phase {
            Phase::Down => {
                self.fingers.retain(|f| f.id != e.id);
                if self.fingers.len() >= 5 {
                    return;
                }
                let bear = self.bear_at(c);
                if bear.is_none() {
                    // a fish leaves the water below where the finger touched
                    let h = 1.45 + 0.35 * ((e.t * 7.3).sin() as f32 + 1.0);
                    self.falls.leap_at(c[0], h, None);
                }
                ctx.haptic();
                self.fingers.push(Finger { id: e.id, bear });
            }
            Phase::Move => {
                if let Some(Some(b)) = self.fingers.iter().find(|f| f.id == e.id).map(|f| f.bear) {
                    let x = c[0].clamp(22.0, NX as f32 - 22.0);
                    self.falls.bears[b].home = x;
                }
            }
            _ => self.fingers.retain(|f| f.id != e.id),
        }
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        let dt = (dt as f32).clamp(0.0, 0.1);
        self.t = t;
        self.falls.step(dt);
        self.falls.carry();
        self.sound.tell(&mut self.falls.heard, self.falls.churn);
        let hz = if self.motion { FRAMES_HZ } else { STILL_HZ };
        let f = (t * hz).floor() as i64;
        if self.away(ctx, f, false) {
            return;
        }
        if self.frame != Some(f) {
            self.shoot(ctx, f);
        } else {
            self.work(ctx);
        }
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        if !self.shot && !self.away(ctx, self.frame.unwrap_or(0), true) {
            if self.frame.is_none() {
                self.shoot(ctx, 0);
            }
            while self.step < STEPS {
                self.work(ctx);
            }
        }
        self.shot = true;
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        let v = self.view;
        let film = if self.motion {
            (self.t * 24.0).floor() as f32 % 1009.0
        } else {
            0.0
        };
        let params = BackdropParams {
            time: self.t as f32,
            scale: 1.0,
            center: [0.0, 0.0],
            p: [v.left, v.top, v.k, film, self.ppp, 0.0, 0.0, 0.0],
        };
        self.surface
            .render(&ctx.gpu, &mut enc, target, self.size, &params);
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn save(&self) -> Option<String> {
        let b = &self.falls.bears;
        Some(format!("{:.1} {:.1}", b[0].home, b[1].home))
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        let xs: Vec<f32> = saved
            .split_whitespace()
            .filter_map(|s| s.parse::<f32>().ok())
            .filter(|x| x.is_finite())
            .collect();
        for (i, x) in xs.iter().take(2).enumerate() {
            let x = x.clamp(22.0, NX as f32 - 22.0);
            self.falls.bears[i].home = x;
            self.falls.bears[i].x = x;
        }
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let v = self.view;
        let k = self.ppp.max(0.1);
        let pt = |c: [f32; 2]| {
            let p = v.px(c);
            [(p[0] / k) as f64, (p[1] / k) as f64]
        };
        let b = &self.falls.bears;
        vec![
            ("pool".into(), pt([110.0, board::CHURN - 10.0])),
            ("pool-right".into(), pt([196.0, board::CHURN])),
            (
                "bear".into(),
                pt([b[0].x + 8.0 * b[0].size, board::LIP - 22.0 * b[0].size]),
            ),
            ("jacuzzi".into(), pt([b[1].x, board::CHURN - 22.0])),
            ("lip-left".into(), pt([70.0, board::LIP - 28.0])),
        ]
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let a = self.anchors();
        let at = |n: &str| {
            a.iter()
                .find(|x| x.0 == n)
                .map(|x| x.1)
                .unwrap_or([200.0, 400.0])
        };
        let bear = at("bear");
        Some(info::Demo::new(
            "Salmon leap the falls. Tap the water, drag a bear.",
            vec![
                info::Stroke::tap(0.4, at("pool")),
                info::Stroke::tap(1.1, at("pool-right")),
                info::Stroke::drag(2.0, 1.6, bear, [bear[0] - 90.0, bear[1]]),
            ],
        ))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "Mona Lisa Descending a Staircase",
            maker: "Joan C. Gratz",
            place: "Portland, Oregon",
            year: 1992,
        })
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "Sockeye climb Brooks Falls in July. How many leaps get over?",
            "Six or seven in a hundred. The biggest bears hold the lip and the pool below, where the fish come.",
            "Tap the water to send a fish up. Drag a bear to move it. The rules are above.",
        ]))
    }

    fn switches(&self) -> Vec<Switch> {
        Switch::all(&falls::RULES, &self.falls.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(r) = self.falls.on.get_mut(i) {
            *r = on;
        }
    }

    fn museum(&self) -> Vec<toy_kit::info::Exhibit> {
        museum()
    }
}

toy_kit::ios_shell!(Brooks);

/// The museum card's labels (`Toy::museum`), for Terra's wings too.
pub fn museum() -> Vec<toy_kit::info::Exhibit> {
    use info::Exhibit;
    vec![
        Exhibit::look(
            "Mona Lisa Descending a Staircase",
            "Joan C. Gratz, Portland, Oregon, 1992",
            "Modelling clay thinned with mineral oil until it pushes like oil paint, changed by hand and shot a frame at a time.",
        ).at(-122.68, 45.52)
        .see(
            "Read about Gratz at OPB",
            "https://www.opb.org/television/programs/oregon-art-beat/article/portland-animator-joan-gratz-clay-painting-mona-lisa-descending-staircase/",
        ),
        Exhibit::sound(
            "Yamaha DX7",
            "Yamaha, Hamamatsu, Japan, 1983",
            "Six sine oscillators a note, each able to bend another's frequency: here a log drum, a bell and a knock.",
        ).at(137.73, 34.71)
        .see(
            "See it on Google Arts & Culture",
            "https://artsandculture.google.com/asset/synthesizer-dx7-yamaha/ygGQHBnhsh0yaA",
        ),
        Exhibit::real(
            "Sockeye at Brooks Falls",
            "Katmai National Park and Preserve",
            "A ranger reckons six or seven leaps in a hundred clear the falls; at the peak, up to 300 a minute.",
        ).here()
        .see(
            "Read the rangers' count",
            "https://home.nps.gov/katm/blogs/one-fish-two-fish.htm",
        ),
        Exhibit::place(
            "Brooks Falls, Katmai, Alaska",
            "July, from the falls platform",
            "Bears fish the falls all through July. A big male may catch and eat more than 30 fish in a day.",
        )
        .see(
            "Watch the park's bearcam",
            "https://home.nps.gov/katm/learn/photosmultimedia/brown-bear-salmon-cam-brooks-falls.htm",
        ),
    ]
}
