//! The Pagoda (a working title): the five-storey pagoda of Hōryū-ji, Nara, in an earthquake. Shake the
//! phone and you are the quake (`quake.rs`): the ground moves as hard as you shake, and the storeys sway
//! each the opposite way to the next, knocking on the central pillar that stands free of them
//! (`building.rs`). The longer and harder you go on, the bigger your quake: its magnitude climbs the scale
//! beside the pagoda past Japan's own, and when you stop it is stencilled big, then kept as your mark. Too
//! violent, past any quake, and the joints go red (the smoked drum's pen reaching its red lines), then break
//! and the pagoda comes down round its pillar. Pass the phone: up to four players' marks on the scale, the
//! best standing behind a red disc and on the banner beside the pagoda. By touch, rub the screen to shake;
//! a tap jolts the ground once.
//!
//! Stencilled as Katsudō Shashin was (Japan, about 1907): each frame printed onto the clear film through cut
//! stencils in red and black (`cut.rs`, `scene.rs`), sixteen a second, through a home projector's lamp
//! (`camera.wgsl`); the sound is the projector's and the temple's (`sound.rs`).

pub mod building;
pub mod cut;
pub mod quake;
pub mod scene;
mod sound;

use quake::{Quake, RULES};
use scene::{Burst, View, BURST};
use std::sync::Arc;
use toy_kit::backdrop::{Backdrop, BackdropParams};
use toy_kit::layer::Layer;
use toy_kit::paint::Painter;
use toy_kit::switches::Switch;
use toy_kit::{info, Ctx, Haptic, Phase as Touch, PointerEvent, Toy};

/// Where it is: Hōryū-ji, Ikaruga, Nara (lon, lat).
pub const PLACE: (f64, f64) = (135.7343, 34.6143);
/// Katsudō Shashin's sixteen frames a second: a new pair of stencils for each.
const FRAMES: f64 = 16.0;
/// A rub's speed (points a second) that shakes like a firm hand (2 g).
const RUB: f64 = 1100.0;
/// The simulation's steps a second.
const STEPS: f64 = 240.0;

const CAMERA: &str = include_str!("camera.wgsl");

struct Finger {
    id: u64,
    last: [f64; 2],
    at: f64,
    last_t: f64,
    moved: f64,
}

pub struct Pagoda {
    quake: Quake,
    painter: Painter,
    sheet: Layer,
    camera: Backdrop,
    ears: Arc<sound::Ears>,
    size: [u32; 2],
    ppp: f64,
    still: bool,
    fingers: Vec<Finger>,
    rub: f64,
    bursts: Vec<Burst>,
    t: f64,
    frame: i64,
    drawn: Option<i64>,
    felt: f64,
    sensed: f64,
    sensed_at: f64,
    shake: f64,
}

fn sheet_size(w: u32, h: u32) -> [u32; 2] {
    [(w / 2).max(1), (h / 2).max(1)]
}

impl Pagoda {
    /// How hard the phone shakes: the sensor's level, let go when no new motion comes (a phone's motion
    /// stops arriving when it is still in some shells; the check's plans stop with the last stroke).
    fn shake_level(&mut self, ctx: &Ctx, t: f64, dt: f64) -> f64 {
        let raw = ctx.sensors.shaking.unwrap_or(0.0);
        let raw = if raw.is_finite() {
            raw.clamp(0.0, 4.0)
        } else {
            0.0
        };
        if raw != self.sensed {
            self.sensed = raw;
            self.sensed_at = t;
        }
        let stale = (t - self.sensed_at - 0.1).max(0.0);
        let now = raw * (-stale / 0.3).exp();
        self.shake = now.max(self.shake * (-dt / 0.35).exp());
        self.shake
    }

    fn view(&self) -> View {
        let s = sheet_size(self.size[0], self.size[1]);
        View::new([s[0] as f32, s[1] as f32])
    }

    /// A point of the pagoda's world (m) on the screen, in points.
    fn pt(&self, x: f32, y: f32) -> [f64; 2] {
        let q = self.view().px(x, y);
        let k = 2.0 / self.ppp.max(0.1);
        [q[0] as f64 * k, q[1] as f64 * k]
    }

    fn listen(&mut self, ctx: &mut Ctx) {
        let q = &self.quake;
        let h = &q.heard;
        let ears = &self.ears;
        // Japan's own quakes, left alone, rumble quieter than a hand's
        let hist = if q.history().is_some() { 0.6 } else { 1.0 };
        ears.ground.set(q.env * 24.0 * 0.35 * hist);
        for i in 0..building::STOREYS {
            ears.swing[i].set(q.b.a[i]);
        }
        // the timbers groan as the joints near what they hold (the sound's creak begins at 34)
        ears.strain.set(q.danger() * 48.0);
        let mut knocked = false;
        for k in h.knocks.iter().take(6) {
            ears.send(sound::Ev::Knock {
                storey: k.storey as u8,
                speed: k.speed,
            });
            knocked = true;
        }
        for _ in 0..h.tiles.min(3) {
            ears.send(sound::Ev::Tile);
        }
        if h.cracked {
            ears.send(sound::Ev::Crack);
            ctx.feel(Haptic::Firm);
        }
        if let Some(i) = h.notch {
            let rank = quake::HISTORY
                .iter()
                .filter(|(_, m)| *m < quake::HISTORY[i].1)
                .count();
            ears.send(sound::Ev::Notch { rank: rank as u8 });
            ctx.feel(Haptic::Soft);
        }
        if h.felled {
            ears.send(sound::Ev::Felled);
            ctx.feel(Haptic::Thud);
        }
        if h.payoff {
            ears.send(sound::Ev::Payoff {
                best: h.best,
                felled: q.damage >= 1.0,
            });
            ctx.feel(Haptic::Firm);
        }
        for _ in 0..h.set.min(3) {
            ears.send(sound::Ev::Set);
        }
        if h.jolt {
            ears.send(sound::Ev::Jolt);
        }
        if h.warned {
            ears.send(sound::Ev::Crack);
            ctx.feel(Haptic::Soft);
        }
        // the knocks felt in the hand, now and then
        if knocked && q.playing() && self.t - self.felt > 0.25 {
            self.felt = self.t;
            ctx.feel(Haptic::Tick);
        }
    }

    fn paint(&mut self, ctx: &mut Ctx) {
        let v = self.view();
        let seed = if self.still { 7 } else { self.frame as u32 };
        let wobble = if self.still { 0.0 } else { 1.5 };
        let f = scene::Frame {
            v,
            q: &self.quake,
            bursts: &self.bursts,
        };
        let mut k = cut::Knife::new(&mut self.painter, wobble, seed);
        scene::cut(&mut k, &f);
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

    fn bursts(&mut self, dt: f32) {
        for b in self.bursts.iter_mut() {
            b.age += dt;
        }
        self.bursts.retain(|b| b.age < BURST);
        for k in self.quake.heard.knocks.iter() {
            if self.bursts.len() < 12 {
                self.bursts.push(Burst {
                    storey: k.storey,
                    side: k.side,
                    speed: k.speed,
                    age: 0.0,
                });
            }
        }
    }
}

fn hash(x: i64) -> f32 {
    let s = ((x as f32 * 12.9898).sin() * 43758.547).fract();
    s.abs()
}

impl Toy for Pagoda {
    fn senses(&self) -> toy_kit::Senses {
        // the shake is the quake; nothing else is read
        toy_kit::Senses {
            shake: true,
            gravity: false,
            field: false,
            heading: false,
        }
    }

    // (its camera's pipeline is made on a thread of its own: toy_kit::backdrop)
    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.camera.ready()
    }

    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let size = [ctx.width.max(1), ctx.height.max(1)];
        let sheet = Layer::new(&ctx.gpu, sheet_size(size[0], size[1]));
        let camera = Backdrop::textured(&ctx.gpu, "pagoda camera", CAMERA, &sheet.view);
        let mut quake = Quake::new(1);
        // it opens in the middle of the 1854 quake, the pagoda already swaying
        for _ in 0..(3.0 * STEPS) as usize {
            quake.step(1.0 / STEPS as f32, 0.0);
        }
        quake.heard = Default::default();
        Ok(Pagoda {
            quake,
            painter: Painter::new(&ctx.gpu),
            sheet,
            camera,
            ears: Arc::new(sound::Ears::new()),
            size,
            ppp: ctx.ppp,
            still: ctx.reduce_motion,
            fingers: Vec::with_capacity(4),
            rub: 0.0,
            bursts: Vec::with_capacity(12),
            t: 0.0,
            frame: 0,
            drawn: None,
            felt: 0.0,
            sensed: 0.0,
            sensed_at: 0.0,
            shake: 0.0,
        })
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size = [ctx.width.max(1), ctx.height.max(1)];
        self.ppp = ctx.ppp;
        self.sheet = Layer::new(&ctx.gpu, sheet_size(self.size[0], self.size[1]));
        self.camera = Backdrop::textured(&ctx.gpu, "pagoda camera", CAMERA, &self.sheet.view);
        self.drawn = None;
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.still = ctx.reduce_motion;
    }

    fn pointer(&mut self, _ctx: &mut Ctx, e: PointerEvent) {
        let p = [e.x, e.y];
        match e.phase {
            Touch::Down => {
                if self.fingers.len() >= 4 {
                    return;
                }
                self.fingers.push(Finger {
                    id: e.id,
                    last: p,
                    at: e.t,
                    last_t: e.t,
                    moved: 0.0,
                });
            }
            Touch::Move => self.moved(e.id, p, e.t),
            Touch::Up | Touch::Cancel => {
                let Some(i) = self.fingers.iter().position(|f| f.id == e.id) else {
                    return;
                };
                let f = self.fingers.remove(i);
                if e.phase == Touch::Up && f.moved < 14.0 && e.t - f.at < 0.5 {
                    // a tap: the ground jolts once
                    self.quake.tap();
                }
            }
        }
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        self.t = t;
        let dt = dt.clamp(0.0, 0.1);
        self.rub *= (-dt / 0.35).exp();
        let level = self.shake_level(ctx, t, dt).max(self.rub);
        let steps = (dt * STEPS).ceil().max(1.0) as usize;
        let h = (dt / steps as f64) as f32;
        let mut heard = quake::Heard::default();
        // what the last frame heard was told; this frame hears afresh
        self.quake.heard = quake::Heard::default();
        for _ in 0..steps {
            self.quake.step(h, level as f32);
            let s = std::mem::take(&mut self.quake.heard);
            heard.knocks.extend(s.knocks);
            heard.tiles += s.tiles;
            heard.cracked |= s.cracked;
            heard.notch = s.notch.or(heard.notch);
            heard.felled |= s.felled;
            heard.payoff |= s.payoff;
            heard.best |= s.best;
            heard.set += s.set;
            heard.jolt |= s.jolt;
            heard.warned |= s.warned;
        }
        heard.knocks.truncate(16);
        self.quake.heard = heard;
        self.bursts(dt as f32);
        self.listen(ctx);
        self.frame = (t * FRAMES).floor() as i64;
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        if self.drawn != Some(self.frame) {
            self.paint(ctx);
            self.drawn = Some(self.frame);
        }
        let e = self.frame.rem_euclid(100_000);
        let still = if self.still { 1.0 } else { 0.0 };
        let moving = 1.0 - still;
        let flicker = 1.0 + 0.025 * (hash(e) - 0.5) * moving;
        let k = self.ppp as f32;
        let params = BackdropParams {
            time: self.t as f32,
            scale: 1.0,
            center: [0.0, 0.0],
            p: [
                e as f32,
                still,
                (hash(e * 3 + 1) - 0.5) * 3.4 * moving,
                (hash(e * 5 + 2) - 0.5) * 3.4 * moving,
                flicker,
                (hash(e * 7 + 3) - 0.5) * 1.6 * k * moving,
                (hash(e * 11 + 4) - 0.5) * 1.2 * k * moving,
                0.5,
            ],
        };
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.camera
            .render(&ctx.gpu, &mut enc, target, [ctx.width, ctx.height], &params);
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn synth(&mut self) -> Option<Box<dyn toy_kit::Synth>> {
        Some(Box::new(sound::Sound::new(self.ears.clone())))
    }

    fn save(&self) -> Option<String> {
        Some(self.quake.save())
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        self.quake.restore(saved);
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        vec![
            ("pagoda".into(), self.pt(0.0, 12.0)),
            ("left".into(), self.pt(-5.0, 10.0)),
            ("right".into(), self.pt(5.0, 14.0)),
        ]
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let a = self.pt(-4.5, 11.0);
        let b = self.pt(4.5, 13.0);
        let mut rub = Vec::new();
        for k in 0..13 {
            rub.push(if k % 2 == 0 { a } else { b });
        }
        Some(info::Demo::new(
            "Shake the phone: you are the quake. Or rub the screen.",
            vec![info::Stroke {
                start: 0.3,
                seconds: 3.6,
                path: rub,
            }],
        ))
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "Why has no quake brought down Hōryū-ji's pagoda in 1,300 years? Each storey sways against the next, round a pillar touching none.",
            "The rules are above. Shake the phone, or rub: the longer, the bigger your quake. Too hard, and the joints go red, then break.",
            "Pass the phone: the biggest quake left standing wins.",
        ]))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "Katsudō Shashin",
            maker: "maker unknown",
            place: "Japan",
            year: 1907,
        })
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        museum()
    }

    fn switches(&self) -> Vec<Switch> {
        Switch::all(&RULES, &self.quake.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(o) = self.quake.on.get_mut(i) {
            *o = on;
        }
    }
}

impl Pagoda {
    fn moved(&mut self, id: u64, p: [f64; 2], t: f64) {
        let Some(i) = self.fingers.iter().position(|f| f.id == id) else {
            return;
        };
        let f = &mut self.fingers[i];
        let d = ((p[0] - f.last[0]).powi(2) + (p[1] - f.last[1]).powi(2)).sqrt();
        let dt = (t - f.last_t).max(1.0 / 240.0);
        f.moved += d;
        f.last = p;
        f.last_t = t;
        // a rub: the faster, the harder the ground shakes
        self.rub = self.rub.max((d / dt / RUB * 2.0).min(3.0));
    }
}

fn museum() -> Vec<info::Exhibit> {
    use info::Exhibit;
    vec![
        Exhibit::look(
            "Katsudō Shashin",
            "Maker unknown, Japan, about 1907; found in Kyoto in 2005",
            "Fifty frames printed onto film through stencils in red and black, its ends joined in a loop: three seconds for a home projector.",
        )
        .see("Read about it", "https://en.wikipedia.org/wiki/Katsud%C5%8D_Shashin"),
        Exhibit::sound(
            "The bonshō",
            "A Japanese temple's great bronze bell",
            "Struck from outside with a hanging beam, it gives a low rumble rich in harmonics for up to ten seconds. Here it rings for each quake's end.",
        )
        .see("Read about it", "https://en.wikipedia.org/wiki/Bonsh%C5%8D"),
        Exhibit::real(
            "The shinbashira",
            "The central pillar of a Japanese pagoda",
            "It carries none of the pagoda's weight. Records show only two pagodas have come down in a quake in 1,400 years.",
        )
        .see("Read about it", "https://en.wikipedia.org/wiki/Shinbashira"),
        Exhibit::place(
            "Hōryū-ji, Ikaruga, Nara",
            "The Five-storied Pagoda, in the temple's western precinct",
            "About 32.5 metres tall; its central pillar is a cypress felled in 594.",
        )
        .see(
            "Visit the temple",
            "https://www.horyuji.or.jp/en/garan/gojyunoto/",
        ),
    ]
}

toy_kit::ios_shell!(Pagoda);
