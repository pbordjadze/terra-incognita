//! Kungu (a working title): Lake Victoria off Bukakata, Uganda, a few days after the new moon, when the lake
//! flies hatch together and rise off the water in columns that look from the shore like smoke. The people on
//! the shore sweep them out of the air and press them into kungu cakes.
//!
//! It is drawn as Winsor McCay drew *How a Mosquito Operates* (1912): black ink on translucent rice paper,
//! every drawing made whole with its background (no cels: the background traced again on every sheet, so it
//! boils), hatching for shade, and the sheets photographed one at a time and projected (`ink.rs`, `scene.rs`, `swarm.rs`, `camera.wgsl`). The flies are `lake.rs`; the
//! sound is a cinema pianist on an upright tuned to Buganda's five equal steps, with the lake under it
//! (`sound.rs`, `pianist.rs`, `piano.rs`, `shore.rs`).
//!
//! A finger held on a column stirs it; a drag sweeps the harvester's basket through the flies, and the
//! near ones she catches are pressed into cakes on the mat; a shake is a gust.

pub mod camp;
pub mod figure;
pub mod ink;
pub mod lake;
mod museum;
pub mod pianist;
pub mod piano;
pub mod scene;
pub mod shore;
pub mod sound;
pub mod swarm;

use ink::{Pen, Rng, Sheet};
use lake::{Event, Fly, Lake, Stir};
use scene::Pose;
use std::sync::Arc;
use toy_kit::backdrop::{Backdrop, BackdropParams};
use toy_kit::layer::Layer;
use toy_kit::paint::Painter;
use toy_kit::{info, Ctx, Phase, PointerEvent, Synth, Toy};

/// Where it is: Bukakata, on Lake Victoria's western shore (lon, lat).
pub const PLACE: (f64, f64) = (32.04, -0.305);

/// Drawings a second: each sheet photographed once and projected at sixteen frames a second.
const DRAWINGS: f64 = 16.0;
/// Left alone, she sweeps once in this many seconds, the sweep taking this long.
const IDLE_EVERY: f64 = 11.0;
const IDLE_SWEEP: f64 = 1.5;

/// A finger: where it came down and is now (px), when, and whether it has become a sweep.
struct Finger {
    id: u64,
    from: [f64; 2],
    at: [f64; 2],
    since: f64,
    sweeping: bool,
}

pub struct Kungu {
    lake: Lake,
    body: figure::Body,
    /// where a finger (or she, left alone) aims the basket (px)
    aim: Option<[f64; 2]>,
    ears: Arc<sound::Ears>,
    painter: Painter,
    sheet: Layer,
    camera: Backdrop,
    tone: swarm::Tone,
    /// the flies and the background's pose as this drawing shows them
    flies: Vec<Fly>,
    pose: Pose,
    drawn: Option<i64>,
    drawing: i64,
    finger: Option<Finger>,
    /// a tap's stir lingers this long after the finger lifts
    tap_until: f64,
    /// when a finger was last on the lake, and whether she is sweeping by herself
    touched: f64,
    sweeping_alone: bool,
    /// warming steps run so far
    settled: u32,
    t: f64,
    size: [u32; 2],
    ppp: f64,
    still: bool,
}

const CAMERA: &str = include_str!("camera.wgsl");

impl Kungu {
    fn sheet_now(&self) -> Sheet {
        Sheet::new([self.size[0] as f64, self.size[1] as f64], self.ppp)
    }

    fn draw_sheet(&mut self, ctx: &mut Ctx, d: i64) {
        let sheet = self.sheet_now();
        let seed = if self.still { 7 } else { d as u64 };
        let mut pen = Pen::new(&mut self.painter, sheet, seed);
        scene::draw(&mut pen, &self.pose);
        swarm::draw(&mut pen, &mut self.tone, &self.flies);
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.painter.render(
            &ctx.gpu,
            &mut enc,
            &self.sheet.view,
            self.sheet.size,
            Some([0.0, 0.0, 0.0, 0.0]),
        );
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn px(&self, e: &PointerEvent) -> [f64; 2] {
        [e.x * self.ppp, e.y * self.ppp]
    }

    /// The near column's middle on screen, in points (for the plans and the demo).
    fn near_pt(&self) -> [f64; 2] {
        let s = self.sheet_now();
        let c = self.lake.cols.iter().find(|c| c.near).copied();
        let q = c.map_or([s.size[0] * 0.5, s.horizon * 0.7], |c| {
            s.px([c.x + c.lean * c.height * 0.4, c.height * 0.4, c.z])
        });
        let q = [
            q[0].min(s.size[0] - 40.0 * self.ppp).max(0.0),
            q[1].min(s.horizon).max(0.0),
        ];
        [q[0] / self.ppp, q[1] / self.ppp]
    }

    /// A far column's middle, in points.
    fn far_pt(&self) -> [f64; 2] {
        let s = self.sheet_now();
        let best = self
            .lake
            .cols
            .iter()
            .filter(|c| !c.near && c.feed > 0.5)
            .min_by(|a, b| a.z.total_cmp(&b.z))
            .copied();
        let q = best.map_or([s.size[0] * 0.3, s.horizon * 0.85], |c| {
            s.px([c.x, c.height * 0.5, c.z])
        });
        [
            q[0].min(s.size[0]).max(0.0) / self.ppp,
            q[1].min(s.horizon).max(0.0) / self.ppp,
        ]
    }

    /// Left alone, the harvester sweeps her basket up through the near column by herself every so often.
    fn idle_sweep(&mut self, sheet: &Sheet, t: f64) {
        if self.finger.is_some() {
            self.touched = t;
            return;
        }
        let phase = (t - self.touched).max(0.0) % IDLE_EVERY;
        let into = phase - (IDLE_EVERY - IDLE_SWEEP);
        if t - self.touched < 4.0 || into < 0.0 {
            if self.sweeping_alone {
                self.aim = None;
                self.sweeping_alone = false;
            }
            return;
        }
        // an arc from low at her left, up over her head and out over the water to her right
        let k = sheet.scale(figure::AT[1]);
        let foot = sheet.px([figure::AT[0], 0.0, figure::AT[1]]);
        let c = [foot[0], foot[1] - 1.3 * k];
        let u = into / IDLE_SWEEP;
        let a = std::f64::consts::PI * (1.15 + 0.65 * u * u * (3.0 - 2.0 * u));
        self.aim = Some([c[0] + 2.0 * k * a.cos(), c[1] + 1.9 * k * a.sin()]);
        self.sweeping_alone = true;
    }

    fn hear(&mut self) {
        let e = &self.ears;
        e.thick.set(self.lake.thickness() as f32);
        let b = self.lake.boat;
        e.boat.set((60.0 / b[1]) as f32);
        e.boat_pan
            .set((b[0] / (0.45 * b[1])).clamp(-1.0, 1.0) as f32);
        e.wind.set((self.lake.gust / 10.0).clamp(0.0, 1.0) as f32);
        let mut stirred = 0.0;
        let mut sweep = 0.0;
        for ev in &self.lake.events {
            match *ev {
                Event::Stir { n, pan, z } => {
                    stirred += n as f32;
                    e.stir_pan.set(pan);
                    e.stir_z.set(z);
                }
                Event::Sweep { speed, pan } => {
                    sweep = speed;
                    e.sweep_pan.set(pan);
                }
                Event::Caught { n } => e.caught.add(n as f32),
                Event::Cake => e.cakes.add(1.0),
                Event::Gust => e.gusts.add(1.0),
                Event::Rise { z, pan } => {
                    e.rises.add(1.0);
                    e.rise_z.set(z);
                    e.rise_pan.set(pan);
                }
            }
        }
        e.stir.set((stirred / 120.0).min(1.0));
        e.sweep.set((sweep / 900.0).min(1.0));
    }
}

impl Toy for Kungu {
    // the hatch runs on in slices before it opens, so the columns are already up; the camera's pipeline is
    // made on a thread of its own (toy_kit::backdrop)
    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        // a few steps at a time, stopping after about 8 ms of work (`toy_kit::work_clock`; without one,
        // as in the headless check, thirty steps a slice)
        let start = toy_kit::work_clock();
        let mut n = 0;
        while self.settled < lake::WARM && n < 30 {
            let k = 3.min(lake::WARM - self.settled);
            self.lake.settle(k);
            self.settled += k;
            n += k;
            if let (Some(a), Some(b)) = (start, toy_kit::work_clock()) {
                if b - a > 0.008 {
                    break;
                }
            }
        }
        self.camera.ready() && self.settled >= lake::WARM
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        museum::exhibits()
    }

    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let size = [ctx.width.max(1), ctx.height.max(1)];
        let sheet = Layer::new(&ctx.gpu, size);
        let camera = Backdrop::textured(&ctx.gpu, "kungu camera", CAMERA, &sheet.view);
        Ok(Kungu {
            lake: Lake::new(),
            body: figure::Body::default(),
            aim: None,
            ears: Arc::new(sound::Ears::default()),
            painter: Painter::new(&ctx.gpu),
            sheet,
            camera,
            tone: swarm::Tone::default(),
            flies: Vec::with_capacity(lake::FLIES),
            pose: Pose::default(),
            drawn: None,
            drawing: 0,
            finger: None,
            tap_until: -1.0,
            settled: 0,
            touched: 0.0,
            sweeping_alone: false,
            t: 0.0,
            size,
            ppp: ctx.ppp,
            still: ctx.reduce_motion,
        })
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size = [ctx.width.max(1), ctx.height.max(1)];
        self.ppp = ctx.ppp;
        self.sheet = Layer::new(&ctx.gpu, self.size);
        self.camera = Backdrop::textured(&ctx.gpu, "kungu camera", CAMERA, &self.sheet.view);
        self.drawn = None;
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.still = ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        let p = self.px(&e);
        match e.phase {
            Phase::Down => {
                if self.finger.is_none() {
                    self.ears.touches.add(1.0);
                    let w = self.size[0] as f64;
                    self.ears
                        .touch_pan
                        .set(((p[0] / w) * 2.0 - 1.0).clamp(-1.0, 1.0) as f32);
                    self.finger = Some(Finger {
                        id: e.id,
                        from: p,
                        at: p,
                        since: e.t,
                        sweeping: false,
                    });
                    self.lake.stir = Some(Stir {
                        at: p,
                        since: self.t,
                    });
                }
            }
            Phase::Move => {
                if let Some(f) = self.finger.as_mut().filter(|f| f.id == e.id) {
                    f.at = p;
                    let d = ((p[0] - f.from[0]).powi(2) + (p[1] - f.from[1]).powi(2)).sqrt();
                    if !f.sweeping && d > 14.0 * self.ppp {
                        f.sweeping = true;
                        self.lake.stir = None;
                    }
                    if f.sweeping {
                        self.aim = Some(p);
                    } else if let Some(s) = self.lake.stir.as_mut() {
                        s.at = p;
                    }
                }
            }
            Phase::Up | Phase::Cancel => {
                if self.finger.as_ref().is_some_and(|f| f.id == e.id) {
                    let f = self.finger.take();
                    self.aim = None;
                    if f.is_some_and(|f| !f.sweeping && e.t - f.since < 0.35) {
                        // a tap stirs for a moment after the finger lifts
                        self.tap_until = self.t + 0.5;
                        ctx.haptic();
                    } else {
                        self.lake.stir = None;
                    }
                }
            }
        }
    }

    fn shaken(&mut self, ctx: &mut Ctx) {
        self.lake.shake();
        ctx.haptic();
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        self.t = t;
        if self.finger.is_none() && self.lake.stir.is_some() && t > self.tap_until {
            self.lake.stir = None;
        }
        let sheet = self.sheet_now();
        self.idle_sweep(&sheet, t);
        // the hand aims the basket; it goes where her body and the pole can take it, and catches there
        self.body.step(&sheet, self.aim, t, dt);
        self.lake.basket = self.aim.map(|_| self.body.mouth(&sheet));
        self.lake.step(&sheet, dt);
        self.hear();
        if self.finger.is_some() && self.lake.events.iter().any(|e| matches!(e, Event::Cake)) {
            ctx.haptic();
        }
        self.lake.events.clear();
        let rate = if self.still { 4.0 } else { DRAWINGS };
        let d = (t * rate).floor() as i64;
        if d != self.drawing || self.drawn.is_none() {
            self.drawing = d;
            self.flies.clone_from(&self.lake.flies);
            self.pose = Pose {
                boat: self.lake.boat,
                body: self.body,
                near: self
                    .lake
                    .cols
                    .iter()
                    .find(|c| c.near && c.feed > 0.2)
                    .map(|c| [c.x, c.z, c.width]),
                cakes: self.lake.cakes,
                t,
            };
        }
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        if self.drawn != Some(self.drawing) {
            let d = self.drawing;
            self.draw_sheet(ctx, d);
            self.drawn = Some(d);
        }
        let e = self.drawing as f64;
        let mut r = Rng::new(self.drawing as u64 ^ 0xC0FFEE);
        let k = if self.still { 0.0 } else { 1.0 };
        let reg = [
            r.signed() * 0.6 * self.ppp * k,
            r.signed() * 0.5 * self.ppp * k,
        ];
        let turn = r.signed() * 0.0005 * k;
        let flicker = 1.0 + 0.04 * r.signed() * k;
        let params = BackdropParams {
            time: self.t as f32,
            scale: 1.0,
            center: [0.0, 0.0],
            p: [
                reg[0] as f32,
                reg[1] as f32,
                turn as f32,
                (e.rem_euclid(100_000.0)) as f32,
                (self.drawing.rem_euclid(997)) as f32 * 0.37,
                flicker as f32,
                self.ppp as f32,
                if self.still { 1.0 } else { 0.0 },
            ],
        };
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.camera
            .render(&ctx.gpu, &mut enc, target, [ctx.width, ctx.height], &params);
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(sound::synth(self.ears.clone()))
    }

    fn save(&self) -> Option<String> {
        Some(format!("{} {}", self.lake.caught, self.lake.cakes))
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        let v: Vec<f64> = saved
            .split_whitespace()
            .filter_map(|s| s.parse().ok())
            .collect();
        if v.len() == 2 {
            self.lake.restore(v[0], v[1]);
        }
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        vec![
            ("near".to_string(), self.near_pt()),
            ("far".to_string(), self.far_pt()),
        ]
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let q = self.near_pt();
        let w = self.size[0] as f64 / self.ppp;
        Some(info::Demo::new(
            "Lake flies rising like smoke. Drag to sweep them.",
            vec![info::Stroke::drag(
                0.4,
                1.6,
                [w * 0.12, q[1] + 40.0],
                [w * 0.88, q[1] - 30.0],
            )],
        ))
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "Off Bukakata, on Lake Victoria, a few days after the new moon. Is that smoke?",
            "No. Lake flies, hatching together off the water, rising in columns.",
            "People sweep them from the air and press them into kungu cakes.",
            "Hold a column to stir it. Drag to sweep the basket. Shake for wind.",
        ]))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "How a Mosquito Operates",
            maker: "Winsor McCay",
            place: "New York",
            year: 1912,
        })
    }

    fn switches(&self) -> Vec<toy_kit::switches::Switch> {
        toy_kit::switches::Switch::all(&lake::RULES, &self.lake.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(o) = self.lake.on.get_mut(i) {
            *o = on;
        }
    }
}

toy_kit::ios_shell!(Kungu);
