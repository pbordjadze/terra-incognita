//! The toy: the chorus kept here (alone, or as the big screen), or followed from the screen (a phone in
//! the room); drawn as the set, the cel and the camera; sounded.

use crate::chorus::{self, Chorus, Who, PLAYERS};
use crate::room::{Clock, FromPad, World};
use crate::sound::{ChirpSound, Sound};
use crate::stage::{self, Framing, Layout, Moment, PadMoment};
use toy_kit::backdrop::{Backdrop, BackdropParams};
use toy_kit::chrome::Haptic;
use toy_kit::paint::Painter;
use toy_kit::switches::Switch;
use toy_kit::together::{News, Role, Together};
use toy_kit::{info, Ctx, Phase, PointerEvent, Synth, Toy};

/// This device's own cricket, when it plays one (alone, or a touch on the screen): a seat no relay gives.
const ME: u8 = 255;
/// Drawings a second: the set's platform steps on twos, the cel on ones; with Reduce Motion, few.
const SET_HZ: f64 = 12.0;
const CEL_HZ: f64 = 24.0;
const STILL_HZ: f64 = 4.0;
/// How often the screen tells the phones the night (s), and a phone says hello (s).
const WORLD_S: f64 = 0.25;
const HELLO_S: f64 = 3.0;
/// A touch that moves more than this (points) is a drag of the temperature, and how many °F a point.
const DRAG_PT: f64 = 12.0;
const F_PER_PT: f32 = 0.06;

/// The pulses' rate at `f` °F (Walker: about 52 a second at 25 °C, 77 °F), in step with Dolbear's chirps.
pub fn pulse_rate(f: f32) -> f32 {
    52.0 * chorus::dolbear_rate(f) / chorus::dolbear_rate(77.0)
}

/// How long a chirp of eight pulses lasts at `f` °F (s).
pub fn chirp_len(f: f32) -> f32 {
    (8.0 + 0.9) / pulse_rate(f).max(5.0)
}

/// The tone at `f` °F (Hz): 2.7 to 2.9 kHz at 25 °C, a little lower as it cools.
pub fn tone(f: f32) -> f32 {
    (2800.0 + 9.0 * (f - 77.0)).clamp(2300.0, 3100.0)
}

struct Finger {
    id: u64,
    start: [f64; 2],
    at: [f64; 2],
    dragging: bool,
}

/// A phone's side: its number, its reckoning of the screen's clock, the last world, its own chirps.
#[derive(Default)]
struct Pad {
    id: u32,
    clock: Clock,
    world: Option<World>,
    heard_at: f64,
    hello_at: f64,
    /// its own last chirp (this device's clock) and the verdict it gave itself
    last: f64,
    in_time: bool,
}

pub struct Crickets {
    chorus: Chorus,
    pad: Pad,
    sound: Sound,
    set: Backdrop,
    blit: Backdrop,
    camera: Backdrop,
    set_tex: wgpu::TextureView,
    stack: wgpu::TextureView,
    painter: Painter,
    layout: Layout,
    fingers: Vec<Finger>,
    t: f64,
    /// the drawings last made (the set's, the cel's)
    set_drawn: Option<i64>,
    cel_drawn: Option<i64>,
    motion: bool,
    size: [u32; 2],
    ppp: f64,
    role: Role,
    my_seat: Option<u8>,
    world_at: f64,
    /// the next field over (Dolbear's: the same rate, its own beat), and the beat last seen
    far: f32,
    beat_was: f32,
    /// the platform's turn
    pan: f32,
    rng: chorus::Rng,
}

/// How large the painted set is made for a view of `w`×`h`: at most about a 1080p screen's, since the cards
/// are soft paint (the cel and the camera stay at the view's size); a 4K TV's set costs a quarter as much.
fn set_size(w: u32, h: u32) -> [u32; 2] {
    let k = (2200.0 / w.max(h).max(1) as f32).min(1.0);
    [
        ((w as f32 * k) as u32).max(1),
        ((h as f32 * k) as u32).max(1),
    ]
}

fn target(ctx: &Ctx, label: &str) -> wgpu::TextureView {
    target_sized(ctx, label, [ctx.width, ctx.height])
}

fn target_sized(ctx: &Ctx, label: &str, size: [u32; 2]) -> wgpu::TextureView {
    ctx.gpu
        .texture(&wgpu::TextureDescriptor {
            label: Some(label),
            size: wgpu::Extent3d {
                width: size[0].max(1),
                height: size[1].max(1),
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

fn framing(role: Role, w: u32, h: u32) -> Framing {
    match role {
        Role::Pad => Framing::Pad,
        _ if w >= h => Framing::Wide,
        _ => Framing::Tall,
    }
}

impl Crickets {
    fn rebuild(&mut self, ctx: &Ctx) {
        self.size = [ctx.width.max(1), ctx.height.max(1)];
        self.ppp = ctx.ppp;
        self.set_tex = target_sized(ctx, "crickets-set", set_size(ctx.width, ctx.height));
        self.stack = target(ctx, "crickets-stack");
        self.blit = Backdrop::textured(
            &ctx.gpu,
            "crickets-blit",
            include_str!("blit.wgsl"),
            &self.set_tex,
        );
        self.camera = Backdrop::textured(
            &ctx.gpu,
            "crickets-camera",
            include_str!("camera.wgsl"),
            &self.stack,
        );
        self.relayout();
        self.fingers.clear();
    }

    fn relayout(&mut self) {
        let slot = self.pad_slot();
        self.layout = Layout::new(
            self.size[0] as f32,
            self.size[1] as f32,
            framing(self.role, self.size[0], self.size[1]),
            slot,
        );
        self.set_drawn = None;
        self.cel_drawn = None;
    }

    fn pad_slot(&self) -> Option<usize> {
        let w = self.pad.world.as_ref()?;
        let me = self.my_seat?;
        w.part(me).map(|p| p.0 as usize).filter(|s| *s < PLAYERS)
    }

    /// This device's own chirp, now: heard here at once, felt, and kept or sent.
    fn chirp_here(&mut self, ctx: &mut Ctx) {
        let pulses = if self.rng.f() < 0.6 { 8 } else { 5 };
        let air = match (&self.role, &self.pad.world) {
            (Role::Pad, Some(w)) => w.a,
            _ => self.chorus.air,
        };
        self.sound.chirp(ChirpSound {
            delay: 0.0,
            pulses,
            rate: pulse_rate(air),
            tone: tone(air) + 25.0,
            amp: 0.5,
            pan: 0.0,
            far: false,
        });
        if self.role == Role::Pad {
            self.pad_chirp(ctx, pulses);
            return;
        }
        if self.chorus.player(ME).is_none() {
            self.chorus.arrive(ME, 1);
        }
        let t = self.t;
        let ok = self.chorus.chirp_player(ME, t, pulses).unwrap_or(false);
        ctx.feel(if ok { Haptic::Soft } else { Haptic::Tick });
    }

    fn pad_chirp(&mut self, ctx: &mut Ctx, pulses: u8) {
        let local = self.t;
        self.pad.last = local;
        let mut ok = false;
        if let (Some(w), Some(s)) = (&self.pad.world, self.pad.clock.screen(local)) {
            let ph = ((s - w.b) / w.p.max(0.05) as f64).rem_euclid(1.0) as f32;
            let o = if ph > 0.5 { ph - 1.0 } else { ph };
            ok = (-0.12..0.25).contains(&o);
            ctx.together.send(FromPad::chirp(self.pad.id, s, pulses));
        }
        self.pad.in_time = ok;
        ctx.feel(if ok { Haptic::Soft } else { Haptic::Tick });
    }
}

impl Crickets {
    /// The keeper's turn (alone, or the big screen): what the phones said, the chorus a step on, the
    /// chirps sounded, and the night told to the phones.
    fn keep(&mut self, ctx: &mut Ctx, dt: f32) {
        let t = self.t;
        for n in ctx.together.take_news() {
            match n {
                News::Went(s) => self.chorus.depart(s),
                News::Parted => {
                    let seats: Vec<u8> = self
                        .chorus
                        .players
                        .iter()
                        .filter_map(|p| p.seat)
                        .filter(|s| *s != ME)
                        .collect();
                    for s in seats {
                        self.chorus.depart(s);
                    }
                }
                _ => {}
            }
        }
        let screen = self.role == Role::Screen;
        for m in ctx.together.take() {
            if !screen {
                continue;
            }
            let Some(fp) = FromPad::read(&m.text, t) else {
                continue;
            };
            if self.chorus.player(m.from).is_none_or(|p| p.id != fp.h) {
                self.chorus.arrive(m.from, fp.h);
            }
            if let Some(c) = fp.c {
                self.chorus.chirp_player(m.from, c, fp.p.unwrap_or(8));
            }
        }
        self.chorus.step(t, dt);
        self.sound_chirps();
        self.far_field(dt);
        let b = self.chorus.beat;
        if self.beat_was > 0.7 && b < 0.3 && !self.chorus.day() {
            self.sound.beat();
        }
        self.beat_was = b;
        let band = ((self.chorus.unison - 0.72) / 0.18).clamp(0.0, 1.0)
            * if self.chorus.day() { 0.0 } else { 1.0 };
        self.sound
            .set(band, 1.0, self.chorus.night().min(1.0) as f32);
        if screen && t - self.world_at >= WORLD_S {
            self.world_at = t;
            ctx.together.send(self.world().text());
        }
    }

    /// The field's chirps (and this device's own, sounded already at the touch) to the sound.
    fn sound_chirps(&mut self) {
        let air = self.chorus.air;
        let n = self.layout.perches.len();
        let w = self.size[0] as f32;
        for ch in self.chorus.take_chirps() {
            let Who::Field(i) = ch.who else {
                continue;
            };
            // a visible cricket sounds from where it is; the rest from the grass, quieter
            let (pan, amp) = match self.layout.perches.get(i) {
                Some(p) if i < n => ((p.at[0] / w.max(1.0)) * 1.6 - 0.8, 0.24),
                _ => (((i * 7919) % 100) as f32 / 50.0 - 1.0, 0.13),
            };
            self.sound.chirp(ChirpSound {
                delay: 0.0,
                pulses: ch.pulses,
                rate: pulse_rate(air),
                tone: tone(air) + ((i * 37) % 9) as f32 * 11.0 - 44.0,
                amp,
                pan,
                far: false,
            });
        }
    }

    /// The next field over: the same rate, its own beat, far off (Dolbear).
    fn far_field(&mut self, dt: f32) {
        if self.chorus.day() {
            return;
        }
        self.far += dt / self.chorus.period.max(0.1);
        if self.far >= 1.0 {
            self.far -= 1.0;
            let air = self.chorus.air;
            for k in 0..4 {
                self.sound.chirp(ChirpSound {
                    delay: self.rng.f() * 0.03,
                    pulses: if k % 2 == 0 { 8 } else { 5 },
                    rate: pulse_rate(air),
                    tone: tone(air) - 30.0 + 20.0 * k as f32,
                    amp: 0.08,
                    pan: if k % 2 == 0 { -0.85 } else { 0.85 },
                    far: true,
                });
            }
        }
    }

    /// The night as the screen tells it.
    fn world(&self) -> World {
        let c = &self.chorus;
        let mut w = World {
            t: (self.t * 1000.0).round() / 1000.0,
            b: (c.next_beat() * 1000.0).round() / 1000.0,
            p: c.period.clamp(0.2, 2.0),
            a: c.air,
            m: c.says.clamp(0.0, 130.0),
            u: c.unison.clamp(0.0, 1.0),
            n: (c.night() as f32).clamp(0.0, 2.0),
            ..Default::default()
        };
        for p in &c.players {
            if let Some(s) = p.seat.filter(|s| *s != ME) {
                w.s.insert(
                    s.to_string(),
                    (p.slot as u8, p.streak.min(9999) as u16, p.in_time as u8),
                );
            }
        }
        w
    }

    /// A phone's turn: the screen's night heard, hellos said.
    fn follow(&mut self, ctx: &mut Ctx, dt: f32) {
        let t = self.t;
        for n in ctx.together.take_news() {
            match n {
                News::Joined(_) | News::Came(_) => self.pad.hello_at = -100.0,
                News::Parted => {
                    self.pad.world = None;
                    self.pad.clock.forget();
                }
                News::Went(_) => {}
            }
        }
        for m in ctx.together.take() {
            if ctx.together.screen().is_some_and(|s| s != m.from) {
                continue;
            }
            if let Some(w) = World::read(&m.text) {
                self.pad.clock.heard(w.t, t);
                self.pad.heard_at = t;
                let slot_was = self.pad_slot();
                self.pad.world = Some(w);
                if self.pad_slot() != slot_was {
                    self.relayout();
                }
            }
        }
        if t - self.pad.hello_at > HELLO_S {
            self.pad.hello_at = t;
            ctx.together.send(FromPad::hello(self.pad.id));
        }
        // the chorus runs here too, unseen, so a phone whose screen is away has a night to go on with
        self.chorus.step(t, dt);
        self.chorus.take_chirps();
        self.sound.set(0.0, 0.0, 0.0);
    }

    /// The phone's words: whose cricket it is, and how it is doing.
    fn pad_words(&self, ctx: &Ctx) -> (Vec<String>, String) {
        let size = self.size[0] as f32 * 0.052;
        let most = self.size[0] as f32 * 0.88;
        let away = ctx.together.screen().is_none() || self.t - self.pad.heard_at > 3.0;
        let Some(w) = self.pad.world.as_ref().filter(|_| !away) else {
            return (
                letters_wrap("Waiting for the big screen.", size, most),
                "Tap to chirp.".into(),
            );
        };
        let me = self.my_seat.and_then(|s| w.part(s));
        let Some((slot, streak, _)) = me else {
            return (
                letters_wrap("Finding you a leaf.", size, most),
                "Tap to chirp.".into(),
            );
        };
        let (_, colour) = stage::flower_of(slot as usize);
        let twin = w.s.iter().any(|(k, p)| {
            Some(k.as_str()) != self.my_seat.map(|s| s.to_string()).as_deref()
                && p.0 != slot
                && stage::flower_of(p.0 as usize).1 == colour
        });
        let x = self
            .layout
            .slots
            .get(slot as usize)
            .map(|_| slot_side(slot as usize));
        let side = match (twin, x) {
            (true, Some(true)) => " on the left",
            (true, Some(false)) => " on the right",
            _ => "",
        };
        let top = letters_wrap(
            &format!("You are the cricket by the {colour} flower{side}."),
            size,
            most,
        );
        let bottom = if w.n >= 1.0 {
            "Day. The crickets wait for dusk.".to_string()
        } else if streak >= 3 {
            format!("In time. {streak} in a row.")
        } else {
            "Tap with the crickets you hear.".to_string()
        };
        (top, bottom)
    }
}

fn letters_wrap(t: &str, size: f32, most: f32) -> Vec<String> {
    crate::letters::wrap(t, size, most)
}

/// Whether a leaf is on the left half of the big screen.
fn slot_side(slot: usize) -> bool {
    slot < PLAYERS / 2
}

impl Toy for Crickets {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let seed = (toy_kit::wall_clock().to_bits() ^ 0x9E37_79B9_7F4A_7C15) | 1;
        let mut rng = chorus::Rng(seed);
        let id = (rng.next_u64() as u32) | 1;
        let set_tex = target_sized(ctx, "crickets-set", set_size(ctx.width, ctx.height));
        let stack = target(ctx, "crickets-stack");
        let mut c = Crickets {
            chorus: Chorus::new(0x00C2_1C4E_7500 ^ (seed & 0xff), 0.0),
            pad: Pad {
                id,
                ..Default::default()
            },
            sound: Sound::default(),
            set: Backdrop::new(&ctx.gpu, "crickets-set", include_str!("set.wgsl")),
            blit: Backdrop::textured(
                &ctx.gpu,
                "crickets-blit",
                include_str!("blit.wgsl"),
                &set_tex,
            ),
            camera: Backdrop::textured(
                &ctx.gpu,
                "crickets-camera",
                include_str!("camera.wgsl"),
                &stack,
            ),
            set_tex,
            stack,
            painter: Painter::new(&ctx.gpu),
            layout: Layout::new(
                ctx.width as f32,
                ctx.height as f32,
                framing(Role::Alone, ctx.width, ctx.height),
                None,
            ),
            fingers: Vec::new(),
            t: 0.0,
            set_drawn: None,
            cel_drawn: None,
            motion: !ctx.reduce_motion,
            size: [ctx.width.max(1), ctx.height.max(1)],
            ppp: ctx.ppp,
            role: Role::Alone,
            my_seat: None,
            world_at: 0.0,
            far: 0.37,
            beat_was: 0.0,
            pan: 0.0,
            rng,
        };
        // the field already singing as it opens: a few seconds of the night run ahead
        let mut t = -6.0;
        c.chorus = Chorus::new(seed, t);
        while t < 0.0 {
            t += 1.0 / 30.0;
            c.chorus.step(t, 1.0 / 30.0);
            c.chorus.take_chirps();
        }
        c.chorus.night_from = 0.0;
        Ok(c)
    }

    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.set.ready() & self.blit.ready() & self.camera.ready()
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.rebuild(ctx);
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.motion = !ctx.reduce_motion;
    }

    fn together(&self) -> Option<Together> {
        Some(Together::room("crickets", 16))
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        let p = [e.x, e.y];
        match e.phase {
            Phase::Down => {
                self.fingers.retain(|f| f.id != e.id);
                if self.fingers.len() >= 5 {
                    return;
                }
                self.fingers.push(Finger {
                    id: e.id,
                    start: p,
                    at: p,
                    dragging: false,
                });
                self.chirp_here(ctx);
            }
            Phase::Move => {
                let pad = self.role == Role::Pad;
                if let Some(f) = self.fingers.iter_mut().find(|f| f.id == e.id) {
                    let dy = p[1] - f.at[1];
                    f.at = p;
                    if (p[1] - f.start[1]).abs() > DRAG_PT {
                        f.dragging = true;
                    }
                    if f.dragging && !pad && dy.is_finite() {
                        self.chorus.nudge =
                            (self.chorus.nudge - dy as f32 * F_PER_PT).clamp(-22.0, 22.0);
                    }
                }
            }
            _ => self.fingers.retain(|f| f.id != e.id),
        }
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        let dt = (dt as f32).clamp(0.0, 0.1);
        self.t = t;
        self.my_seat = ctx.together.me();
        let role = ctx.together.role();
        if role != self.role {
            self.role = role;
            self.relayout();
        }
        match role {
            Role::Pad => self.follow(ctx, dt),
            _ => self.keep(ctx, dt),
        }
        // the platform turns slowly through the night, and back through the day
        let n = self.chorus.night();
        let aim = if n < 1.0 {
            0.22 * (2.0 * n as f32 - 1.0)
        } else {
            0.22 - 0.44 * ((n as f32 - 1.0) / 0.057).clamp(0.0, 1.0)
        };
        // and sways a little either way as it goes, so its cards slide past each other at their depths
        let aim = aim + 0.07 * (t * std::f64::consts::TAU / 36.0).sin() as f32;
        if self.motion {
            self.pan += (aim - self.pan) * (dt * 0.5).min(1.0);
        }
    }

    fn draw(&mut self, ctx: &mut Ctx, out: &wgpu::TextureView) {
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        let (set_hz, cel_hz) = if self.motion {
            (SET_HZ, CEL_HZ)
        } else {
            (STILL_HZ, STILL_HZ)
        };
        let night = match (&self.role, &self.pad.world) {
            (Role::Pad, Some(w)) => w.n as f64,
            _ => self.chorus.night(),
        };
        let sd = (self.t * set_hz).floor() as i64;
        let mut fresh = false;
        if self.set_drawn != Some(sd) {
            let cam = self.layout.cam;
            let ss = set_size(self.size[0], self.size[1]);
            let k = ss[0] as f32 / self.size[0].max(1) as f32;
            let params = BackdropParams {
                time: self.t as f32,
                scale: 1.0,
                center: [0.0, 0.0],
                p: [
                    self.pan,
                    night as f32,
                    (sd % 997) as f32,
                    self.ppp as f32 * k,
                    cam[0],
                    cam[1],
                    cam[2],
                    cam[3],
                ],
            };
            self.set
                .render(&ctx.gpu, &mut enc, &self.set_tex, ss, &params);
            self.set_drawn = Some(sd);
            fresh = true;
        }
        let cd = (self.t * cel_hz).floor() as i64;
        if fresh || self.cel_drawn != Some(cd) {
            self.compose(ctx, &mut enc, night);
            self.cel_drawn = Some(cd);
        }
        let frame = (self.t * 24.0).floor() as f32 % 1009.0;
        let m = if self.motion { 1.0 } else { 0.0 };
        let params = BackdropParams {
            time: self.t as f32,
            scale: 1.0,
            center: [0.0, 0.0],
            p: [
                frame * m,
                (cd % 997) as f32,
                self.ppp as f32,
                m,
                0.35,
                -0.25,
                1.16,
                0.0,
            ],
        };
        self.camera
            .render(&ctx.gpu, &mut enc, out, self.size, &params);
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn save(&self) -> Option<String> {
        Some(format!("{:.2}", self.chorus.nudge))
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        if let Ok(v) = saved.trim().parse::<f32>() {
            if v.is_finite() {
                self.chorus.nudge = v.clamp(-22.0, 22.0);
            }
        }
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let k = self.ppp.max(0.1);
        let pt = |p: [f32; 2]| [p[0] as f64 / k, p[1] as f64 / k];
        let me = self.layout.slots[chorus::SLOT_ORDER[0]];
        let mut a = vec![
            (
                "me".to_string(),
                pt([me.leaf[0], me.leaf[1] - me.len * 0.2]),
            ),
            (
                "sky".to_string(),
                pt([self.size[0] as f32 * 0.5, self.size[1] as f32 * 0.4]),
            ),
        ];
        if let Some(r) = self.layout.thermo {
            a.push((
                "thermometer".to_string(),
                pt([r[0] + r[2] / 2.0, r[1] + r[3] / 2.0]),
            ));
        }
        a
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let a = self.anchors();
        let at = |n: &str| {
            a.iter()
                .find(|x| x.0 == n)
                .map(|x| x.1)
                .unwrap_or([200.0, 300.0])
        };
        let me = at("me");
        let sky = at("sky");
        Some(info::Demo::new(
            "Crickets keep time by the heat. Tap to chirp.",
            vec![
                info::Stroke::tap(0.4, me),
                info::Stroke::tap(0.85, me),
                info::Stroke::tap(1.3, me),
                info::Stroke::drag(2.2, 1.4, [sky[0], sky[1] + 60.0], [sky[0], sky[1] - 80.0]),
            ],
        ))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "the Stereoptical Process",
            maker: "Max Fleischer",
            place: "Fleischer Studios, New York",
            year: 1936,
        })
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "Snowy tree crickets on an August night in Medford, Massachusetts, chirping on one beat. The rules are above.",
            "Who keeps the beat? No one. Each cricket hears its neighbours and nudges its next chirp toward theirs.",
            "Warmth sets the pace. Count the chirps in 15 seconds and add 40: the night's warmth in degrees Fahrenheit.",
            "Tap to chirp with them. Drag up or down to warm or cool the night.",
        ]))
    }

    fn switches(&self) -> Vec<Switch> {
        Switch::all(&chorus::RULES, &self.chorus.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(r) = self.chorus.on.get_mut(i) {
            if *r != on {
                *r = on;
                self.chorus.scatter();
            }
        }
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        crate::museum::labels()
    }
}

impl Crickets {
    /// The cel over the set as last photographed: the stack the camera shoots.
    fn compose(&mut self, ctx: &mut Ctx, enc: &mut wgpu::CommandEncoder, night: f64) {
        let p0 = BackdropParams::default();
        self.blit.render(&ctx.gpu, enc, &self.stack, self.size, &p0);
        let line = (self.size[1].min(self.size[0]) as f32 * 0.0025).max(1.2);
        if self.role == Role::Pad {
            let (top, bottom) = self.pad_words(ctx);
            let (beat, period, air) = match (&self.pad.world, self.pad.clock.screen(self.t)) {
                (Some(w), Some(s)) => (
                    Some(((s - w.b) / w.p.max(0.05) as f64).rem_euclid(1.0) as f32),
                    w.p,
                    w.a,
                ),
                _ => (Some(self.chorus.beat), self.chorus.period, self.chorus.air),
            };
            let m = PadMoment {
                slot: self.pad_slot(),
                beat,
                period,
                dur: chirp_len(air),
                ago: self.t - self.pad.last,
                in_time: self.pad.in_time,
                t: self.t,
                night,
                top: &top,
                bottom: &bottom,
                line,
            };
            stage::draw_pad(&mut self.painter, &self.layout, &m);
        } else {
            let m = Moment {
                chorus: &self.chorus,
                t: self.t,
                dur: chirp_len(self.chorus.air),
                night,
                mine: self.chorus.player(ME).map(|p| p.slot),
                line,
            };
            stage::draw(&mut self.painter, &self.layout, &m);
        }
        self.painter
            .render(&ctx.gpu, enc, &self.stack, self.size, None);
    }
}

toy_kit::ios_shell!(Crickets);
