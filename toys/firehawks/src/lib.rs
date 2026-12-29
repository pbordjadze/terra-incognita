//! Firehawks (a working title): a grass fire's front in Australia's Top End, and the kites that fly into
//! it for the grasshoppers and lizards it drives out of the grass, carrying burning sticks on to unburnt
//! grass (Bonta et al. 2017, with the Aboriginal knowledge of it). The reader is one of the kites, on the
//! loop of the owner's game Wrong Way (`against`): the thumb steers it into the fire, the grasshoppers
//! taken at the flames' edge are its close calls and a chain of them climbs the music; tall flames burn
//! it, and a touch sends the next kite in. Left alone, a kite of the toy's own flies the front.
//!
//! It is painted as Aleksandr Petrov painted *The Old Man and the Sea* (1999): oil on glass at two levels,
//! each painting worked from the last (`glass.rs`, `scene.rs`), twenty-four a second. The sound is a
//! sound stage's fire and a few plucked strings (`sound.rs`).

pub mod birds;
pub mod finger;
pub mod fire;
pub mod glass;
pub mod marks;
pub mod rng;
pub mod scene;
pub mod sound;
pub mod view;
pub mod world;

#[cfg(test)]
mod loop_tests;

use against::{Event, Pilot};
use glass::{Glass, SCALE};
use rng::Rng;
use scene::Brush;
use sound::{Hit, Sound};
use std::collections::VecDeque;
use toy_kit::backdrop::BackdropParams;
use toy_kit::paint::Painter;
use toy_kit::{info, Ctx, Haptic, Phase, PointerEvent, Synth, Toy};
use view::View;
use world::World;

/// Where it is: the savanna by Kakadu, Northern Territory (lon, lat), where the ranger saw a kite carry a
/// smoking stick ahead of a fire.
pub const PLACE: (f64, f64) = (132.55, -12.68);

/// Paintings a second (each photographed once, at 24 frames a second).
const PAINTINGS: f64 = 24.0;

pub struct Firehawks {
    world: World,
    glass: Glass,
    painter: Painter,
    sound: Sound,
    /// the screen (px) and its px a point
    size: [u32; 2],
    ppp: f64,
    t: f64,
    /// the painting due and how many have been made
    due: i64,
    count: u64,
    /// metres flown since the last painting
    flown: f64,
    still: bool,
    /// the finger steering, if any
    finger: Option<u64>,
    /// the world as it was at each painting the clock asked for since the last frame drawn: painted in
    /// `draw` (the GPU's work, beside the update on a phone), each from its own moment, so the glass is
    /// the same however many frames are shown
    shots: VecDeque<Shot>,
    shot_due: i64,
}

/// One painting's moment: the world then, the clock, the metres flown since the painting before.
struct Shot {
    world: World,
    t: f64,
    flown: f64,
    idx: u64,
}

/// The most paintings kept for one frame: 24 repaintings leave almost nothing of what came before on the
/// ground (the sky, laid thinly and not pushed along, keeps a trace: the touch check finds a few blocks).
const SHOTS: usize = 24;

impl Firehawks {
    /// The camera, in the glass's pixels, for a kite at `z`.
    fn view(&self, z: f64) -> View {
        View::new(
            (self.size[0] as f64 * SCALE).max(1.0),
            (self.size[1] as f64 * SCALE).max(1.0),
            z,
        )
    }

    /// The world now, kept for a painting.
    fn shoot(&mut self) {
        let idx = self.due.max(0) as u64;
        let flown = std::mem::take(&mut self.flown);
        if self.shots.len() >= SHOTS {
            if let Some(mut old) = self.shots.pop_front() {
                old.world.clone_from(&self.world);
                (old.t, old.flown, old.idx) = (self.t, flown, idx);
                self.shots.push_back(old);
                return;
            }
        }
        self.shots.push_back(Shot {
            world: self.world.clone(),
            t: self.t,
            flown,
            idx,
        });
    }

    /// The same camera in the screen's points.
    fn view_pt(&self) -> View {
        View::new(
            self.size[0] as f64 / self.ppp,
            self.size[1] as f64 / self.ppp,
            self.world.z,
        )
    }

    fn fit(&mut self) {
        let hw = self.view_pt().half_width();
        self.world.set_half_width(hw);
    }

    /// The kite on the screen (points).
    fn kite_pt(&self) -> [f64; 2] {
        let v = self.view_pt();
        v.project(self.world.run.x, fire::KITE_UP, self.world.z)
            .unwrap_or([v.w * 0.5, v.h * 0.7])
    }

    /// One painting, of the world at one shot; its place in the clock's count seeds its strokes.
    fn paint(&mut self, ctx: &mut Ctx, shot: &Shot) {
        let (w, idx) = (&shot.world, shot.idx);
        let v = self.view(w.z);
        let fresh = self.count < 3;
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        let repaint = BackdropParams {
            p: [
                v.horizon as f32,
                v.f as f32,
                v.up as f32,
                shot.flown as f32,
                0.0,
                0.0,
                (idx % 10_000) as f32,
                if self.still { 0.0 } else { 0.7 },
            ],
            ..Default::default()
        };
        // the kites move fast: a third of the last painting of them stays as a ghost
        let keep = if fresh { 0.0 } else { 0.34 };
        let seed = (idx % 977) as f32 * 0.31;
        self.glass.turn(ctx, &mut enc, &repaint, keep, seed);
        let mut b = Brush {
            p: &mut self.painter,
            rng: Rng::new(idx ^ 0xBEEF),
            rework: if fresh { 1.0 } else { 0.55 },
            ppp: (self.ppp * SCALE) as f32,
        };
        let burning = w.fire.burning_near(w.z + 40.0, w.run.x) as f32;
        scene::sky(&mut b, &v, burning, shot.t);
        scene::ground(&mut b, &v, &w.fire, shot.t);
        let size = self.glass.size;
        let (ground, _) = self.glass.sheets();
        // the first painting starts on glass primed with the plain's colour, so nothing bare shows
        let prime = (self.count == 0).then_some([0.62, 0.5, 0.33, 1.0]);
        self.painter.render(&ctx.gpu, &mut enc, ground, size, prime);
        // then the fingers over the wet paint
        let len = (3.0 * self.ppp * SCALE) as f32;
        self.glass.drag(
            ctx,
            &mut enc,
            if self.still { len * 0.5 } else { len },
            seed,
            v.horizon as f32,
        );
        let (_, upper) = self.glass.sheets();
        let mut b = Brush {
            p: &mut self.painter,
            rng: Rng::new(idx ^ 0xCAFE),
            rework: 1.0,
            ppp: (self.ppp * SCALE) as f32,
        };
        scene::upper(&mut b, &v, w, shot.t);
        if w.fell.is_some() && w.run.pilot == Pilot::Thumb {
            let show = (w.run.since_over() / 0.6).clamp(0.0, 1.0) as f32;
            scene::tally(&mut b, &v, w.took, w.run.best_nears, show);
        }
        self.painter.render(&ctx.gpu, &mut enc, upper, size, None);
        ctx.gpu.queue.submit([enc.finish()]);
        self.count += 1;
    }

    /// The paintings the clock asked for since the last frame drawn, each of its own moment.
    fn paint_due(&mut self, ctx: &mut Ctx) {
        if self.shots.is_empty() && self.count == 0 {
            self.shoot();
        }
        let shots = std::mem::take(&mut self.shots);
        // after a long gap (the app in the background) only the last few: eight repaintings leave under
        // 0.2% of what came before, and two dozen at once would be a hitch
        for shot in shots.iter().skip(shots.len().saturating_sub(8)) {
            self.paint(ctx, shot);
        }
        // the queue's room goes back, for the next frame's shots
        self.shots = shots;
        self.shots.clear();
    }

    /// What the world did, heard and felt.
    fn hear(&mut self, ctx: &mut Ctx) {
        let w = &mut self.world;
        let me = [w.run.x, w.z];
        for e in w.events.drain(..) {
            match e {
                Event::Near { how, chain } => {
                    self.sound.hit(Hit::Took {
                        chain,
                        near: how as f32,
                    });
                    if w.run.pilot == Pilot::Thumb {
                        ctx.feel(Haptic::Tick);
                    }
                }
                Event::Hit { .. } => {
                    self.sound.hit(Hit::Burnt);
                    if w.run.pilot == Pilot::Thumb {
                        ctx.feel(Haptic::Thud);
                    }
                }
                Event::Start { .. } => self.sound.hit(Hit::Begin),
            }
        }
        let hw = w.run.feel.half_width.max(1.0);
        for h in w.heard.drain(..) {
            match h {
                birds::Heard::Call { x, z, whistler } => self.sound.hit(Hit::Call {
                    whistler,
                    pan: ((x - me[0]) / (hw * 3.0)).clamp(-1.0, 1.0) as f32,
                    far: ((z - me[1]) / 90.0).clamp(0.0, 1.0) as f32,
                }),
                birds::Heard::Dropped { x, z } => self.sound.hit(Hit::Whoomph {
                    pan: ((x - me[0]) / (hw * 3.0)).clamp(-1.0, 1.0) as f32,
                    far: ((z - me[1]) / 90.0).clamp(0.0, 1.0) as f32,
                }),
            }
        }
        w.caught.clear();
        let ears = &self.sound.ears;
        let (_, nearest) = w.fire.under(me[0], me[1] + 3.0, world::SPAN);
        ears.burning
            .set(w.fire.burning_near(me[1] + 2.0, me[0]) as f32);
        ears.close.set((1.0 - nearest / 5.0).clamp(0.0, 1.0) as f32);
        // the fire heard on the side it burns: more to the right, the crackle pans right
        let (l, r) = (
            w.fire.burning_near(me[1] + 2.0, me[0] - 5.0),
            w.fire.burning_near(me[1] + 2.0, me[0] + 5.0),
        );
        ears.side
            .set(((r - l) / (r + l + 1e-3)).clamp(-1.0, 1.0) as f32);
        ears.speed.set(if w.run.going() {
            w.run.speed as f32
        } else {
            3.0
        });
        ears.mine.set(if w.run.pilot == Pilot::Thumb {
            1.0
        } else {
            0.0
        });
    }
}

impl Toy for Firehawks {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let size = [ctx.width.max(1), ctx.height.max(1)];
        let mut toy = Firehawks {
            world: World::new(0x51DE_F12E, 6.0),
            glass: Glass::new(&ctx.gpu, size),
            painter: Painter::new(&ctx.gpu),
            sound: Sound::default(),
            size,
            ppp: ctx.ppp.max(0.5),
            t: 0.0,
            due: 0,
            count: 0,
            flown: 0.0,
            still: ctx.reduce_motion,
            finger: None,
            shots: VecDeque::new(),
            shot_due: -1,
        };
        toy.fit();
        Ok(toy)
    }

    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.glass.ready()
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size = [ctx.width.max(1), ctx.height.max(1)];
        self.ppp = ctx.ppp.max(0.5);
        self.glass = Glass::new(&ctx.gpu, self.size);
        self.count = 0;
        self.fit();
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.still = ctx.reduce_motion;
    }

    fn pointer(&mut self, _ctx: &mut Ctx, e: PointerEvent) {
        let v = self.view_pt();
        let x = v.across(e.x);
        match e.phase {
            Phase::Down => {
                self.finger = Some(e.id);
                self.world.run.thumb(x, true);
            }
            Phase::Move if self.finger == Some(e.id) => {
                self.world.run.thumb(x, false);
            }
            Phase::Up | Phase::Cancel if self.finger == Some(e.id) => self.finger = None,
            _ => {}
        }
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        self.t = t;
        let z0 = self.world.z;
        // in steps no longer than a sixtieth, so a slow frame doesn't let the kite jump a flame
        let dt = if dt.is_finite() {
            dt.clamp(0.0, 0.1)
        } else {
            0.0
        };
        let n = (dt * 60.0).ceil().clamp(1.0, 6.0) as usize;
        for _ in 0..n {
            self.world.step(dt / n as f64);
        }
        self.flown += self.world.z - z0;
        self.hear(ctx);
        let rate = if self.still {
            PAINTINGS / 2.0
        } else {
            PAINTINGS
        };
        self.due = (t * rate).floor() as i64;
        if self.due != self.shot_due {
            self.shot_due = self.due;
            self.shoot();
        }
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        self.paint_due(ctx);
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        let params = BackdropParams {
            p: [
                (self.due.max(0) % 100_000) as f32,
                if self.still { 1.0 } else { 0.0 },
                self.ppp as f32,
                0.0,
                0.0,
                0.0,
                0.0,
                0.0,
            ],
            ..Default::default()
        };
        self.glass.photograph(ctx, &mut enc, target, &params);
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn save(&self) -> Option<String> {
        Some(self.world.save())
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        self.world.run.restore(saved);
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let v = self.view_pt();
        let k = self.kite_pt();
        let y = k[1] + 60.0;
        vec![
            ("kite".into(), k),
            ("left".into(), [v.w * 0.22, y]),
            ("right".into(), [v.w * 0.78, y]),
            ("middle".into(), [v.w * 0.5, y]),
        ]
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let v = self.view_pt();
        let y = self.kite_pt()[1] + 60.0;
        let (l, r, m) = ([v.w * 0.3, y], [v.w * 0.7, y], [v.w * 0.5, y]);
        Some(info::Demo::new(
            "A kite flying into a grass fire. Drag to steer it.",
            vec![
                info::Stroke::drag(0.4, 1.0, m, l),
                info::Stroke::drag(1.6, 1.2, l, r),
                info::Stroke::drag(3.0, 0.8, r, m),
            ],
        ))
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "Kites in Australia's Top End fly into grass fires. Why would a bird fly toward the flames?",
            "The fire drives grasshoppers out of the grass ahead of it. Some kites even carry burning sticks to start new fires.",
            "The rules are above.",
            "Drag to steer. Take the grasshoppers at the flames' edge; tall flames burn you. Touch to send the next kite.",
        ]))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "The Old Man and the Sea",
            maker: "Aleksandr Petrov",
            place: "Montreal",
            year: 1999,
        })
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        use info::Exhibit;
        vec![
            Exhibit::look(
                "The Old Man and the Sea",
                "Aleksandr Petrov, Montreal, 1999",
                "Slow-drying oil on glass at several levels, laid on with fingertips; each painting photographed, then changed for the next.",
            )
            .see(
                "Read about it",
                "https://en.wikipedia.org/wiki/The_Old_Man_and_the_Sea_(1999_film)",
            ),
            Exhibit::sound(
                "The Old Man and the Sea",
                "Normand Roger and Denis L. Chartrand, music; Marcel Pothier, sound",
                "A score and a world of sound effects laid together. Here, a sound stage's fire under plucked strings.",
            )
            .see(
                "Read the credits",
                "https://cfe.tiff.net/canadianfilmencyclopedia/content/films/old-man-and-the-sea",
            ),
            Exhibit::real(
                "Intentional Fire-Spreading by \"Firehawk\" Raptors in Northern Australia",
                "Bonta, Gosford, Eussen, Ferguson, Loveless and Witwer, Journal of Ethnobiology, 2017",
                "Black kites, whistling kites and brown falcons carrying burning sticks across breaks, long known to Aboriginal people.",
            )
            .see(
                "Read the paper",
                "https://bioone.org/journals/journal-of-ethnobiology/volume-37/issue-4/0278-0771-37.4.700/Intentional-Fire-Spreading-by-Firehawk-Raptors-in-Northern-Australia/10.2993/0278-0771-37.4.700.short",
            ),
            Exhibit::place(
                "Kakadu National Park, Northern Territory",
                "The savanna of the Top End, early in the dry season",
                "Traditional Owners and rangers light small, cool, patchy grass fires early in the dry season. Watch the sky over one.",
            )
            .see(
                "Read about caring for country",
                "https://kakadu.gov.au/discover/culture/caring-country/",
            ),
        ]
    }

    fn switches(&self) -> Vec<toy_kit::switches::Switch> {
        toy_kit::switches::Switch::all(&fire::RULES, &self.world.fire.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(o) = self.world.fire.on.get_mut(i) {
            *o = on;
        }
        if i == fire::FLUSH && !on {
            self.world.life.hoppers.clear();
        }
    }
}

toy_kit::ios_shell!(Firehawks);
