//! Barn Raising (a working title): a Pennsylvania barn's frame raised in a day by many hands, in
//! Lancaster County. Each bent (a cross-frame of posts, beams and braces) is laid on the floor and pinned,
//! then pushed up by its top, by hand and then on pike poles, in time to the master carpenter's call, a crew
//! at each side; pushed faster on one side it twists, binds and slips back (`game.rs`). When the last bent
//! stands, the plates and rafters go up, everyone climbs onto the frame for the picture and the dinner bell
//! rings.
//!
//! Friends play from their own phones (`toy_kit::together`, `play.rs`, `net.rs`): each is a crew at one side
//! of the bent in their own colour, coming up the lane in a buggy when they join and leaving the same way;
//! alone, the neighbours hold the other side.
//!
//! It is shown as Henry Heyl's Phasmatrope showed the first projected photographs of people in motion
//! (Academy of Music, Philadelphia, 1870): posed photographs taken as time exposures on wet plates, printed
//! as positives on very thin glass, a few to the second brought into a lantern's beam by a wheel turned by a
//! ratchet and pawl, a shutter cutting the light between. Here the scene is posed and exposed as a plate
//! (`scene.rs`, `sheet.rs`, `land.wgsl`), a colourist's dye laid on each crew, and the plate projected
//! (`draw.rs`, `plate.wgsl`). The sound is the wheel and the work (`sound.rs`).

pub mod draw;
pub mod figures;
pub mod finale;
pub mod frame;
pub mod game;
pub mod net;
pub mod play;
pub mod scene;
pub mod sheet;
pub mod sound;
pub mod words;
pub mod yard;

use game::{Ev, Stage, NEIGHBOURS, PEGS, SEATS};
use play::Play;
use sheet::Sheet;
use sound::Hit;
use toy_kit::{Ctx, Phase as Touch, PointerEvent, Synth, Toy};

/// Where it is: Lancaster County, Pennsylvania, by Intercourse (lon, lat).
pub const PLACE: (f64, f64) = (-76.10, 40.04);

/// Plates a second (the wheel's turn), and with Reduce Motion.
const PLATES: f64 = 8.0;
const PLATES_STILL: f64 = 4.0;
/// A touch this near a peg (points) drives it.
const NEAR_PEG: f64 = 36.0;

pub struct Barn {
    play: Play,
    sound: sound::Sound,
    lantern: draw::Lantern,
    sheet: Sheet,
    screen: [u32; 2],
    ppp: f64,
    /// angles shown, and as the last plate had them
    th: [f32; 2],
    th_plate: [f32; 2],
    heaved: [f64; 2],
    heaved_by: [u8; 2],
    strikes: Vec<(u8, u8, f64)>,
    call_t: f64,
    plate: i64,
    /// the plate put together, and the one exposed on the GPU (the held picture's is its own)
    composed: Option<i64>,
    exposed: Option<i64>,
    land: [f32; 4],
    /// when the last plate came in (for the ratchet's jerk)
    came: f64,
    bells: u32,
    bell_t: f64,
    nail_t: f64,
    hoof_t: f64,
    rising: f32,
    /// the step of the work between lifts last heard
    work_k: i64,
    t: f64,
    still: bool,
}

impl Barn {
    fn k(&self) -> f64 {
        f64::from(self.lantern.size[0]) / f64::from(self.screen[0].max(1))
    }

    /// A point in the picture (exposure pixels) as the screen's points.
    fn pt(&self, p: [f32; 2]) -> [f64; 2] {
        let k = self.k() * self.ppp;
        [f64::from(p[0]) / k, f64::from(p[1]) / k]
    }

    fn look(&self) -> scene::Look<'_> {
        Barn::look_of(
            &self.play,
            &self.strikes,
            [self.th, self.th_plate],
            self.heaved,
            self.heaved_by,
            self.t,
            self.call_t,
        )
    }

    fn look_of<'a>(
        play: &'a Play,
        strikes: &'a [(u8, u8, f64)],
        th: [[f32; 2]; 2],
        heaved: [f64; 2],
        heaved_by: [u8; 2],
        t: f64,
        call_t: f64,
    ) -> scene::Look<'a> {
        let since = t - call_t;
        scene::Look {
            game: &play.game,
            rules: play.rules,
            crews: &play.crews,
            me: play.me,
            together: play.crews.len() > 1,
            yard: &play.yard,
            th: th[0],
            th_was: th[1],
            t,
            heaved,
            heaved_by,
            strikes,
            call: if (0.0..0.35).contains(&since) {
                1.0
            } else {
                0.15
            },
        }
    }

    /// Where each peg of the laid bent is, in points.
    fn pegs_at(&self) -> Vec<[f64; 2]> {
        let look = self.look();
        let pose = scene::work_pose(&look, [0.0; 2]);
        (0..PEGS)
            .filter_map(|i| self.sheet.cam.project(frame::peg_world(&pose, i)))
            .map(|p| self.pt([p[0], p[1]]))
            .collect()
    }

    fn pan_of(side: u8) -> f32 {
        if side == 0 {
            -0.55
        } else {
            0.55
        }
    }

    /// What the game did, to the eye and the ear.
    fn heard(&mut self, ctx: &mut Ctx) {
        let evs: Vec<Ev> = self.play.take_events().collect();
        for e in evs {
            match e {
                Ev::Call(_) => {
                    self.call_t = self.t;
                    self.sound.hit(Hit::Call);
                }
                Ev::Heave { by, side, good, .. } => {
                    let s = usize::from(side.min(1));
                    self.heaved[s] = self.t;
                    self.heaved_by[s] = by;
                    self.sound.hit(Hit::Heave {
                        voice: if usize::from(by) < SEATS {
                            by
                        } else {
                            NEIGHBOURS
                        },
                        pan: Barn::pan_of(side),
                        good,
                    });
                }
                Ev::Peg { i, by } => {
                    if self.strikes.len() >= 12 {
                        self.strikes.remove(0);
                    }
                    self.strikes.push((i, by, self.t));
                    let pan = (f32::from(i) / (PEGS - 1) as f32) * 1.2 - 0.6;
                    self.sound.hit(Hit::Peg { i, voice: by, pan });
                }
                Ev::Bind { side } => self.sound.hit(Hit::Bind {
                    pan: Barn::pan_of(side),
                }),
                Ev::Slip => {
                    self.sound.hit(Hit::Slip);
                    if !self.still {
                        ctx.haptic();
                    }
                }
                Ev::Stood => self.sound.hit(Hit::Stood),
                Ev::Brace => {
                    self.sound.hit(Hit::Nail { pan: -0.5 });
                    self.nail_t = self.t + 0.4;
                }
                Ev::Stage(Stage::Photo) => {
                    self.bells = 6;
                    self.bell_t = self.t + 0.6;
                }
                Ev::Stage(_) | Ev::Bell | Ev::Day => {}
            }
        }
        if self.nail_t > 0.0 && self.t >= self.nail_t {
            self.nail_t = 0.0;
            self.sound.hit(Hit::Nail { pan: -0.5 });
        }
        if self.bells > 0 && self.t >= self.bell_t {
            self.bells -= 1;
            self.bell_t = self.t + 0.85;
            self.sound.hit(Hit::Bell);
        }
        self.strikes.retain(|s| self.t - s.2 < 2.0);
    }

    /// The work between the lifts, heard: each timber carried out and set down with the carriers' "ho",
    /// and the plates and rafters going up with mallets driving their pins.
    fn work(&mut self) {
        let g = &self.play.game;
        let k = match g.stage {
            Stage::Lay => (g.since / game::LAY * frame::TIMBER_COUNT as f64) as i64,
            Stage::Plates => 100 + (g.since / 0.3) as i64,
            _ => -1,
        };
        if k == self.work_k {
            return;
        }
        self.work_k = k;
        if k < 0 {
            return;
        }
        let pan = (game::hash(k as u64, 3) as f32 - 0.5) * 1.2;
        if k < 100 {
            self.sound.hit(Hit::Timber { pan });
            self.sound.hit(Hit::Heave {
                voice: NEIGHBOURS,
                pan,
                good: true,
            });
        } else if k % 3 == 0 {
            self.sound.hit(Hit::Timber { pan });
        } else {
            self.sound.hit(Hit::Peg {
                i: (k % PEGS as i64) as u8,
                voice: NEIGHBOURS,
                pan,
            });
        }
    }

    /// Hooves while a friend's buggy is on the lane.
    fn hooves(&mut self) {
        let moving = self.play.yard.iter().any(|c| {
            let a = match c.went {
                None => self.t - c.came,
                Some(w) => self.t - w - 2.8,
            };
            (0.0..if c.went.is_some() { 4.0 } else { 3.0 }).contains(&a)
        });
        if moving && self.t >= self.hoof_t {
            self.hoof_t = self.t + 0.19;
            let k = (self.t * 5.3).sin() as f32;
            self.sound.hit(Hit::Hoof {
                pan: 0.6 + 0.2 * k,
                vel: 0.7 + 0.3 * k.abs(),
            });
        }
    }

    /// How dark the hall goes between days, and the evening's dimming.
    fn fades(&self) -> (f32, f32) {
        let g = &self.play.game;
        let between = match g.stage {
            Stage::Dinner => ((g.since - 4.5) / 1.5).clamp(0.0, 1.0) as f32,
            Stage::Lay if g.bent == 0 && g.clock < 1.0 => (1.0 - g.since).clamp(0.0, 1.0) as f32,
            _ => 0.0,
        };
        let dusk = ((g.hour() - 16.5) / 3.0).clamp(0.0, 1.0) as f32;
        (between, dusk)
    }

    /// The plate's picture put together, as the scene stands as it comes into the wheel (in the update, so
    /// what a plate shows never depends on when it is drawn).
    fn compose(&mut self) {
        let look = Barn::look_of(
            &self.play,
            &self.strikes,
            [self.th, self.th_plate],
            self.heaved,
            self.heaved_by,
            self.t,
            self.call_t,
        );
        scene::compose(&mut self.sheet, &look);
        let (_, dusk) = self.fades();
        let land = [
            self.play.game.hour() as f32,
            (self.play.game.day % 97) as f32 * 0.37,
            dusk * 0.8,
            0.0,
        ];
        self.land = land;
        self.th_plate = self.th;
        self.came = self.t;
    }
}

impl Toy for Barn {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let screen = [ctx.width.max(1), ctx.height.max(1)];
        let lantern = draw::Lantern::new(&ctx.gpu, screen);
        let s = lantern.size;
        let play = Play::new();
        let th = play.game.th;
        Ok(Barn {
            play,
            sound: sound::Sound::default(),
            sheet: Sheet::new(s[0] as f32, s[1] as f32, ctx.ppp as f32),
            lantern,
            screen,
            ppp: ctx.ppp,
            th,
            th_plate: th,
            heaved: [-10.0; 2],
            heaved_by: [NEIGHBOURS; 2],
            strikes: Vec::with_capacity(12),
            call_t: -10.0,
            plate: 0,
            composed: None,
            exposed: None,
            land: [8.0, 0.0, 0.0, 0.0],
            came: 0.0,
            bells: 0,
            bell_t: 0.0,
            nail_t: 0.0,
            hoof_t: 0.0,
            rising: 0.0,
            work_k: -1,
            t: 0.0,
            still: ctx.reduce_motion,
        })
    }

    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.lantern.ready()
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.screen = [ctx.width.max(1), ctx.height.max(1)];
        self.ppp = ctx.ppp;
        self.lantern = draw::Lantern::new(&ctx.gpu, self.screen);
        let s = self.lantern.size;
        self.sheet = Sheet::new(s[0] as f32, s[1] as f32, ctx.ppp as f32);
        self.exposed = None;
        self.compose();
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.still = ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        if e.phase != Touch::Down {
            return;
        }
        let stage = self.play.game.stage;
        match stage {
            Stage::Peg => {
                let at = self.pegs_at();
                let near = (0..at.len())
                    .filter(|&i| self.play.game.pegs[i] == game::NONE)
                    .map(|i| (i, (at[i][0] - e.x).hypot(at[i][1] - e.y)))
                    .min_by(|a, b| a.1.total_cmp(&b.1));
                if let Some((i, d)) = near {
                    if d < NEAR_PEG && self.play.peg(&mut ctx.together, i) {
                        ctx.haptic();
                    }
                }
            }
            Stage::Raise if self.play.heave(&mut ctx.together) == Some(true) => ctx.haptic(),
            _ => {}
        }
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        self.t = t;
        self.play.update(&mut ctx.together, t, dt);
        self.heard(ctx);
        self.hooves();
        self.work();
        let g = &self.play.game;
        let before = self.th;
        if g.stage == Stage::Raise || g.stage == Stage::Plumb {
            let k = (dt as f32 * 14.0).min(1.0);
            for s in 0..2 {
                self.th[s] += (g.th[s] - self.th[s]) * k;
            }
        } else {
            self.th = g.th;
        }
        let r = ((self.th[0] - before[0]).max(0.0) + (self.th[1] - before[1]).max(0.0))
            / (dt as f32).max(1e-3);
        self.rising += (r - self.rising) * (dt as f32 * 6.0).min(1.0);
        let (_, dusk) = self.fades();
        let photo = g.stage == Stage::Photo;
        self.sound.0.rising.set(self.rising);
        self.sound.0.still.set(if photo { 1.0 } else { 0.0 });
        self.sound.0.dusk.set(dusk);
        let rate = if self.still { PLATES_STILL } else { PLATES };
        let p = (t * rate).floor() as i64;
        if p != self.plate {
            self.plate = p;
            if !photo {
                self.sound.hit(Hit::Click);
            }
        }
        // the held picture is one plate, put together as the stage begins
        let key = if photo {
            -1 - i64::from(self.play.game.day)
        } else {
            self.plate
        };
        if self.composed != Some(key) {
            self.compose();
            self.composed = Some(key);
        }
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        let photo = self.play.game.stage == Stage::Photo;
        if self.composed.is_none() {
            self.compose();
            self.composed = Some(i64::MIN);
        }
        if self.exposed != self.composed {
            self.lantern.expose(&ctx.gpu, &self.sheet, self.land);
            self.exposed = self.composed;
        }
        let (between, _) = self.fades();
        let since = (self.t - self.came) as f32;
        let k = if self.still || photo { 0.0 } else { 1.0 };
        // the pawl's jerk as the wheel brings the plate in, and the shutter just opening
        let jerk = (1.8 * self.ppp as f32) * (-since / 0.03).exp() * k;
        let dim = 0.05 * (-since / 0.025).exp() * k;
        let slot = if photo {
            0.0
        } else {
            self.plate.rem_euclid(16) as f32
        };
        let p = [
            jerk,
            dim,
            slot,
            self.ppp as f32,
            self.play.game.hour() as f32,
            if photo { 1.0 } else { 0.0 },
            between,
            0.0,
        ];
        self.lantern
            .project(&ctx.gpu, target, [ctx.width, ctx.height], self.t as f32, p);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn together(&self) -> Option<toy_kit::together::Together> {
        Some(toy_kit::together::Together::new("barnraising", 4))
    }

    fn save(&self) -> Option<String> {
        let g = &self.play.game;
        Some(format!(
            "{} {}",
            g.day,
            g.best.map_or(-1.0, |b| (b * 10.0).round() / 10.0)
        ))
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        let v: Vec<f64> = saved
            .split_whitespace()
            .filter_map(|s| s.parse().ok())
            .filter(|x: &f64| x.is_finite())
            .collect();
        if let [day, best] = v[..] {
            self.play.game.day = day.clamp(0.0, 1.0e6) as u32;
            self.play.game.best = (0.0..1.0e6)
                .contains(&best)
                .then_some((best * 10.0).round() / 10.0);
        }
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let mut out: Vec<(String, [f64; 2])> = self
            .pegs_at()
            .into_iter()
            .enumerate()
            .map(|(i, p)| (format!("peg{i}"), p))
            .collect();
        // the plans' fingers pin the inner pegs, on the screen at any size (the ends can fall past its edges)
        let open: Vec<usize> = self
            .play
            .game
            .open_pegs()
            .filter(|&i| (1..PEGS - 1).contains(&i))
            .collect();
        for (name, i) in [("peg", open.first()), ("pegr", open.last())] {
            // (none open: the floor's middle, where a tap does nothing)
            let p = i
                .and_then(|&i| out.get(i))
                .map(|o| o.1)
                .or_else(|| out.get(1).map(|o| o.1));
            if let Some(p) = p {
                out.push((name.into(), p));
            }
        }
        // the heave: anywhere does; the plans tap the rising bent's top, where it shows
        let look = self.look();
        let pose = scene::work_pose(&look, self.th);
        let top = self
            .sheet
            .cam
            .project(pose.at(0.0, frame::TOP))
            .map(|p| self.pt([p[0], p[1]]));
        let w = f64::from(self.screen[0]) / self.ppp;
        let h = f64::from(self.screen[1]) / self.ppp;
        out.push(("heave".into(), top.unwrap_or([w * 0.5, h * 0.5])));
        out
    }

    fn demo(&self, _ctx: &Ctx) -> Option<toy_kit::info::Demo> {
        words::demo(self)
    }

    fn rules(&self) -> Option<toy_kit::info::Rules> {
        Some(words::rules())
    }

    fn style(&self) -> Option<toy_kit::info::Style> {
        Some(words::style())
    }

    fn museum(&self) -> Vec<toy_kit::info::Exhibit> {
        words::museum()
    }

    fn switches(&self) -> Vec<toy_kit::switches::Switch> {
        toy_kit::switches::Switch::all(&words::RULES, &self.play_on())
    }

    fn set_switch(&mut self, ctx: &mut Ctx, i: usize, on: bool) {
        let r = words::set(&self.play, i, on);
        self.play.set_rules(&mut ctx.together, r);
    }
}

impl Barn {
    fn play_on(&self) -> [bool; 3] {
        let r = self.play.rules;
        [r.call, r.braces, r.pegs]
    }

    /// For the demo: where the next open peg is, and a place to tap the call.
    pub fn demo_points(&self) -> ([f64; 2], [f64; 2]) {
        let w = f64::from(self.screen[0]) / self.ppp;
        let h = f64::from(self.screen[1]) / self.ppp;
        let peg = self
            .play
            .game
            .open_pegs()
            .next()
            .and_then(|i| self.pegs_at().get(i).copied())
            .unwrap_or([w * 0.4, h * 0.5]);
        (peg, [w * 0.5, h * 0.25])
    }
}

toy_kit::ios_shell!(Barn);
