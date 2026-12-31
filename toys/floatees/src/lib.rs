//! Floatees (a working title): the 28,800 bath toys a storm took off a container ship in the North Pacific
//! on January 10, 1992, drifting on the month's real currents and winds, round the gyres and ashore by Sitka,
//! a month every four seconds. Everyone with the toy open shares the one sea: each person's own toy (a duck, a
//! turtle, a frog or a beaver) goes in where they tap, and again wherever they tap next, and drifts with
//! everyone else's; toys that meet stay together. Alone, the 1992 toys are always at sea.
//!
//! Drawn as Lucasfilm's Genesis Demo was (1982): the spill, the splashes and the wakes are particle systems in
//! William Reeves' sense (`drift.rs`, `sparks.rs`), point lights added into the frame buffer and clamped,
//! motion-blurred, over a planet lit by a key light and by local lights under the toys (`look.rs`); a drop
//! sends out the wall of fire's rings, and each person's toy is a system born on its own outline (`shapes.rs`). Heard as
//! the Audio Signal Processor's additive voices (`sound.rs`). The shared sea is `world.rs`.

pub mod crowd;
pub mod drift;
pub mod hand;
pub mod look;
pub mod scene;
pub mod sea;
pub mod shapes;
pub mod sound;
pub mod sparks;
pub mod world;

use drift::Spill;
use hand::{Did, Hand};
use look::{Camera, Look, Part, HOME};
use sea::Sea;
use sound::{Hit, Sound};
use sparks::{Burst, Sparks};
use toy_kit::later::Later;
use toy_kit::switches::Switch;
use toy_kit::{info, Ctx, PointerEvent, Synth, Toy};
use world::{Net, World};

/// The spill: 44.7 N, 178.1 E.
pub const PLACE: (f64, f64) = (178.1, 44.7);
/// Sitka, Alaska, where the first ten were found on November 16, 1992.
pub const SITKA: (f32, f32) = (-135.33, 57.05);
/// The sea's days a second: a month every four seconds.
pub const DAYS_PER_S: f64 = 30.44 / 4.0;
/// The toy opens this many days after the spill: the toys are nearing the coast of Alaska.
pub const OPEN_DAY: f64 = 272.0;
/// The opening eye: over the Gulf of Alaska, near enough to see the toys.
const OPEN_DIST: f32 = 1.66;
/// The opening view: over the North Pacific, the Gulf of Alaska and the Aleutians.
const HOME_AT: (f32, f32) = (-153.0, 53.5);

pub const RULES: [&str; 3] = [
    "The wind pushes them too",
    "Shores keep what they catch",
    "Toys that meet stay together",
];

type Made = anyhow::Result<(Sea, Vec<u8>)>;

pub struct Floatees {
    made: Option<Later<Made>>,
    sea: Option<Sea>,
    look: Option<Look>,
    spill: Spill,
    sparks: Sparks,
    world: World,
    net: Box<dyn Net>,
    sound: Sound,
    ears: scene::Ears,
    cam: Camera,
    hand: Hand,
    parts: Vec<Part>,
    /// the sea's step not yet taken (days)
    owed: f64,
    t: f64,
    ppp: f64,
    on: [bool; 3],
    reduce: bool,
    wake_at: f64,
    voiced_at: f64,
    /// when a finger last touched (the eye follows my toy only once the hand has been still a while)
    touched_at: f64,
    /// the beach's crowding, and the sea's step it was counted at
    beach: (u64, scene::Beach),
}

impl Floatees {
    /// The toy on a given line to the world (`world::Alone` for now).
    pub fn open(ctx: &mut Ctx, net: Box<dyn Net>) -> anyhow::Result<Floatees> {
        let currents = ctx.assets.read("ocean-currents.png")?;
        let wind = ctx.assets.read("floatees-wind.bin")?;
        let sheet = ctx.assets.read("floatees-sea.png")?;
        let made = Later::new(move || -> Made {
            let c = toy_kit::gpu::textures::decode(&currents, 4)?;
            let s = toy_kit::gpu::textures::decode(&sheet, 4)?;
            let sea = Sea::new(&c.data, c.width as usize, &wind, &s.data, s.width as usize)?;
            Ok((sea, s.data))
        });
        let size = ctx.points();
        Ok(Floatees {
            made: Some(made),
            sea: None,
            // (its pipelines now, while the data decodes: the sheet is filled when it is ready)
            look: Some(Look::new(&ctx.gpu, 2048, 1024)),
            spill: Spill::new(),
            sparks: Sparks::default(),
            world: World::new(),
            net,
            sound: Sound::default(),
            ears: scene::Ears::default(),
            cam: Camera {
                lon: HOME_AT.0,
                lat: HOME_AT.1,
                dist: OPEN_DIST,
                size: [size[0] as f32, size[1] as f32],
            },
            hand: Hand::default(),
            parts: Vec::with_capacity(look::MOST),
            owed: 0.0,
            t: 0.0,
            ppp: ctx.ppp,
            on: [true; 3],
            reduce: ctx.reduce_motion,
            wake_at: 0.0,
            voiced_at: 0.0,
            touched_at: f64::NEG_INFINITY,
            beach: (u64::MAX, scene::Beach::default()),
        })
    }

    fn rules(&self) -> drift::Rules {
        drift::Rules {
            wind: self.on[0],
            shores: self.on[1],
            rafts: self.on[2],
        }
    }

    fn toy_places(&self) -> Vec<(f32, f32)> {
        self.world.toys.iter().map(|t| (t.lon, t.lat)).collect()
    }

    /// Runs the spill on, a part of its toys at a time, until `day` (at most `most` steps now); true once there.
    fn run_to(&mut self, day: f64, most: usize) -> bool {
        let Some(sea) = &self.sea else { return false };
        let toys = self.toy_places();
        for _ in 0..most {
            let left = day - self.spill.day();
            if left < drift::STEP {
                return true;
            }
            self.spill.step(sea, drift::STEP, self.rules(), &toys);
        }
        false
    }

    /// The keeper's calendar, for a phone that isn't the keeper: run to it (from the storm again if this
    /// phone is on another cycle or far ahead), wait while it is a little ahead, or nudge the pace when near.
    fn follow(&mut self) -> f64 {
        let Some((c, t)) = self.world.sync else {
            return 1.0;
        };
        if self.net.keeper() {
            return 1.0;
        }
        let ahead = t - self.spill.day();
        // (far ahead of the keeper, or on another cycle: the storm again, and run on to where it is; a little
        // ahead, as a phone that warmed sooner is: wait for it, the sea still)
        if c != self.spill.cycle || ahead < -120.0 {
            self.spill.restart(c);
        }
        if ahead < -3.0 && c == self.spill.cycle && self.spill.day() > t {
            return 0.0;
        }
        if ahead > 3.0 || c != self.spill.cycle {
            self.run_to(t, 8);
            return 1.0;
        }
        1.0 + (ahead / 10.0).clamp(-0.2, 0.2)
    }

    fn drop_at(&mut self, ctx: &mut Ctx, s: [f32; 2]) {
        let view = self.cam.view();
        let (Some((lon, lat)), Some(sea)) = (view.unproject(s), &self.sea) else {
            return;
        };
        if sea.is_sea(lon, lat) {
            self.world.drop_mine(self.net.as_ref(), lon, lat, self.t);
            ctx.haptic();
        } else {
            // land: a little dust, no toy
            let mut b = Burst::splash([0.35, 0.28, 0.2]);
            b.n = 24;
            b.speed *= 0.4;
            self.sparks.burst(lon, lat, b);
            if let Some(p) = view.point(lon, lat) {
                let pan = (p[0] / self.cam.size[0] * 2.0 - 1.0).clamp(-1.0, 1.0);
                self.sound.hit(Hit::Note {
                    hz: scene::degree(0),
                    vel: 0.05,
                    pan,
                    bright: 0.2,
                });
            }
        }
    }

    fn tick_world(&mut self, days: f64) {
        let Some(sea) = &self.sea else { return };
        let month = self.spill.month();
        self.world.tick(
            self.net.as_mut(),
            sea,
            self.t,
            days as f32,
            month,
            (self.spill.cycle, self.spill.day()),
        );
    }

    /// The eye drifts after my toy when it nears the screen's edge, gently, once the hand has been still for
    /// three seconds, so the toy I dropped stays in view as the sea carries it.
    fn follow_mine(&mut self, dt: f32) {
        if self.hand.busy() || self.hand.spin != [0.0; 2] || self.t - self.touched_at < 3.0 {
            return;
        }
        let Some(m) = self.world.mine(self.net.as_ref()) else {
            return;
        };
        let view = self.cam.view();
        let (w, h) = (self.cam.size[0], self.cam.size[1]);
        let off = view.point(m.lon, m.lat).map_or(1.0, |p| {
            let (x, y) = (p[0] / w - 0.5, p[1] / h - 0.5);
            ((x.abs() - 0.3).max(0.0) / 0.2).max((y.abs() - 0.3).max(0.0) / 0.2)
        });
        if off <= 0.0 {
            return;
        }
        let k = (0.6 * off.min(1.0) * dt).min(0.05);
        let dl = ((m.lon - self.cam.lon + 540.0).rem_euclid(360.0)) - 180.0;
        self.cam.lon = (self.cam.lon + dl * k + 540.0).rem_euclid(360.0) - 180.0;
        self.cam.lat = (self.cam.lat + (m.lat - self.cam.lat) * k).clamp(-75.0, 80.0);
    }

    /// The people's toys leave wakes: a few sparks a second each, the most near the eye.
    fn wakes(&mut self) {
        if self.t < self.wake_at {
            return;
        }
        self.wake_at = self.t + 0.25;
        let me = self.net.me();
        for t in self
            .world
            .toys
            .iter()
            .filter(|t| t.gone.is_none())
            .take(world::MOST + 1)
        {
            if t.seat == me || drift::hash(t.seat, (self.t * 4.0) as u32).is_multiple_of(3) {
                self.sparks
                    .burst(t.lon, t.lat, Burst::wake(drift::KINDS[t.kind() as usize]));
            }
        }
    }
}

impl Toy for Floatees {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        // (the kit's world line: alone, as `world::Alone` is, until the line opens)
        Floatees::open(ctx, Box::new(toy_kit::together::Mailbox::new()))
    }

    // (the currents and the sea's sheet are decoded on a thread of their own, then the spill is run on to the
    // autumn of 1992 a slice at a time)
    fn warm(&mut self, ctx: &mut Ctx) -> bool {
        if let Some(m) = &mut self.made {
            if !m.ready() {
                return false;
            }
            let mut m = self.made.take().expect("made");
            // (the data is the toy's own, checked by its plans: a broken file is a broken build)
            let (sea, sheet) = m.take().expect("made").expect("floatees' data");
            if let Some(look) = &self.look {
                look.fill(&ctx.gpu, &sheet);
            }
            self.sea = Some(sea);
            return false;
        }
        if self.spill.day() < OPEN_DAY - 0.5 && self.spill.cycle == 0 {
            // (a slice of a few milliseconds where there is a clock for it; all at once where there isn't)
            let start = toy_kit::work_clock();
            while !self.run_to(OPEN_DAY, 1) {
                if let (Some(a), Some(b)) = (start, toy_kit::work_clock()) {
                    if b - a > 0.005 {
                        break;
                    }
                }
            }
            return self.spill.day() >= OPEN_DAY - 0.5;
        }
        true
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        let p = ctx.points();
        self.cam.size = [p[0] as f32, p[1] as f32];
        self.ppp = ctx.ppp;
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.reduce = ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        self.touched_at = self.t;
        let r = self.cam.view().radius();
        if let Did::Tap(s) = self.hand.pointer(&mut self.cam, r, e) {
            self.drop_at(ctx, s);
        }
    }

    fn together(&self) -> Option<toy_kit::together::Together> {
        Some(toy_kit::together::Together::world(
            "floatees",
            world::MOST as u8,
        ))
    }

    /// A stranger's toy dropped somewhere at sea in the North Pacific (its seat and the moment pick where), now
    /// and then again, and a still-here between; a keeper stranger sends no world, so the phones drift their
    /// own.
    fn stranger(&self, seat: u8, keeper: bool, roll: u64) -> Option<String> {
        use world::{encode, Msg};
        if keeper {
            return None;
        }
        let m = match roll % 20 {
            0 => {
                let u = |k: u32| ((roll >> k) & 0xffff) as f32 / 65535.0;
                let lon = 150.0 + 80.0 * u(8) + (seat % 7) as f32;
                let (x, y) = ((lon + 180.0) % 360.0 - 180.0, 22.0 + 34.0 * u(24));
                if !self.sea.as_ref().is_some_and(|s| s.is_sea(x, y)) {
                    return None;
                }
                Msg::Drop { x, y }
            }
            1..=4 => Msg::Hi,
            _ => return None,
        };
        Some(encode(&m))
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        self.net.sync(&mut ctx.together);
        let dt = if dt.is_finite() {
            dt.clamp(0.0, 0.1)
        } else {
            0.0
        };
        self.t = t;
        self.hand.coast(&mut self.cam, dt as f32);
        self.follow_mine(dt as f32);
        if self.sea.is_none() && !self.warm(ctx) {
            return;
        }
        let pace = if self.reduce { 0.5 } else { 1.0 } * self.follow();
        self.owed += dt * DAYS_PER_S * pace;
        let toys = self.toy_places();
        let mut stepped = 0;
        while self.owed >= drift::STEP && stepped < 2 {
            self.owed -= drift::STEP;
            stepped += 1;
            let sea = self.sea.as_ref().expect("sea");
            if self.spill.step(sea, drift::STEP, self.rules(), &toys) {
                self.sound.hit(Hit::Storm);
                self.sparks
                    .burst(drift::SPILL.0, drift::SPILL.1, Burst::storm());
            }
            let view = self.cam.view();
            self.ears.landed(&self.sound, &self.spill, &view, t);
        }
        self.owed = self.owed.min(drift::STEP * 2.0);
        self.tick_world(dt * DAYS_PER_S * pace);
        self.wakes();
        self.sparks.step(dt as f32);
        let view = self.cam.view();
        let events = std::mem::take(&mut self.world.events);
        scene::Ears::events(&self.sound, &mut self.sparks, &events, &view);
        let me = self.net.me();
        self.ears
            .chimes(&self.sound, &self.world.toys, me, &view, t);
        if t - self.voiced_at > 0.1 {
            self.voiced_at = t;
            scene::voices(&self.sound, &self.spill, &view, 1.0);
        }
    }

    fn draw(&mut self, ctx: &mut Ctx, out: &wgpu::TextureView) {
        let look = self.look.as_ref().filter(|_| self.sea.is_some());
        let Some(look) = look else {
            // (not yet made: a black frame, as the shell's own would be)
            let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
            enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("floatees wait"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: out,
                    resolve_target: None,
                    depth_slice: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            ctx.gpu.queue.submit([enc.finish()]);
            return;
        };
        let view = self.cam.view();
        let alpha = (self.owed / drift::STEP) as f32;
        let zoom = HOME / self.cam.dist;
        if self.spill.steps.abs_diff(self.beach.0) >= 16 {
            self.beach.1.count(&self.spill);
            self.beach.0 = self.spill.steps;
        }
        scene::parts(
            &mut self.parts,
            &self.spill,
            &self.beach.1,
            alpha,
            scene::shutter(DAYS_PER_S),
            &self.sparks,
            &self.world.toys,
            self.net.me(),
            self.t,
            &view,
            zoom,
        );
        let lights = scene::lights(&self.world.toys, self.net.me(), &view, self.t);
        look.draw(
            &ctx.gpu,
            out,
            &view,
            ctx.ppp as f32,
            [ctx.width, ctx.height],
            self.t as f32,
            &self.parts,
            &lights,
        );
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn save(&self) -> Option<String> {
        Some(format!(
            "{:.3} {:.3} {:.3}",
            self.cam.lon, self.cam.lat, self.cam.dist
        ))
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        let v: Vec<f32> = saved
            .split_whitespace()
            .filter_map(|s| s.parse().ok())
            .collect();
        if let [lon, lat, dist] = v[..] {
            if lon.is_finite() && lat.is_finite() && dist.is_finite() {
                self.cam.lon = (lon + 540.0).rem_euclid(360.0) - 180.0;
                self.cam.lat = lat.clamp(-75.0, 80.0);
                self.cam.dist = dist.clamp(hand::NEAR, hand::FAR);
            }
        }
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let view = self.cam.view();
        let mut a = Vec::new();
        let mut put = |name: &str, lon: f32, lat: f32| {
            if let Some(p) = view.point(lon, lat) {
                a.push((name.to_string(), [p[0] as f64, p[1] as f64]));
            }
        };
        put("spill", PLACE.0 as f32, PLACE.1 as f32);
        put("sitka", SITKA.0, SITKA.1);
        put("gulf", -145.0, 52.0);
        put("hawaii", -157.0, 26.0);
        put("japan", 150.0, 36.0);
        if let Some(m) = self.world.mine(self.net.as_ref()) {
            put("mine", m.lon, m.lat);
        }
        let c = view.centre;
        a.push(("globe".to_string(), [c[0] as f64, c[1] as f64]));
        a
    }

    fn project(&self, lonlat: [f64; 2]) -> Option<[f64; 2]> {
        let p = self.cam.view().point(lonlat[0] as f32, lonlat[1] as f32)?;
        Some([p[0] as f64, p[1] as f64])
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let view = self.cam.view();
        let at = view.point(-150.0, 48.0).unwrap_or(view.centre);
        let from = [view.centre[0] as f64 + 60.0, view.centre[1] as f64];
        Some(info::Demo::new(
            "Bath toys lost at sea in 1992. Tap the ocean to drop yours.",
            vec![
                info::Stroke::tap(0.5, [at[0] as f64, at[1] as f64]),
                info::Stroke::drag(2.0, 1.2, from, [from[0] - 90.0, from[1] + 10.0]),
            ],
        ))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "the Genesis Demo",
            maker: "William Reeves, Lucasfilm",
            place: "San Rafael, California",
            year: 1982,
        })
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        use info::Exhibit;
        vec![
            Exhibit::look(
                "The Genesis Demo, Star Trek II",
                "William Reeves, Lucasfilm's Computer Graphics project, 1982",
                "A wall of fire made of points of light, each born at random, moved, and added into the picture.",
            )
            .see(
                "Read Reeves' paper",
                "https://history.siggraph.org/learning/particle-systems-a-technique-for-modeling-a-class-of-fuzzy-objects-by-reeves/",
            ),
            Exhibit::sound(
                "The Audio Signal Processor",
                "James A. Moorer, Lucasfilm, 1982",
                "Thirty oscillators on a cello's tone, each set wandering at random, then drawn to one chord.",
            )
            .see(
                "Read how it was made",
                "https://ccrma.stanford.edu/courses/220a-fall-2015/homework/1/hw1-thx.pdf",
            ),
            Exhibit::real(
                "The Friendly Floatees",
                "Curtis Ebbesmeyer and James Ingraham, 1994",
                "Beachcombers reported where the toys came ashore, and a model of the currents showed how they got there.",
            )
            .see("Read the paper's summary", "https://marineinfo.org/id/publication/356622"),
            Exhibit::place(
                "Sitka, Alaska",
                "Baranof Island, the Gulf of Alaska",
                "The first ten toys came ashore near here, in November 1992.",
            )
            .see("Plan a visit", "https://www.nps.gov/sitk/index.htm"),
        ]
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "On 10 January 1992 a storm took 28,800 bath toys off a ship near the date line. Ten months later the first washed up near Sitka, Alaska.",
            "Where do they go? Where the month's real currents and winds take them, round the North Pacific. A month passes every four seconds.",
            "Tap the ocean to drop your toy. Everyone's drift on the same sea. The rules are above.",
        ]))
    }

    fn switches(&self) -> Vec<Switch> {
        Switch::all(&RULES, &self.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(r) = self.on.get_mut(i) {
            *r = on;
        }
    }
}

toy_kit::ios_shell!(Floatees);
