//! Naneghat (a working title): the pass in the Western Ghats, Maharashtra, where in the monsoon the wind off
//! the Arabian Sea comes up the cliff faster than rain can fall, so the stream going over the edge is torn
//! into drops and blown back up over the top: the "reverse waterfall". Drawn as Yuri Norstein made *Hedgehog
//! in the Fog* (Soyuzmultfilm, 1975): cut-outs moved by hand on sheets of glass one above another under a
//! camera, fog made of tracing paper lifted toward the lens, shot one frame at a time (glass.rs, stand.rs).
//! The sound is drawn as on Murzin's ANS synthesizer (sound.rs). A drag up or down sets the wind and the fall
//! turns; a tap sends more water over.

pub mod air;
pub mod cuts;
pub mod glass;
pub mod scarp;
pub mod sound;
pub mod stand;
pub mod water;
pub mod weather;

use air::Gusts;
use cuts::{CutPass, Cuts};
use glass::{FilmU, Glass, VeilU, PLANES};
use stand::View;
use toy_kit::info::{Demo, Rules, Stroke, Style};
use toy_kit::switches::Switch;
use toy_kit::{Ctx, Phase, PointerEvent, Synth, Toy};
use water::Water;
use weather::Sky;

/// Where it is: the Naneghat pass (Wikipedia's coordinates; lon, lat).
pub const PLACE: (f64, f64) = (73.6760, 19.2919);
const SEED: u32 = 0x0a4e_6ea7;
/// Drawings a second (shot on twos) and the projector's frames a second.
const DRAWINGS: f64 = 12.0;
const PROJECTOR: f64 = 24.0;
/// The run-ahead before the first frame, so the water is already flying: seconds, and how many a slice.
const AHEAD_S: f32 = 7.0;
const STEP: f32 = 1.0 / 60.0;
/// A tap: quicker than this, moving less than this many points.
const TAP_S: f64 = 0.35;
const TAP_PT: f64 = 12.0;
/// How far a drag moves the wind: strength per point dragged, and its bounds.
const DRAG_PER_PT: f32 = 0.0065;
const BASE_MIN: f32 = 0.12;
const BASE_MAX: f32 = 1.9;

pub const RULES: [&str; 3] = [
    "Wind up the cliff",
    "Water tears into drops",
    "Gusts and lulls",
];

struct Finger {
    id: u64,
    down: [f64; 2],
    down_t: f64,
    base0: f32,
    travelled: f64,
}

pub struct Naneghat {
    gusts: Gusts,
    water: Water,
    sky: Sky,
    cuts: Cuts,
    pass: CutPass,
    glass: Glass,
    sound: sound::Sound,
    on: [bool; 3],
    finger: Option<Finger>,
    pours: u32,
    t: f64,
    owed: f32,
    drawing: i64,
    /// The drawing laid out and not yet shot.
    pending: Option<(stand::Laid, [VeilU; PLANES])>,
    px: [u32; 2],
    ppp: f64,
    reduce_motion: bool,
    /// The run-ahead still owed (`Toy::warm`), in steps.
    ahead: u32,
}

impl Naneghat {
    fn step(&mut self, dt: f32) {
        let t = self.t as f32;
        self.gusts.step(dt);
        let up = self.on[air::RULE_UPDRAFT];
        self.water.step(dt, self.gusts.now, t, up);
        self.sky.on_updraft = up;
        self.sky.step(dt, self.gusts.now, t);
        self.t += dt as f64;
    }

    /// The time of the drawing being made (its number over the drawings a second), so what the hand moves by
    /// time comes out the same whenever within its twelfth of a second the drawing is shot.
    fn drawn_at(&self) -> f32 {
        (self.drawing.max(0) as f64 / DRAWINGS) as f32
    }

    fn view(&self) -> View {
        let cam = if self.reduce_motion {
            0.0
        } else {
            (self.drawn_at() * 0.07).sin() * 9.0 * self.ppp as f32
        };
        View::new(self.px[0] as f32, self.px[1] as f32, self.ppp as f32, cam)
    }

    /// Lays out the drawing due now (on the CPU, as the sim stands at its twelfth of a second), to be shot
    /// at the next draw.
    fn lay(&mut self) {
        let frame = self.drawing.max(0) as u32;
        let v = self.view();
        let t = self.drawn_at();
        let laid = stand::lay(
            &mut self.cuts,
            &v,
            &self.water,
            &self.sky,
            self.gusts.now,
            frame,
            t,
        );
        let drift = |k: f32| [t * 14.0 * k * v.k, 0.0];
        let veil = std::array::from_fn::<VeilU, PLANES, _>(|p| VeilU {
            size: [v.w, v.h],
            plane: p as f32,
            frame: frame as f32,
            drift: drift(p as f32 * 0.6),
            dust: 0.8,
            light: 1.0,
            horizon: v.horizon(),
            wind: self.gusts.now,
            ppp: v.k,
            _p: 0.0,
        });
        self.pending = Some((laid, veil));
    }

    fn shoot(&mut self, ctx: &mut Ctx) {
        let Some((laid, veil)) = self.pending.take() else {
            return;
        };
        let frame = self.drawing.max(0) as u32;
        self.pass
            .upload(&ctx.gpu, &self.cuts.v, self.px, frame as f32, laid.shadow);
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.glass.shoot(
            &ctx.gpu,
            &mut enc,
            &self.pass,
            &veil,
            &laid.paper,
            &laid.pieces,
        );
        ctx.gpu.queue.submit([enc.finish()]);
    }
}

impl Toy for Naneghat {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let px = [ctx.width.max(1), ctx.height.max(1)];
        Ok(Naneghat {
            gusts: Gusts::new(SEED),
            water: Water::new(SEED ^ 0x55),
            sky: Sky::new(SEED ^ 0xaa),
            cuts: Cuts::default(),
            pass: CutPass::new(&ctx.gpu),
            glass: Glass::new(&ctx.gpu, px),
            sound: sound::Sound::default(),
            on: [true; 3],
            finger: None,
            pours: 0,
            t: 0.0,
            owed: 0.0,
            drawing: -1,
            pending: None,
            px,
            ppp: ctx.ppp,
            reduce_motion: ctx.reduce_motion,
            ahead: (AHEAD_S / STEP) as u32,
        })
    }

    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        let n = self.ahead.min(20);
        for _ in 0..n {
            self.step(STEP);
        }
        self.ahead -= n;
        if self.ahead == 0 {
            self.t = 0.0;
        }
        self.ahead == 0
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.px = [ctx.width.max(1), ctx.height.max(1)];
        self.ppp = ctx.ppp;
        self.glass.resize(&ctx.gpu, self.px);
        self.drawing = -1;
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.reduce_motion = ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        match e.phase {
            Phase::Down => {
                if self.finger.is_none() {
                    self.finger = Some(Finger {
                        id: e.id,
                        down: [e.x, e.y],
                        down_t: e.t,
                        base0: self.gusts.base,
                        travelled: 0.0,
                    });
                }
            }
            Phase::Move => {
                let Some(f) = self.finger.as_mut().filter(|f| f.id == e.id) else {
                    return;
                };
                let (dx, dy) = (e.x - f.down[0], e.y - f.down[1]);
                f.travelled = f.travelled.max(dx.hypot(dy));
                if f.travelled > TAP_PT && dy.is_finite() {
                    // up the screen, a harder wind; down, a softer
                    let b = f.base0 - dy as f32 * DRAG_PER_PT;
                    self.gusts.base = b.clamp(BASE_MIN, BASE_MAX);
                }
            }
            Phase::Up | Phase::Cancel => {
                if self.finger.as_ref().is_none_or(|f| f.id != e.id) {
                    return;
                }
                let Some(f) = self.finger.take() else {
                    return;
                };
                let quick = e.t - f.down_t < TAP_S && f.travelled < TAP_PT;
                if e.phase == Phase::Up && quick {
                    self.water.pour();
                    self.pours = self.pours.wrapping_add(1);
                    ctx.haptic();
                }
            }
        }
    }

    fn update(&mut self, ctx: &mut Ctx, _t: f64, dt: f64) {
        self.px = [ctx.width.max(1), ctx.height.max(1)];
        self.ppp = ctx.ppp;
        let dt = if dt.is_finite() {
            dt.clamp(0.0, 0.1)
        } else {
            0.0
        } as f32;
        self.owed += dt;
        let mut n = 0;
        while self.owed >= STEP && n < 6 {
            self.step(STEP);
            self.owed -= STEP;
            n += 1;
        }
        self.owed = self.owed.min(STEP);
        let d = (self.t * DRAWINGS).floor() as i64;
        if d != self.drawing {
            self.drawing = d;
            self.lay();
        }
        let aloft = (self.water.aloft() / 6000.0).min(1.5);
        self.sound.set(sound::Mix {
            gust: self.gusts.now,
            base: self.gusts.base,
            aloft,
            patter: self.water.patter,
            landed: self.water.landed,
            pours: self.pours,
            splits: self.water.splits,
            updraft: self.on[air::RULE_UPDRAFT],
        });
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        if self.pending.is_none() && !self.glass.made {
            self.lay();
        }
        self.shoot(ctx);
        let frame = (self.t * PROJECTOR).floor() as u32;
        let mut r = air::Rng(frame.wrapping_mul(0x2c1b_3c6d) | 1);
        r.u();
        let k = self.ppp as f32;
        let still = self.reduce_motion;
        let weave = if still {
            [0.0, 0.0]
        } else {
            [r.s() * 0.35 * k, r.s() * 0.5 * k]
        };
        let u = FilmU {
            size: [self.px[0] as f32, self.px[1] as f32],
            frame: (frame % 997) as f32,
            flicker: if still { 1.0 } else { 1.0 + 0.018 * r.s() },
            weave,
            ppp: k,
            still: still as u8 as f32,
        };
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.glass.film(&ctx.gpu, &mut enc, target, &u);
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn save(&self) -> Option<String> {
        Some(format!(
            "{:.3},{},{},{}",
            self.gusts.base, self.on[0] as u8, self.on[1] as u8, self.on[2] as u8
        ))
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        let parts: Vec<&str> = saved.split(',').collect();
        if let Some(b) = parts.first().and_then(|s| s.trim().parse::<f32>().ok()) {
            if b.is_finite() {
                self.gusts.base = b.clamp(BASE_MIN, BASE_MAX);
            }
        }
        for i in 0..3 {
            if let Some(v) = parts.get(i + 1) {
                match v.trim() {
                    "0" => self.apply(i, false),
                    "1" => self.apply(i, true),
                    _ => {}
                }
            }
        }
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let k = self.ppp.max(0.1);
        let v = self.view();
        let lip = v.at(2, [-1.0, 1.0]);
        vec![
            ("lip".to_string(), [lip[0] as f64 / k, lip[1] as f64 / k]),
            (
                "sky".to_string(),
                [v.w as f64 * 0.5 / k, v.h as f64 * 0.25 / k],
            ),
        ]
    }

    fn demo(&self, ctx: &Ctx) -> Option<Demo> {
        let [w, h] = ctx.points();
        Some(Demo::new(
            "Wind blows Naneghat's waterfall up. Drag down to calm.",
            vec![
                Stroke::drag(0.4, 1.3, [0.55 * w, 0.32 * h], [0.55 * w, 0.62 * h]),
                Stroke::drag(2.6, 1.3, [0.55 * w, 0.62 * h], [0.55 * w, 0.32 * h]),
            ],
        ))
    }

    fn style(&self) -> Option<Style> {
        Some(Style {
            name: "Hedgehog in the Fog",
            maker: "Yuri Norstein",
            place: "Soyuzmultfilm, Moscow",
            year: 1975,
        })
    }

    fn museum(&self) -> Vec<toy_kit::info::Exhibit> {
        crate::museum()
    }

    fn rules(&self) -> Option<Rules> {
        Some(Rules::lines(&[
            "In the monsoon, which way does Naneghat's waterfall fall?",
            "Up. Wind off the Arabian Sea climbs the cliff faster than rain can fall.",
            "It tears the stream into drops and blows them back over the top. The rules are above.",
            "Drag up or down to set the wind. Tap for more water.",
        ]))
    }

    fn switches(&self) -> Vec<Switch> {
        Switch::all(&RULES, &self.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        self.apply(i, on);
    }
}

impl Naneghat {
    fn apply(&mut self, i: usize, on: bool) {
        if i >= self.on.len() {
            return;
        }
        self.on[i] = on;
        match i {
            water::RULE_BREAKUP => self.water.breakup = on,
            air::RULE_GUSTS => self.gusts.on = on,
            _ => {}
        }
    }
}

toy_kit::ios_shell!(Naneghat);

/// The museum card (`Toy::museum`), and where each label comes from for its wing's globe in Terra.
pub fn museum() -> Vec<toy_kit::info::Exhibit> {
    use toy_kit::info::Exhibit;
    vec![
        Exhibit::look(
            "Hedgehog in the Fog",
            "Yuri Norstein, Soyuzmultfilm, Moscow, 1975",
            "Cutouts on sheets of glass under the camera. The fog is tracing paper, lifted toward the lens until the hedgehog fades.",
        ).at(37.62, 55.75)
        .see("Watch it on Soyuzmultfilm's own channel", "https://www.youtube.com/watch?v=HPTkvoQZYlg"),
        Exhibit::sound(
            "The ANS synthesizer",
            "Evgeny Murzin, Moscow, 1937 to 1957",
            "Sine waves printed on glass discs, played through a score scratched in black mastic. 720 pitches, 72 to the octave.",
        ).at(37.62, 55.75)
        .see("Read about it on Wikipedia", "https://en.wikipedia.org/wiki/ANS_synthesizer"),
        Exhibit::real(
            "The reverse waterfall",
            "Naneghat and the Western Ghats, in the monsoon",
            "Wind of about 75 km/h, blowing up the cliff, throws the falling water back up as spray.",
        ).here()
        .see("Read about it on Wikipedia", "https://en.wikipedia.org/wiki/Reverse_waterfall"),
        Exhibit::place(
            "Naneghat, Maharashtra",
            "In the monsoon, best mid-July to late August",
            "Walk up the pass to the plateau by its ancient stone-laid trail, 120 km north of Pune and 165 km east of Mumbai.",
        )
        .see("Read about the pass on Wikipedia", "https://en.wikipedia.org/wiki/Naneghat"),
    ]
}
