//! The Scramble (a working title): Shibuya Crossing, Tokyo, seen from the roof of MAGNET on its north-east
//! corner. Every light stops the cars at once and people cross from every corner, the diagonal too.
//! Nobody organises them, yet the flows that meet head on sort themselves into lanes within seconds: each
//! walker keeps its distance and steps aside for whoever is coming at it (Helbing and Molnár's social
//! force model, `crowd.rs`), and the lanes are what that does to a crowd.
//!
//! Drawn as the Computer Technique Group drew in Tokyo in 1967–68, on a CalComp plotter driven by FORTRAN
//! (`pen.rs`, `plot.rs`): the street as plotted boxes of the buildings' real footprints and heights, each
//! walker a contour figure, and every crosser's path laid down in ink as it walks, red one way and blue
//! the other, so the lanes draw themselves; each crossing on a fresh sheet (`sheet.rs`).
//!
//! A tap changes the lights: the cars stop and the corners empty into the crossing, or the walk ends. A
//! drag walks one person of your own, in black, wherever the finger leads, against the flow if you like.

pub mod cars;
pub mod crowd;
pub mod figure;
pub mod grid;
pub mod pen;
pub mod plot;
pub mod sheet;
pub mod signal;
pub mod site;
pub mod sound;
pub mod view;

use crowd::{Crowd, Stage};
use pen::Pens;
use signal::{Phase, Signal};
use site::Site;
use toy_kit::backdrop::{Backdrop, BackdropParams};
use toy_kit::layer::Layer;
use toy_kit::paint::Painter;
use toy_kit::switches::Switch;
use toy_kit::{info, Ctx, Haptic, Phase as Touch, PointerEvent, Toy};
use view::View;

/// Where it is (lon, lat): the crossing.
pub const PLACE: (f64, f64) = (139.7005, 35.6595);
/// The simulation's step (s).
const DT: f32 = 1.0 / 30.0;
/// The opening: the lights change this long after the toy starts its run-ahead, and it opens this long
/// into the crossing (s).
const LIGHTS_AT: f32 = 2.0;
const OPEN_AT: f32 = 9.0;
/// How many are already waiting at the kerbs when the run-ahead begins.
const WAITING: usize = 420;
/// Steps a slice of the run-ahead.
const SLICE: usize = 12;
/// A finger that moves this far (points) is a drag, not a tap.
const DRAG_PT: f64 = 12.0;

const RULES: [&str; 2] = ["Step aside", "Wait for the light"];

const PAPER_WGSL: &str = r#"
fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  // the paper: a faint tooth of fibres, no more
  let n = noise2(px * 0.45) * 0.6 + noise2(px * 0.08) * 0.4;
  return vec4<f32>(u.p0.rgb * (0.988 + 0.024 * n), 1.0);
}
"#;

struct Finger {
    down: [f64; 2],
    moved: bool,
}

pub struct Scramble {
    site: Site,
    crowd: Crowd,
    cars: cars::Cars,
    signal: Signal,
    sound: sound::Sound,
    /// the simulation's own seconds (ahead of the shell's by the run-ahead)
    t: f32,
    acc: f32,
    /// what is left to run ahead before the first frame (s)
    ahead: f32,
    finger: Option<Finger>,
    on: [bool; 2],
    size_pt: [f32; 2],
    ppp: f32,
    px: [u32; 2],
    srgb: bool,
    view: View,
    painter: Painter,
    paper: Backdrop,
    scene: Option<Layer>,
    sheets: Option<sheet::Sheets>,
}

impl Scramble {
    fn pens(&self) -> Pens {
        Pens::new(self.ppp, self.srgb)
    }

    /// One step of everything.
    fn step(&mut self) {
        self.t += DT;
        if self.signal.step(self.t) {
            self.renew();
        }
        self.crowd.step(&self.site, &self.signal, DT);
        self.cars.step(&self.signal, &self.crowd, DT);
    }

    /// A walk has begun: a fresh sheet under the pens.
    fn renew(&mut self) {
        if let Some(s) = &mut self.sheets {
            s.renew(self.t);
        }
        // strokes not yet drawn belong to the last sheet: they go with it
        self.crowd.ink.clear();
    }

    fn resized(&mut self, ctx: &Ctx) {
        self.size_pt = [
            (ctx.width as f64 / ctx.ppp) as f32,
            (ctx.height as f64 / ctx.ppp) as f32,
        ];
        self.ppp = ctx.ppp as f32;
        self.view = View::new(&self.site, self.size_pt);
        if self.px != [ctx.width, ctx.height] {
            self.px = [ctx.width, ctx.height];
            self.scene = None;
            self.sheets = None;
        }
    }

    /// The fixed picture, plotted once into its layer.
    fn plot_scene(&mut self, ctx: &Ctx, enc: &mut wgpu::CommandEncoder) {
        let layer = Layer::new(&ctx.gpu, self.px);
        layer.clear(enc);
        let pens = self.pens();
        plot::scene(&mut self.painter, &pens, &self.view, &self.site);
        self.painter
            .render(&ctx.gpu, enc, &layer.view, self.px, None);
        self.scene = Some(layer);
    }

    fn touch_at(&self, e: &PointerEvent) -> Option<site::V2> {
        self.view.ground([e.x as f32, e.y as f32])
    }

    fn yours(&self) -> bool {
        self.crowd.walkers.iter().any(|w| w.stage == Stage::Yours)
    }
}

impl Toy for Scramble {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let site = Site::load(&ctx.assets.read("shibuya.json")?)?;
        let mut crowd = Crowd::new(7);
        for i in 0..WAITING {
            crowd.arrive(&site, i % 4, true);
        }
        let cars = cars::Cars::new(&site);
        let size = ctx.points();
        let view = View::new(&site, [size[0] as f32, size[1] as f32]);
        let srgb = ctx.gpu.format.is_srgb();
        let mut s = Scramble {
            crowd,
            cars,
            signal: Signal::new(LIGHTS_AT - signal::CARS_S),
            sound: sound::Sound::default(),
            t: 0.0,
            acc: 0.0,
            ahead: LIGHTS_AT + OPEN_AT,
            finger: None,
            on: [true; 2],
            size_pt: [size[0] as f32, size[1] as f32],
            ppp: ctx.ppp as f32,
            px: [ctx.width, ctx.height],
            srgb,
            view,
            painter: Painter::new(&ctx.gpu),
            paper: Backdrop::new(&ctx.gpu, "scramble paper", PAPER_WGSL),
            scene: None,
            sheets: None,
            site,
        };
        s.resized(ctx);
        Ok(s)
    }

    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        for _ in 0..SLICE {
            if self.ahead <= 0.0 {
                return true;
            }
            self.step();
            self.ahead -= DT;
        }
        self.ahead <= 0.0
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.resized(ctx);
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        match e.phase {
            Touch::Down => {
                self.finger = Some(Finger {
                    down: [e.x, e.y],
                    moved: false,
                });
            }
            Touch::Move => {
                let Some(f) = &mut self.finger else { return };
                if !f.moved && (e.x - f.down[0]).hypot(e.y - f.down[1]) > DRAG_PT {
                    f.moved = true;
                    let at = self.view.ground([f.down[0] as f32, f.down[1] as f32]);
                    if let Some(p) = at {
                        self.crowd.yours(p);
                        ctx.feel(Haptic::Soft);
                    }
                }
                if let Some(p) = self.touch_at(&e) {
                    self.crowd.lead(p);
                }
            }
            Touch::Up | Touch::Cancel => {
                let Some(f) = self.finger.take() else { return };
                if f.moved {
                    self.crowd.release();
                } else if self.signal.change(self.t) {
                    self.renew();
                    ctx.feel(Haptic::Firm);
                } else {
                    ctx.feel(Haptic::Tick);
                }
            }
        }
    }

    fn update(&mut self, _ctx: &mut Ctx, _t: f64, dt: f64) {
        self.acc += (dt as f32).clamp(0.0, 0.1);
        while self.acc >= DT {
            self.acc -= DT;
            self.step();
        }
        let (wait, cross) = self.crowd.counts();
        let lamp = self.signal.go() && self.signal.age(self.t) < signal::WALK_S;
        self.sound
            .set(cross as f32, wait as f32, lamp, self.yours());
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        if self.scene.is_none() {
            self.plot_scene(ctx, &mut enc);
        }
        if self.sheets.is_none() {
            self.sheets = Some(sheet::Sheets::new(&ctx.gpu, self.px));
        }
        let pens = self.pens();
        let params = BackdropParams {
            time: self.t,
            scale: 1.0,
            center: [0.0, 0.0],
            p: [
                pen::PAPER[0],
                pen::PAPER[1],
                pen::PAPER[2],
                1.0,
                0.0,
                0.0,
                0.0,
                0.0,
            ],
        };
        let paper = pens.colour(pen::PAPER, 1.0);
        let params = BackdropParams {
            p: [paper[0], paper[1], paper[2], 1.0, 0.0, 0.0, 0.0, 0.0],
            ..params
        };
        self.paper
            .render(&ctx.gpu, &mut enc, target, self.px, &params);
        if let Some(scene) = &self.scene {
            scene.composite(&mut enc, target);
        }
        // the strokes since the last frame, onto the sheet the pens are on
        let strokes = std::mem::take(&mut self.crowd.ink);
        if let Some(sheets) = &mut self.sheets {
            sheets.prepare(&mut enc);
            plot::strokes(&mut self.painter, &pens, &self.view, &strokes);
            let layer = &sheets.layers[sheets.now];
            self.painter
                .render(&ctx.gpu, &mut enc, &layer.view, self.px, None);
            sheets.composite(&ctx.gpu, &mut enc, target, self.t);
        }
        self.cars.draw(&mut self.painter, &pens, &self.view);
        plot::signals(
            &mut self.painter,
            &pens,
            &self.view,
            &self.site,
            &self.signal,
            self.t,
        );
        plot::figures(
            &mut self.painter,
            &pens,
            &self.view,
            &self.crowd,
            self.size_pt,
        );
        self.painter
            .render(&ctx.gpu, &mut enc, target, self.px, None);
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn synth(&mut self) -> Option<Box<dyn toy_kit::Synth>> {
        Some(self.sound.synth())
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let mut out = Vec::new();
        for c in &self.site.corners {
            if let Some((s, _)) = self.view.project([c.at[0], c.at[1], 0.0]) {
                out.push((c.id.clone(), [s[0] as f64, s[1] as f64]));
            }
        }
        let m = self.site.middle();
        if let Some((s, _)) = self.view.project([m[0], m[1], 0.0]) {
            out.push(("middle".into(), [s[0] as f64, s[1] as f64]));
        }
        out
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let a = self.anchors();
        let at = |n: &str| a.iter().find(|x| x.0 == n).map(|x| x.1);
        let (from, to) = (at("sw")?, at("ne")?);
        Some(info::Demo::new(
            "Shibuya's scramble crossing. Drag to walk against the crowd.",
            vec![info::Stroke::drag(0.4, 3.2, from, to)],
        ))
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "At Shibuya every light stops the cars at once, and a thousand people or more cross from every corner.",
            "Each keeps their distance, steps aside for whoever walks at them, and minds what's ahead more than behind. No one plans the lanes.",
            "Tap to change the lights. Drag to walk against the crowd.",
        ]))
    }

    fn origins(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "Dirk Helbing and Péter Molnár, 1995: people walk as if pushed by \"social forces\", toward where they are going and away from one another, and in their simulations opposite flows sorted into lanes, as real crowds do.",
            "Shibuya's crossing has let people cross every way at once since 1973. Its five crosswalks and the buildings round it are drawn from OpenStreetMap.",
        ]))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "the Computer Technique Group's plotter drawings",
            maker: "Masao Komura, Haruki Tsuchiya, Kunio Yamanaka and Junichiro Kakizaki",
            place: "Tokyo",
            year: 1968,
        })
    }

    fn switches(&self) -> Vec<Switch> {
        Switch::all(&RULES, &self.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(o) = self.on.get_mut(i) {
            *o = on;
        }
        let r = &mut self.crowd.rules;
        r.step_aside = self.on[0];
        r.wait = self.on[1];
        // stepping aside shows best in a crossing: if the cars have the light, the people get it now
        if i == 0 && !on && self.signal.phase == Phase::Cars && self.signal.change(self.t) {
            self.renew();
        }
    }
}

toy_kit::ios_shell!(Scramble);
