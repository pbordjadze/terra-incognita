//! Hustai (a working title): a harem of Przewalski's horses, the takhi, on the steppe of Hustai National
//! Park, Mongolia, at dusk. The wolves come out of the birch woods; the mares close into a ring with the
//! foals inside, and the stallion trots round it and charges any wolf that comes near (`herd.rs`,
//! `wolves.rs`). A finger held on the ground is a wolf; a tap sends the pack out of the woods.
//!
//! It is made as Mongolia's first animated film, *Two Friends* (Хоёр найз, Ts. Zandraa, Mongol Kino,
//! Ulaanbaatar, 1962–63), was made: figures sculpted in clay, moved by hand and photographed a frame at a
//! time, in colour. Here the figures are sculpted shapes on a tabletop set before a painted backcloth
//! (`scene.wgsl`), posed by the animator's hand twelve times a second, each pose held for two frames
//! (`pose.rs`), and photographed through a lens and onto a print (`film.wgsl`). Its sound is a morin
//! khuur and the herd on an optical track (`sound.rs`).

pub mod herd;
pub mod museum;
pub mod pose;
pub mod sound;
pub mod stage;
pub mod view;
pub mod wolves;

#[cfg(test)]
mod tests;

use herd::Herd;
use pose::Figure;
use stage::{Light, Stage};
use toy_kit::backdrop::{Backdrop, BackdropParams};
use toy_kit::layer::Layer;
use toy_kit::{info, Ctx, Phase, PointerEvent, Synth, Toy};
use view::View;

/// Where it is: Hustai National Park, about 100 km west of Ulaanbaatar (lon, lat).
pub const PLACE: (f64, f64) = (105.85, 47.7);

/// Poses a second (on twos: each photographed for two frames of 24).
const DRAWINGS: f64 = 12.0;
const FRAMES: f64 = 24.0;
/// The set is photographed at this share of the screen's pixels each way (clay is soft; the lens softer).
const EXPOSE: f64 = 0.5;

const FILM: &str = include_str!("film.wgsl");

/// A finger on the ground: where it came down, when, and whether it has become a wolf yet.
struct Hold {
    id: u64,
    from: [f64; 2],
    at: f64,
    wolf: bool,
}

pub struct Hustai {
    herd: Herd,
    view: View,
    stage: Stage,
    picture: Layer,
    camera: Backdrop,
    figures: Vec<Figure>,
    sound: sound::Sound,
    hold: Option<Hold>,
    /// the drawing on the picture now, and the one due
    exposed: Option<i64>,
    drawing: i64,
    t: f64,
    size: [u32; 2],
    ppp: f64,
    still: bool,
    /// where the lens is focused: the ring, or the stallion while he runs at a wolf (followed smoothly)
    focus_at: Option<[f64; 2]>,
    /// how far the camera is pushed in toward the focus (0..1)
    push: f64,
    /// the last clash the camera was pushed in on, and until when (the herd's clock) it stays on it
    clash: Option<([f64; 2], f64)>,
}

fn picture_size(size: [u32; 2]) -> [u32; 2] {
    [
        ((size[0] as f64 * EXPOSE).round() as u32).max(1),
        ((size[1] as f64 * EXPOSE).round() as u32).max(1),
    ]
}

impl Hustai {
    fn px(&self, e: &PointerEvent) -> [f64; 2] {
        [e.x * self.ppp, e.y * self.ppp]
    }

    /// A point on the ground (x, z) on the screen, in points.
    fn pt(&self, g: [f64; 2], y: f64) -> [f64; 2] {
        let q = self.view.screen([g[0], y, g[1]]);
        [q[0] / self.ppp, q[1] / self.ppp]
    }

    /// A finger's place on the ground, kept far enough from the lens that its wolf is seen from the side.
    fn finger_at(&self, px: [f64; 2]) -> [f64; 2] {
        let g = self.view.ground(px);
        [g[0], g[1].max(self.herd.c[1] - 5.0)]
    }

    /// Follows the lens' focus toward the ring's middle, or the stallion's charge.
    fn refocus(&mut self, dt: f64) {
        let s = &self.herd.horses[0];
        let to = match s.charge {
            Some(w) if s.here() => {
                let wp = self.herd.pack.wolves[w].p;
                [(s.p[0] + wp[0]) * 0.5, (s.p[1] + wp[1]) * 0.5]
            }
            // (the strike just landed: the camera stays on it a moment before it turns back to the ring)
            _ => match self.clash {
                Some((at, until)) if self.herd.t < until => at,
                _ => self.herd.c,
            },
        };
        // (pushed in once he has broken out of the ring, not while he turns to go)
        let charging =
            s.charge.is_some() && s.here() && herd::dist(s.p, self.herd.c) > herd::RING_R + 1.5;
        if charging {
            self.clash = Some((to, self.herd.t + 0.9));
        }
        let k = 1.0 - (-dt * 2.5).exp();
        let at = self.focus_at.unwrap_or(to);
        let at = [at[0] + (to[0] - at[0]) * k, at[1] + (to[1] - at[1]) * k];
        self.focus_at = Some(at);
        // the camera pushed in on the clash, and drawn back more slowly once it is over
        let (goal, rate) = if charging { (1.0, 1.6) } else { (0.0, 1.3) };
        self.push += (goal - self.push) * (1.0 - (-dt * rate).exp());
        self.view = View::framed([self.size[0] as f64, self.size[1] as f64], self.push, at);
    }

    /// How far the lens is focused (m).
    fn focus(&self) -> f64 {
        let f = self.focus_at.unwrap_or(self.herd.c);
        let c = [f[0], 0.6, f[1]];
        let d = [
            c[0] - self.view.eye[0],
            c[1] - self.view.eye[1],
            c[2] - self.view.eye[2],
        ];
        (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt()
    }

    fn expose(&mut self, ctx: &mut Ctx) {
        let focus = self.focus();
        let light = Light {
            drawing: self.drawing as f32,
            still: if self.still { 1.0 } else { 0.0 },
            dusk: (0.35 + 0.25 * self.herd.alarm) as f32,
            c: [self.herd.c[0] as f32, self.herd.c[1] as f32],
            alarm: self.herd.alarm as f32,
            focus: focus as f32,
            time: self.t as f32,
        };
        let size = self.picture.size;
        self.stage.shoot(
            &ctx.gpu,
            &self.picture.view,
            size,
            &self.view,
            &light,
            &self.figures,
        );
    }
}

impl Toy for Hustai {
    // (both pipelines are made on threads of their own)
    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        let a = self.stage.ready();
        let b = self.camera.ready();
        a && b
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        museum::labels()
    }

    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let size = [ctx.width.max(1), ctx.height.max(1)];
        let picture = Layer::new(&ctx.gpu, picture_size(size));
        let camera = Backdrop::textured(
            &ctx.gpu,
            "hustai camera",
            &stage::source("film.wgsl", FILM),
            &picture.view,
        );
        let mut herd = Herd::new(7);
        // it opens with the wolves already out of the woods and the mares closing up
        herd.pack.next = 0.0;
        for _ in 0..330 {
            herd.run(1.0 / 60.0);
        }
        herd.events.clear();
        Ok(Hustai {
            herd,
            view: View::new([size[0] as f64, size[1] as f64]),
            stage: Stage::new(&ctx.gpu),
            picture,
            camera,
            figures: Vec::with_capacity(pose::MAX),
            sound: sound::Sound::default(),
            hold: None,
            exposed: None,
            focus_at: None,
            push: 0.0,
            clash: None,
            drawing: 0,
            t: 0.0,
            size,
            ppp: ctx.ppp,
            still: ctx.reduce_motion,
        })
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size = [ctx.width.max(1), ctx.height.max(1)];
        self.ppp = ctx.ppp;
        let at = self.focus_at.unwrap_or(self.herd.c);
        self.view = View::framed([self.size[0] as f64, self.size[1] as f64], self.push, at);
        self.picture = Layer::new(&ctx.gpu, picture_size(self.size));
        self.camera = Backdrop::textured(
            &ctx.gpu,
            "hustai camera",
            &stage::source("film.wgsl", FILM),
            &self.picture.view,
        );
        self.exposed = None;
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.still = ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        let px = self.px(&e);
        match e.phase {
            Phase::Down => {
                if self.hold.is_none() {
                    self.hold = Some(Hold {
                        id: e.id,
                        from: px,
                        at: e.t,
                        wolf: false,
                    });
                }
            }
            Phase::Move => {
                if let Some(h) = self.hold.as_mut().filter(|h| h.id == e.id) {
                    let moved = (px[0] - h.from[0]).hypot(px[1] - h.from[1]) > 12.0 * self.ppp;
                    if moved || e.t - h.at > 0.2 {
                        h.wolf = true;
                    }
                    if h.wolf {
                        self.herd.pack.finger = Some(self.finger_at(px));
                    }
                }
            }
            Phase::Up | Phase::Cancel => {
                let Some(h) = self.hold.take() else {
                    return;
                };
                if h.id != e.id {
                    self.hold = Some(h);
                    return;
                }
                self.herd.pack.finger = None;
                if !h.wolf && e.phase == Phase::Up && e.t - h.at < 0.35 {
                    // a tap: the pack comes out of the woods above where it fell
                    let g = self.view.ground(px);
                    let sent = self
                        .herd
                        .pack
                        .raid(self.herd.t, 2, g[0], &mut self.herd.rng);
                    // the herd hears it: the ring closes, the stallion wheels round
                    self.herd.startle(g);
                    if sent > 0 {
                        self.herd.events.push(herd::Event::Howl { voices: sent });
                        ctx.haptic();
                    }
                }
            }
        }
    }

    fn update(&mut self, _ctx: &mut Ctx, t: f64, dt: f64) {
        self.t = t;
        // a finger held still becomes a wolf where it is
        if let Some(h) = self.hold.as_mut() {
            if !h.wolf && t - h.at > 0.2 {
                h.wolf = true;
            }
            if h.wolf && self.herd.pack.finger.is_none() {
                let from = h.from;
                self.herd.pack.finger = Some(self.finger_at(from));
            }
        }
        // a long gap (the app put away) is not lived through: the herd steps at most a second
        let mut left = dt.clamp(0.0, 1.0);
        while left > 1e-6 {
            let step = left.min(1.0 / 30.0);
            self.herd.run(step);
            left -= step;
        }
        self.herd.ear = [0.0, 6.0];
        self.refocus(dt.clamp(0.0, 1.0));
        let s = &self.herd.horses[0];
        self.sound
            .hear(&self.herd.events, self.herd.alarm, s.phase, s.speed);
        self.herd.events.clear();
        let rate = if self.still { DRAWINGS / 4.0 } else { DRAWINGS };
        let d = (t * rate).floor() as i64;
        if d != self.drawing || self.exposed.is_none() {
            self.drawing = d;
            pose::pose(&self.herd, d, &mut self.figures);
        }
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        if self.exposed != Some(self.drawing) {
            if self.figures.is_empty() {
                pose::pose(&self.herd, self.drawing, &mut self.figures);
            }
            self.expose(ctx);
            self.exposed = Some(self.drawing);
        }
        let frame = (self.t * FRAMES).floor();
        let mut r = herd::Rng::new(self.drawing as u64 ^ 0xC1A7);
        let k = if self.still { 0.0 } else { 1.0 };
        let reg = [
            r.signed() * 0.9 * self.ppp * k,
            r.signed() * 0.7 * self.ppp * k,
        ];
        let mut f = herd::Rng::new(frame as u64 ^ 0xF11C);
        // each exposure its own: the lamps and the hand on the aperture never quite the same
        let mut d = herd::Rng::new(self.drawing as u64 ^ 0xE4);
        let flicker = 1.0 + (0.03 * d.signed() + 0.012 * f.signed()) * k;
        let focus = self.focus() / 100.0;
        let params = BackdropParams {
            time: self.t as f32,
            scale: 1.0,
            center: [0.0, 0.0],
            p: [
                reg[0] as f32,
                reg[1] as f32,
                (frame % 100_000.0) as f32,
                (self.drawing.rem_euclid(9973)) as f32,
                flicker as f32,
                self.ppp as f32,
                if self.still { 1.0 } else { 0.0 },
                focus as f32,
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
        let mut s = String::new();
        for h in &self.herd.horses {
            s.push_str(&format!("{:.2} {:.2} ", h.p[0], h.p[1]));
        }
        Some(s)
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        let v: Vec<f64> = saved
            .split_whitespace()
            .filter_map(|s| s.parse().ok())
            .filter(|x: &f64| x.is_finite())
            .collect();
        if v.len() == self.herd.horses.len() * 2 {
            for (i, h) in self.herd.horses.iter_mut().enumerate() {
                h.p = [v[2 * i].clamp(-60.0, 60.0), v[2 * i + 1].clamp(-60.0, 60.0)];
                h.aim = h.p;
                h.v = [0.0, 0.0];
            }
        }
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let c = self.herd.c;
        let mut out = vec![
            ("ring".to_string(), self.pt(c, 0.5)),
            ("near".to_string(), self.pt([c[0] - 2.0, c[1] - 6.0], 0.0)),
            ("woods".to_string(), self.pt([c[0] + 3.0, 22.0], 0.0)),
        ];
        let s = &self.herd.horses[0];
        out.push(("stallion".to_string(), self.pt(s.p, 1.0)));
        out
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let c = self.herd.c;
        let from = self.pt([c[0] - 2.0, c[1] - 6.5], 0.0);
        let to = self.pt([c[0] - 0.8, c[1] - 3.4], 0.0);
        Some(info::Demo::new(
            "Takhi at dusk. Hold and drag to be the wolf.",
            vec![info::Stroke::drag(0.4, 3.2, from, to)],
        ))
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "Takhi, the last wild horses, on the steppe at Hustai at dusk. Wolves come out of the birch woods.",
            "What are they after? The foals. The mares ring them, and the stallion runs at any wolf that comes near.",
            "The rules are above. Hold and drag to be a wolf; tap and more wolves come out of the woods.",
        ]))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "Two Friends",
            maker: "Ts. Zandraa",
            place: "Ulaanbaatar",
            year: 1963,
        })
    }

    fn switches(&self) -> Vec<toy_kit::switches::Switch> {
        toy_kit::switches::Switch::all(&herd::RULES, &self.herd.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(o) = self.herd.on.get_mut(i) {
            *o = on;
        }
    }
}

toy_kit::ios_shell!(Hustai);
