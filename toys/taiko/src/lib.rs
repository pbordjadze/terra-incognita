//! Taiko (a working title): kumi-daiko at Ogi on Sado Island, where Kodo live and play. The shime-daiko
//! keeps the ji, the base rhythm, and on the ō-daiko the sensei calls a bar and you answer it the next; each
//! clean answer the phrase grows a stroke (`game.rs`). Strike the head's centre for don, the rim for ka. Two
//! can play: one answers on the big drum, one keeps the ji on the shime across the table; whoever isn't
//! there, the toy plays, and before anyone touches a student answers by itself.
//!
//! It is printed as Hokusai's books were (Odori hitori geiko, the dance lessons drawn as numbered steps,
//! Edo, 1815; the Hokusai Manga's three colours, from 1814): every picture cut into blocks, the key
//! block's black lines and a grey and a flesh tint (`print.rs`, `scene.rs`), and pulled on washi with the
//! baren (`print.wgsl`), a fresh impression each bar. The drums are their modes (`drums.rs`).

pub mod drums;
pub mod game;
pub mod glyphs;
pub mod print;
pub mod scene;
mod words;
pub use words::museum;

use drums::{Clock, Drum, Hit, Kind, Shared, Sound};
use game::{Lesson, Part, Stroke, Who};
use print::{Cut, Frame};
use scene::{Layout, View};
use std::sync::atomic::Ordering;
use std::sync::Arc;
use toy_kit::backdrop::{Backdrop, BackdropParams};
use toy_kit::layer::Layer;
use toy_kit::paint::Painter;
use toy_kit::seats::Seats;
use toy_kit::{info, Ctx, Phase, PointerEvent, Synth, Toy};

/// Ogi, Sado Island, Niigata (lon, lat): Kodo's home.
pub const PLACE: (f64, f64) = (138.2839, 37.8186);

/// How far ahead the toy's own strokes go to the sound (s): past a frame and a block.
const LOOK: f64 = 0.12;

/// The switches' rules, in the sheet's order.
pub const RULES: [&str; 4] = [
    "The ji keeps time",
    "The phrase grows",
    "The far head rings too",
    "A dry day",
];

pub struct Taiko {
    lesson: Lesson,
    shared: Arc<Shared>,
    clock: Clock,
    seats: Seats,
    layout: Layout,
    painter: Painter,
    seals: Painter,
    sheet: Layer,
    press: Backdrop,
    /// the toy's own strokes not yet sent, and those sent but not yet struck (for the picture)
    ahead: Vec<Stroke>,
    coming: Vec<Stroke>,
    /// the strokes struck lately, for the picture
    seen: Vec<Stroke>,
    on: [bool; 4],
    t: f64,
    size: [u32; 2],
    ppp: f64,
    still: bool,
    /// what the sheet holds now, to cut it again only when it changes
    drawn: Option<u64>,
    /// bars pulled so far (each a fresh impression)
    impression: u64,
    last_bar: f64,
}

const PRESS: &str = include_str!("print.wgsl");

fn layout_for(seats: &Seats, ppp: f64) -> Layout {
    Layout::new(Frame::of(seats.seat(0), ppp), Frame::of(seats.seat(1), ppp))
}

impl Taiko {
    fn send(&self, s: &Stroke, at: Option<u64>) {
        let pan = match s.drum {
            Drum::Odaiko => -0.12 + 0.08 * s.spot[0],
            Drum::Shime => 0.35,
        };
        self.shared.send(Hit {
            at,
            drum: s.drum,
            kind: s.kind,
            vel: s.vel,
            r: (s.spot[0] * s.spot[0] + s.spot[1] * s.spot[1]).sqrt(),
            dead: s.dead,
            pan,
        });
    }

    /// A finger's place on a drum: don or ka, and where on the head in the drum's frame.
    fn on_drum(&self, frame: &Frame, c: [f64; 2], r: f64, p: [f64; 2]) -> (Kind, [f32; 2]) {
        let q = frame.local(p);
        let d = [(q[0] - c[0]) / r, (q[1] - c[1]) / r];
        let dist = (d[0] * d[0] + d[1] * d[1]).sqrt();
        let kind = if dist < scene::KA_FROM {
            Kind::Don
        } else {
            Kind::Ka
        };
        let s = match kind {
            Kind::Don => 1.0,
            Kind::Ka => 0.97 / dist.max(1e-6),
        };
        (kind, [(d[0] * s) as f32, (d[1] * s) as f32])
    }

    /// The toy's own strokes: sent ahead to the sound, struck in the picture when their time comes.
    fn schedule(&mut self, t: f64) {
        if self.lesson.fresh {
            // a new go: the old one's planned strokes are dropped (those already sent still ring, and are seen)
            self.lesson.fresh = false;
            self.ahead.clear();
        }
        self.ahead.append(&mut self.lesson.out);
        let mut i = 0;
        while i < self.ahead.len() {
            let s = self.ahead[i];
            if s.at <= t + LOOK {
                self.ahead.swap_remove(i);
                // the toy's ji falls silent under a friend's hands, or switched off
                if s.who == Who::Ji && !self.lesson.toy_ji(s.at) {
                    continue;
                }
                let at = if s.at > t {
                    self.clock.sample(s.at, &self.shared)
                } else {
                    None
                };
                self.send(&s, at);
                if self.coming.len() < 64 {
                    self.coming.push(s);
                }
            } else {
                i += 1;
            }
        }
        let mut j = 0;
        while j < self.coming.len() {
            if self.coming[j].at <= t {
                let s = self.coming.swap_remove(j);
                self.seen.push(s);
            } else {
                j += 1;
            }
        }
        self.seen.retain(|s| t - s.at < 1.2);
        self.seen.sort_by(|a, b| a.at.total_cmp(&b.at));
        if self.seen.len() > 48 {
            let extra = self.seen.len() - 48;
            self.seen.drain(..extra);
        }
    }

    /// The state the sheet shows, as one number: cut again only when it changes.
    fn key(&self) -> u64 {
        let t = self.t;
        let mut h: u64 = 1469598103934665603;
        let mut mix = |x: u64| {
            h ^= x;
            h = h.wrapping_mul(1099511628211);
        };
        let l = &self.lesson;
        mix(l.bar.part as u64);
        mix(l.now_slot(t).map_or(99, |s| s as u64));
        mix(l.wrong as u64);
        for (p, m) in l.phrase.iter().zip(l.marks.iter()) {
            mix(p.map_or(0, |k| k as u64 + 1));
            mix(*m as u64);
        }
        // a stroke still moving: a drawing every 1/30 s
        let busy = self.seen.iter().any(|s| t - s.at < 0.9);
        mix(if busy { (t * 30.0).floor() as u64 } else { 0 });
        mix(self.seen.len() as u64);
        mix((t * 4.0).floor() as u64);
        mix(self.seen.last().map_or(0, |s| s.at.to_bits()));
        h
    }

    fn cut_sheet(&mut self, ctx: &mut Ctx) {
        let l = &self.lesson;
        let view = View {
            t: self.t,
            phrase: l.phrase,
            marks: l.marks,
            part: l.bar.part,
            slot: l.now_slot(self.t),
            wrong: l.wrong,
            strokes: &self.seen,
            progress: ((self.t - l.bar.start) / l.bar.len).clamp(0.0, 1.0),
            damp: !self.on[3],
        };
        let lay = self.layout;
        {
            let mut c = Cut {
                p: &mut self.painter,
                f: lay.small,
            };
            scene::small_half(&mut c, &lay, &view);
        }
        {
            let mut c = Cut {
                p: &mut self.painter,
                f: lay.big,
            };
            scene::big_half(&mut c, &lay, &view);
            scene::row(&mut c, &lay, &view);
            scene::ogi(&mut c, &lay, (self.t * 4.0).floor() / 4.0);
        }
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

    /// The red seals, one for each clean answer, stamped in a line from the right over the page's row.
    fn stamp_seals(&mut self) {
        let l = &self.lesson;
        let n = if matches!(l.bar.part, Part::Rest) && l.score == 0 {
            l.last
        } else {
            l.score
        };
        let f = self.layout.big;
        let w = f.size[0];
        let side = 13.0;
        let fresh = l
            .judged
            .filter(|(at, ok)| *ok && self.t - at < 0.25)
            .is_some();
        for k in 0..n.min(40) {
            let line = (k / 16) as f64;
            let along = (k % 16) as f64;
            let lay = &self.layout;
            let c = [
                w * 0.5 - 18.0 - along * (side + 5.0),
                lay.row_v + lay.row_h + 11.0 + line * (side + 4.0),
            ];
            let p = f.px(c);
            let r = (side * 0.5 * f.ppp) as f32;
            let s = if fresh && k + 1 == n { 1.15 } else { 1.0 };
            let ink = [0.74, 0.19, 0.13, 0.86];
            self.seals.line(
                [p[0] - r * 0.25 * s, p[1]],
                [p[0] + r * 0.25 * s, p[1]],
                r * 0.78 * s,
                0.8,
                ink,
            );
            // the carved strokes of the seal's character, the paper showing through
            let paper = [0.94, 0.91, 0.84, 0.9];
            let q = |x: f64, y: f64| f.px([c[0] + x * side * 0.3, c[1] + y * side * 0.3]);
            let lw = (0.55 * f.ppp) as f32;
            self.seals.line(q(-1.0, 0.8), q(1.0, 0.8), lw, 0.6, paper);
            self.seals.line(q(0.0, 1.0), q(0.0, -1.0), lw, 0.6, paper);
            self.seals.line(q(-1.0, -0.2), q(1.0, -0.2), lw, 0.6, paper);
            self.seals
                .line(q(-0.8, -0.9), q(-0.2, -0.4), lw, 0.6, paper);
            self.seals.line(q(0.8, -0.9), q(0.2, -0.4), lw, 0.6, paper);
        }
    }

    fn drum_points(&self) -> ([f64; 2], [f64; 2], [f64; 2]) {
        let l = &self.layout;
        let pt = |f: &Frame, q: [f64; 2]| {
            let p = f.px(q);
            [p[0] as f64 / self.ppp, p[1] as f64 / self.ppp]
        };
        let don = pt(
            &l.big,
            [l.big_c[0] - l.big_r * 0.12, l.big_c[1] + l.big_r * 0.1],
        );
        let ka = pt(
            &l.big,
            [l.big_c[0] + l.big_r * 0.83, l.big_c[1] + l.big_r * 0.83],
        );
        let shime = pt(&l.small, l.small_c);
        (don, ka, shime)
    }
}

impl Toy for Taiko {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let size = [ctx.width.max(1), ctx.height.max(1)];
        let seats = Seats::facing(2, ctx.points());
        let sheet = Layer::new(&ctx.gpu, size);
        let press = Backdrop::textured(&ctx.gpu, "taiko press", PRESS, &sheet.view);
        let mut lesson = Lesson::new(0.0, 0x5AD0);
        // it opens partway into the student's go: the ji running, the sensei calling
        lesson.bar.start = -lesson.bar.len * 0.6;
        Ok(Taiko {
            layout: layout_for(&seats, ctx.ppp),
            lesson,
            shared: Shared::new(),
            clock: Clock::default(),
            seats,
            painter: Painter::new(&ctx.gpu),
            seals: Painter::new(&ctx.gpu),
            sheet,
            press,
            ahead: Vec::with_capacity(64),
            coming: Vec::with_capacity(64),
            seen: Vec::with_capacity(64),
            on: [true; 4],
            t: 0.0,
            size,
            ppp: ctx.ppp,
            still: ctx.reduce_motion,
            drawn: None,
            impression: 0,
            last_bar: f64::NAN,
        })
    }

    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.press.ready()
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size = [ctx.width.max(1), ctx.height.max(1)];
        self.ppp = ctx.ppp;
        self.seats.resize(ctx.points());
        self.layout = layout_for(&self.seats, ctx.ppp);
        self.sheet = Layer::new(&ctx.gpu, self.size);
        self.press = Backdrop::textured(&ctx.gpu, "taiko press", PRESS, &self.sheet.view);
        self.drawn = None;
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.still = ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        let seat = self.seats.finger(&e);
        if e.phase != Phase::Down {
            return;
        }
        let p = [e.x, e.y];
        let l = self.layout;
        let s = match seat {
            Some(1) => {
                let (kind, spot) = self.on_drum(&l.small, l.small_c, l.small_r, p);
                self.lesson.keep_ji(e.t, kind, spot, 0.8)
            }
            _ => {
                let (kind, spot) = self.on_drum(&l.big, l.big_c, l.big_r, p);
                self.lesson.strike(e.t, kind, spot, 0.9)
            }
        };
        // the bachi on the side the finger struck moves (near the centre, the hands alternate)
        let mut s = s;
        if s.spot[0].abs() > 0.3 {
            s.hand = if s.spot[0] > 0.0 { 0 } else { 1 };
        }
        // a finger's stroke sounds at once, in the next block
        self.send(&s, None);
        self.seen.push(s);
        ctx.haptic();
    }

    fn update(&mut self, _ctx: &mut Ctx, t: f64, _dt: f64) {
        self.t = t;
        self.clock.tick(t, &self.shared);
        self.lesson.update(t);
        if self.lesson.began {
            self.lesson.began = false;
            toy_kit::watch::note("start", 0.0);
        }
        if let Some(score) = self.lesson.ended.take() {
            if self.lesson.you {
                toy_kit::watch::note("end", score as f64);
            }
        }
        self.schedule(t);
        if self.lesson.bar.start != self.last_bar {
            self.last_bar = self.lesson.bar.start;
            self.impression += 1;
        }
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        let key = self.key();
        if self.drawn != Some(key) {
            self.cut_sheet(ctx);
            self.drawn = Some(key);
        }
        // each tint laid against its kento by hand: off the key block by two points to nearly four, a new
        // way each impression (under Reduce Motion one impression, so the page holds still)
        let k = if self.still { 0.0 } else { 1.0 };
        let pull = if self.still { 1 } else { self.impression };
        let mut r = game::Rng(pull.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
        let mut slip = || {
            let a = r.f() * std::f64::consts::TAU;
            let m = (2.0 + 1.8 * r.f()) * self.ppp;
            [(a.cos() * m) as f32, (a.sin() * m) as f32]
        };
        let (g, f) = (slip(), slip());
        let p0 = [g[0], g[1], f[0], f[1]];
        let params = BackdropParams {
            time: self.t as f32,
            scale: 1.0,
            center: [0.0, 0.0],
            p: [
                p0[0],
                p0[1],
                p0[2],
                p0[3],
                (self.impression % 997) as f32 * 0.37,
                self.ppp as f32,
                k as f32,
                0.0,
            ],
        };
        self.stamp_seals();
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.press
            .render(&ctx.gpu, &mut enc, target, [ctx.width, ctx.height], &params);
        self.seals
            .render(&ctx.gpu, &mut enc, target, [ctx.width, ctx.height], None);
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(Box::new(Sound::new(self.shared.clone())))
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let (don, ka, shime) = self.drum_points();
        vec![
            ("don".to_string(), don),
            ("ka".to_string(), ka),
            ("shime".to_string(), shime),
        ]
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let (don, ka, _) = self.drum_points();
        let beat = 60.0 / 92.0 * 0.5;
        let taps = vec![
            info::Stroke::tap(0.4, don),
            info::Stroke::tap(0.4 + beat * 2.0, don),
            info::Stroke::tap(0.4 + beat * 3.0, ka),
            info::Stroke::tap(0.4 + beat * 4.0, don),
        ];
        Some(info::Demo::new(words::DEMO, taps))
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&words::RULES_TEXT))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "Odori hitori geiko",
            maker: "Katsushika Hokusai",
            place: "Edo",
            year: 1815,
        })
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        words::museum()
    }

    fn switches(&self) -> Vec<toy_kit::switches::Switch> {
        toy_kit::switches::Switch::all(&RULES, &self.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(o) = self.on.get_mut(i) {
            *o = on;
        }
        self.lesson.rules.ji = self.on[0];
        self.lesson.rules.grows = self.on[1];
        self.shared.two_heads.store(self.on[2], Ordering::Relaxed);
        self.shared.dry.store(self.on[3], Ordering::Relaxed);
        self.drawn = None;
    }

    fn save(&self) -> Option<String> {
        Some(format!("{}", self.lesson.last.max(self.lesson.score)))
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        if let Ok(n) = saved.trim().parse::<u32>() {
            self.lesson.last = n.min(99);
        }
    }

    fn senses(&self) -> toy_kit::Senses {
        toy_kit::Senses::default()
    }
}

toy_kit::ios_shell!(Taiko);
