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
pub mod sound;
pub mod water;

use canvas::{Canvas, NX, NY};
use falls::{Falls, Where};
use sound::Sound;
use toy_kit::backdrop::BackdropParams;
use toy_kit::field::Field;
use toy_kit::switches::Switch;
use toy_kit::{info, Ctx, Phase, PointerEvent, Synth, Toy};
use water::Water;

/// Brooks Falls, Katmai National Park, Alaska (lon, lat).
pub const PLACE: (f64, f64) = (-155.7914, 58.5550);

/// Frames a second (shot on twos at 24), and with Reduce Motion.
const FRAMES_HZ: f64 = 12.0;
const STILL_HZ: f64 = 3.0;
/// How much of the scene the painter lays back over where a figure was, each frame.
const LAY_BACK: f32 = 0.62;
/// The steps of a frame's work.
const STEPS: u8 = 5;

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
    canvas: Canvas,
    painted: usize,
    water: Water,
    falls: Falls,
    field: Field,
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
        if self.painted < board::PARTS {
            board::paint(&mut self.canvas, self.painted);
            self.painted += 1;
        }
        self.painted >= board::PARTS
    }

    /// One frame, a step at a time (one step an update, so the hand's work is spread over the frames the
    /// drawing is shown for): the scene laid back where figures were and the face's water pressed again,
    /// then the pool's, then the figures pressed anew (behind, then in front), then the surface shot.
    fn work(&mut self, ctx: &Ctx) {
        let t = self.falls.t;
        match self.step {
            0 => {
                while !self.paint_scene() {}
                self.canvas.lift_figures(LAY_BACK);
                self.water.face(&mut self.canvas, t);
            }
            1 => self.water.pool(&mut self.canvas, t, self.falls.churn),
            2 | 3 => {
                let f = self.frame.unwrap_or(0);
                self.canvas.tracking = true;
                if self.step == 2 {
                    figures::press_back(&mut self.canvas, &self.falls, f);
                } else {
                    figures::press_front(&mut self.canvas, &self.falls, f);
                }
                self.canvas.tracking = false;
            }
            4 => {
                self.field.upload(&ctx.gpu, &self.canvas.cells);
                self.shot = true;
            }
            _ => return,
        }
        self.step += 1;
    }

    /// A new frame begins: the last one finished first if it wasn't.
    fn shoot(&mut self, ctx: &Ctx, f: i64) {
        while self.step < STEPS {
            self.work(ctx);
        }
        self.frame = Some(f);
        self.step = 0;
        self.work(ctx);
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
        self.field.ready() & done
    }

    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let field = Field::new(
            &ctx.gpu,
            "brooks-clay",
            [NX as u32, NY as u32],
            include_str!("clay.wgsl"),
            None,
        );
        Ok(Brooks {
            canvas: Canvas::new(),
            painted: 0,
            water: Water::new(),
            falls: Falls::new(),
            field,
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
        if self.frame != Some(f) {
            self.shoot(ctx, f);
        } else {
            self.work(ctx);
        }
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        if self.frame.is_none() {
            self.shoot(ctx, 0);
        }
        if !self.shot {
            while self.step < STEPS {
                self.work(ctx);
            }
            self.shot = true;
        }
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
        self.field
            .render(&ctx.gpu, &mut enc, target, self.size, &params, true);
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
            "Tap the water to send a fish up. Drag a bear to move it.",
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

    fn museum(&self) -> Vec<info::Exhibit> {
        use info::Exhibit;
        vec![
            Exhibit::look(
                "Mona Lisa Descending a Staircase",
                "Joan C. Gratz, Portland, Oregon, 1992",
                "Modelling clay thinned with mineral oil until it pushes like oil paint, changed by hand and shot a frame at a time.",
            )
            .see(
                "Read about Gratz at OPB",
                "https://www.opb.org/television/programs/oregon-art-beat/article/portland-animator-joan-gratz-clay-painting-mona-lisa-descending-staircase/",
            ),
            Exhibit::sound(
                "Yamaha DX7",
                "Yamaha, Hamamatsu, Japan, 1983",
                "Six sine oscillators a note, each able to bend another's frequency: here a log drum, a bell and a knock.",
            )
            .see(
                "Read about it at the Deutsches Museum",
                "https://artsandculture.google.com/asset/synthesizer-dx7-yamaha/ygGQHBnhsh0yaA",
            ),
            Exhibit::real(
                "Sockeye at Brooks Falls",
                "Katmai National Park and Preserve",
                "A ranger reckons six or seven leaps in a hundred clear the falls; at the peak, up to 300 a minute.",
            )
            .see(
                "Read the rangers' count",
                "https://home.nps.gov/katm/blogs/one-fish-two-fish.htm",
            ),
            Exhibit::place(
                "Brooks Falls, Katmai, Alaska",
                "July, from the falls platform",
                "Visitors first sit a short bear safety talk, and keep 50 yards from every bear.",
            )
            .see(
                "Watch the park's bearcam",
                "https://home.nps.gov/katm/learn/photosmultimedia/brown-bear-salmon-cam-brooks-falls.htm",
            ),
        ]
    }
}

toy_kit::ios_shell!(Brooks);
