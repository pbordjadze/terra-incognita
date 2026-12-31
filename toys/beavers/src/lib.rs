//! Beavers (a working title): a beaver stream in the Biebrza valley, by Osowiec in north-east Poland, in
//! autumn. The beavers lay their dam stick by stick and pack it with mud to raise the pond until the
//! lodge's door is under water before the ice closes over it; the stream gets out through every gap. They
//! build where they hear running water (`beaver.rs`), so a gap under the stream below, leaking without a
//! sound, they never find: a finger shows them. A go is one autumn; it ends won with the door under the
//! ice, or lost with the lodge standing dry in the frost or the dam torn open by a spate, and the next is
//! laid out by itself (`go.rs`, `sim.rs`).
//!
//! It is shot as Franciszka and Stefan Themerson shot their films in Warsaw from 1930: on Stefan's trick
//! table, a sheet of glass covered with tracing paper, Franciszka moving the objects and the lights above
//! it while Stefan, lying underneath, photographed it frame by frame from below: photograms in motion.
//! Twigs, leaves, clay, card cut-outs and glass with water on it are laid on the paper (`table.rs`,
//! `scene.rs`, `dam.rs`, `water.rs`) twelve times a second, each laid again by hand, and the camera under
//! the glass photographs it (`camera.wgsl`). The sound is a Warsaw sound film's optical track (`sound.rs`).

pub mod beaver;
pub mod dam;
pub mod fx;
pub mod go;
pub mod rng;
pub mod scene;
pub mod sim;
pub mod sound;
pub mod table;
pub mod view;
pub mod water;

mod ears;

use go::{End, Go, ENDING, FADE};
use rng::Rng;
use sim::{Cell, ROWS, ROW_H};
use table::Table;
use toy_kit::backdrop::{Backdrop, BackdropParams};
use toy_kit::layer::Layer;
use toy_kit::paint::Painter;
use toy_kit::{info, Ctx, Phase, PointerEvent, Synth, Toy};
use view::View;

/// Where it is: the Biebrza valley by Osowiec-Twierdza, Podlaskie, Poland (lon, lat).
pub const PLACE: (f64, f64) = (22.6613, 53.4666);

/// Drawings a second (each laid again on the table and photographed for two frames of 24).
const DRAWINGS: f64 = 12.0;
const FRAMES: f64 = 24.0;
/// The go it opens on is this far under way (s): the beavers already out, the water already pouring.
const OPENS_AT: f64 = 2.0;
const STEP: f64 = 1.0 / 60.0;

/// A finger down: where and when.
struct Press {
    id: u64,
    at: [f64; 2],
    t: f64,
    moved: bool,
    /// where it is now (px), and when it last left a glint (the clock, s)
    now: [f64; 2],
    glinted: f64,
}

/// Glints a finger leaves on the glass at once, wherever it is: the answer that it was felt.
const GLINTS: usize = 8;

pub struct Beavers {
    go: Go,
    fx: fx::Fx,
    ears: ears::Ears,
    sound: sound::Sound,
    painter: Painter,
    sheet: Layer,
    camera: Backdrop,
    drawn: Option<i64>,
    drawing: i64,
    press: Option<Press>,
    /// the clock (s), and what of it the simulation has not yet stepped
    t: f64,
    spare: f64,
    size: [u32; 2],
    ppp: f64,
    still: bool,
    /// where fingers touched the glass (px) and when, for their glints, and the next to replace
    glints: [([f32; 2], f64); GLINTS],
    next_glint: usize,
}

const CAMERA: &str = include_str!("camera.wgsl");

impl Beavers {
    fn view(&self) -> View {
        View::new(
            self.size[0] as f64,
            self.size[1] as f64,
            self.go.stream.cols,
        )
    }

    /// The cell a finger at `px` means: the nearest one a stick or mud can go into, the leaking ones
    /// first, within reach of a fingertip.
    fn cell_at(&self, px: [f64; 2]) -> Option<(usize, usize)> {
        let s = &self.go.stream;
        let reach = 70.0 * self.ppp;
        let mut best: Option<((usize, usize), f64)> = None;
        for c in 0..s.cols {
            let crest = s.crest_row(c);
            for r in 0..ROWS.min(crest + 1) {
                if matches!(s.cells[c][r], Cell::Bank) {
                    continue;
                }
                let p = self.cell_px(c, r);
                let d = ((p[0] as f64 - px[0]).powi(2) + (p[1] as f64 - px[1]).powi(2)).sqrt();
                let leaking = s.leaks[c][r].q > 1e-4;
                let score = d - if leaking { 30.0 * self.ppp } else { 0.0 }
                    + if s.cells[c][r] == Cell::Mud {
                        25.0 * self.ppp
                    } else {
                        0.0
                    };
                if d < reach && best.is_none_or(|(_, b)| score < b) {
                    best = Some(((c, r), score));
                }
            }
        }
        best.map(|(cell, _)| cell)
    }

    /// Where a cell is seen (px): on the dam's face, or for a gap leaking under the stream below, its
    /// boil on the stream, which is what a finger goes to.
    fn cell_px(&self, c: usize, r: usize) -> [f32; 2] {
        let s = &self.go.stream;
        let v = self.view();
        let l = s.leaks[c][r];
        if s.cells[c][r] == Cell::Open && l.q >= 2e-5 && l.fall < 0.03 && r < s.crest_row(c) {
            return v.at(s.x_mid(c), s.tail, dam::BOIL_Z);
        }
        v.at(s.x_mid(c), (r as f64 + 0.5) * ROW_H, 0.0)
    }

    /// The point (pt) of a cell as seen, for the plans and the demo.
    fn cell_pt(&self, c: usize, r: usize) -> [f64; 2] {
        let p = self.cell_px(c, r);
        [p[0] as f64 / self.ppp, p[1] as f64 / self.ppp]
    }

    /// The leak taking the most water that the beavers can't hear (or else the most water of all).
    fn quiet_leak(&self) -> (usize, usize) {
        let s = &self.go.stream;
        let mut best = (s.cols / 2, s.bed_row(s.cols / 2).min(ROWS - 1));
        let mut most = -1.0;
        for c in 0..s.cols {
            for r in 0..ROWS {
                let l = s.leaks[c][r];
                let q = l.q * if l.fall < 0.03 { 10.0 } else { 1.0 };
                if l.q > 1e-5 && q > most {
                    most = q;
                    best = (c, r);
                }
            }
        }
        best
    }

    /// A glint where a finger is, now.
    fn glint(&mut self, px: [f64; 2]) {
        self.glints[self.next_glint] = ([px[0] as f32, px[1] as f32], self.t);
        self.next_glint = (self.next_glint + 1) % GLINTS;
        // drawn on the next drawing at once, not a twelfth of a second on
        self.drawn = None;
    }

    fn tap(&mut self, ctx: &mut Ctx, px: [f64; 2]) {
        if self.go.end.is_some() {
            // the go is over: a tap is a tail slapped on the water, nothing more
            self.sound.hit(sound::Hit::Slap(0.6));
            if let Some(b) = self.go.colony.b.first() {
                self.fx.ripple(b.x, b.z, 0.8);
            }
            return;
        }
        match self.cell_at(px) {
            Some((c, r)) => {
                self.go.colony.ask(c, r);
                self.glint(px);
                self.sound.hit(sound::Hit::Splash(0.6));
                let leak = self.go.stream.leaks[c][r];
                if leak.q > 1e-4 {
                    self.sound.hit(sound::Hit::Listen(ears::trickle(&leak)));
                }
                ctx.haptic();
            }
            None => {
                // away from the dam: the nearest beaver slaps its tail
                let b = self.go.colony.b[0];
                self.fx.ripple(b.x, b.z, 1.0);
                self.sound.hit(sound::Hit::Slap(0.8));
            }
        }
    }

    /// Lays this drawing's sheet on the table: everything, back to front.
    fn draw_sheet(&mut self, ctx: &mut Ctx, d: i64) {
        let v = self.view();
        let clock = d as f64 / DRAWINGS;
        let lamp = [
            v.w as f32 * (0.5 + 0.16 * (clock * 0.07).sin() as f32),
            v.h as f32 * (0.1 + 0.05 * (clock * 0.05).cos() as f32),
        ];
        let seed = if self.still { 7 } else { d as u64 };
        let go = &self.go;
        let frost = match go.end {
            Some((End::Froze, at)) => ((go.t - at) / 4.0).clamp(0.0, 1.0) as f32,
            _ => 0.0,
        };
        let mut t = Table {
            p: &mut self.painter,
            v,
            lamp,
            ppp: self.ppp as f32,
            hand: Rng::new(seed),
            wander: if self.still { 0.0 } else { 1.0 },
        };
        // laid in four passes, back to front, so that what lies in front stops the light gathered behind
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        let season = match go.end {
            Some((End::Won | End::Froze, _)) => 1.0,
            _ => (go.t / go.freeze_at).clamp(0.0, 1.0),
        };
        scene::woods(&mut t, go.far(), clock, season);
        water::pond(&mut t, go, clock);
        water::ice(&mut t, go);
        water::seam(&mut t, go);
        let size = self.sheet.size;
        t.p.render(
            &ctx.gpu,
            &mut enc,
            &self.sheet.view,
            size,
            Some([0.0, 0.0, 0.0, 0.0]),
        );
        // the lodge stands up out of the water and the ice, so it stops the light they gather behind it
        scene::lodge(&mut t, go, frost);
        water::beavers(&mut t, go, &self.fx, clock);
        t.p.render(&ctx.gpu, &mut enc, &self.sheet.view, size, None);
        water::tail(&mut t, go, clock);
        scene::banks(&mut t, go);
        dam::earth(&mut t, go);
        dam::face(&mut t, go);
        water::climbers(&mut t, go, clock);
        t.p.render(&ctx.gpu, &mut enc, &self.sheet.view, size, None);
        dam::leaks(&mut t, go, clock);
        for d in &self.fx.drifts {
            let a = t.at(
                d.p[0] - 0.18 * d.turn.cos(),
                d.p[1] - 0.18 * d.turn.sin(),
                d.p[2],
            );
            let b = t.at(
                d.p[0] + 0.18 * d.turn.cos(),
                d.p[1] + 0.18 * d.turn.sin(),
                d.p[2],
            );
            let r = t.v.m(d.p[2]) as f32 * 0.02;
            table::twig(&mut t, a, b, r, 0.8, 31);
        }
        for &(at, when) in &self.glints {
            let age = (self.t - when) as f32;
            if (0.0..0.8).contains(&age) {
                // a ring of light spreading on the glass from the fingertip, and its bright point
                t.glow_ring(
                    at,
                    (8.0 + 46.0 * age) * t.ppp,
                    1.4 * t.ppp,
                    0.9 * (1.0 - age / 0.8),
                );
                if age < 0.25 {
                    t.glow(at, at, 5.0 * t.ppp, 0.5, 0.8 * (1.0 - age / 0.25));
                }
            }
        }
        scene::foreground(&mut t, go);
        t.p.render(&ctx.gpu, &mut enc, &self.sheet.view, size, None);
        ctx.gpu.queue.submit([enc.finish()]);
    }

    /// The lamp's light now: turned down at the end of a go and up on the next.
    fn exposure(&self) -> f64 {
        match self.go.since_end() {
            Some(s) if s > ENDING - FADE => (1.0 - (s - (ENDING - FADE)) / FADE).clamp(0.0, 1.0),
            _ if self.go.t < FADE && self.go.n > 0 => (self.go.t / FADE).clamp(0.0, 1.0),
            _ => 1.0,
        }
    }

    fn step(&mut self, dt: f64) {
        self.go.step(dt);
        self.fx.step(&self.go, dt);
        self.ears.hear(&self.go, &self.sound);
        self.go.stream.events.clear();
        if self.go.since_end().is_some_and(|s| s >= ENDING) {
            self.go = self.go.next();
            self.fx.clear();
            self.ears.reset(&self.go);
        }
    }
}

impl Toy for Beavers {
    // (its camera's pipeline is made on a thread of its own: toy_kit::backdrop)
    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.camera.ready()
    }

    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let size = [ctx.width.max(1), ctx.height.max(1)];
        let sheet = Layer::new(&ctx.gpu, size);
        let camera = Backdrop::textured(&ctx.gpu, "beavers camera", CAMERA, &sheet.view);
        let mut go = Go::new(0, 0, 0, 0x5EED_B1EB);
        // it opens on a go already under way
        let mut fx = fx::Fx::default();
        let n = (OPENS_AT / STEP) as usize;
        for _ in 0..n {
            go.step(STEP);
            fx.step(&go, STEP);
            go.stream.events.clear();
        }
        let ears = ears::Ears::new(&go);
        Ok(Beavers {
            go,
            fx,
            ears,
            sound: sound::Sound::default(),
            painter: Painter::new(&ctx.gpu),
            sheet,
            camera,
            drawn: None,
            drawing: 0,
            press: None,
            t: 0.0,
            spare: 0.0,
            size,
            ppp: ctx.ppp,
            still: ctx.reduce_motion,
            glints: [([0.0; 2], -9.0); GLINTS],
            next_glint: 0,
        })
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size = [ctx.width.max(1), ctx.height.max(1)];
        self.ppp = ctx.ppp;
        self.sheet = Layer::new(&ctx.gpu, self.size);
        self.camera = Backdrop::textured(&ctx.gpu, "beavers camera", CAMERA, &self.sheet.view);
        self.drawn = None;
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.still = ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        let at = [e.x * self.ppp, e.y * self.ppp];
        match e.phase {
            Phase::Down => {
                if self.press.is_none() {
                    self.press = Some(Press {
                        id: e.id,
                        at,
                        t: e.t,
                        moved: false,
                        now: at,
                        glinted: self.t,
                    });
                    // felt at once, wherever it is: a glint on the glass and a drop's plip
                    self.glint(at);
                    self.sound.hit(sound::Hit::Splash(0.2));
                }
            }
            Phase::Move => {
                if let Some(p) = self.press.as_mut().filter(|p| p.id == e.id) {
                    let d = ((at[0] - p.at[0]).powi(2) + (at[1] - p.at[1]).powi(2)).sqrt();
                    if d > 24.0 * self.ppp {
                        p.moved = true;
                    }
                    p.now = at;
                }
            }
            Phase::Up | Phase::Cancel => {
                let Some(p) = self.press.take() else { return };
                if p.id != e.id {
                    self.press = Some(p);
                    return;
                }
                if e.phase == Phase::Up && !p.moved && e.t - p.t < 1.5 {
                    self.tap(ctx, p.at);
                }
            }
        }
    }

    fn update(&mut self, _ctx: &mut Ctx, t: f64, dt: f64) {
        self.t = t;
        // a finger held or drawn across the glass keeps leaving glints behind it
        if let Some(p) = self.press.as_mut() {
            let gap = if p.moved { 0.1 } else { 0.4 };
            if t - p.glinted >= gap {
                p.glinted = t;
                let at = p.now;
                self.glint(at);
            }
        }
        // a long gap (the app away) is not lived through: at most a quarter second a frame
        self.spare = (self.spare + dt.clamp(0.0, 0.25)).min(0.25);
        while self.spare >= STEP {
            self.spare -= STEP;
            self.step(STEP);
        }
        let rate = if self.still { DRAWINGS / 2.0 } else { DRAWINGS };
        self.drawing = (t * rate).floor() as i64;
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        if self.drawn != Some(self.drawing) {
            let d = self.drawing;
            self.draw_sheet(ctx, d);
            self.drawn = Some(d);
        }
        let e = (self.t * FRAMES).floor();
        let mut r = Rng::new(self.drawing as u64 ^ 0xF11A);
        let k = if self.still { 0.0 } else { 1.0 };
        let mut f = Rng::new(e as u64 ^ 0xF11C);
        let flicker = 1.0 + 0.03 * f.signed() * k;
        let clock = self.drawing as f64 / DRAWINGS;
        let lamp = [
            0.5 + 0.16 * (clock * 0.07).sin(),
            0.1 + 0.05 * (clock * 0.05).cos(),
        ];
        let params = BackdropParams {
            time: self.t as f32,
            scale: 1.0,
            center: [0.0, 0.0],
            p: [
                (r.signed() * 1.2 * self.ppp * k) as f32,
                (r.signed() * 0.9 * self.ppp * k) as f32,
                (e % 100_000.0) as f32,
                (self.drawing.rem_euclid(997)) as f32 * 0.37,
                lamp[0] as f32,
                lamp[1] as f32,
                (self.exposure() * flicker) as f32,
                (self.ppp * if self.still { -1.0 } else { 1.0 }) as f32,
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
        Some(self.go.save())
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        if let Some(g) = Go::restore(saved, self.go.stream.on) {
            self.go = g;
            self.fx.clear();
            self.ears.reset(&self.go);
            self.drawn = None;
        }
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let (c, r) = self.quiet_leak();
        let mut out = vec![("quiet".to_string(), self.cell_pt(c, r))];
        if let Some((c, r)) = self.go.stream.loudest(&[]) {
            out.push(("loud".to_string(), self.cell_pt(c, r)));
        }
        let v = self.view();
        let pond = v.at(0.0, self.go.stream.level, 2.5);
        out.push((
            "pond".to_string(),
            [pond[0] as f64 / self.ppp, pond[1] as f64 / self.ppp],
        ));
        out
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let (c, r) = self.quiet_leak();
        let at = self.cell_pt(c, r);
        Some(info::Demo::new(
            "Beavers before the freeze. Tap the leak they can't hear.",
            vec![info::Stroke::tap(0.6, at), info::Stroke::tap(2.4, at)],
        ))
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "Beavers raise their pond over the lodge's door before the ice closes.",
            "They mend only what they hear; one gap at the dam's foot is silent.",
            "Tap it. The rules are above: what if you switch one off?",
        ]))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "Europa",
            maker: "Franciszka and Stefan Themerson",
            place: "Warsaw",
            year: 1931,
        })
    }

    fn museum(&self) -> Vec<toy_kit::info::Exhibit> {
        crate::museum()
    }

    fn switches(&self) -> Vec<toy_kit::switches::Switch> {
        toy_kit::switches::Switch::all(&sim::RULES, &self.go.stream.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(o) = self.go.stream.on.get_mut(i) {
            *o = on;
        }
    }
}

toy_kit::ios_shell!(Beavers);

/// The museum card (`Toy::museum`), and where each label comes from for its wing's globe in Terra.
pub fn museum() -> Vec<toy_kit::info::Exhibit> {
    use toy_kit::info::Exhibit;
    vec![
        Exhibit::look(
            "Europa",
            "Franciszka and Stefan Themerson, Warsaw, 1931",
            "Photograms in motion: things on tracing paper over glass, lit from above and filmed a frame at a time from below.",
        ).at(21.01, 52.23)
        .see(
            "Read about it at Tate",
            "https://www.tate.org.uk/visit/tate-modern/display/franciszka-and-stefan-themerson",
        ),
        Exhibit::sound(
            "Short Circuit",
            "the Themersons, music by Witold Lutosławski, Warsaw, 1935",
            "A lost film warning of electricity, each note given its count of frames. Here each leak's bubbles play on an optical track.",
        ).at(21.01, 52.23)
        .see(
            "Read about it (in Polish)",
            "https://ejournals.eu/czasopismo/kmmuj/artykul/kadry-muzyka-opatrzone-o-krotkiej-wspolpracy-witolda-lutoslawskiego-z-filmowcami",
        ),
        Exhibit::real(
            "Building activity of beavers",
            "Wirgiliusz Żurowski, Acta Theriologica, 1992",
            "Beavers brought back to two Polish lakelands, watched for years. They build where water can be heard, most in autumn.",
        ).at(23.86, 52.70)
        .see(
            "Read the paper",
            "https://rcin.org.pl//Content/11814/PDF/BI002_2613_Cz-40-2_Acta-T37-nr38-403-411_o.pdf",
        ),
        Exhibit::place(
            "Biebrza National Park, Poland",
            "The Biebrza marshes, by Osowiec-Twierdza",
            "Beavers from Voronezh were let go in the old fortress's canals in 1948–49. Look for their dams at dusk.",
        )
        .see(
            "Read about it",
            "https://en.wikipedia.org/wiki/Biebrza_National_Park",
        ),
    ]
}
