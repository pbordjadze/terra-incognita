//! Sky Lanterns (a working title): Shifen, Pingxi, in Taiwan, on the night of the Lantern Festival, the first
//! full moon of the lunar year. The crowd along the old street's railway lights paper lanterns and holds them
//! by their bamboo rings until they pull; let go, they rise on their own hot air, the wind above the valley's
//! ridges takes them away, and their fuel burns down. A held finger lights one and holds it while it fills
//! (`sky.rs`: the real hot-air arithmetic decides): let go too soon and it sags back into the hands.
//!
//! Shown as an Edo *utsushi-e* magic-lantern show (`troupe.rs`, `show.rs`): every lantern is a figure on a
//! painted glass slide, thrown onto the back of a washi screen by a projectionist walking a wooden furo
//! about behind it, with the valley and the moon thrown by two more furo on stands.

pub mod glass;
pub mod rise;
pub mod rng;
pub mod show;
pub mod sky;
pub mod slides;
pub mod sound;
pub mod troupe;
pub mod unpack;
pub mod valley;

use rise::Rise;
use show::{Building, FuroU, Plates, Show, Uniform};
use sky::RULES;
use slides::{CELL, FAR, MOON_PX, PANES, SLIDES, VALLEY, WASHI};
use sound::Sound;
use toy_kit::gpu::Texture;
use toy_kit::switches::Switch;
use toy_kit::{info, Ctx, Phase, PointerEvent, Synth, Toy};
use troupe::Troupe;
use unpack::Unpack;

/// Where it is: the old street at Shifen, Pingxi District, New Taipei (lon, lat).
pub const PLACE: (f64, f64) = (121.7752, 25.0420);

/// The oil lamp's light (rapeseed oil on a bundled wick): a warm, low flame.
const LAMP: [f32; 3] = [1.0, 0.64, 0.33];
/// The far lanterns' slide takes this long to pull through (toy s).
const FAR_CYCLE: f32 = 80.0;
/// Toy seconds the show has been running when it opens (lanterns already up).
const RUN_AHEAD: f32 = 34.0;

/// The plates as they come out of their box, a slice at a time (`warm`): each decoded a band of rows a
/// slice, then sent to the GPU in a slice of its own.
#[derive(Default)]
struct Box_ {
    /// the plate being unpacked now
    open: Option<Unpack>,
    /// unpacked, going up to the GPU
    rising: Option<Rise>,
    /// up on the GPU: the lanterns', the scenery's, the washi's
    up: Vec<Texture>,
    /// the plates' files, read in `Toy::new` (so a toy whose data hasn't come yet, on the web, isn't opened:
    /// toy_kit::Arriving), each taken as its plate is opened
    files: Vec<Vec<u8>>,
}

/// The plates in the order they come out: name, channels, sRGB.
const PLATES: [(&str, u32, bool); 3] = [
    ("lanterns.png", 4, true),
    ("scenery.png", 4, true),
    ("washi.png", 1, false),
];

impl Box_ {
    /// One slice of unpacking; true once every plate is up.
    fn next(&mut self, ctx: &Ctx) -> anyhow::Result<bool> {
        let Some(&(name, ch, srgb)) = PLATES.get(self.up.len()) else {
            return Ok(true);
        };
        if let Some(r) = &mut self.rising {
            if let Some(t) = r.step(&ctx.gpu) {
                self.up.push(t);
                self.rising = None;
            }
            return Ok(false);
        }
        if self.open.is_none() {
            let bytes = match self.files.get_mut(self.up.len()) {
                Some(f) => std::mem::take(f),
                None => ctx.assets.read(name)?,
            };
            self.open = Some(Unpack::open(bytes, ch)?);
        }
        if let Some(p) = self.open.as_mut().map(Unpack::step).transpose()?.flatten() {
            anyhow::ensure!(
                name != "washi.png" || p.width as usize == WASHI,
                "the washi isn't {WASHI} wide"
            );
            self.rising = Some(Rise::new(&ctx.gpu, name, p, srgb));
            self.open = None;
        }
        Ok(false)
    }

    fn plates(self) -> Option<Plates> {
        let mut up = self.up.into_iter();
        Some(Plates {
            lanterns: up.next()?,
            scenery: up.next()?,
            washi: up.next()?,
        })
    }
}

pub struct Lanterns {
    troupe: Troupe,
    show: Option<Show>,
    /// the show being set up, a pass a slice
    building: Option<Building>,
    plates: Option<Plates>,
    unpacked: Box_,
    /// a plate wouldn't read or decode: said once, and warming stops (the show draws nothing)
    failed: bool,
    sound: Sound,
    t: f64,
    size_pt: [f32; 2],
}

impl Lanterns {
    /// The furo as the shader takes them: the valley's, the moon's, then the five in hands.
    fn uniform(&self, ctx: &Ctx) -> (Uniform, u32) {
        let out = [ctx.width as f32, ctx.height as f32];
        let ls = show::light_size([ctx.width, ctx.height]);
        let lpx = ls[0] as f32 / self.size_pt[0];
        let (w, h) = (ls[0] as f32, ls[1] as f32);
        let t = self.t as f32;
        let mut u = Uniform {
            screen: [w, h, t, lpx],
            out: [out[0], out[1], 210.0 * ctx.ppp as f32, 1.7],
            ..Default::default()
        };
        let breath = |k: f32| 1.0 + 0.035 * ((t * 2.7 + k).sin() * (t * 1.3 + 2.0 * k).sin());
        let (sw, sh) = ((VALLEY[0] + MOON_PX) as f32, VALLEY[1] as f32);
        // the valley: as wide as the screen, standing on its foot
        let vh = w * VALLEY[1] as f32 / VALLEY[0] as f32;
        u.furo[0] = FuroU {
            rect: [w * 0.5, h - vh * 0.5, w * 0.5, vh * 0.5],
            uv: [0.0, 0.0, VALLEY[0] as f32 / sw, 1.0],
            s: [0.0, 0.0, 0.42 * breath(0.0), 0.6],
            x: [1.0, 1.0, 0.002, 0.0],
            lamp: [LAMP[0], LAMP[1], LAMP[2], 0.0],
        };
        let mr = w * 0.13;
        u.furo[1] = FuroU {
            rect: [w * 0.27, h * 0.12, mr, mr],
            uv: [
                VALLEY[0] as f32 / sw,
                0.0,
                MOON_PX as f32 / sw,
                MOON_PX as f32 / sh,
            ],
            s: [
                0.0,
                0.0,
                0.85 * breath(1.0) * (1.0 - self.troupe.moon_lid),
                0.9,
            ],
            x: [1.0, 1.0, 0.004, 0.0],
            lamp: [LAMP[0], LAMP[1], LAMP[2], 0.0],
        };
        u.furo[2] = self.far(w, h, sw, sh);
        let aspect = CELL[0] as f32 / CELL[1] as f32;
        let mut n = 3;
        for (i, f) in self.troupe.furo.iter().enumerate() {
            if f.lantern.is_none() || f.lid >= 0.999 {
                continue;
            }
            let half = f.size * 0.5 * lpx;
            u.furo[n] = FuroU {
                rect: [f.at[0] * lpx, f.at[1] * lpx, half * aspect, half],
                uv: [
                    0.0,
                    f.row as f32 / SLIDES as f32,
                    1.0 / PANES as f32,
                    1.0 / SLIDES as f32,
                ],
                s: [
                    f.slide,
                    f.lid,
                    f.flicker * breath(i as f32 + 2.0),
                    f.defocus,
                ],
                x: [0.0, PANES as f32, 0.014, 0.0],
                lamp: [LAMP[0], LAMP[1], LAMP[2], 0.0],
            };
            n += 1;
        }
        (u, n as u32)
    }
}

impl Lanterns {
    /// The far lanterns' long slide, pulled slowly up through a furo on a stand that its projectionist edges
    /// along with the wind; at the strip's end the cloth comes down while it is pushed back, and up again.
    fn far(&self, w: f32, h: f32, sw: f32, sh: f32) -> FuroU {
        let t = self.t as f32 + RUN_AHEAD;
        let cycle = (t / FAR_CYCLE).fract();
        let (gw, gh) = (w * 0.62, h * 0.30);
        let window = FAR[0] as f32 * gh / gw;
        let panes = FAR[1] as f32 / window;
        let lid = 1.0
            - (cycle * FAR_CYCLE / 4.0)
                .min((1.0 - cycle) * FAR_CYCLE / 4.0)
                .clamp(0.0, 1.0);
        let walk = if self.troupe.on[sky::WIND] {
            cycle * 0.16
        } else {
            0.0
        };
        FuroU {
            rect: [w * (0.48 + walk), h * 0.34, gw, gh],
            uv: [
                VALLEY[0] as f32 / sw,
                MOON_PX as f32 / sh,
                FAR[0] as f32 / sw,
                window / sh,
            ],
            s: [cycle * (panes - 1.0), lid, 0.6, 0.7],
            x: [1.0, panes, 0.004, 1.0],
            lamp: [LAMP[0], LAMP[1], LAMP[2], 0.0],
        }
    }
}

impl Toy for Lanterns {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let p = ctx.points();
        let size_pt = [p[0] as f32, p[1] as f32];
        let mut troupe = Troupe::new(size_pt, 0x5EED_2026);
        // the show has been going a while: lanterns are up, others filling in the crowd's hands
        let dt = 1.0 / 30.0;
        for _ in 0..(RUN_AHEAD / dt) as usize {
            troupe.step(dt);
        }
        troupe.cues.clear();
        Ok(Lanterns {
            troupe,
            show: None,
            building: None,
            plates: None,
            unpacked: Box_ {
                files: PLATES
                    .iter()
                    .map(|p| ctx.assets.read(p.0))
                    .collect::<anyhow::Result<_>>()?,
                ..Box_::default()
            },
            failed: false,
            sound: Sound::default(),
            t: 0.0,
            size_pt,
        })
    }

    fn warm(&mut self, ctx: &mut Ctx) -> bool {
        if self.plates.is_some() || self.failed {
            return true;
        }
        match self.unpacked.next(ctx) {
            Ok(false) => false,
            Ok(true) if self.show.is_none() => {
                let b = self.building.get_or_insert_with(|| Building::new(&ctx.gpu));
                self.show = b.step(&ctx.gpu);
                if self.show.is_some() {
                    self.building = None;
                }
                false
            }
            Ok(true) => {
                self.plates = std::mem::take(&mut self.unpacked).plates();
                true
            }
            Err(e) => {
                eprintln!("lanterns: a plate won't load: {e}");
                self.failed = true;
                self.unpacked = Box_::default();
                true
            }
        }
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        let p = ctx.points();
        self.size_pt = [p[0] as f32, p[1] as f32];
        self.troupe.size_pt = self.size_pt;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        let p = [e.x as f32, e.y as f32];
        match e.phase {
            Phase::Down => {
                self.troupe.down(e.id, p);
                ctx.haptic();
            }
            Phase::Move => self.troupe.moved(e.id, p),
            _ => self.troupe.up(e.id),
        }
    }

    fn update(&mut self, _ctx: &mut Ctx, t: f64, dt: f64) {
        self.t = t;
        self.troupe.step((dt as f32).clamp(0.0, 0.1));
        let cues = std::mem::take(&mut self.troupe.cues);
        self.sound.cues(&cues);
        self.sound.state(
            self.troupe.held(),
            self.troupe.highest(),
            self.troupe.gust(),
            self.troupe.on[sky::WIND],
        );
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        let (u, n) = self.uniform(ctx);
        if let (Some(show), Some(plates)) = (&mut self.show, &self.plates) {
            show.draw(&ctx.gpu, plates, target, [ctx.width, ctx.height], &u, n);
        }
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let s = self.size_pt;
        let y = self.troupe.crowd_y() as f64 - 40.0;
        vec![
            ("crowd".into(), [s[0] as f64 * 0.5, y]),
            ("left".into(), [s[0] as f64 * 0.25, y]),
            ("right".into(), [s[0] as f64 * 0.72, y]),
        ]
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let s = self.size_pt;
        Some(info::Demo::new(
            "Pingxi's sky lanterns. Hold one until it pulls.",
            vec![info::Stroke::hold(
                0.4,
                5.5,
                [s[0] as f64 * 0.5, self.troupe.crowd_y() as f64 - 40.0],
            )],
        ))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "utsushi-e",
            maker: "Toraku (Kameya Kumakichi)",
            place: "Edo",
            year: 1803,
        })
    }

    fn museum(&self) -> Vec<toy_kit::info::Exhibit> {
        crate::museum()
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "A sky lantern rises once its flame heats the air inside enough to outweigh paper, bamboo and fuel.",
            "Above the ridges the wind takes it. When the fuel runs out, it cools and comes down.",
            "Hold to light one; let go when it pulls. The rules are above.",
        ]))
    }

    fn switches(&self) -> Vec<Switch> {
        Switch::all(&RULES, &self.troupe.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(r) = self.troupe.on.get_mut(i) {
            *r = on;
        }
    }
}

toy_kit::ios_shell!(Lanterns);

/// The museum card (`Toy::museum`), and where each label comes from for its wing's globe in Terra.
pub fn museum() -> Vec<toy_kit::info::Exhibit> {
    use toy_kit::info::Exhibit;
    vec![
        Exhibit::look(
            "Utsushi-e",
            "Edo, from the early 1800s",
            "Painted glass slides thrown from hand-held wooden furo onto a washi screen.",
        ).at(139.69, 35.69)
        .see("See the National Theatre's furo and slides", "https://artexhibition.jp/topics/features/20250226-AEJ2587923/"),
        Exhibit::sound(
            "The shamisen",
            "Edo theatre and storytelling",
            "Three silk strings, struck with a plectrum over a skin: the voice of kabuki.",
        ).at(139.69, 35.69)
        .see("Read about the shamisen", "https://en.wikipedia.org/wiki/Shamisen"),
        Exhibit::real(
            "How a sky lantern rises",
            "A small hot-air balloon of paper",
            "It rises once its flame makes the air inside light enough to outweigh paper, bamboo and fuel.",
        ).here()
        .see("Read about sky lanterns", "https://en.wikipedia.org/wiki/Sky_lantern"),
        Exhibit::place(
            "Pingxi Sky Lantern Festival, Shifen, New Taipei",
            "The Lantern Festival night, the first full moon of the lunar year",
            "Lanterns go up all year on Shifen's old railway street. On the festival night, thousands at once.",
        )
        .see("See the festival", "https://newtaipei.travel/en/news/detail/3199"),
    ]
}
