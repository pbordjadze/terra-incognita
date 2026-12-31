//! Tinikling (a working title): the bamboo dance of Palo, Leyte. Two clappers kneel at the ends of two
//! bamboo poles and strike them on their blocks twice, apart, then slide them together and clap them on
//! the third beat, faster as the dance goes on; the dancer hops in between on the first two beats and out
//! before they close (`dance.rs`). Left alone, she dances by herself and now and then is caught. A touch
//! starts a reader's round: tap each step on its beat (the left half of the screen the left foot, the
//! right half the right). Every clean bar hangs a paper flag over the plaza; a step still between the
//! poles when they close is a caught ankle, and the round is over. The best round is a star lantern on
//! the string, and the face hidden in the crowd waves when it is beaten.
//!
//! It is drawn as Larry Alcala made the first Filipino animated short (8 mm, 1950s): pencil drawings on
//! paper, a girl skipping rope, shot a frame at a time on a home movie camera. Every frame here is a new
//! drawing in pencil (`pencil.rs`, `scene.rs`, `crowd.rs`), sixteen a second, photographed through a small
//! lens onto coarse-grained black-and-white film (`camera.wgsl`). The crowd is packed in as his weekend
//! cartoons packed theirs, with someone hidden in it. The sound is a rondalla the steps play (`music.rs`,
//! `sound.rs`).

pub mod crowd;
pub mod dance;
pub mod figure;
pub mod marks;
pub mod music;
pub mod pencil;
pub mod scene;
pub mod sound;

use dance::{Dance, Event, Mode, Quality, Side};
use pencil::{Pencil, Rng, Sheet};
use scene::Pose;
use std::f64::consts::TAU;
use toy_kit::backdrop::{Backdrop, BackdropParams};
use toy_kit::layer::Layer;
use toy_kit::paint::Painter;
use toy_kit::{info, Ctx, Haptic, Phase, PointerEvent, Synth, Toy};

/// Where it is: the plaza at Palo, Leyte (lon, lat).
pub const PLACE: (f64, f64) = (125.0103, 11.1583);

/// Frames a second: Regular 8's silent speed, a new drawing every frame.
const FRAMES: f64 = 16.0;

const CAMERA: &str = include_str!("camera.wgsl");

/// The demo's ghost finger's ids (toy-kit `info.rs`: far from any a shell gives).
const GHOST: u64 = 1 << 48;

pub struct Tinikling {
    dance: Dance,
    crowd: crowd::Crowd,
    sound: sound::Sound,
    painter: Painter,
    sheet: Layer,
    camera: Backdrop,
    drawn: Option<i64>,
    drawing: i64,
    pose: Pose,
    t: f64,
    size: [u32; 2],
    ppp: f64,
    still: bool,
    /// when the poles last struck, when the round last beat the best (s)
    struck: f64,
    bested: f64,
    /// when the last perfect step landed (s)
    sparked: f64,
    /// the flags as the sheet shows them, and the lantern's place
    flags: Vec<bool>,
    mark: usize,
    /// the last step: when, where she lands, on which foot, how well
    took_at: f64,
    took_a: f64,
    took_side: f64,
    took_q: marks::Took,
    /// when the last clean bar was cut in the dust (s)
    cut_at: f64,
    /// a hit is held: no new drawing until then (s); and a new drawing is wanted at once
    hold_until: f64,
    fresh: bool,
    /// the sixteenth of a second the last drawing was made in
    tick: i64,
}

impl Tinikling {
    /// Where the plaza sits on the sheet for this screen: the dancer's feet a little below the middle.
    fn layout(&self) -> Sheet {
        let (w, h) = (self.size[0] as f64, self.size[1] as f64);
        let s = (w / 4.2).min(h / 9.0);
        Sheet {
            s,
            origin: [w * 0.5, h * 0.55],
            ppp: self.ppp,
            size: [w, h],
            k: 1.0,
        }
    }

    fn pose_now(&self) -> Pose {
        let t = self.t;
        let d = &self.dance;
        let (open, lift) = d.poles(t);
        let (x, up, foot, travel) = d.dancer(t);
        let caught = if d.mode == Mode::Caught {
            t - d.since
        } else {
            -1.0
        };
        let cheer = (1.0 - (t - d.cheered) / 0.9).clamp(0.0, 1.0);
        let pulse = (1.0 - (t - self.struck) / 0.12).clamp(0.0, 1.0);
        let wave = (1.0 - (t - self.bested) / 2.5).clamp(0.0, 1.0);
        Pose {
            open,
            lift,
            x,
            up,
            left_foot: scene::left(foot),
            travel,
            caught,
            cheer,
            pulse,
            wave,
            resting: d.mode == Mode::Rest,
            spark: (1.0 - (t - self.sparked) / 0.6).clamp(0.0, 1.0),
            dust: if t >= d.hop.at + d.hop.air {
                (1.0 - (t - d.hop.at - d.hop.air) / 0.3).clamp(0.0, 1.0)
            } else {
                0.0
            },
            took: (1.0 - (t - self.took_at) / 0.75).clamp(0.0, 1.0),
            took_a: self.took_a,
            took_side: self.took_side,
            took_q: self.took_q,
            next: d.next_step(t).or_else(|| {
                // after a catch, and resting, her place to start from pulses: a touch begins again
                let wait = match d.mode {
                    Mode::Caught => t - d.since - dance::HOLD,
                    Mode::Rest => t - d.since,
                    _ => -1.0,
                };
                (wait >= 0.0).then(|| (-1.0, 0.55 + 0.45 * (wait * TAU * 1.1).cos()))
            }),
            tally: d.flags.len(),
            best: d.mark,
            fresh: (1.0 - (t - self.cut_at) / 0.6).clamp(0.0, 1.0),
            beckon: if d.mode == Mode::Rest {
                t - d.since
            } else {
                -1.0
            },
        }
    }

    fn draw_sheet(&mut self, ctx: &mut Ctx, d: i64) {
        let sheet = self.layout();
        let seed = if self.still { 7 } else { d as u64 };
        let pose = self.pose;
        let top = sheet.world([0.0, 0.0])[1];
        let mut p = Pencil::new(&mut self.painter, sheet, seed);
        crowd::town(&mut p);
        crowd::ground(&mut p);
        p.touch = 0.85;
        self.crowd.draw(&mut p, &pose, d, true);
        p.touch = 1.0;
        // the strings hang over the plaza, nearer than the far bank of the crowd
        crowd::flags(&mut p, &self.flags, self.mark, top, d, self.still);
        marks::tally(&mut p, pose.tally, pose.best, pose.fresh);
        scene::clapper(&mut p, &pose, true, 11);
        scene::poles(&mut p, &pose);
        if let Some((a, k)) = pose.next {
            marks::footprints(&mut p, a, k);
        }
        // the dancer a size up, as a cartoonist draws the one the panel is about
        let old = p.zoom(scene::g(pose.x * scene::OUT, 0.0, 0.0), 1.0);
        scene::dancer(&mut p, &pose);
        p.unzoom(old);
        marks::step(&mut p, pose.took, pose.took_a, pose.took_side, pose.took_q);
        scene::clapper(&mut p, &pose, false, 12);
        self.crowd.draw(&mut p, &pose, d, false);
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.painter.render(
            &ctx.gpu,
            &mut enc,
            &self.sheet.view,
            self.sheet.size,
            Some([1.0, 1.0, 1.0, 1.0]),
        );
        ctx.gpu.queue.submit([enc.finish()]);
    }

    /// A point of the plaza on screen, in points.
    fn pt(&self, x: f64, y: f64, z: f64) -> [f64; 2] {
        let q = self.layout().px(scene::v(x, y, z));
        [q[0] / self.ppp, q[1] / self.ppp]
    }

    fn side_of(&self, e: &PointerEvent) -> Side {
        if e.x * self.ppp < self.size[0] as f64 * 0.5 {
            Side::Left
        } else {
            Side::Right
        }
    }

    /// A bar cut in the dust, or her ankle caught: drawn at once.
    fn mark_event(&mut self, e: &Event) {
        match e {
            Event::Clean { .. } => self.cut_at = self.t,
            Event::Caught { .. } => {
                // the catch drawn at once and held, the frame jolted in the gate: the blow lands
                self.fresh = true;
                self.hold_until = self.t + 0.22;
            }
            _ => {}
        }
    }

    /// What the dance did this frame: heard, felt, and shown.
    fn take_events(&mut self, ctx: &mut Ctx) {
        let reader = self.dance.felt();
        let streak = self.dance.streak;
        let to = self.dance.hop.to;
        // (taken out and put back, keeping its room: no allocation a frame)
        let mut events = std::mem::take(&mut self.dance.events);
        for e in events.drain(..) {
            music::play(&self.sound, &e, streak);
            if let Event::Step { quality, foot, .. } = e {
                if quality == Quality::Perfect {
                    self.sparked = self.t;
                }
                // the step's mark, at once in a new drawing, and held a moment as a cartoonist holds a blow
                self.took_at = self.t;
                // where she lands: the mark is at her feet as they come down
                self.took_a = match to {
                    dance::Place::In => 0.0,
                    dance::Place::Out(s) => s.sign(),
                };
                self.took_side = foot.sign();
                self.took_q = match quality {
                    Quality::Perfect => marks::Took::Perfect,
                    Quality::Good => marks::Took::Good,
                    Quality::Rough => marks::Took::Rough,
                };
                self.fresh = true;
                if reader && quality != Quality::Rough {
                    let hold = if quality == Quality::Perfect {
                        0.13
                    } else {
                        0.09
                    };
                    self.hold_until = self.t + hold;
                }
            }
            self.mark_event(&e);
            match e {
                Event::Strike { .. } => self.struck = self.t,
                Event::Step { quality, .. } if reader => ctx.feel(match quality {
                    Quality::Perfect => Haptic::Firm,
                    _ => Haptic::Tick,
                }),
                Event::Caught { .. } if reader => ctx.feel(Haptic::Thud),
                Event::Clean { .. } => ctx.feel(Haptic::Soft),
                Event::Best => self.bested = self.t,
                _ => {}
            }
        }
        self.dance.events = events;
    }
}

impl Toy for Tinikling {
    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.camera.ready()
    }

    fn museum(&self) -> Vec<toy_kit::info::Exhibit> {
        museum()
    }

    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let size = [ctx.width.max(1), ctx.height.max(1)];
        let sheet = Layer::new(&ctx.gpu, size);
        let camera = Backdrop::textured(&ctx.gpu, "tinikling camera", CAMERA, &sheet.view);
        Ok(Tinikling {
            dance: Dance::new(),
            crowd: crowd::Crowd::new(),
            sound: sound::Sound::default(),
            painter: Painter::new(&ctx.gpu),
            sheet,
            camera,
            drawn: None,
            drawing: 0,
            pose: Pose::default(),
            t: 0.0,
            size,
            ppp: ctx.ppp,
            still: ctx.reduce_motion,
            struck: -10.0,
            bested: -10.0,
            sparked: -10.0,
            flags: Vec::with_capacity(dance::FLAGS_MAX),
            mark: 0,
            took_at: -10.0,
            took_a: 0.0,
            took_side: 1.0,
            took_q: marks::Took::Perfect,
            cut_at: -10.0,
            hold_until: -10.0,
            fresh: false,
            tick: -1,
        })
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size = [ctx.width.max(1), ctx.height.max(1)];
        self.ppp = ctx.ppp;
        self.sheet = Layer::new(&ctx.gpu, self.size);
        self.camera = Backdrop::textured(&ctx.gpu, "tinikling camera", CAMERA, &self.sheet.view);
        self.drawn = None;
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.still = ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        if e.phase == Phase::Down {
            let side = self.side_of(&e);
            // the demo's ghost finger (toy-kit's ids from 1 << 48) dances a round that never sets the best
            self.dance.touch(e.t, side, e.id >= GHOST);
            self.t = self.t.max(e.t);
            self.take_events(ctx);
        }
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, _dt: f64) {
        self.t = t;
        self.dance.run(t);
        self.take_events(ctx);
        let rate = if self.still { FRAMES / 2.0 } else { FRAMES };
        let d = (t * rate).floor() as i64;
        let due = d != self.tick && t >= self.hold_until;
        if due || self.fresh || self.drawn.is_none() {
            self.tick = d;
            self.fresh = false;
            self.drawing += 1;
            self.pose = self.pose_now();
            self.flags.clone_from(&self.dance.flags);
            self.mark = self.dance.mark;
        }
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        if self.drawn != Some(self.drawing) {
            let d = self.drawing;
            self.draw_sheet(ctx, d);
            self.drawn = Some(d);
        }
        let mut r = Rng::new(self.drawing as u64 ^ 0xA1CA1A);
        let k = if self.still { 0.0 } else { 1.0 };
        // a held hit jolts the frame in the gate, once
        let jolt = if self.t < self.hold_until { 1.6 } else { 0.0 };
        let reg = [
            r.signed() * 1.2 * self.ppp * k,
            (r.signed() * 0.9 + jolt) * self.ppp * k,
        ];
        let turn = r.signed() * 0.001 * k;
        let flicker = 1.0 + 0.05 * r.signed() * k;
        let params = BackdropParams {
            time: self.t as f32,
            scale: 1.0,
            center: [0.0, 0.0],
            p: [
                reg[0] as f32,
                reg[1] as f32,
                turn as f32,
                (self.drawing.rem_euclid(100_000)) as f32,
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
        Some(self.sound.synth())
    }

    fn save(&self) -> Option<String> {
        Some(format!("{}", self.dance.best))
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        if let Some(b) = saved
            .split_whitespace()
            .next()
            .and_then(|s| s.parse::<usize>().ok())
        {
            self.dance.keep_best(b);
            self.mark = self.dance.mark;
        }
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        vec![
            ("left".to_string(), self.pt(-1.3, 0.0, -0.6)),
            ("right".to_string(), self.pt(1.3, 0.0, -0.6)),
            ("dancer".to_string(), self.pt(0.0, 0.8, 0.0)),
        ]
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        // the first touch starts a round; then its steps on the beats as the count-in leads them in
        let l = self.pt(-1.3, 0.0, -0.6);
        let r = self.pt(1.3, 0.0, -0.6);
        let beat0 = 60.0 / dance::START_BPM;
        let beat1 = 60.0 / (dance::START_BPM + dance::STEP_BPM);
        let first = 0.4 + 0.25 + 3.0 * beat0;
        let mut taps = vec![info::Stroke::tap(0.4, l)];
        for k in 0..6 {
            let at = if k < 3 {
                first + k as f64 * beat0
            } else {
                first + 3.0 * beat0 + (k - 3) as f64 * beat1
            };
            taps.push(info::Stroke::tap(at, if k % 2 == 0 { r } else { l }));
        }
        Some(info::Demo::new(
            "Tap each step: in, in, out. On three your feet had better be outside.",
            taps,
        ))
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "Palo, Leyte. Two bamboo poles strike the ground twice, then clap together on the third beat, faster every bar.",
            "Tap either half of the screen, once a beat: she steps in on one, in on two, out on three. A clean bar is a tally in the dust.",
            "Still between them on three, or tripped by an extra tap, and the bamboo has an ankle.",
            "The rules are above.",
        ]))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "the first Filipino animated short",
            maker: "Larry Alcala",
            place: "Manila",
            year: 1953,
        })
    }

    fn switches(&self) -> Vec<toy_kit::switches::Switch> {
        toy_kit::switches::Switch::all(&dance::RULES, &self.dance.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(o) = self.dance.on.get_mut(i) {
            *o = on;
        }
    }
}

toy_kit::ios_shell!(Tinikling);
/// The museum card: the film the toy is drawn after, and the phenomenon's sources (Terra's
/// card reads it before the toy opens).
pub fn museum() -> Vec<toy_kit::info::Exhibit> {
    use toy_kit::info::Exhibit;
    vec![
        Exhibit::look(
            "A girl skipping rope",
            "Larry Alcala, Manila, 1950s",
            "Counted as the first Filipino animated short: pencil drawings on paper, shot in black and white on 8 mm.",
        ).at(120.98, 14.60)
        .see(
            "Read about Philippine animation",
            "https://en.wikipedia.org/wiki/Philippine_animation",
        ),
        Exhibit::sound(
            "The rondalla",
            "The Philippines' band of plucked strings",
            "Bandurria, octavina, laúd and guitar, played with a plectrum. It plays for the tinikling.",
        ).at(120.98, 14.60)
        .see("Read about it", "https://en.wikipedia.org/wiki/Rondalla"),
        Exhibit::real(
            "The tinikling",
            "Palo, Leyte, in the Visayas",
            "Two poles tapped twice on the ground, brought together on the third beat, faster as the dance goes on.",
        ).here()
        .see("Read about it", "https://en.wikipedia.org/wiki/Tinikling"),
        Exhibit::place(
            "Palo, Leyte, Philippines",
            "Eight miles south of Tacloban",
            "Where it is said to have begun. Its name is for a bird known there as the tikling.",
        )
        .see("Read about it", "https://en.wikipedia.org/wiki/Palo,_Leyte"),
    ]
}
