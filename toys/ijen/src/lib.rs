//! Ijen (a working title): the crater floor of Kawah Ijen, East Java, at night. Hot gas leaves the vents
//! and its sulfur burns blue in the air; molten sulfur runs down the rock toward the acid lake, dark red,
//! burning blue as it runs while hot enough, and sets lemon yellow as it cools (`crater.rs`). A tap on the
//! rock opens a vent; a tap on set sulfur breaks it, as the miners do; a sideways drag is wind.
//!
//! Painted straight onto film as Stan Brakhage painted *The Dante Quartet* (1987) and his later films
//! (`strip.rs`): ink dried in blooms on a chemically treated strip, wiped and dyed by finger, alcohol drops,
//! scratches; each painted image held two or three frames and projected at 24 a second.

pub mod crater;
pub mod sound;
pub mod strip;

use crater::{Crater, NX, NY};
use sound::Sound;
use strip::Strip;
use toy_kit::switches::Switch;
use toy_kit::{info, Ctx, Phase, PointerEvent, Synth, Toy};

/// Kawah Ijen's crater lake (lon, lat).
pub const PLACE: (f64, f64) = (114.242, -8.058);

/// A touch that moves less than this (points) is a tap; more, a drag of the wind.
const STILL_PT: f64 = 12.0;
/// The wind (cells/s) a point of sideways drag gives, and the most.
const WIND_PER_PT: f32 = 0.14;
const WIND_MAX: f32 = 26.0;
/// The opening, run before the first frame: twenty seconds of the crater's steps.
const OPENING_STEPS: u32 = 600;
/// Drawings with Reduce Motion (a second).
const STILL_HZ: f64 = 3.0;

struct Finger {
    id: u64,
    start: [f64; 2],
    at: [f64; 2],
    moved: bool,
}

pub struct Ijen {
    crater: Crater,
    strip: Strip,
    sound: Sound,
    fingers: Vec<Finger>,
    t: f64,
    drawn: Option<i64>,
    /// the crater as it stood at the last frame before each drawing, kept by the drawing's parity:
    /// each drawing is painted from it, so what is shown never depends on how often the host draws
    snap: [Crater; 2],
    snap_d: [Option<i64>; 2],
    /// the drawing whose ground is laid on the wet strip
    grounded: Option<i64>,
    /// the drawing on the front strip
    shown: Option<i64>,
    motion: bool,
    size: [f64; 2],
}

/// The drawing on screen at frame `f` (24 a second): each painted image printed for two frames, then
/// three, as Brakhage's later films held theirs.
fn drawing(f: i64) -> i64 {
    (f * 5).div_euclid(12)
}

impl Ijen {
    /// The drawing due at time `t`; with Reduce Motion, a few a second.
    fn drawing_at(&self, t: f64) -> i64 {
        if self.motion {
            drawing((t * 24.0).floor() as i64)
        } else {
            (t * STILL_HZ).floor() as i64
        }
    }
}

impl Ijen {
    fn uv(&self, p: [f64; 2]) -> (f32, f32) {
        (
            (p[0] / self.size[0].max(1.0)) as f32,
            (p[1] / self.size[1].max(1.0)) as f32,
        )
    }

    fn pt(&self, u: f32, v: f32) -> [f64; 2] {
        [u as f64 * self.size[0], v as f64 * self.size[1]]
    }

    fn tap(&mut self, ctx: &mut Ctx, p: [f64; 2]) {
        let (u, v) = self.uv(p);
        self.crater.tap(u, v);
        self.sound.0.at.set((u * 2.0 - 1.0).clamp(-1.0, 1.0));
        self.listen();
        ctx.haptic();
    }

    /// Hands the sound what the crater did.
    fn listen(&mut self) {
        let c = &mut self.crater;
        let e = &self.sound.0;
        let h = std::mem::take(&mut c.heard);
        if h.opened > 0 {
            e.opened.add(h.opened as f32);
        }
        if h.flared > 0 {
            e.flared.add(h.flared as f32);
        }
        if h.broke > 0 {
            e.broke.add(h.broke as f32);
        }
        if h.quenched > 0.0 {
            e.quench.add(h.quenched * 0.6);
        }
        e.burn
            .set((c.burning / 40.0 + c.licks.len() as f32 / 900.0).min(1.0));
        let jets: f32 = c.vents.iter().map(|v| v.strength()).sum();
        e.jets.set((jets / 6.0).min(1.5));
        let side: f32 = c
            .vents
            .iter()
            .map(|v| (v.x / NX as f32 * 2.0 - 1.0) * v.strength())
            .sum::<f32>()
            / jets.max(1e-3);
        e.side.set(side);
        e.wind.set((c.wind.abs() / WIND_MAX).min(1.0));
        e.crackle.set((c.young / 30.0 + h.set * 2.0).min(1.0));
        e.setting.set((h.set * 3.0).min(1.0));
        e.gust
            .set(((c.wind_aim - c.wind).abs() / WIND_MAX * 2.5).min(1.0));
    }
}

impl Toy for Ijen {
    // the opening's twenty seconds of fire, run a slice at a time so the toy opens with it already running
    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        let spun = self.crater.spin_some(OPENING_STEPS, 1);
        self.strip.ready() & spun
    }

    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let crater = Crater::new();
        Ok(Ijen {
            snap: [crater.clone(), crater.clone()],
            crater,
            strip: Strip::new(ctx),
            sound: Sound::default(),
            fingers: Vec::new(),
            t: 0.0,
            drawn: None,
            snap_d: [None; 2],
            grounded: None,
            shown: None,
            motion: !ctx.reduce_motion,
            size: [
                ctx.width as f64 / ctx.ppp.max(0.1),
                ctx.height as f64 / ctx.ppp.max(0.1),
            ],
        })
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size = [
            ctx.width as f64 / ctx.ppp.max(0.1),
            ctx.height as f64 / ctx.ppp.max(0.1),
        ];
        self.strip.resize(ctx);
        self.fingers.clear();
        self.drawn = None;
        self.grounded = None;
        self.shown = None;
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.motion = !ctx.reduce_motion;
        self.strip.calm = ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        let p = [e.x, e.y];
        if !p[0].is_finite() || !p[1].is_finite() {
            return;
        }
        match e.phase {
            Phase::Down => {
                self.fingers.retain(|f| f.id != e.id);
                if self.fingers.len() < 5 {
                    self.fingers.push(Finger {
                        id: e.id,
                        start: p,
                        at: p,
                        moved: false,
                    });
                }
            }
            Phase::Move => {
                if let Some(f) = self.fingers.iter_mut().find(|f| f.id == e.id) {
                    let dx = p[0] - f.at[0];
                    f.at = p;
                    if (p[0] - f.start[0]).hypot(p[1] - f.start[1]) > STILL_PT {
                        f.moved = true;
                    }
                    if f.moved {
                        let w = self.crater.wind_aim + dx as f32 * WIND_PER_PT;
                        self.crater.wind_aim = w.clamp(-WIND_MAX, WIND_MAX);
                    }
                }
            }
            Phase::Up => {
                if let Some(k) = self.fingers.iter().position(|f| f.id == e.id) {
                    let f = self.fingers.remove(k);
                    if !f.moved {
                        self.tap(ctx, f.start);
                    }
                }
            }
            _ => self.fingers.retain(|f| f.id != e.id),
        }
    }

    fn update(&mut self, _ctx: &mut Ctx, t: f64, dt: f64) {
        let dt = if dt.is_finite() { dt as f32 } else { 0.0 };
        self.t = if t.is_finite() { t } else { self.t };
        self.crater.advance(dt);
        self.listen();
        let d = self.drawing_at(self.t);
        self.drawn = Some(d);
        // the last frame before a new drawing: keep the crater as it is for painting it
        let next = self.drawing_at(self.t + dt.max(0.0) as f64);
        if next != d {
            let k = next.rem_euclid(2) as usize;
            self.snap[k].clone_from(&self.crater);
            self.snap_d[k] = Some(next);
        }
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        let d = self.drawn.unwrap_or(0);
        let k = d.rem_euclid(2) as usize;
        let c = if self.snap_d[k] == Some(d) {
            &self.snap[k]
        } else {
            &self.crater
        };
        if self.shown != Some(d) {
            // painted whole, or finished when its ground was laid the frame before
            if self.grounded != Some(d) {
                self.strip.ground(ctx, &mut enc, c, d, c.wind);
            }
            self.strip.finish(ctx, &mut enc, c, d);
            self.shown = Some(d);
            self.grounded = None;
        } else if let Some(n) =
            self.snap_d[1 - k].filter(|&n| n == d + 1 && self.grounded != Some(n))
        {
            // the next drawing's crater is kept: lay its ground now, half the work a frame early
            let next = &self.snap[1 - k];
            self.strip.ground(ctx, &mut enc, next, n, next.wind);
            self.grounded = Some(n);
        }
        let f = (self.t * 24.0).floor() as i64;
        self.strip.project(ctx, &mut enc, target, f, d, self.motion);
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn save(&self) -> Option<String> {
        Some(format!("{:.2}", self.crater.wind_aim))
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        if let Ok(w) = saved.trim().parse::<f32>() {
            if w.is_finite() {
                self.crater.wind_aim = w.clamp(-WIND_MAX, WIND_MAX);
            }
        }
        self.crater.sane();
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let c = &self.crater;
        let vent = c
            .vents
            .first()
            .map(|v| self.pt(v.x / NX as f32, v.y / NY as f32))
            .unwrap_or(self.pt(0.3, 0.5));
        let crust = c
            .most_crust()
            .map(|(u, v)| self.pt(u, v))
            .unwrap_or(self.pt(0.5, 0.74));
        vec![
            ("vent".into(), vent),
            ("rock".into(), self.pt(0.14, 0.42)),
            ("rock2".into(), self.pt(0.86, 0.40)),
            ("crust".into(), crust),
            ("sky".into(), self.pt(0.5, 0.08)),
            ("lake".into(), self.pt(0.5, 0.9)),
            ("left".into(), self.pt(0.15, 0.3)),
            ("right".into(), self.pt(0.85, 0.3)),
        ]
    }

    // (asked for every frame: the places are the anchors' rock, left and right, without the crater's scan)
    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        Some(info::Demo::new(
            "Ijen's blue fire. Tap the rock. Drag for wind.",
            vec![
                info::Stroke::tap(0.4, self.pt(0.14, 0.42)),
                info::Stroke::drag(2.2, 1.2, self.pt(0.15, 0.3), self.pt(0.85, 0.3)),
            ],
        ))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "The Dante Quartet",
            maker: "Stan Brakhage",
            place: "Boulder, Colorado",
            year: 1987,
        })
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "Why is this fire blue? Sulfur, burning where the vents' hot gas meets the air.",
            "Molten sulfur runs dark red, burns above 260 °C and sets yellow at 115 °C. The rules are above.",
            "Tap the rock to open a vent, or yellow sulfur to break it. Drag for wind.",
        ]))
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        crate::museum()
    }

    fn switches(&self) -> Vec<Switch> {
        Switch::all(&crater::RULES, &self.crater.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(r) = self.crater.on.get_mut(i) {
            *r = on;
        }
    }
}

toy_kit::ios_shell!(Ijen);

/// The museum card (`Toy::museum`), and where each label comes from for its wing's globe in Terra.
pub fn museum() -> Vec<toy_kit::info::Exhibit> {
    use toy_kit::info::Exhibit;
    vec![
        Exhibit::look(
            "The Dante Quartet",
            "Stan Brakhage, Boulder, 1987",
            "Painted straight onto IMAX, 70 mm and 35 mm film, by hand, over six years. The paint is up to half an inch thick.",
        ).at(-105.27, 40.01)
        .see(
            "Read about it at the Centre Pompidou",
            "https://centrepompidou.fr/en/ressources/oeuvre/cnyyjyz",
        ),
        Exhibit::sound(
            "A silent print in the projector",
            "Stan Brakhage, from the 1960s on",
            "His painted films are silent. What you hear is the projector's 24 frames a second, and paint read as sound.",
        ).at(-105.27, 40.01)
        .see(
            "Read Brakhage on painting film, at the BFI",
            "https://www.bfi.org.uk/sight-and-sound/interviews/all-that-light-stan-brakhage-film",
        ),
        Exhibit::real(
            "The blue fire of Kawah Ijen",
            "Ijen, East Java, Indonesia",
            "Gas leaves the cracks at up to 600 °C. Its sulfur burns blue, and runs down the rock still burning.",
        ).here()
        .see(
            "Read it at Smithsonian",
            "https://www.smithsonianmag.com/science-nature/why-does-indonesian-volcano-burn-bright-blue-180949576/",
        ),
        Exhibit::place(
            "Kawah Ijen, East Java",
            "Before dawn, from the crater's rim",
            "Climb to the rim before dawn: the fire shows only in the dark. Below is a turquoise acid lake a kilometre across.",
        )
        .see(
            "Read about Kawah Ijen at geology.com",
            "https://geology.com/volcanoes/kawah-ijen/",
        ),
    ]
}
