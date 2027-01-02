//! The toy's life: what a finger does, the night kept and told, the frame painted and the sound set, on
//! the big screen, on a phone in the room, or alone.

use crate::layout::Layout;
use crate::pack::{Night, Phase, Who, RULES};
use crate::pad::Pad;
use crate::room::Screen;
use crate::sound::{Near, Sound, SLOTS};
use crate::wax::{Wax, KEEP};
use crate::words::Words;
use crate::{padview, scene, voice, Howl, DRAWINGS_HZ, STILL_HZ};
use toy_kit::switches::Switch;
use toy_kit::together::{Role, Together};
use toy_kit::{info, Ctx, Haptic, PointerEvent, Synth, Toy};

/// The room's most: the screen and fifteen phones.
const MOST: u8 = 16;

impl Howl {
    fn layout_of(ctx: &Ctx) -> Layout {
        Layout::new(ctx.width as f32, ctx.height as f32)
    }

    /// The finger's pitch: higher on the glass, higher.
    fn pitch(&self, e: &PointerEvent, ctx: &Ctx) -> f32 {
        Pad::pitch_at(e.y, ctx.points()[1])
    }

    fn touch_night(&mut self, ctx: &mut Ctx, e: &PointerEvent) {
        let p = self.pitch(e, ctx);
        match e.phase {
            toy_kit::Phase::Down => {
                if self.finger.is_some() {
                    return;
                }
                self.finger = Some(e.id);
                self.night.arrive(Who::Here);
                if let Some(w) = self.night.wolf(Who::Here) {
                    w.voice.hold(p);
                }
                ctx.feel(Haptic::Soft);
            }
            toy_kit::Phase::Move => {
                if self.finger == Some(e.id) {
                    if let Some(w) = self.night.wolf(Who::Here) {
                        w.voice.hold(p);
                    }
                }
            }
            _ => {
                if self.finger == Some(e.id) {
                    self.finger = None;
                    if let Some(w) = self.night.wolf(Who::Here) {
                        w.voice.release();
                    }
                }
            }
        }
    }

    fn touch_pad(&mut self, ctx: &mut Ctx, e: &PointerEvent) {
        let p = self.pitch(e, ctx);
        match e.phase {
            toy_kit::Phase::Down => {
                if self.pad.finger.is_none() {
                    self.pad.down(e.id, p);
                    ctx.feel(Haptic::Soft);
                }
            }
            toy_kit::Phase::Move => self.pad.moved(e.id, p),
            _ => self.pad.up(e.id),
        }
    }

    /// A new part for this device: the big screen, a phone in the room, or alone again.
    fn became(&mut self, role: Role) {
        match role {
            Role::Pad | Role::Screen => {
                self.finger = None;
                self.night.leave_here();
            }
            Role::Alone => {
                self.pad.up(self.pad.finger.unwrap_or(0));
                self.night.arrive(Who::Here);
            }
        }
        self.pad.voice.release();
        self.role = role;
        self.drawing = None;
        self.sound.gain(gain(role));
    }

    fn update_pad(&mut self, ctx: &mut Ctx, t: f64, dt: f32) {
        let was_near = self.pad.near;
        if let Some(a) = self.pad.update(&mut ctx.together, t, dt) {
            ctx.feel(if a == 2 { Haptic::Thud } else { Haptic::Soft });
        }
        // (a buzz as the note lands on another's, and again now and then while it sits there)
        if self.pad.near && (!was_near || t - self.felt_near > 0.7) {
            self.felt_near = t;
            ctx.feel(Haptic::Firm);
        }
    }

    /// A phone's sound: its own wolf alone, beating against another's note when it sits on it.
    fn pad_sound(&self) {
        let s = &self.sound;
        let v = &self.pad.voice;
        let me = v.pitch;
        let beat = self
            .pad
            .world
            .as_ref()
            .and_then(|w| {
                w.v.iter()
                    .map(|n| (voice::hz(n[1] as f32 / 1000.0) - voice::hz(me)).abs())
                    .filter(|d| *d > 0.3)
                    .min_by(|a, b| a.total_cmp(b))
            })
            .filter(|_| self.pad.near)
            .unwrap_or(0.0);
        s.voice(
            0,
            voice::hz(me),
            v.level * 0.9,
            0.5,
            Near::Hand,
            false,
            beat,
        );
        for i in 1..SLOTS {
            s.silence(i);
        }
        s.world(0.0);
    }

    /// The sound for this device's part.
    fn voice_sound(&mut self) {
        let s = &self.sound;
        if self.role == Role::Pad {
            self.pad_sound();
            return;
        }
        let l = &self.layout;
        let n = &self.night;
        s.voice(
            0,
            voice::hz(n.naturalist.pitch) * 0.55,
            n.naturalist.level,
            0.6,
            Near::Road,
            true,
            0.0,
        );
        for i in 0..7 {
            match n.far.get(i) {
                Some((v, _)) => s.voice(
                    1 + i,
                    voice::hz(v.pitch),
                    v.level,
                    0.85,
                    Near::Far,
                    false,
                    0.0,
                ),
                None => s.silence(1 + i),
            }
        }
        let mut place = 9;
        let mut here = false;
        for w in &n.wolves {
            let (foot, _) = l.stand(w.spot, 0);
            let pan = (foot[0] / l.w).clamp(0.0, 1.0) * 0.7 + 0.1;
            let slot = match w.who {
                // (a phone's own wolf sounds from that phone; the screen gives back only the lake's echo
                // of it, faint and late, so the room hears the water answer its howls)
                Who::Pad(_) => {
                    place += 1;
                    place - 1
                }
                Who::Here => {
                    here = true;
                    8
                }
                Who::Place => {
                    place += 1;
                    place - 1
                }
            };
            if slot < SLOTS {
                let near = match w.who {
                    Who::Here => Near::Hand,
                    Who::Pad(_) => Near::Echo,
                    Who::Place => Near::Lake,
                };
                s.voice(
                    slot,
                    voice::hz(w.voice.pitch),
                    w.voice.level * w.here.max(0.0),
                    pan,
                    near,
                    false,
                    0.0,
                );
            }
        }
        if !here {
            s.silence(8);
        }
        for i in place..SLOTS {
            s.silence(i);
        }
        s.world(1.0);
    }

    fn maybe_loon(&mut self, t: f64) {
        let quiet = matches!(self.night.phase, Phase::Night { .. })
            && self.night.wolves.iter().all(|w| !w.voice.sounding());
        // (a round that draws no answer: the loon calls instead, as it often did at the park's howls)
        if std::mem::take(&mut self.night.loon_due) && t - self.loon_at > 6.0 {
            self.loon_at = t;
            self.sound.loon();
        }
        if quiet && t - self.loon_at > 26.0 {
            self.loon_at = t + 20.0 * self.night.rand() as f64;
            self.sound.loon();
        }
        if t < self.loon_at - 120.0 {
            self.loon_at = t;
        }
    }

    fn paint_frame(&mut self, ctx: &Ctx, d: i64) {
        let (w, h) = (ctx.width as f32, ctx.height as f32);
        if self.role == Role::Pad {
            padview::paint(&mut self.strokes, &self.pad, &ctx.together, None, w, h, d);
        } else {
            scene::paint(&mut self.strokes, &self.night, &self.layout, d, self.motion);
        }
        self.drawing = Some(d);
        self.due = true;
    }
}

/// Each device's level, set by ear and the loudness meter to sit near -16 LUFS: alone the place's wolves
/// sing with you; a screen without the phones' voices is quieter; a phone has only its own howl.
fn gain(role: Role) -> f32 {
    match role {
        Role::Alone => 0.55,
        Role::Screen => 0.8,
        Role::Pad => crate::sound::PAD_GAIN,
    }
}

impl Toy for Howl {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let words_png = ctx.assets.read("howl-words.png").ok();
        let pixels = words_png.and_then(|b| toy_kit::gpu::textures::decode(&b, 1).ok());
        let words = ctx
            .assets
            .read("howl-words.json")
            .ok()
            .and_then(|b| Words::read(&b))
            .unwrap_or_else(Words::none);
        let wax = Wax::new(&ctx.gpu, [ctx.width, ctx.height], pixels.as_ref());
        let mut night = Night::new(0x4A11_0C1E);
        night.arrive(Who::Here);
        night.settle();
        let sound = Sound::default();
        sound.gain(gain(Role::Alone));
        Ok(Howl {
            night,
            screen: Screen::default(),
            pad: Pad::default(),
            wax,
            words,
            sound,
            strokes: crate::wax::Strokes::new(),
            layout: Howl::layout_of(ctx),
            role: Role::Alone,
            drawing: None,
            due: false,
            ground_pad: None,
            t: 0.0,
            motion: !ctx.reduce_motion,
            size: [ctx.width, ctx.height],
            finger: None,
            loon_at: 0.0,
            felt_near: -9.0,
            ppp: ctx.ppp,
        })
    }

    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.wax.ready()
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size = [ctx.width, ctx.height];
        self.ppp = ctx.ppp;
        self.layout = Howl::layout_of(ctx);
        self.wax.resize(&ctx.gpu, self.size);
        self.drawing = None;
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.motion = !ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        if !(e.x.is_finite() && e.y.is_finite()) {
            return;
        }
        if self.role == Role::Pad {
            self.touch_pad(ctx, &e);
        } else {
            self.touch_night(ctx, &e);
        }
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        let dt = if dt.is_finite() {
            dt.clamp(0.0, 0.1) as f32
        } else {
            0.0
        };
        self.t = t;
        let role = ctx.together.role();
        if role != self.role {
            self.became(role);
        }
        if role == Role::Pad {
            self.update_pad(ctx, t, dt);
        } else {
            self.screen.update(&mut ctx.together, &mut self.night, t);
            self.night.step(t, dt);
            self.maybe_loon(t);
        }
        self.voice_sound();
        let hz = if self.motion { DRAWINGS_HZ } else { STILL_HZ };
        let d = (t * hz).floor() as i64;
        if self.drawing != Some(d) {
            self.paint_frame(ctx, d);
        }
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        let pad = self.role == Role::Pad;
        // (a new picture, the board scraped clean first: the last one's stains don't carry into it)
        let mut keep = KEEP;
        if self.wax.ground_due || self.ground_pad != Some(pad) {
            self.wax
                .ground(&ctx.gpu, &mut enc, self.layout.uniform(), pad);
            self.ground_pad = Some(pad);
            keep = -1.0;
            self.due = true;
        }
        if self.due {
            self.wax.frame(&ctx.gpu, &mut enc, &self.strokes, keep);
            self.due = false;
        }
        let cuts = if pad {
            let said = padview::lines(&self.pad, &ctx.together, false);
            padview::cuts(&self.words, &said, ctx.width as f32, ctx.height as f32, 1.0)
        } else {
            Vec::new()
        };
        self.wax.compose(
            &ctx.gpu,
            &mut enc,
            target,
            self.t as f32,
            pad,
            self.motion,
            &cuts,
        );
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn together(&self) -> Option<Together> {
        Some(Together::room("howl", MOST))
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let l = &self.layout;
        let ppp = self.ppp.max(1e-6);
        let to = |x: f32, y: f32| [x as f64 / ppp, y as f64 / ppp];
        vec![
            ("high".into(), to(0.5 * l.w, 0.2 * l.h)),
            ("middle".into(), to(0.5 * l.w, 0.5 * l.h)),
            ("low".into(), to(0.5 * l.w, 0.8 * l.h)),
            ("ridge".into(), to(0.3 * l.w, l.rbase)),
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
        let (m, h) = (at("middle"), at("high"));
        Some(info::Demo::new(
            "Wolves answering across a lake. Hold to howl, slide to bend.",
            vec![
                info::Stroke::hold(0.4, 1.4, m),
                info::Stroke::drag(1.8, 1.6, m, h),
            ],
        ))
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "August nights at Algonquin Park: a naturalist howled, and wolves across the lake often answered. The rules are above.",
            "How many wolves is that? Fewer than you think. Each keeps its own note and bends it, so a pair can sound like a pack.",
            "Sound like a big pack and the pack across answers. Hold to howl, slide up or down to bend your note.",
        ]))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "The Physics of Sorrow",
            maker: "Theodore Ushev",
            place: "the National Film Board of Canada, Montreal",
            year: 2019,
        })
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        crate::toy_museum()
    }

    fn switches(&self) -> Vec<Switch> {
        Switch::all(&RULES, &self.night.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(r) = self.night.on.get_mut(i) {
            *r = on;
        }
    }

    fn save(&self) -> Option<String> {
        let on: String = self
            .night
            .on
            .iter()
            .map(|b| if *b { '1' } else { '0' })
            .collect();
        Some(on)
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        for (i, c) in saved.trim().chars().take(3).enumerate() {
            self.night.on[i] = c != '0';
        }
    }
}
