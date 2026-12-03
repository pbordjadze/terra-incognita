//! Boobies (a working title): blue-footed boobies courting on North Seymour, Galápagos, as a Victorian
//! zoetrope shows them. The male parades on his blue feet, points his bill to the sky and whistles, brings
//! her a twig; she answers only while his feet are bright, and they are bright only while he eats well, so
//! when they dull she turns away and the pair go fishing (`dance.rs`).
//!
//! Done the long way: each behaviour is a strip of thirteen drawings, printed from a block in black line and
//! coloured by hand (`pose.rs`, `print.wgsl`, `press.rs`), inside a slotted tin drum that turns; the screen is
//! an eye at its slits, each ray passing through a slit only as one goes by, and seeing the far wall's strip
//! at that moment (`drum.wgsl`). A finger turns the drum (fast, slow, backward, or held still to stop it), and
//! a tap starts his next dance. Sound: the drum, and a music box whose pins are the drawings (`sound.rs`).

pub mod dance;
pub mod pose;
pub mod press;
pub mod sound;

use dance::{Courtship, Spin, RULES};
use press::{Press, Strip, PER_FRAME};
use sound::Sound;
use toy_kit::backdrop::{Backdrop, BackdropParams};
use toy_kit::switches::Switch;
use toy_kit::{info, Ctx, Phase, PointerEvent, Synth, Toy};

/// North Seymour, Galápagos (lon, lat).
pub const PLACE: (f64, f64) = (-90.287, -0.394);

/// The drum's camera, as drum.wgsl has it: its narrower side's half-view (tan), the near wall's distance (cm).
const FOV: f64 = 0.13;
const NEAR_CM: f64 = 12.0;
const RADIUS_CM: f64 = 14.75;
/// How much harder a finger turns the drum than the few centimetres of it under the glass would.
const FINGER_GAIN: f64 = 15.0;
/// A touch that moves less than this (points) and lifts within `TAP_S` is a tap.
const STILL_PT: f64 = 9.0;
const TAP_S: f64 = 0.35;

struct Finger {
    id: u64,
    start: [f64; 2],
    at: [f64; 2],
    t0: f64,
    last_t: f64,
    moved: bool,
}

pub struct Boobies {
    press: Press,
    drum: Backdrop,
    court: Courtship,
    spin: Spin,
    sound: Sound,
    finger: Option<Finger>,
    seeds: u32,
    t: f64,
    motion: bool,
    size: [u32; 2],
    ppp: f64,
    /// the strip laid flat on the screen instead of in the drum (`BOOBIES_STRIP=1`: tools/toys/boobies)
    flat: bool,
}

impl Boobies {
    /// Points on screen a centimetre of the drum's near wall moves.
    fn pt_per_cm(&self) -> f64 {
        let side = (self.size[0].min(self.size[1]) as f64 / self.ppp.max(0.1)).max(1.0);
        side * 0.5 / (FOV * NEAR_CM)
    }

    fn print_now(&mut self) {
        self.seeds = self.seeds.wrapping_add(1);
        let s = self.court.now;
        self.press.print(Strip {
            dance: s.dance,
            answered: s.answered,
            shows: s.shows,
            seed: (self.seeds % 97) as f32 * 0.37,
        });
        self.court.changed = false;
        self.sound.changed();
    }

    /// How long the eye keeps a glimpse: about half the time between slits, or (Reduce Motion) all of it, so
    /// nothing flickers.
    fn keep(&self) -> f32 {
        let between =
            (std::f64::consts::TAU / pose::FRAMES as f64) / self.spin.speed.abs().max(0.05);
        if self.motion {
            (0.85 * between).clamp(0.02, 0.6) as f32
        } else {
            (1.05 * between).min(0.6) as f32
        }
    }
}

/// Slits passing a second below which the dark between glimpses is drawn whole, and above which it is drawn
/// only faintly: the real zoetrope flickers at ten or more a second over the whole picture, a flash rate that
/// can set off a seizure (WCAG 2.3.1; toy-kit flashes.rs), so the screen keeps only a shimmer of it at speed.
const WHOLE_DARK_HZ: f64 = 2.2;
const FAINT_HZ: f64 = 2.8;
const FAINT: f32 = 0.1;

impl Boobies {
    /// How dark the tin between glimpses is drawn (1: as dark as it is).
    fn shutter(&self) -> f32 {
        let passes = self.spin.speed.abs() * pose::FRAMES as f64 / std::f64::consts::TAU;
        let x = ((passes - WHOLE_DARK_HZ) / (FAINT_HZ - WHOLE_DARK_HZ)).clamp(0.0, 1.0) as f32;
        let depth = 1.0 + (FAINT - 1.0) * x;
        if self.motion || passes < 0.05 {
            depth
        } else {
            0.0
        }
    }
}

impl Toy for Boobies {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let press = Press::new(&ctx.gpu);
        let drum = Backdrop::textured(
            &ctx.gpu,
            "boobies-drum",
            include_str!("drum.wgsl"),
            &press.view,
        );
        let mut b = Boobies {
            press,
            drum,
            court: Courtship::default(),
            spin: Spin::default(),
            sound: Sound::default(),
            finger: None,
            seeds: 0,
            t: 0.0,
            motion: !ctx.reduce_motion,
            size: [ctx.width, ctx.height],
            ppp: ctx.ppp,
            flat: std::env::var("BOOBIES_STRIP").is_ok(),
        };
        b.print_now();
        Ok(b)
    }

    // the press's and the drum's pipelines are made on threads of their own (the opening strip is printed
    // whole in the first draw)
    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.press.ready() & self.drum.ready()
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size = [ctx.width, ctx.height];
        self.ppp = ctx.ppp;
        self.finger = None;
        self.spin.release();
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.motion = !ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        let p = [e.x, e.y];
        match e.phase {
            Phase::Down => {
                if self.finger.is_some() {
                    return;
                }
                self.finger = Some(Finger {
                    id: e.id,
                    start: p,
                    at: p,
                    t0: e.t,
                    last_t: e.t,
                    moved: false,
                });
                self.spin.held = true;
                self.spin.still = 0.0;
                self.spin.finger_speed = self.spin.speed;
                self.sound.touched();
                ctx.haptic();
            }
            Phase::Move => {
                let k = self.pt_per_cm();
                let Some(f) = self.finger.as_mut().filter(|f| f.id == e.id) else {
                    return;
                };
                let dt = (e.t - f.last_t).max(1.0 / 240.0);
                let dx = p[0] - f.at[0];
                f.at = p;
                f.last_t = e.t;
                if (p[0] - f.start[0]).hypot(p[1] - f.start[1]) > STILL_PT {
                    f.moved = true;
                }
                if f.moved && dx.is_finite() {
                    // the finger turns the drum as a hand on its rim does: the screen shows a few centimetres
                    // of it, so a sweep across the glass is a good push
                    let v = dx / dt / k / RADIUS_CM * FINGER_GAIN;
                    self.spin.finger_speed += (v - self.spin.finger_speed) * 0.5;
                    if v.abs() > 1.0 {
                        self.spin.way = v.signum();
                    }
                    if dx.abs() > 0.5 {
                        self.spin.still = 0.0;
                    }
                }
            }
            _ => {
                let Some(f) = self.finger.take().filter(|f| f.id == e.id) else {
                    return;
                };
                if !f.moved && e.t - f.t0 < TAP_S {
                    self.court.next();
                    self.spin.held = false;
                } else {
                    self.spin.release();
                }
                self.spin.held = false;
            }
        }
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        let dt = dt.clamp(0.0, 0.1);
        self.t = t;
        if let Some(f) = &self.finger {
            if t - f.t0 > TAP_S || f.moved {
                self.spin.still += dt as f32;
            }
        }
        let turned = self.spin.step(dt);
        let frames = turned / (std::f64::consts::TAU / pose::FRAMES as f64);
        self.court.turned(frames, dt as f32);
        if self.court.changed {
            self.print_now();
        }
        // the press works in time, not in frames drawn (a check draws only some): the opening strip whole
        // (in the first draw, if the drum is not yet ready), then a few drawings a frame
        if self.press.next() != self.press.showing && self.press.ready() {
            let n = if self.press.showing.is_none() {
                pose::FRAMES
            } else {
                PER_FRAME
            };
            let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
            self.press.work(&ctx.gpu, &mut enc, n);
            ctx.gpu.queue.submit([enc.finish()]);
        }
        let s = self.press.showing.unwrap_or(Strip {
            dance: self.court.now.dance,
            answered: self.court.now.answered,
            shows: true,
            seed: 0.0,
        });
        self.sound
            .set(self.spin.angle, self.spin.speed, s.dance, s.answered);
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        if self.press.showing.is_none() {
            self.press.work(&ctx.gpu, &mut enc, pose::FRAMES);
        }
        let lamp = if self.motion {
            1.0 + 0.025 * ((self.t * 7.3).sin() * (self.t * 2.9).sin()) as f32
        } else {
            1.0
        };
        let params = BackdropParams {
            time: self.t as f32,
            scale: 1.0,
            center: [0.0, 0.0],
            p: [
                self.spin.angle.rem_euclid(std::f64::consts::TAU) as f32,
                self.spin.speed as f32,
                self.keep(),
                self.press.shown as f32,
                self.court.blue[0],
                self.court.blue[1],
                if self.flat { 1000.0 } else { self.shutter() },
                lamp,
            ],
        };
        self.drum
            .render(&ctx.gpu, &mut enc, target, self.size, &params);
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn save(&self) -> Option<String> {
        Some(format!(
            "{:.3} {:.3} {}",
            self.court.fed[0], self.court.fed[1], self.spin.way
        ))
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        let v: Vec<f32> = saved
            .split_whitespace()
            .filter_map(|s| s.parse::<f32>().ok())
            .filter(|x| x.is_finite())
            .collect();
        if v.len() == 3 {
            self.court.fed = [v[0].clamp(0.0, 1.0), v[1].clamp(0.0, 1.0)];
            self.spin.way = if v[2] < 0.0 { -1.0 } else { 1.0 };
        }
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let w = self.size[0] as f64 / self.ppp.max(0.1);
        let h = self.size[1] as f64 / self.ppp.max(0.1);
        vec![
            ("drum".into(), [w * 0.5, h * 0.5]),
            ("left".into(), [w * 0.2, h * 0.5]),
            ("right".into(), [w * 0.8, h * 0.5]),
            ("below".into(), [w * 0.5, h * 0.75]),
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
        Some(info::Demo::new(
            "Courting boobies in a zoetrope. Drag to spin it.",
            vec![
                info::Stroke::drag(0.4, 1.2, at("left"), at("right")),
                info::Stroke::tap(3.0, at("drum")),
            ],
        ))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "the zoetrope",
            maker: "the London Stereoscopic Company",
            place: "London",
            year: 1860,
        })
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "Blue-footed boobies on North Seymour, in the Galápagos. He high-steps, points his bill at the sky and whistles, brings her a twig.",
            "What is she looking at? His feet. Fish make them bright blue; two days without, and they dull.",
            "Drag to spin the drum, hold to slow it. Tap for his next dance.",
        ]))
    }

    fn switches(&self) -> Vec<Switch> {
        Switch::all(&RULES, &self.court.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        self.court.set_rule(i, on);
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        museum()
    }
}

fn museum() -> Vec<info::Exhibit> {
    use toy_kit::info::Exhibit;
    vec![
        Exhibit::look(
            "The zoetrope",
            "London Stereoscopic and Photographic Company, London, about 1860",
            "A tin drum with thirteen slits and a strip of drawings inside. Turn it and look through the slits.",
        )
        .see(
            "See one at the Whipple Museum",
            "https://collections.whipplemuseum.cam.ac.uk/objects/9646",
        ),
        Exhibit::sound(
            "The singing bird box and the music box",
            "Blaise Bontems, Paris; and the pinned cylinder's steel comb",
            "A bellows blows a whistle whose piston rides a cam; a turning cylinder's pins pluck tuned teeth.",
        )
        .see(
            "Read the Speelklok museum's notes",
            "https://www.museumspeelklok.nl/en/news/curators-blog-the-hummingbird-clock/",
        ),
        Exhibit::real(
            "Sula nebouxii, the blue-footed booby",
            "Animal Diversity Web, University of Michigan",
            "He high-steps on his blue feet, points his bill at the sky and whistles, and brings her nest material.",
        )
        .see(
            "Read the account",
            "https://animaldiversity.org/accounts/Sula_nebouxii/",
        ),
        Exhibit::place(
            "North Seymour, Galápagos, Ecuador",
            "A visitor site of the Galápagos National Park",
            "Uplifted lava, 28 m at its highest. A short loop of trail runs through the boobies.",
        )
        .see(
            "Read about North Seymour",
            "https://galapagos.org/about_galapagos/the-islands/north-seymour-island/",
        ),
    ]
}

toy_kit::ios_shell!(Boobies);
