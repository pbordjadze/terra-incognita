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

pub mod course;
pub mod figures;
pub mod glyphs;
pub mod hide;
pub mod marks;
pub mod pad;
pub mod padview;
pub mod race;
pub mod room;
pub mod scene;
pub mod screen;
pub mod shows;
pub mod sound;

use figures::Cuts;
use glyphs::Glyphs;
use hide::{Hides, LampLight, Shapes, Table};
use race::{Event, Phase, Race};
use screen::Pieces;
use shows::Shows;
use sound::{Hit, Sound};
use toy_kit::together::{News, Together};
use toy_kit::{info, Ctx, Haptic, PointerEvent, Synth, Toy};

/// Where it is: the Miluo River at Miluo, Hunan (lon, lat).
pub const PLACE: (f64, f64) = (113.08, 28.80);
/// The most in a room: the screen and fifteen phones.
const MOST: u8 = 16;
/// How often the screen tells the phones the world (s).
const WORLD_EVERY: f64 = 0.2;

pub struct Dragonboats {
    race: Race,
    pieces: Pieces,
    glyphs: Glyphs,
    hides: Hides,
    table: Table,
    sound: Sound,
    screen: room::Screen,
    pad: pad::Pad,
    shows: Shows,
    t: f64,
    size: [u32; 2],
    ppp: f64,
    cam: f64,
    /// the camera's goal last step
    goal: f64,
    still: bool,
    out: Vec<String>,
    /// the crowd's roar now (0..1)
    cheer: f32,
    /// the drums' beats printed as they strike, for the room plan's maker (`DRAGONBOATS_BEATS=1`)
    beats: bool,
}

impl Dragonboats {
    /// The race's events heard on the screen (or alone): the drums, the village's catches, the gongs.
    fn play(&mut self) {
        for e in self.race.events.drain(..) {
            match e {
                Event::Gong { n } => {
                    self.sound.hit(Hit::Gong {
                        vel: if n == 3 { 1.0 } else { 0.55 },
                    });
                }
                Event::Drum { boat, hard } => {
                    self.sound.hit(Hit::Drum {
                        boat: boat as u8,
                        vel: if hard { 1.0 } else { 0.8 },
                    });
                    if self.beats {
                        eprintln!("beat {boat} {:.3}", self.race.boats[boat].drum.last);
                    }
                }
                Event::Catch { quality, human, .. } => {
                    if !human {
                        self.sound.hit(Hit::Splash { vel: 0.2, quality });
                    }
                }
                Event::Finish { first, .. } => {
                    if first {
                        self.sound.hit(Hit::Cymbals { vel: 1.0 });
                        self.sound.hit(Hit::Gong { vel: 0.9 });
                        self.sound.hit(Hit::Suona);
                        self.sound.hit(Hit::Crackers);
                    } else {
                        self.sound.hit(Hit::Cymbals { vel: 0.5 });
                    }
                }
                Event::Together { boat, together } => {
                    // the whole boat's strokes landing as one: the hull surges and its bank shouts
                    self.sound.hit(Hit::Surge { vel: together });
                    if together > 0.6 {
                        self.sound.hit(Hit::Shout {
                            vel: (together - 0.5) * 2.0 * (0.5 + self.cheer),
                            boat: boat as u8,
                        });
                    }
                }
            }
        }
        let (lead, gap) = self.race.lead();
        let goal = match self.race.phase {
            Phase::Race { .. } => {
                let near = (lead / race::RACE_M).clamp(0.0, 1.0) as f32;
                let close = (1.0 - gap as f32 / 12.0).clamp(0.0, 1.0);
                0.3 + 0.45 * near * near + 0.25 * close * near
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
                pad::Said::Done { won } => {
                    if won {
                        // your own crew's shout, from your hand
                        let boat = self.pad.part.map_or(0, |p| p.0) as u8;
                        self.sound.hit(Hit::Shout { vel: 1.0, boat });
                    } else {
                        ctx.feel(Haptic::Soft);
                    }
                }
                pad::Said::Roll => {
                    // the winners' drum roll felt in the hand, the last beat the heaviest
                    let last = self
                        .pad
                        .done
                        .is_some_and(|d| d.2 as usize == pad::ROLL.len());
                    ctx.feel(if last { Haptic::Thud } else { Haptic::Firm });
                    self.sound.hit(Hit::Splash {
                        vel: if last { 0.9 } else { 0.5 },
                        quality: 1.0,
                    });
                }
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
        // the view holds both boats while it can, then follows the leader and lets the other fall behind,
        // the leader's dragon (its head reaching about 1.5 m past the bow) always whole
        let v = screen::view(self.size, 0.0);
        let half = (v.w / v.s) as f64 * 0.5;
        let goal = if v.h > v.w {
            // upright, the reader's (red) boat held whole in the middle, from its sweep oar to its dragon
            // (the dragon's head reaches further past the bow than the sweep oar past the stern)
            a - figures::HULL as f64 * 0.5 + 0.45
        } else {
            (0.5 * (a + b) - figures::HULL as f64 * 0.5).max(a.max(b) - half + 2.6)
        };
        let k = if self.still {
            1.0
        } else {
            1.0 - (-dt * 2.5).exp()
        };
        // the camera eases toward the goal and moves with it as it moves, so a boat going at speed isn't
        // left trailing past the glass's edge
        let rate = if dt > 0.0 {
            ((goal - self.goal) / dt).clamp(-20.0, 20.0)
        } else {
            0.0
        };
        self.goal = goal;
        self.cam += rate * dt + (goal - self.cam) * k;
        // back to the line after a race: a cut, not a sweep past the whole course (which flickers)
        if !self.cam.is_finite() || (goal - self.cam).abs() > 25.0 {
            self.cam = goal;
        }
    }

    /// Where the drum is to tap (points): upright, the drum below the race; on a wide screen, its middle.
    fn drum_anchor(&self) -> [f64; 2] {
        let v = screen::view(self.size, 0.0);
        let at = if v.h > v.w {
            [v.drum[0], v.drum[1] - v.drum[2] * 0.3]
        } else {
            [v.w * 0.5, v.h * 0.5]
        };
        [at[0] as f64 / self.ppp, at[1] as f64 / self.ppp]
    }

    /// The room's paddlers' marks: (seat, mark, boat).
    fn marks(&self) -> Vec<(u8, u8, usize)> {
        self.screen
            .parts
            .iter()
            .map(|(s, p)| (*s, p.mark, p.boat))
            .collect()
    }
}

/// Whether the sheet of pieces was asked for (never on the web: no environment there).
fn sheet_asked() -> bool {
    asked("DRAGONBOATS_SHEET")
}

/// Whether a tool asked for something by the environment (`tools/toys/dragonboats/README.md`).
fn asked(name: &str) -> bool {
    #[cfg(not(target_arch = "wasm32"))]
    {
        std::env::var_os(name).is_some()
    }
    #[cfg(target_arch = "wasm32")]
    {
        let _ = name;
        false
    }
}

impl Toy for Dragonboats {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let size = [ctx.width.max(1), ctx.height.max(1)];
        let mut shapes = Shapes::default();
        let pieces = Pieces {
            cuts: Cuts::cut(&mut shapes),
            flags: marks::Flags::cut(&mut shapes),
            more: course::More::cut(&mut shapes),
        };
        let glyphs = Glyphs::cut(&mut shapes);
        let hides = Hides::new(&ctx.gpu, &shapes, size);
        let mut race = Race::new(7);
        race.hand = Some(0);
        Ok(Dragonboats {
            race,
            pieces,
            glyphs,
            hides,
            table: Table::default(),
            sound: Sound::default(),
            screen: room::Screen::default(),
            pad: pad::Pad::default(),
            shows: Shows::Alone,
            t: 0.0,
            size,
            ppp: ctx.ppp,
            cam: -5.0,
            goal: -5.0,
            still: ctx.reduce_motion,
            out: Vec::new(),
            cheer: 0.15,
            beats: asked("DRAGONBOATS_BEATS"),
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
        match self.shows {
            Shows::Bank => {
                // on the bank: a tap is the reader's choice to drum for the red boat alone
                if e.phase == toy_kit::Phase::Down {
                    self.shows = Shows::Alone;
                    self.pad = pad::Pad::default();
                }
            }
            Shows::Pad => {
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
        let shows = self.shows.after(ctx.together.role());
        if shows != self.shows {
            // a new part: the room's benches back to the villages; a phone's state anew, except a phone
            // going to the bank, which keeps its flag and boat to show
            let seats: Vec<u8> = self.screen.parts.keys().copied().collect();
            for s in seats {
                self.screen.unseat(&mut self.race, s);
            }
            if shows != Shows::Bank {
                self.pad = pad::Pad::default();
            }
            self.shows = shows;
        }
        match shows {
            Shows::Pad => self.be_pad(ctx),
            Shows::Bank => {
                let _ = ctx.together.take_news();
                let _ = ctx.together.take();
            }
            Shows::Screen => {
                self.keep_room(ctx);
                self.step_race(t, dt);
                self.play();
            }
            Shows::Alone => {
                self.step_race(t, dt);
                self.play();
            }
        }
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        if self.shows.phone() {
            let size = [self.size[0] as f32, self.size[1] as f32];
            let line = if self.shows == Shows::Bank {
                padview::Line::Bank
            } else if (ctx.together.screen().is_some() || self.pad.world.is_some())
                && self.pad.part.is_some()
            {
                padview::Line::Seated
            } else {
                padview::Line::Joining
            };
            padview::lay(
                &mut self.table,
                &self.pieces,
                &self.glyphs,
                &self.pad,
                self.t,
                size,
                line,
            );
        } else if sheet_asked() {
            screen::sheet(&mut self.table, &self.pieces, self.size);
        } else {
            let marks = self.marks();
            let now = screen::Now {
                race: &self.race,
                t: self.t,
                cam: self.cam,
                cheer: self.cheer,
                marks: &marks,
                drums: self.screen.parts.is_empty(),
            };
            screen::lay(&mut self.table, &self.pieces, self.size, &now);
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
            "Alone, you drum for the red boat; its crew pulls hard for a steady drum and goes slack without one. On a big screen, each phone pulls a bench, and an idle bench pulls nothing.",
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
        museum()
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

/// The museum card (`Toy::museum`), and where each label comes from for its wing's globe in Terra.
pub fn museum() -> Vec<info::Exhibit> {
    use toy_kit::info::Exhibit;
    vec![
            Exhibit::look(
                "Chinese shadow figures",
                "A Peking troupe's holdings, bought by Berthold Laufer in 1901",
                "Donkey hide scraped thin with stone and bamboo, cut with knives, dyed, oiled, jointed and held on rods against a lit screen.",
            ).at(116.40, 39.90)
            .see(
                "Read the conservators' study",
                "https://cool.culturalheritage.org/jaic/articles/jaic40-01-001.html",
            ),
            Exhibit::sound(
                "China's first recordings",
                "Berthold Laufer, Peking and Shanghai, 1901–02",
                "Wax cylinders of drama, songs and shadow plays. Here, a troupe's drums, gong and suona as a cylinder might hold them.",
            ).at(116.40, 39.90)
            .see(
                "Hear them at Indiana University",
                "https://libraries.indiana.edu/firstrecordings",
            ),
            Exhibit::real(
                "The dragon boat paddling stroke",
                "Gomory, Stokes and Ball, Victoria University, 2012",
                "A paddle with strain gauges: about 70 strokes a minute, 3 m a stroke, and late in each a blade that slips forward and brakes.",
            ).at(144.96, -37.80)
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
