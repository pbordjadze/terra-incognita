//! Abu Simbel (a working title): the Great Temple of Ramesses II at Abu Simbel, on the morning of 22 February
//! (or 22 October). We stand among the crowd in the passage to the sanctuary, looking in along the axis; the
//! sun has just risen over the lake behind us and its light runs 60 m into the rock, through every doorway,
//! onto the gods on their bench: Amun first, then Ramesses, then Re-Horakhty, sliding across and down as the
//! sun climbs, and gone in some twenty minutes (here a few seconds a minute). Ptah, at the left end, stays in
//! the dark. The geometry does it (`sun.rs`): the sun's bearing on these two days, the axis, the doorways.
//! Each morning opens looking the other way, out down the axis to the doorway, the sun coming up in it
//! (`outward.rs`); then the cut to the gods. A finger dragged sideways moves the date: a few days off and the
//! beam lands on the walls instead. A tap on a god and he waves and plays his note; anywhere else, a phone's
//! flash, and the qanun answers.
//!
//! It is made as the Frenkel brothers made Egypt's first cartoons, Mish-Mish Effendi (Cairo, from 1936): a
//! background painted in gouache (`temple.rs`, the thrones in `gods.rs`), cels inked and painted flat laid
//! over it (the gods, rubber hose, dancing once the sun wakes them: `gods.rs`; the crowd: `crowd.rs`), shot
//! twelve drawings a second on a camera stand of their own making, the sunlight a second exposure through a
//! matte (`light.rs`), printed on black-and-white nitrate (`camera.wgsl`). The sound is a 1936 optical track: a qanun, a nay, the crowd, the festival's darbuka
//! outside, all ringing in the stone (`sound.rs`).

pub mod brush;
pub mod crowd;
pub mod gods;
pub mod ink;
pub mod light;
pub mod outward;
pub mod sound;
pub mod sun;
pub mod temple;
pub mod view;

use brush::Brush;
use std::sync::Arc;
use sun::{Ball, Beam};
use toy_kit::backdrop::{Backdrop, BackdropParams};
use toy_kit::layer::Layer;
use toy_kit::paint::Painter;
use toy_kit::{info, Ctx, Phase, PointerEvent, Synth, Toy};
use view::View;

/// Where it is: the Great Temple at Abu Simbel (lon, lat).
pub const PLACE: (f64, f64) = (31.6256, 22.3369);

/// Drawings a second (on twos), frames a second.
const DRAWINGS: f64 = 12.0;
const FRAMES: f64 = 24.0;

/// One morning, in seconds: the sun coming up in the doorway seen from the gods (`OUT` seconds of it), the cut
/// to the gods and the beam's twenty minutes (a few seconds a minute), the iris closing as the light runs
/// out; then the next festival.
const MORNING: f64 = 13.2;
const OUT: f64 = 2.0;
/// The sun's height at the morning's start (degrees) and how fast it climbs (degrees a second).
const ALT0: f64 = -0.5;
const CLIMB: f64 = 0.24;
/// It opens with the beam already in, on Amun.
const OPEN_AT: f64 = 2.4;
/// Points of a sideways drag a day.
const PT_PER_DAY: f64 = 14.0;

pub const RULES: [&str; 3] = ["Doorways frame it", "Dust in the air", "The halls echo"];

struct Drag {
    id: u64,
    x0: f64,
    days0: f64,
    at: f64,
    moved: bool,
    from: [f64; 2],
}

pub struct AbuSimbel {
    view: View,
    bg: Layer,
    sheet: Layer,
    painter: Painter,
    camera: Backdrop,
    painted: bool,
    drawn: Option<i64>,
    drawing: i64,
    /// the morning's clock, and which festival (even: February, odd: October)
    tau: f64,
    festival: u32,
    /// days off the festival (a finger's), and when it let go
    days: f64,
    let_go: f64,
    drag: Option<Drag>,
    beam: Beam,
    balls: Vec<Ball>,
    /// the sunlight's matte for the drawing now (light.rs)
    dabs: Vec<[f32; 3]>,
    /// the lit patch on the back wall (m), for the rays and the dust
    patch: Option<[f64; 4]>,
    eyes: [f32; 4],
    /// when each god was last tapped (he waves)
    waved: [f64; 4],
    /// the view out of the temple the morning opens on
    out_bg: Layer,
    crowd: f32,
    bounce: f32,
    flash: Option<(usize, f64)>,
    on: [bool; 3],
    ears: Arc<sound::Ears>,
    t: f64,
    still: bool,
}

const CAMERA: &str = include_str!("camera.wgsl");

impl AbuSimbel {
    fn day(&self) -> f64 {
        let base = if self.festival.is_multiple_of(2) {
            sun::FEB22
        } else {
            sun::OCT22
        };
        base + self.days
    }

    fn alt(&self) -> f64 {
        ALT0 + CLIMB * self.tau
    }

    fn faces(&self) -> [f64; 4] {
        let mut out = [0.0; 4];
        for (o, x) in out.iter_mut().zip(sun::GODS) {
            let mut s = 0.0;
            for dx in [-0.1, 0.0, 0.1] {
                s += sun::light_through(
                    [x + dx, sun::FACE_Y, sun::BACK],
                    &self.beam,
                    &self.balls,
                    self.on[0],
                );
            }
            *o = s / 3.0;
        }
        out
    }

    fn iris(&self) -> f64 {
        // never to black: it closes to a small circle, and the next morning opens from one
        let open = (self.tau / 0.35).min(1.0);
        let close = ((MORNING - self.tau) / 0.45).min(1.0);
        (0.28 + 0.72 * open.min(close)).clamp(0.0, 1.0)
    }

    /// The eyes, the crowd's mood and the sound, once a drawing.
    fn step_drawing(&mut self) {
        crowd::balls(self.t, &mut self.balls);
        if self.tau < OUT {
            // looking out of the temple: no matte on the sanctuary to cut
            self.dabs.clear();
            (self.bounce, self.patch) = (0.0, None);
        } else {
            (self.bounce, self.patch) = light::cut(
                &self.view,
                &self.beam,
                &self.balls,
                self.on[0],
                (self.drawing / 2) as u64,
                &mut self.dabs,
            );
        }
        let faces = self.faces();
        let mut lit_most = 0.0f64;
        for (g, f) in faces.iter().enumerate() {
            lit_most = lit_most.max(*f);
            // Ptah keeps his eyes shut, lit or not
            let want = if *f > 0.3 && g != 0 { 1.0 } else { 0.0 };
            let before = self.eyes[g];
            // a Fleischer take: the eyes pop open in three drawings, close in four
            let step = if want > before { 0.36 } else { 0.25 };
            self.eyes[g] = before + (want - before).clamp(-step, step);
            if before < 0.8 && self.eyes[g] >= 0.8 {
                self.ears.opened[g].add(1.0);
                self.crowd = (self.crowd + 0.35).min(1.0);
            }
        }
        let rest = 0.25 + 0.25 * self.beam.power as f32;
        self.crowd += (rest - self.crowd) * 0.03;
        self.ears.crowd.set(self.crowd);
        self.ears
            .power
            .set((self.beam.power * lit_most.max(0.15)) as f32);
        self.ears.across.set((self.beam.tx / 0.025) as f32);
        self.ears.echo.set(if self.on[2] { 1.0 } else { 0.0 });
    }

    fn paint_background(&mut self, ctx: &mut Ctx) {
        let mut b = Brush {
            p: &mut self.painter,
            rng: brush::Rng::new(1936),
            ppp: self.view.ppp as f32,
            size: [self.view.size[0] as f32, self.view.size[1] as f32],
        };
        temple::paint(&mut b, &self.view);
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.painter.render(
            &ctx.gpu,
            &mut enc,
            &self.bg.view,
            self.bg.size,
            Some([0.05, 0.0, 0.0, 1.0]),
        );
        let mut b = Brush {
            p: &mut self.painter,
            rng: brush::Rng::new(1937),
            ppp: self.view.ppp as f32,
            size: [self.view.size[0] as f32, self.view.size[1] as f32],
        };
        let o = outward::Out::new(self.view.f, self.view.size);
        let size = b.size;
        outward::paint_bg(&mut b, &o, size);
        self.painter.render(
            &ctx.gpu,
            &mut enc,
            &self.out_bg.view,
            self.out_bg.size,
            Some([0.05, 0.0, 0.0, 1.0]),
        );
        ctx.gpu.queue.submit([enc.finish()]);
        self.painted = true;
    }

    fn paint_sheet(&mut self, ctx: &mut Ctx) {
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.sheet.clear(&mut enc);
        if self.tau < OUT {
            self.out_bg.composite(&mut enc, &self.sheet.view);
            self.paint_out(&ctx.gpu, &mut enc);
            ctx.gpu.queue.submit([enc.finish()]);
            return;
        }
        self.bg.composite(&mut enc, &self.sheet.view);
        let slip = crowd::slip(self.drawing, self.view.ppp);
        let mut cel = self.view;
        cel.c = [cel.c[0] + slip[0] as f64, cel.c[1] + slip[1] as f64];
        let size = [self.view.size[0] as f32, self.view.size[1] as f32];
        let ppp = self.view.ppp as f32;
        let mut b = Brush {
            p: &mut self.painter,
            rng: brush::Rng::new(self.drawing as u64),
            ppp,
            size,
        };
        // the gods' eyes (a cel), the sun's matte and the air's gauze
        let look = (self.beam.tx / 0.03).clamp(-1.0, 1.0) as f32;
        let beat = self.t * sound::TEMPO / 60.0;
        let poses: [gods::Pose; 4] = std::array::from_fn(|i| gods::Pose {
            awake: self.eyes[i],
            wave: (1.0 - (self.t - self.waved[i]) / 1.4).clamp(0.0, 1.0) as f32,
            beat,
            look,
        });
        gods::paint(&mut b, &cel, poses);
        light::matte(&mut b, &self.view, &self.dabs);
        if self.on[1] {
            light::shaft(&mut b, &self.view, &self.beam, 1.0, self.on[0]);
            light::rays(
                &mut b, &self.view, &self.beam, self.patch, self.t, self.on[0],
            );
            light::motes(
                &mut b, &self.view, &self.beam, self.patch, self.t, self.on[0],
            );
        }
        self.painter
            .render(&ctx.gpu, &mut enc, &self.sheet.view, self.sheet.size, None);
        // the crowd's cels over it all, the farthest first, each in its own render
        for who in 0..crowd::PEOPLE.len() {
            let mut b = Brush {
                p: &mut self.painter,
                rng: brush::Rng::new(self.drawing as u64 ^ (7 + who as u64)),
                ppp,
                size,
            };
            let flash = self
                .flash
                .filter(|(w, _)| *w == who)
                .map(|(_, at)| (1.0 - (self.t - at) / 0.25).clamp(0.0, 1.0) as f32);
            let sun = (&self.beam, self.on[0]);
            crowd::paint(&mut b, &cel, self.t, self.bounce, who, flash, sun);
            self.painter
                .render(&ctx.gpu, &mut enc, &self.sheet.view, self.sheet.size, None);
        }
        ctx.gpu.queue.submit([enc.finish()]);
    }

    /// The view out of the temple: the sun in the doorway, its light coming in.
    fn paint_out(&mut self, gpu: &toy_kit::Gpu, enc: &mut wgpu::CommandEncoder) {
        let o = outward::Out::new(self.view.f, self.view.size);
        let k = (self.tau / OUT).clamp(0.0, 1.0);
        let mut shown = self.beam;
        shown.power = shown.power.max(0.75 * k);
        let reach = 2.0 + 58.0 * k.powf(1.6);
        let alt = self.alt();
        let mut b = Brush {
            p: &mut self.painter,
            rng: brush::Rng::new(self.drawing as u64),
            ppp: self.view.ppp as f32,
            size: [self.view.size[0] as f32, self.view.size[1] as f32],
        };
        outward::paint_light(&mut b, &o, &shown, self.on[0], alt, self.t, reach);
        self.painter
            .render(gpu, enc, &self.sheet.view, self.sheet.size, None);
    }

    /// The god whose figure a point (px) is on, if any.
    fn god_at(&self, q: [f64; 2]) -> Option<usize> {
        let k = self.view.scale(gods::Z);
        let top = self.view.at([0.0, 2.7, gods::Z])[1] as f64;
        let foot = self.view.at([0.0, 0.45, gods::Z])[1] as f64;
        if q[1] < top || q[1] > foot {
            return None;
        }
        sun::GODS.iter().position(|x| {
            let c = self.view.at([*x, 1.4, gods::Z])[0] as f64;
            (q[0] - c).abs() < 0.46 * k
        })
    }

    fn gods_pt(&self) -> [f64; 2] {
        let q = self.view.at([0.5, 1.5, gods::Z]);
        [q[0] as f64 / self.view.ppp, q[1] as f64 / self.view.ppp]
    }
}

impl Toy for AbuSimbel {
    fn museum(&self) -> Vec<toy_kit::info::Exhibit> {
        museum()
    }

    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let size = [ctx.width.max(1), ctx.height.max(1)];
        let bg = Layer::new(&ctx.gpu, size);
        let sheet = Layer::new(&ctx.gpu, size);
        let camera = Backdrop::textured(&ctx.gpu, "abusimbel camera", CAMERA, &sheet.view);
        let mut s = AbuSimbel {
            view: View::new(size, ctx.ppp),
            bg,
            sheet,
            painter: Painter::new(&ctx.gpu),
            camera,
            painted: false,
            drawn: None,
            drawing: 0,
            tau: OPEN_AT,
            festival: 0,
            days: 0.0,
            let_go: -10.0,
            drag: None,
            beam: Beam::default(),
            balls: Vec::with_capacity(16),
            dabs: Vec::new(),
            patch: None,
            eyes: [0.0; 4],
            waved: [-10.0; 4],
            out_bg: Layer::new(&ctx.gpu, size),
            crowd: 0.4,
            bounce: 0.0,
            flash: None,
            on: [true; 3],
            ears: Arc::new(sound::Ears::default()),
            t: 0.0,
            still: ctx.reduce_motion,
        };
        s.beam = Beam::new(s.day(), s.alt(), sun::AXIS);
        crowd::balls(0.0, &mut s.balls);
        // (the eyes open in the first second, as the light reaches the faces: something happens at once)
        s.ears.echo.set(1.0);
        Ok(s)
    }

    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.camera.ready()
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        let size = [ctx.width.max(1), ctx.height.max(1)];
        self.view = View::new(size, ctx.ppp);
        (self.bounce, self.patch) = light::cut(
            &self.view,
            &self.beam,
            &self.balls,
            self.on[0],
            (self.drawing / 2) as u64,
            &mut self.dabs,
        );
        self.bg = Layer::new(&ctx.gpu, size);
        self.out_bg = Layer::new(&ctx.gpu, size);
        self.sheet = Layer::new(&ctx.gpu, size);
        self.camera = Backdrop::textured(&ctx.gpu, "abusimbel camera", CAMERA, &self.sheet.view);
        self.painted = false;
        self.drawn = None;
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.still = ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        match e.phase {
            Phase::Down => {
                if self.drag.is_none() {
                    self.drag = Some(Drag {
                        id: e.id,
                        x0: e.x,
                        days0: self.days,
                        at: e.t,
                        moved: false,
                        from: [e.x, e.y],
                    });
                }
            }
            Phase::Move => {
                if let Some(d) = self.drag.as_mut().filter(|d| d.id == e.id) {
                    let dx = e.x - d.x0;
                    if dx.abs() > 6.0 || (e.y - d.from[1]).abs() > 10.0 {
                        d.moved = true;
                    }
                    if d.moved && dx.is_finite() {
                        let before = self.days.round();
                        self.days = (d.days0 + dx / PT_PER_DAY).clamp(-30.0, 30.0);
                        if self.days.round() != before {
                            self.ears.day.set(self.days.round() as f32);
                            self.ears.ticks.add(1.0);
                        }
                    }
                }
            }
            Phase::Up | Phase::Cancel => {
                if let Some(d) = self.drag.take() {
                    if d.id != e.id {
                        self.drag = Some(d);
                        return;
                    }
                    self.let_go = e.t;
                    if !d.moved && e.phase == Phase::Up && e.t - d.at < 0.5 {
                        let ppp = self.view.ppp;
                        let q = [d.from[0] * ppp, d.from[1] * ppp];
                        if let Some(g) = self.god_at(q).filter(|_| self.tau >= OUT) {
                            // a tap on a god: he waves, and plays his note (Ptah only his, in his sleep)
                            if g != 0 {
                                self.waved[g] = self.t;
                            }
                            self.ears.tapped[g].add(1.0);
                            self.crowd = (self.crowd + 0.2).min(1.0);
                            ctx.haptic();
                            return;
                        }
                        // a tap elsewhere: the phone nearest it takes a picture, with its flash
                        let who = crowd::nearest_phone(
                            &self.view,
                            self.t,
                            [d.from[0] * ppp, d.from[1] * ppp],
                        );
                        self.flash = Some((who, self.t));
                        self.ears.click.add(1.0);
                        self.ears.pluck.add(1.0);
                        self.crowd = (self.crowd + 0.15).min(1.0);
                        ctx.haptic();
                    }
                }
            }
        }
    }

    fn update(&mut self, _ctx: &mut Ctx, t: f64, dt: f64) {
        self.t = t;
        let dt = if dt.is_finite() {
            dt.clamp(0.0, 0.25)
        } else {
            0.0
        };
        self.tau += dt;
        if self.tau >= MORNING {
            self.tau = 0.0;
            self.festival = self.festival.wrapping_add(1);
            self.eyes = [0.0; 4];
            self.waved = [-10.0; 4];
        }
        // let go, the year comes round again: the date eases back to the festival after a moment
        if self.drag.is_none() && t - self.let_go > 1.5 {
            self.days *= (-dt / 1.6).exp();
            if self.days.abs() < 1e-3 {
                self.days = 0.0;
            }
        }
        self.beam = Beam::new(self.day(), self.alt(), sun::AXIS);
        if self.flash.is_some_and(|(_, at)| t - at > 0.4 || t < at) {
            self.flash = None;
        }
        let rate = if self.still { DRAWINGS / 2.0 } else { DRAWINGS };
        let d = (t * rate).floor() as i64;
        if d != self.drawing || self.drawn.is_none() {
            self.drawing = d;
            self.step_drawing();
        }
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        if !self.painted {
            self.paint_background(ctx);
        }
        if self.drawn != Some(self.drawing) {
            self.paint_sheet(ctx);
            self.drawn = Some(self.drawing);
        }
        let e = (self.t * FRAMES).floor();
        let k = if self.still { 0.0 } else { 1.0 };
        let mut r = brush::Rng::new(self.drawing as u64 ^ 0x57A);
        let shift = [
            r.signed() as f64 * 0.9 * self.view.ppp * k,
            r.signed() as f64 * 0.7 * self.view.ppp * k,
        ];
        let mut f = brush::Rng::new(e as u64 ^ 0xF11C);
        let flicker = 1.0 + 0.04 * f.signed() as f64 * k;
        let flash = self
            .flash
            .map(|(_, at)| (1.0 - (self.t - at) / 0.2).clamp(0.0, 1.0))
            .unwrap_or(0.0);
        let amb = 0.28 + 0.3 * self.bounce as f64 * self.beam.power;
        let params = BackdropParams {
            time: self.t as f32,
            scale: 1.0,
            center: [flash as f32, 0.0],
            p: [
                shift[0] as f32,
                shift[1] as f32,
                (e % 100_000.0) as f32,
                flicker as f32,
                amb as f32,
                self.iris() as f32,
                self.view.ppp as f32,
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
        Some(format!("{} {} {}", self.tau, self.festival % 2, self.days))
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        let v: Vec<f64> = saved
            .split_whitespace()
            .filter_map(|s| s.parse().ok())
            .filter(|x: &f64| x.is_finite())
            .collect();
        if v.len() == 3 {
            self.tau = v[0].clamp(0.0, MORNING - 0.01);
            self.festival = if v[1] >= 0.5 { 1 } else { 0 };
            self.days = v[2].clamp(-30.0, 30.0);
        }
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let ppp = self.view.ppp;
        let pt = |q: [f32; 2]| [q[0] as f64 / ppp, q[1] as f64 / ppp];
        vec![
            ("gods".to_string(), self.gods_pt()),
            (
                "left".to_string(),
                pt(crowd::phone_at(&self.view, self.t, 1)),
            ),
            (
                "right".to_string(),
                pt(crowd::phone_at(&self.view, self.t, 0)),
            ),
        ]
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let g = self.gods_pt();
        let a = [g[0] + 40.0, g[1] + 120.0];
        let b = [g[0] - 110.0, g[1] + 120.0];
        Some(info::Demo::new(
            "Sunrise in the temple. Drag sideways to change the day.",
            vec![info::Stroke::drag(0.5, 2.6, a, b)],
        ))
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "Twice a year, near 22 February and 22 October, the rising sun lines up with the temple's 60 m axis.",
            "For some twenty minutes it lights Amun, Ramesses and Re-Horakhty. Which god stays dark? Ptah.",
            "Drag sideways to change the day. Tap a god and he waves to a note; tap the crowd and a phone flashes. The rules are above.",
        ]))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "Mish-Mish Effendi",
            maker: "the Frenkel brothers",
            place: "Cairo",
            year: 1936,
        })
    }

    fn switches(&self) -> Vec<toy_kit::switches::Switch> {
        toy_kit::switches::Switch::all(&RULES, &self.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(o) = self.on.get_mut(i) {
            *o = on;
            self.drawn = None;
            (self.bounce, self.patch) = light::cut(
                &self.view,
                &self.beam,
                &self.balls,
                self.on[0],
                (self.drawing / 2) as u64,
                &mut self.dabs,
            );
        }
    }
}

toy_kit::ios_shell!(AbuSimbel);

/// The museum card's labels (`Toy::museum`), for Terra's wings too.
pub fn museum() -> Vec<toy_kit::info::Exhibit> {
    use toy_kit::info::Exhibit;
    vec![
        Exhibit::look(
            "Mafish Fayda",
            "the Frenkel brothers, Cairo, 1936",
            "Egypt's first cartoon, Mish-Mish Effendi in a fez: drawings on cels, shot on a camera stand they built themselves, after hours in their furniture shop.",
        ).at(31.24, 30.04)
        .see(
            "Read about it at Cartoon Research",
            "https://cartoonresearch.com/index.php/mish-mish-and-more-the-frenkel-brothers/",
        ),
        Exhibit::sound(
            "The Cairo Congress of Arab Music",
            "Cairo, 1932",
            "Ensembles from across the Arab world came to play, and 334 performances were recorded. Here a qanun, a nay and a darbuka, with the hiss of a 1930s film's soundtrack.",
        ).at(31.24, 30.04)
        .see(
            "Read about it",
            "https://en.wikipedia.org/wiki/Cairo_Congress_of_Arab_Music",
        ),
        Exhibit::real(
            "The sun in the sanctuary",
            "Abu Simbel, every 22 February and 22 October",
            "For about twenty minutes after sunrise the light runs some 60 m into the rock and falls on the statues of the king and two gods.",
        ).here()
        .see(
            "Read the report",
            "https://www.cp24.com/news/world/2026/10/22/twice-a-year-a-golden-sunbeam-illuminates-a-3000-year-old-egyptian-temple/",
        ),
        Exhibit::place(
            "The Great Temple, Abu Simbel, Egypt",
            "Above Lake Nasser, near the border with Sudan",
            "Cut into 1,036 blocks and moved up the cliff in the 1960s, away from the new lake, and set again to face the sunrise.",
        )
        .see("Read about it", "https://en.wikipedia.org/wiki/Abu_Simbel"),
    ]
}
