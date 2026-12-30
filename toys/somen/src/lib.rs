//! Sōmen (a working title): nagashi-sōmen at Takachiho, Miyazaki, where noodles have run down split bamboo
//! in the falls' cold water since 1955 (`flume.rs`). Tilt the phone (or drag) and the flume tilts with it:
//! steeper runs faster. Four guests reach in with chopsticks and catch whatever passes them slowly enough;
//! the guest with the emptiest bowl holds it up for the next bundle, so the game is to rush each bundle past
//! the others and slow it for them. Five bundles a round; how much of each reached its guest fills a small
//! bowl on the player's tray, counted at the front, then kept at a guest's feet in the player's own pattern, and
//! the phone goes to the next. Left alone, the flume plays itself. Drawn on cels over a painted ground and
//! photographed in black and white as Masaoka's studio made *Kumo to Chūrippu* (`cels.rs`, `bamboo.rs`,
//! `people.rs`, `faces.rs`, `stage.rs`), heard as its prescored music was (`sound.rs`).

pub mod bamboo;
pub mod cels;
pub mod faces;
pub mod flume;
pub mod level;
pub mod look;
pub mod people;
mod sound;
pub mod stage;
pub mod trays;
mod words;

use flume::{Flume, Phase, BUNDLES, PLAYERS, RULES, SHOWN};
use look::View;
use std::sync::Arc;
use toy_kit::chrome::Haptic;
use toy_kit::switches::Switch;
use toy_kit::{info, Ctx, Phase as Touch, PointerEvent, Toy};

/// Where it is: Takachiho Gorge, Miyazaki, Japan (lon, lat).
pub const PLACE: (f64, f64) = (131.31, 32.70);
pub const SEED: u64 = 0x50_4E_E5;
/// Drawings a second (shot on twos at 24 frames).
const DRAWINGS_HZ: f64 = 12.0;
/// The flume run before the first frame (s), so it opens mid-bundle.
pub const OPENING: f64 = 11.0;
/// A finished tray's bowls are shown one at a time, this far apart (s), after this long.
pub(crate) const REVEAL_EVERY: f64 = 0.38;
pub(crate) const REVEAL_FROM: f64 = 0.5;

pub struct Somen {
    flume: Flume,
    stage: stage::Stage,
    view: View,
    /// The phone's lean, from its level.
    level: level::Level,
    /// A finger down (its id, where it went down, the control then) and the control a finger left.
    finger: Option<(u64, f64, f64)>,
    touch_u: Option<f64>,
    t: f64,
    origin: Option<f64>,
    drawing: i64,
    ears: Arc<sound::Ears>,
    /// What the flume had done when last heard: drops, snaps, mouthfuls, the score, the tub, rounds.
    heard: [f64; 6],
    revealed: usize,
    /// The asker's mouthfuls eaten by others, and the bowls landed on the stack, when last heard.
    heard_stolen: u32,
    heard_landed: usize,
}

impl Somen {
    /// The control now (-1 flattest .. 1 steepest), and whether a player moved it.
    fn control(&mut self, ctx: &Ctx, dt: f64) -> (f64, bool) {
        let mut moved = false;
        let mut lean_u = None;
        if let Some(g) = ctx.sensors.downhill().filter(|g| g[0].is_finite()) {
            let l = self
                .level
                .lean(g[0], self.t, dt, self.flume.player.is_none());
            let (u, m) = level::control(l);
            lean_u = Some(u);
            moved = m;
        }
        // a finger down always wins over the lean
        if let Some((_, _, u)) = self.finger {
            return (u, true);
        }
        if let Some(u) = lean_u {
            if lean_u.is_some_and(|u| u != 0.0) || self.touch_u.is_none() {
                self.touch_u = None;
                return (u, moved);
            }
        }
        (self.touch_u.unwrap_or(0.0), false)
    }

    /// The flume's events, heard and felt.
    fn events(&mut self, ctx: &mut Ctx) {
        let f = &self.flume;
        let snaps: u32 = f.guests.iter().map(|g| g.snaps).fold(0, u32::wrapping_add);
        let eaten: u32 = f.guests.iter().map(|g| g.eaten).fold(0, u32::wrapping_add);
        let now = [
            f.drops as f64,
            snaps as f64,
            eaten as f64,
            f.score() as f64,
            f.tub as f64,
            f.rounds as f64,
        ];
        let e = &self.ears;
        let bumps = [&e.drop, &e.snap, &e.catch, &e.asked, &e.tub, &e.ended];
        for i in 0..6 {
            if now[i] != self.heard[i] {
                // (a score that falls is a new round's, not a mouthful for the asker)
                if i != 3 || now[i] > self.heard[i] {
                    sound::Ears::bump(bumps[i]);
                }
                if i == 3 && now[i] > self.heard[i] && f.player.is_some() {
                    ctx.feel(Haptic::Tick);
                }
                if i == 5 {
                    ctx.feel(Haptic::Thud);
                    self.revealed = 0;
                    // a lean held from the round just played is not the next player's
                    self.level.retake(self.t);
                }
            }
        }
        self.heard = now;
        if f.stolen != self.heard_stolen {
            self.heard_stolen = f.stolen;
            if f.player.is_some() {
                sound::Ears::bump(&e.stolen);
            }
        }
        let landed = trays::landed(f);
        if landed != self.heard_landed {
            if landed > self.heard_landed && f.player.is_some() {
                sound::Ears::bump(&e.bowl);
                e.bowl_n.set(landed as f32);
                ctx.feel(Haptic::Soft);
            }
            self.heard_landed = landed;
        }
        if let Phase::Shown(at) = f.phase {
            let age = f.t - at;
            let n = (((age - REVEAL_FROM) / REVEAL_EVERY).floor() + 1.0).clamp(0.0, BUNDLES as f64)
                as usize;
            if n > self.revealed {
                self.revealed = n;
                let fill = f
                    .player
                    .and_then(|p| f.marks[p])
                    .map(|m| m.fills[n - 1])
                    .unwrap_or(0.0);
                e.reveal_fill.set(fill);
                sound::Ears::bump(&e.reveal);
                if fill >= flume::BOWL {
                    ctx.feel(Haptic::Soft);
                }
            }
        }
        let w = (f.water - flume::water_speed(flume::FLAT, true))
            / (flume::water_speed(flume::STEEP, true) - flume::water_speed(flume::FLAT, true));
        e.water.set(w.clamp(0.0, 1.0) as f32);
    }

    /// Paints the drawing's cels.
    fn cels(&mut self) {
        let f = &self.flume;
        let v = &self.view;
        let m = cels::Moment {
            t: self.t,
            drawing: self.drawing,
        };
        let mut b = cels::Brush {
            p: &mut self.stage.painter,
            k: self.stage.k,
            pass: cels::Pass::Both,
        };
        bamboo::stands(&mut b, v, f);
        people::bodies(&mut b, v, f, m);
        bamboo::trough_back(&mut b, v, f, m);
        cels::noodles(&mut b, v, f);
        bamboo::trough_front(&mut b, v, f);
        people::arms(&mut b, v, f, m);
        cels::spout_and_server(&mut b, v, f, m);
        cels::tub(&mut b, v, f, m);
        trays(&mut b, v, f, self.revealed, m);
    }
}

/// The players' stacks on the boards: the one being played raised, its bowls landing as bundles feed their
/// askers; a finished one brought forward to the front of the boards, its bowls set on it one by one, then
/// put back.
fn trays(b: &mut cels::Brush, v: &View, f: &Flume, revealed: usize, m: cels::Moment) {
    let shown = match f.phase {
        Phase::Shown(at) => f.player.map(|p| (p, f.t - at)),
        _ => None,
    };
    for p in 0..PLAYERS {
        let (c, half) = v.tray(p);
        if let Some((sp, age)) = shown.filter(|s| s.0 == p) {
            let Some(mk) = f.marks[p] else { continue };
            let (cc, ch) = v.centre();
            let back = ((age - (SHOWN - 0.6)) / 0.6).clamp(0.0, 1.0);
            let grow = (age / 0.3).clamp(0.0, 1.0);
            let k = grow * (1.0 - back);
            let at = [c[0] + (cc[0] - c[0]) * k, c[1] + (cc[1] - c[1]) * k];
            let h = half + (ch - half) * k;
            let n = if back > 0.0 { BUNDLES } else { revealed };
            trays::stack(b, at, h, sp, flume::bowls(&mk.fills[..n]), BUNDLES, None);
            continue;
        }
        if let (Some(pp), Phase::Playing(_)) = (f.player, f.phase) {
            if pp == p {
                let at = [c[0], c[1] - half * 0.1];
                let fly = trays::flight(f).map(|k| {
                    let from = people::bowl_of(v, f, f.last_asker, m);
                    (from, k)
                });
                trays::stack(b, at, half, p, trays::landed(f), 0, fly);
                continue;
            }
        }
        if let Some(mk) = f.marks[p] {
            trays::stack(b, c, half, p, flume::bowls(&mk.fills), 0, None);
        } else if f.player.is_none() && p == f.next {
            // whose turn: the next player's tray, empty, bobbing
            let bob = ((m.drawing as f64) * 0.5).sin().abs() * half * 0.08;
            trays::stack(b, [c[0], c[1] - bob], half, p, 0, 0, None);
        }
    }
}

impl Toy for Somen {
    fn senses(&self) -> toy_kit::Senses {
        // the phone's sideways lean tilts the flume (`Sensors::downhill`)
        toy_kit::Senses {
            shake: false,
            gravity: true,
            field: false,
            heading: false,
        }
    }

    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.stage.ready()
    }

    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let mut flume = Flume::new(SEED);
        for _ in 0..(OPENING * 30.0) as usize {
            let u = flume.pilot();
            flume.step(1.0 / 30.0, u);
        }
        let heard = [0.0; 6];
        let stolen = flume.stolen;
        let mut s = Somen {
            stage: stage::Stage::new(&ctx.gpu, [ctx.width, ctx.height], ctx.ppp),
            view: View { size: ctx.points() },
            flume,
            level: Default::default(),
            finger: None,
            touch_u: None,
            t: 0.0,
            origin: None,
            drawing: -1,
            ears: Default::default(),
            heard,
            revealed: 0,
            heard_stolen: stolen,
            heard_landed: 0,
        };
        let f = &s.flume;
        let eaten: u32 = f.guests.iter().map(|g| g.eaten).sum();
        let snaps: u32 = f.guests.iter().map(|g| g.snaps).sum();
        s.heard = [
            f.drops as f64,
            snaps as f64,
            eaten as f64,
            f.score() as f64,
            f.tub as f64,
            f.rounds as f64,
        ];
        Ok(s)
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.view = View { size: ctx.points() };
        self.stage = stage::Stage::new(&ctx.gpu, [ctx.width, ctx.height], ctx.ppp);
        self.drawing = -1;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        match e.phase {
            Touch::Down => {
                if self.finger.is_some() {
                    return;
                }
                let u = self.touch_u.unwrap_or(0.0);
                self.finger = Some((e.id, e.y, u));
                self.touch_u = Some(u);
                self.flume.claim();
                if self.flume.player.is_some() && matches!(self.flume.phase, Phase::Playing(_)) {
                    self.new_round_level(ctx);
                }
                sound::Ears::bump(&self.ears.knock);
                self.flume.knocked = self.flume.t;
                ctx.feel(Haptic::Tick);
            }
            Touch::Move => {
                if let Some((id, y0, u0)) = self.finger {
                    if id == e.id {
                        let u = self.view.drag(y0, e.y, u0);
                        self.finger = Some((id, y0, u0));
                        self.touch_u = Some(u);
                    }
                }
            }
            _ => {
                if self.finger.is_some_and(|f| f.0 == e.id) {
                    self.finger = None;
                }
            }
        }
    }

    fn synth(&mut self) -> Option<Box<dyn toy_kit::Synth>> {
        Some(Box::new(sound::Sound::new(self.ears.clone())))
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        self.t = t - *self.origin.get_or_insert(t);
        let dt = if dt.is_finite() {
            dt.clamp(0.0, 0.1)
        } else {
            0.0
        };
        let (mut u, moved) = self.control(ctx, dt);
        // the finger's control while it is down
        if let (Some(_), Some(tu)) = (self.finger, self.touch_u) {
            u = tu;
        }
        if moved && self.finger.is_none() {
            // a lean takes the flume: the level it leaned from stays the level
            self.flume.claim();
        }
        if self.flume.player.is_none() && !moved && self.finger.is_none() {
            u = self.flume.pilot();
        }
        self.flume.step(dt, u);
        self.events(ctx);
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        let d = (self.t * DRAWINGS_HZ).floor() as i64;
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        if d != self.drawing {
            self.drawing = d;
            self.cels();
            let h = |k: f64| ((d as f64 * k).sin() * 43758.5).fract() as f32;
            let film = [
                (d % 10_000) as f32,
                (h(1.37) - 0.5) * 0.9,
                (h(2.11) - 0.5) * 0.9,
                1.0 + (h(0.71) - 0.5) * 0.03,
            ];
            let stage = self.view.stage();
            self.stage.shoot(&ctx.gpu, &mut enc, stage, film);
        }
        self.stage
            .show(&ctx.gpu, &mut enc, target, [ctx.width, ctx.height]);
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let (x0, sw) = self.view.stage();
        let y = self.view.h() * 0.62;
        let x = x0 + sw * 0.7;
        Some(info::Demo::new(
            words::DEMO,
            vec![
                info::Stroke::drag(0.4, 1.2, [x, y], [x, y + self.view.h() * 0.12]),
                info::Stroke::drag(2.2, 1.4, [x, y], [x, y - self.view.h() * 0.14]),
            ],
        ))
    }

    fn style(&self) -> Option<info::Style> {
        Some(words::style())
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        words::museum()
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::new(&words::RULES_TEXT, ""))
    }

    fn switches(&self) -> Vec<Switch> {
        Switch::all(&RULES, &self.flume.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(o) = self.flume.on.get_mut(i) {
            *o = on;
        }
    }

    fn save(&self) -> Option<String> {
        Some(words::save(&self.flume))
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        words::restore(&mut self.flume, saved);
    }
}

impl Somen {
    /// A new round: the phone's lean as it is held now is level, and a touch's setting is forgotten.
    fn new_round_level(&mut self, ctx: &Ctx) {
        self.level.retake(self.t);
        let _ = ctx;
        if self.finger.is_none() {
            self.touch_u = None;
        }
    }
}

toy_kit::ios_shell!(Somen);
