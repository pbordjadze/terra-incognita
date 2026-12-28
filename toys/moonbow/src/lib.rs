//! Moonbow (a working title): the lunar rainbow at Victoria Falls (Mosi-oa-Tunya), seen from the Knife-Edge
//! on the Zambian side, looking west along the First Gorge on a night of the full moon at high water. The
//! moon, low behind the viewer, makes a bow in the spray round the point opposite it, 42° out (`optics.rs`);
//! moonlight is too faint for the eye's colour, so the bow looks white; a long exposure shows its colours.
//! A held finger is that exposure: the white bow fills in, band by band (`exposure.rs`). painting-company
//! row for batch seven.
//!
//! Drawn as a hand-coloured print from Élisabeth Thuillier's workshop (Paris, 1897–1912), which coloured
//! Méliès's films frame by frame with fine brushes and aniline dyes, each colourist laying one colour on
//! every frame (`print.rs`, `print.wgsl`): a grey photograph of a painted stage, transparent dyes over it
//! that wander off their outlines and boil from frame to frame, projected at fourteen frames a second. The
//! dyes are Paint by Moonlight's pots, and each band's flood is its fill.

pub mod exposure;
mod later;
pub mod optics;
pub mod print;
pub mod sound;

use exposure::Exposure;
use later::Later;
use print::{Print, PrintU, HZ};
use sound::Sound;
use toy_kit::switches::Switch;
use toy_kit::{info, Ctx, Phase, PointerEvent, Synth, Toy};

/// Where it is: the Knife-Edge, Victoria Falls, Zambia (lon, lat).
pub const PLACE: (f64, f64) = (25.8577, -17.9255);

/// The moon's height above the horizon (degrees): on these nights the bow is seen from moonrise, the moon
/// low in the east behind the viewer; the switch lets it climb past the bow's 42°.
const MOON_LOW: f32 = 22.0;
const MOON_HIGH: f32 = 56.0;
/// Seconds (a time constant) for a switch's change to show.
const EASE: f32 = 0.9;
/// Where the Cataract's lip runs away to, off the frame's left: the falls seen across the chasm, obliquely.
const VANISH: f32 = -0.6;

/// The rules a reader can turn off, in `on` order.
const RULES: [&str; 4] = [
    "Too dim for colour",
    "The moon low",
    "A second bounce",
    "The river in flood",
];

pub struct Moonbow {
    print: Later<Print>,
    exposure: Exposure,
    sound: Sound,
    bands: [optics::Band; 12],
    middles: [f32; 2],
    on: [bool; 4],
    /// the moon's height (degrees), the second bow (0..1), the spray (0..1), eased toward the switches
    moon: f32,
    second: f32,
    flow: f32,
    finger: Option<u64>,
    size_pt: [f64; 2],
    t: f64,
}

impl Moonbow {
    /// The frame's height over its width.
    fn aspect(&self) -> f32 {
        ((self.size_pt[1] / self.size_pt[0].max(1.0)) as f32).clamp(0.25, 4.0)
    }
    fn horizon(&self) -> f32 {
        0.55 * self.aspect()
    }
    /// Stage units a degree: the first bow about 0.43 of the frame's width (wider than any lens; SOURCES.md).
    fn per_degree(&self) -> f32 {
        0.43f32.min(0.3 * self.aspect()) / self.middles[0]
    }
    /// The bow's centre, the antilunar point, in stage units: below the horizon by the moon's height.
    fn centre(&self) -> [f32; 2] {
        [0.52, self.horizon() + self.moon * self.per_degree()]
    }
    /// A point (in points) in stage units.
    fn stage(&self, p: [f64; 2]) -> [f32; 2] {
        let w = self.size_pt[0].max(1.0);
        [(p[0] / w) as f32, (p[1] / w) as f32]
    }
    /// A stage point in points.
    fn points(&self, p: [f32; 2]) -> [f64; 2] {
        let w = self.size_pt[0];
        [p[0] as f64 * w, p[1] as f64 * w]
    }
    /// The top of the first bow, in points.
    fn bow_top(&self) -> [f64; 2] {
        let c = self.centre();
        self.points([c[0], c[1] - self.middles[0] * self.per_degree()])
    }

    fn uniform(&self, size: [u32; 2], drawing: i64, still: bool) -> PrintU {
        let mut bands = [[0.0; 4]; 12];
        for (i, b) in self.bands.iter().enumerate() {
            bands[i] = [
                b.inner,
                b.outer,
                self.exposure.fill[i],
                self.exposure.sparkle[i],
            ];
        }
        let c = self.centre();
        PrintU {
            a: [
                size[0] as f32,
                size[1] as f32,
                if still {
                    0.0
                } else {
                    (drawing % 100_000) as f32
                },
                (drawing as f64 / HZ % 10_000.0) as f32,
            ],
            stage: [self.aspect(), self.horizon(), VANISH, self.exposure.origin],
            bow: [c[0], c[1], self.per_degree(), self.flow],
            look: [
                self.second,
                self.middles[0],
                self.middles[1],
                if still { 1.0 } else { 0.0 },
            ],
            bands,
        }
    }
}

fn ease(x: &mut f32, to: f32, dt: f32) {
    *x += (to - *x) * (1.0 - (-dt / EASE).exp());
}

impl Toy for Moonbow {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let first = optics::bands(1);
        let second = optics::bands(2);
        let mut bands = [first[0]; 12];
        bands[..6].copy_from_slice(&first);
        bands[6..].copy_from_slice(&second);
        let sound = Sound::default();
        sound.flow(1.0);
        Ok(Moonbow {
            print: {
                let (gpu, screen) = (ctx.gpu.clone(), [ctx.width, ctx.height]);
                Later::new(move || Print::new(&gpu, screen))
            },
            exposure: Exposure::default(),
            sound,
            bands,
            middles: optics::middles(),
            on: [true; 4],
            moon: MOON_LOW,
            second: 1.0,
            flow: 1.0,
            finger: None,
            size_pt: ctx.points(),
            t: 0.0,
        })
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size_pt = ctx.points();
        if self.print.ready() {
            self.print.get().resize(&ctx.gpu, [ctx.width, ctx.height]);
        }
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        match e.phase {
            Phase::Down if self.finger.is_none() => {
                self.finger = Some(e.id);
                let p = self.stage([e.x, e.y]);
                let c = self.centre();
                self.exposure.open((p[1] - c[1]).atan2(p[0] - c[0]));
                self.sound.pedal(true);
                ctx.haptic();
            }
            Phase::Up | Phase::Cancel if self.finger == Some(e.id) => {
                self.finger = None;
                if self.on[0] {
                    self.exposure.close();
                    self.sound.pedal(false);
                }
            }
            _ => {}
        }
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        let dt = (dt as f32).clamp(0.0, 0.1);
        self.t = t;
        ease(
            &mut self.moon,
            if self.on[1] { MOON_LOW } else { MOON_HIGH },
            dt,
        );
        ease(&mut self.second, if self.on[2] { 1.0 } else { 0.0 }, dt);
        ease(&mut self.flow, if self.on[3] { 1.0 } else { 0.08 }, dt);
        self.sound.flow(self.flow);
        let seen = !self.on[0];
        if seen {
            self.sound.pedal(true);
        }
        for s in self.exposure.step(dt, seen, self.on[2]) {
            // the second bow is fainter, and so is its note
            let amp = if s.band < 6 { 1.0 } else { 0.6 };
            self.sound.note(s.degree, s.at.cos() * 0.7, amp);
            ctx.haptic();
        }
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        let drawing = (self.t * HZ).floor() as i64;
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        let screen = [ctx.width, ctx.height];
        self.print.get().fit(&ctx.gpu, screen);
        if self.print.get().drawn != Some(drawing) {
            let size = self.print.get().size();
            let u = self.uniform(size, drawing, ctx.reduce_motion);
            self.print.get().make(&ctx.gpu, &mut enc, &u, drawing);
        }
        self.print.get().project(
            &ctx.gpu,
            &mut enc,
            target,
            [ctx.width, ctx.height],
            ctx.reduce_motion,
        );
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.print.ready()
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn save(&self) -> Option<String> {
        Some(format!("{}", self.exposure.tune))
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        if let Ok(n) = saved.trim().parse::<usize>() {
            self.exposure.tune = n % exposure::TUNE.len();
        }
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let s = self.size_pt;
        vec![
            ("bow".into(), self.bow_top()),
            ("gorge".into(), [s[0] * 0.5, s[1] * 0.62]),
            ("sky".into(), [s[0] * 0.3, s[1] * 0.12]),
        ]
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        Some(info::Demo::new(
            "A rainbow by moonlight. Hold to see its colours.",
            vec![info::Stroke::hold(0.4, 3.2, self.bow_top())],
        ))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "the hand-coloured Voyage dans la Lune",
            maker: "Élisabeth Thuillier's workshop",
            place: "Paris",
            year: 1902,
        })
    }

    fn museum(&self) -> Vec<toy_kit::info::Exhibit> {
        crate::museum()
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "On nights round the full moon, Victoria Falls' spray makes a rainbow by moonlight, 42° round the point opposite the moon.",
            "Why does it look white? Moonlight is too faint for the eye to see colour; a long exposure shows the colours. The rules are above.",
            "Hold a finger to open the shutter.",
        ]))
    }

    fn switches(&self) -> Vec<Switch> {
        Switch::all(&RULES, &self.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(r) = self.on.get_mut(i) {
            *r = on;
        }
        if i == 0 && on && self.finger.is_none() {
            self.exposure.close();
            self.sound.pedal(false);
        }
    }
}

toy_kit::ios_shell!(Moonbow);

/// The museum card (`Toy::museum`), and where each label comes from for its wing's globe in Terra.
pub fn museum() -> Vec<toy_kit::info::Exhibit> {
    use toy_kit::info::Exhibit;
    vec![
        Exhibit::look(
            "Le Voyage dans la Lune, hand-coloured",
            "Élisabeth Thuillier's workshop, Paris, 1902",
            "Every frame of the print painted by hand in aniline dyes, each colourist laying one colour.",
        ).at(2.35, 48.86)
        .see("Read about the workshop at ACMI", "https://www.acmi.net.au/stories-and-ideas/mother-and-daughter-duo-who-coloured-first-films/"),
        Exhibit::sound(
            "A theatre's rain box",
            "About 1900, Victoria and Albert Museum, London",
            "Dried peas in a canvas-covered box, rocked to sound like rain; a piano played under the screen.",
        ).at(-0.13, 51.51)
        .see("See it at the V&A", "https://collections.vam.ac.uk/item/O74191/sound-machine"),
        Exhibit::real(
            "The moonbow",
            "A rainbow made by moonlight",
            "Too faint for the eye's colour, so it looks white; a long exposure shows its colours.",
        ).here()
        .see("Read about moonbows", "https://en.wikipedia.org/wiki/Moonbow"),
        Exhibit::place(
            "Victoria Falls, Zambia",
            "The nights round the full moon, about June to August",
            "From the Zambian side, soon after moonrise, with the moon behind you and the spray ahead.",
        )
        .see("Plan a visit with Zambia Tourism", "https://www.zambiatourism.com/destinations/waterfalls/victoria-falls/"),
    ]
}
