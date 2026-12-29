//! Dragon Boats (a working title): the Miluo River in Hunan at Duanwu, where Qu Yuan drowned and the boats
//! still race. Two crews paddle to their drums; strokes in time carry a boat, strokes out of time check it
//! (`race.rs`). Played round one big screen: the screen shows the race and keeps it (`room.rs`), and every
//! phone that joins is a bench in one of the boats, pulled with a finger (`pad.rs`, `padview.rs`). Alone,
//! you are the red boat's drummer: tap and the crew catches on your beat.
//!
//! Cut in hide and lit through gauze as the Beijing shadow figures were (`hide.rs`, `figures.rs`,
//! `scene.rs`): scraped, dyed and oiled hide cut in jointed parts, held on rods against a screen of white
//! gauze with oil lamps behind (the Peking troupe's holdings Berthold Laufer bought in 1901 for New York's
//! natural history museum). Its sound is the troupe's band as Laufer's wax cylinders heard such bands
//! (`sound.rs`).

pub mod figures;
pub mod glyphs;
pub mod hide;
pub mod pad;
pub mod padview;
pub mod race;
pub mod room;
pub mod scene;
pub mod sound;

use figures::Cuts;
use glyphs::Glyphs;
use hide::{Hides, LampLight, Shapes, Table};
use race::{drive_time, Event, Phase, Race};
use sound::{Hit, Sound};
use toy_kit::together::{News, Role, Together};
use toy_kit::{info, Ctx, Haptic, PointerEvent, Synth, Toy};

/// Where it is: the Miluo River at Miluo, Hunan (lon, lat).
pub const PLACE: (f64, f64) = (113.08, 28.80);
/// The most in a room: the screen and fifteen phones.
const MOST: u8 = 16;
/// How often the screen tells the phones the world (s).
const WORLD_EVERY: f64 = 0.2;

pub struct Dragonboats {
    race: Race,
    cuts: Cuts,
    glyphs: Glyphs,
    hides: Hides,
    table: Table,
    sound: Sound,
    screen: room::Screen,
    pad: pad::Pad,
    role: Role,
    t: f64,
    size: [u32; 2],
    ppp: f64,
    cam: f64,
    still: bool,
    out: Vec<String>,
    /// the crowd's roar now (0..1)
    cheer: f32,
}

impl Dragonboats {
    fn lay_screen(&mut self) {
        let (w, h) = (self.size[0] as f32, self.size[1] as f32);
        let v = scene::View::new(w, h, self.cam as f32);
        self.table.begin(w, h, v.s * 0.05);
        scene::banks(&mut self.table, &self.cuts, &v, self.t, self.cheer);
        let winner = match self.race.phase {
            Phase::Done { since, winner } => Some((winner, (self.t - since) as f32)),
            _ => None,
        };
        for i in 0..2 {
            let b = &self.race.boats[i];
            let period = b.drum.interval;
            let drive = drive_time(b.drum.rate());
            // the winners' dragon rears its head
            let rear = match winner {
                Some((w, s)) if w == i => (s * 2.0).min(1.0) * (1.0 + 0.3 * (s * 6.0).sin()),
                _ => 0.0,
            };
            // the far boat held a little back from the gauze
            let back = if i == 0 { 0.25 } else { 0.0 };
            scene::boat(
                &mut self.table,
                &self.cuts,
                &v,
                b,
                i,
                self.t,
                period,
                drive,
                back,
                rear,
            );
            scene::water(&mut self.table, &self.cuts, &v, i, self.t);
        }
    }

    /// The race's events heard on the screen (or alone): the drums, the village's catches, the gongs.
    fn play(&mut self) {
        for e in self.race.events.drain(..) {
            match e {
                Event::Gong { n } => {
                    self.sound.hit(Hit::Gong {
                        vel: if n == 3 { 1.0 } else { 0.55 },
                    });
                }
                Event::Drum { boat, hard } => self.sound.hit(Hit::Drum {
                    boat: boat as u8,
                    vel: if hard { 1.0 } else { 0.8 },
                }),
                Event::Catch { quality, human, .. } => {
                    if !human {
                        self.sound.hit(Hit::Splash { vel: 0.22, quality });
                    }
                }
                Event::Finish { first, .. } => {
                    if first {
                        self.sound.hit(Hit::Cymbals { vel: 1.0 });
                        self.sound.hit(Hit::Gong { vel: 0.9 });
                        self.sound.hit(Hit::Suona);
                    } else {
                        self.sound.hit(Hit::Cymbals { vel: 0.5 });
                    }
                }
            }
        }
        let (lead, gap) = self.race.lead();
        let goal = match self.race.phase {
            Phase::Race { .. } => {
                let near = (lead / race::RACE_M).clamp(0.0, 1.0) as f32;
                let close = (1.0 - gap as f32 / 12.0).clamp(0.0, 1.0);
                0.2 + 0.55 * near * near + 0.25 * close * near
            }
            Phase::Done { since, .. } => {
                (1.0 - (self.t - since) as f32 / race::DONE_S as f32).clamp(0.15, 1.0)
            }
            Phase::Line { .. } => 0.15,
        };
        self.cheer = goal;
        self.sound.crowd(goal);
    }

    /// The screen's turn: who came and went, what the phones pulled, the race, the world sent.
    fn keep_room(&mut self, ctx: &mut Ctx) {
        for n in ctx.together.take_news() {
            match n {
                News::Went(s) => self.screen.unseat(&mut self.race, s),
                News::Parted => {
                    let seats: Vec<u8> = self.screen.parts.keys().copied().collect();
                    for s in seats {
                        self.screen.unseat(&mut self.race, s);
                    }
                }
                News::Came(_) | News::Joined(_) => {}
            }
        }
        let pads: Vec<u8> = ctx.together.pads().collect();
        self.screen.keep_to(&mut self.race, &pads);
        for m in ctx.together.take() {
            self.screen.heard(&mut self.race, m.from, &m.text, self.t);
        }
        self.screen.idle(&mut self.race, self.t);
        if self.t - self.screen.sent >= WORLD_EVERY || self.screen.sent > self.t {
            self.screen.sent = self.t;
            let w = self.screen.world(&self.race, self.t);
            ctx.together.send(w);
        }
    }

    /// A phone's turn: the screen's word, the drum run on, the stroke sent, its sound and buzz.
    fn be_pad(&mut self, ctx: &mut Ctx) {
        let _ = ctx.together.take_news();
        let screen = ctx.together.screen();
        let me = ctx.together.me();
        for m in ctx.together.take() {
            if Some(m.from) == screen {
                self.pad.hear(&m.text, me, self.t);
            }
        }
        self.out.clear();
        let h = self.size[1] as f64;
        self.pad.step(self.t, h, &mut self.out);
        for text in self.out.drain(..) {
            ctx.together.send(text);
        }
        for s in self.pad.said.drain(..) {
            match s {
                pad::Said::Catch { quality, .. } => {
                    self.sound.hit(Hit::Splash { vel: 0.9, quality });
                    ctx.feel(if quality > 0.8 {
                        Haptic::Firm
                    } else if quality < 0.0 {
                        Haptic::Thud
                    } else {
                        Haptic::Soft
                    });
                }
                pad::Said::Through { len } => self.sound.hit(Hit::Pull { len: len as f32 }),
                pad::Said::Beat => {}
            }
        }
    }

    fn step_race(&mut self, t: f64, dt: f64) {
        let dt = dt.clamp(0.0, 0.1);
        let steps = (dt / 0.004).ceil().max(1.0) as usize;
        for k in 0..steps {
            self.race.step(
                t - dt + dt * (k + 1) as f64 / steps as f64,
                dt / steps as f64,
            );
        }
        let (a, b) = (self.race.boats[0].x, self.race.boats[1].x);
        // upright, the view holds the bows: the drums, the dragons and the front benches
        let bows = if self.size[1] > self.size[0] {
            4.2
        } else {
            1.0
        };
        let goal = 0.5 * (a + b) - figures::HULL as f64 * 0.5 + bows;
        let k = if self.still {
            1.0
        } else {
            1.0 - (-dt * 2.5).exp()
        };
        self.cam += (goal - self.cam) * k;
        // back to the line after a race: a cut, not a sweep past the whole course (which flickers)
        if !self.cam.is_finite() || (goal - self.cam).abs() > 25.0 {
            self.cam = goal;
        }
    }

    /// Every piece laid out large, and a paddler in eight poses through his stroke, to look at the cuts
    /// (`DRAGONBOATS_SHEET=1` with any plan: tools/toys/dragonboats/README.md).
    fn lay_sheet(&mut self) {
        let (w, h) = (self.size[0] as f32, self.size[1] as f32);
        self.table.begin(w, h, 4.0);
        let c = self.cuts;
        let s = h / 9.0;
        let look = hide::Look::new(scene::YELLOW).rim(0.03);
        let pieces = [
            c.head, c.mane, c.tail, c.torso, c.face, c.paddle, c.drum, c.steerer, c.flag, c.willow,
            c.strand, c.temple, c.parasol,
        ];
        for (k, p) in pieces.iter().enumerate() {
            let x = (k % 7) as f32 * w / 7.0 + w / 14.0;
            let y = if k < 7 { h * 0.3 } else { h * 0.62 };
            self.table.lay(*p, [x, y], 0.0, s, &look);
        }
        let d = scene::dress(0, false, 0.0);
        for k in 0..8 {
            let b = race::Bench {
                caught: 0.0,
                len: 1.0,
                quality: 1.0,
                ..race::Bench::default()
            };
            let p = scene::pose(&b, k as f64 * 0.833 / 8.0, 0.833, 0.416);
            self.table.lay(
                c.hull,
                [(k as f32 + 0.5) * w / 8.0, h * 0.92],
                0.0,
                s * 0.5,
                &hide::Look::new(scene::RED).rim(0.03),
            );
            scene::paddler(
                &mut self.table,
                &c,
                [(k as f32 + 0.5) * w / 8.0, h * 0.9],
                s * 0.8,
                p,
                &d,
            );
        }
    }

    fn drum_anchor(&self) -> [f64; 2] {
        [
            self.size[0] as f64 / self.ppp * 0.5,
            self.size[1] as f64 / self.ppp * 0.5,
        ]
    }
}

/// Whether the sheet of pieces was asked for (never on the web: no environment there).
fn sheet_asked() -> bool {
    #[cfg(not(target_arch = "wasm32"))]
    {
        std::env::var_os("DRAGONBOATS_SHEET").is_some()
    }
    #[cfg(target_arch = "wasm32")]
    {
        false
    }
}

impl Toy for Dragonboats {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let size = [ctx.width.max(1), ctx.height.max(1)];
        let mut shapes = Shapes::default();
        let cuts = Cuts::cut(&mut shapes);
        let glyphs = Glyphs::cut(&mut shapes);
        let hides = Hides::new(&ctx.gpu, &shapes, size);
        let mut race = Race::new(7);
        race.hand = Some(0);
        Ok(Dragonboats {
            race,
            cuts,
            glyphs,
            hides,
            table: Table::default(),
            sound: Sound::default(),
            screen: room::Screen::default(),
            pad: pad::Pad::default(),
            role: Role::Alone,
            t: 0.0,
            size,
            ppp: ctx.ppp,
            cam: -5.0,
            still: ctx.reduce_motion,
            out: Vec::new(),
            cheer: 0.15,
        })
    }

    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.hides.ready()
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size = [ctx.width.max(1), ctx.height.max(1)];
        self.ppp = ctx.ppp;
        self.hides.resize(&ctx.gpu, self.size);
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.still = ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        let y = e.y * self.ppp;
        match self.role {
            Role::Pad => {
                let checks = self.race.on[0];
                match e.phase {
                    toy_kit::Phase::Down => self.pad.down(e.id, y, self.t, checks),
                    toy_kit::Phase::Move => self.pad.moved(e.id, y),
                    toy_kit::Phase::Up | toy_kit::Phase::Cancel => {
                        self.out.clear();
                        self.pad
                            .up(e.id, self.t, self.size[1] as f64, &mut self.out);
                        for text in self.out.drain(..) {
                            ctx.together.send(text);
                        }
                    }
                }
            }
            _ => {
                // alone, or a screen with no phones yet: a tap is the red boat's drum
                if e.phase == toy_kit::Phase::Down && self.screen.parts.is_empty() {
                    self.race.tap(0, self.t);
                    ctx.feel(Haptic::Firm);
                }
            }
        }
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        let dt = if dt.is_finite() { dt } else { 0.0 };
        self.t = t;
        let role = ctx.together.role();
        if role != self.role {
            // a new part: the room's benches back to the villages, the phone's state anew
            let seats: Vec<u8> = self.screen.parts.keys().copied().collect();
            for s in seats {
                self.screen.unseat(&mut self.race, s);
            }
            self.pad = pad::Pad::default();
            self.role = role;
        }
        match role {
            Role::Pad => self.be_pad(ctx),
            Role::Screen => {
                self.keep_room(ctx);
                self.step_race(t, dt);
                self.play();
            }
            Role::Alone => {
                self.step_race(t, dt);
                self.play();
            }
        }
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        if self.role == Role::Pad {
            let size = [self.size[0] as f32, self.size[1] as f32];
            let ok = ctx.together.screen().is_some() || self.pad.world.is_some();
            padview::lay(
                &mut self.table,
                &self.cuts,
                &self.glyphs,
                &self.pad,
                self.t,
                size,
                ok,
            );
        } else if sheet_asked() {
            self.lay_sheet();
        } else {
            self.lay_screen();
        }
        let flick = if self.still {
            0.0
        } else {
            0.012 * ((self.t * 7.3).sin() * (self.t * 2.9).sin()) as f32
        };
        let light = LampLight {
            flicker: flick,
            glow: 0.5,
            ppp: self.ppp as f32,
            shake: 0.0,
        };
        self.hides
            .render(&ctx.gpu, target, &self.table, self.t as f32, light);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn together(&self) -> Option<Together> {
        Some(Together::room("dragonboats", MOST))
    }

    fn save(&self) -> Option<String> {
        Some(format!(
            "{} {}",
            self.race.boats[0].wins, self.race.boats[1].wins
        ))
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        let v: Vec<u32> = saved
            .split_whitespace()
            .filter_map(|s| s.parse().ok())
            .collect();
        if v.len() == 2 {
            self.race.boats[0].wins = v[0].min(9999);
            self.race.boats[1].wins = v[1].min(9999);
        }
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        vec![("drum".into(), self.drum_anchor())]
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let at = self.drum_anchor();
        let iv = 60.0 / 72.0;
        let taps = (0..6)
            .map(|k| info::Stroke::tap(0.4 + k as f64 * iv, at))
            .collect();
        Some(info::Demo::new(
            "A dragon boat race. Tap the drum in time.",
            taps,
        ))
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "Two crews race on the Miluo River in Hunan at Duanwu. What carries a boat?",
            "Twenty strokes landing as one. The drum keeps them together; a stroke far off it checks the boat, and each bench follows the one in front.",
            "The rules are above.",
            "Alone, you are the red boat's drummer: tap in time. On a big screen, each phone pulls a bench.",
        ]))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "Peking shadow figures",
            maker: "an East City troupe",
            place: "Beijing",
            year: 1901,
        })
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        use toy_kit::info::Exhibit;
        vec![
            Exhibit::look(
                "Chinese shadow figures",
                "A Peking troupe's holdings, bought by Berthold Laufer in 1901",
                "Donkey hide scraped thin with stone and bamboo, cut with knives, dyed, oiled, jointed and held on rods against a lit screen.",
            )
            .see(
                "Read the conservators' study",
                "https://cool.culturalheritage.org/jaic/articles/jaic40-01-001.html",
            ),
            Exhibit::sound(
                "China's first recordings",
                "Berthold Laufer, Peking and Shanghai, 1901–02",
                "Wax cylinders of drama, songs and shadow plays. Here, a troupe's drums, gong and suona as a cylinder might hold them.",
            )
            .see(
                "Hear them at Indiana University",
                "https://libraries.indiana.edu/firstrecordings",
            ),
            Exhibit::real(
                "The dragon boat paddling stroke",
                "Gomory, Stokes and Ball, Victoria University, 2012",
                "A paddle with strain gauges: about 70 strokes a minute, 3 m a stroke, and late in each a blade that slips forward and brakes.",
            )
            .see(
                "Read the paper",
                "https://ojs.ub.uni-konstanz.de/cpa/article/view/5296/4868",
            ),
            Exhibit::place(
                "The Miluo River, Hunan, China",
                "Where Qu Yuan drowned in 278 BC",
                "At Duanwu in 2024, twenty crews of 22 raced 500 m here, thousands watching from the banks.",
            )
            .see(
                "Read about the race",
                "https://www.chinadaily.com.cn/a/202406/11/WS666789a0a31082fc043cbbd1.html",
            ),
        ]
    }

    fn switches(&self) -> Vec<toy_kit::switches::Switch> {
        toy_kit::switches::Switch::all(&race::RULES, &self.race.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(o) = self.race.on.get_mut(i) {
            *o = on;
        }
    }
}

toy_kit::ios_shell!(Dragonboats);
