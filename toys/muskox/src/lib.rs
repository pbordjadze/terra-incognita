//! The Muskoxen (a working title): a herd on Dovrefjell, Norway, in winter, closed into a ring, horns out,
//! the calves inside, while wolves circle it (`herd.rs`, `wolves.rs`). You are one of the ring's oxen: drag
//! to turn your horns to a wolf, tap one to charge it; friends each hold another place on their own phones
//! (`room.rs`, `net.rs`), and alone the herd holds the rest. A round ends when the pack's nerve is spent and
//! the wolves leave, or when every calf is gone.
//!
//! It is made as Ivo Caprino's first puppet films were (En dukkedrøm, 1950): figures modelled round and
//! covered in fur fabric and felt, hung on strings from a keyboard and moved live by hand (`puppet.rs`,
//! `ox_puppet.rs`, `wolf_puppet.rs`, drawn by `felt.rs`), in front of the running camera on a
//! miniature set, cotton-wool snow under studio lamps before a painted cloth of the fjell (`set.wgsl`,
//! `tracks.rs`), filmed on 35 mm colour (`camera.wgsl`). The sound is a Hardanger fiddle and a friend's
//! accordion (`sound.rs`, `fiddle.rs`, `cues.rs`).

pub mod cues;
pub mod felt;
pub mod fiddle;
pub mod herd;
pub mod net;
pub mod ox_puppet;
pub mod puppet;
pub mod room;
pub mod scene;
pub mod sound;
pub mod tracks;
pub mod view;
pub mod wolf_puppet;
pub mod wolves;
pub mod words;

use cues::Who;
use felt::{Felt, Lamps, Parts};
use herd::{ox_at, slot_angle, turn, Kind, Phase, World};
use room::{slot_of, Room};
use scene::{Fx, FX_FOR};
use toy_kit::backdrop::{Backdrop, BackdropParams};
use toy_kit::layer::Layer;
use toy_kit::together::Together;
use toy_kit::{info, Ctx, Phase as Touch, PointerEvent, Synth, Toy};
use view::View;

/// Where it is: Dovrefjell, near Kongsvoll (lon, lat).
pub const PLACE: (f64, f64) = (9.6, 62.3);
/// Frames a second, as the film was shot.
const FRAMES: f64 = 24.0;
/// The most who play at once.
const MOST: u8 = 4;
/// A touch shorter than this, and moved less than `SLOP` points, is a tap (s).
const TAP: f64 = 0.3;
const SLOP: f64 = 14.0;
/// The key lamp's direction (from the left, high, a little in front).
const KEY: [f64; 3] = [-0.55, 0.62, -0.38];

struct Finger {
    id: u64,
    t0: f64,
    from: [f64; 2],
    moved: f64,
}

pub struct Muskox {
    world: World,
    shown: World,
    room: Room,
    view: View,
    parts: Parts,
    felt: Felt,
    stage: Layer,
    set: Backdrop,
    camera: Backdrop,
    tracks: tracks::Tracks,
    sound: sound::Sound,
    fx: Vec<Fx>,
    finger: Option<Finger>,
    /// When this follower played its own charge at the touch (the keeper's word of it is then not played).
    own_charge: Option<f64>,
    t: f64,
    round: u32,
    size: [u32; 2],
    ppp: f64,
    still: bool,
}

const SET: &str = include_str!("set.wgsl");
const CAMERA: &str = include_str!("camera.wgsl");

impl Muskox {
    fn pan(&self, at: [f64; 2]) -> f32 {
        match self.view.project([at[0], 0.0, at[1]]) {
            Some((s, _)) => ((s[0] / self.view.w) * 2.0 - 1.0).clamp(-1.0, 1.0) as f32 * 0.8,
            None => 0.0,
        }
    }

    fn who(&self, slot: usize) -> Who {
        if slot >= herd::N {
            return Who::Herd;
        }
        match self.room.holder(slot, self.world.t) {
            Some(s) if s == self.room.me => Who::Me,
            Some(s) => Who::Friend(s),
            None => Who::Herd,
        }
    }

    /// The world's new events, played once each: their sound, their snow, a player's coloured pool.
    fn happenings(&mut self, ctx: &mut Ctx) {
        let newest = self.world.events.iter().map(|e| e.id).max().unwrap_or(0);
        let fresh: Vec<herd::Event> = self
            .world
            .events
            .iter()
            .filter(|e| e.id > self.room.seen || self.room.seen.wrapping_sub(e.id) > 1 << 20)
            .copied()
            .collect();
        self.room.seen = self.room.seen.max(newest);
        for e in fresh {
            let who = self.who(e.slot as usize);
            if e.kind == Kind::Charge && who == Who::Me {
                if let Some(t0) = self.own_charge.take() {
                    if self.t - t0 < 2.0 {
                        continue;
                    }
                }
            }
            let pan = self.pan(e.at);
            cues::play(&mut self.sound, e.kind, who, pan);
            let seat = match who {
                Who::Me => Some(self.room.me),
                Who::Friend(s) => Some(s),
                Who::Herd => None,
            };
            if matches!(e.kind, Kind::Balk | Kind::Hit | Kind::Breach | Kind::Charge) {
                if self.fx.len() >= 24 {
                    self.fx.remove(0);
                }
                self.fx.push(Fx {
                    at: e.at,
                    t0: self.t,
                    kind: e.kind,
                    seat: if e.kind == Kind::Breach { None } else { seat },
                });
            }
            if who == Who::Me && matches!(e.kind, Kind::Hit | Kind::Balk | Kind::Warn) {
                ctx.feel(toy_kit::Haptic::Firm);
            }
            if e.kind == Kind::Round {
                self.tracks.snowfall();
            }
        }
        self.fx.retain(|f| self.t - f.t0 < FX_FOR);
    }

    /// A follower's own charge, seen and heard at the touch, before the keeper's world comes back with it.
    fn played_at_once(&mut self) {
        let k = slot_of(self.room.me);
        let at = ox_at(k, &self.world.oxen[k]);
        let pan = self.pan(at);
        cues::play(&mut self.sound, Kind::Charge, Who::Me, pan);
        if self.fx.len() >= 24 {
            self.fx.remove(0);
        }
        self.fx.push(Fx {
            at,
            t0: self.t,
            kind: Kind::Charge,
            seat: Some(self.room.me),
        });
        self.own_charge = Some(self.t);
    }

    /// Friends coming and going, heard on every phone as the world says it.
    fn arrivals(&mut self) {
        for s in 0..net::SEATS {
            let here = self.room.seats[s].here;
            if here != self.room.was[s] {
                self.room.was[s] = here;
                if s != self.room.me || !here {
                    let at = ox_at(slot_of(s), &self.world.oxen[slot_of(s)]);
                    let pan = self.pan(at);
                    cues::arrive(&mut self.sound, s, here, pan);
                }
            }
        }
    }

    /// How tight the ring is held: wolves near and staring, for the drone.
    fn tension(&self) -> f32 {
        if self.world.phase != Phase::Siege {
            return 0.0;
        }
        let mut t: f64 = 0.0;
        for w in &self.world.pack.w {
            let r = w.at[0].hypot(w.at[1]);
            let near = (1.0 - (r - 3.5) / 4.0).clamp(0.0, 1.0);
            let k = match w.state {
                wolves::State::Stare | wolves::State::Run => 1.0,
                _ => 0.55,
            };
            t = t.max(near * k);
        }
        t as f32
    }

    /// My ox turns toward the point under the finger.
    fn aim_at(&mut self, ctx: &mut Ctx, p: [f64; 2]) -> Option<f64> {
        let g = self.view.ground([p[0] * self.ppp, p[1] * self.ppp])?;
        let k = slot_of(self.room.me);
        let at = ox_at(k, &self.world.oxen[k]);
        let b = herd::bearing(at, g);
        self.room.steer(&mut ctx.together, &mut self.world, Some(b));
        Some(turn(slot_angle(k), b))
    }

    fn lamps(&self) -> (f64, f64) {
        // the payoff: the lamps come up and the low sun warms; a splice dips them for a moment
        let w = &self.shown;
        let up = if w.phase == Phase::Won {
            // slowly, so the light swells rather than flashes
            let a = (w.pt / 3.0).min(1.0);
            let b = ((w.pt - herd::WON_FOR + 2.0) / 2.0).clamp(0.0, 1.0);
            a * a * (3.0 - 2.0 * a) * (1.0 - b * b * (3.0 - 2.0 * b))
        } else {
            0.0
        };
        let since = self.t - self.room.splice;
        let dip = if (0.0..0.6).contains(&since) {
            1.0 - 0.75 * (1.0 - since / 0.6) * (1.0 - since / 0.6)
        } else {
            1.0
        };
        (up, dip)
    }

    fn draw_stage(&mut self, ctx: &mut Ctx, frame_t: f64) {
        let (up, _) = self.lamps();
        let light = self.view.light(KEY);
        let warm = 0.35 + 0.65 * up;
        let lamps = Lamps {
            light: [light[0] as f32, light[1] as f32, light[2] as f32],
            key: [
                (1.05 + 0.25 * up) as f32,
                (0.98 + 0.12 * up - 0.06 * warm) as f32,
                (0.9 - 0.1 * warm) as f32,
            ],
            fill: [0.36, 0.42, 0.58],
        };
        self.parts.clear();
        let shade = [-KEY[0] / KEY[1], -KEY[2] / KEY[1]];
        let mut m = puppet::Maker {
            view: &self.view,
            parts: &mut self.parts,
            shade,
        };
        scene::build(&mut m, &self.shown, &self.room, &self.fx, self.t);
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.tracks.draw(&ctx.gpu, &mut enc);
        let params = BackdropParams {
            time: frame_t as f32,
            scale: 1.0,
            center: [0.0, 0.0],
            p: [
                (frame_t % 1000.0) as f32,
                (frame_t * FRAMES % 100_000.0) as f32,
                (1.0 + 0.3 * up) as f32,
                if self.still { 1.0 } else { 0.0 },
                self.ppp as f32,
                1.0,
                warm as f32,
                0.0,
            ],
        };
        self.set
            .render(&ctx.gpu, &mut enc, &self.stage.view, self.size, &params);
        self.felt.draw(
            &ctx.gpu,
            &mut enc,
            &self.stage.view,
            self.size,
            self.ppp,
            frame_t,
            &lamps,
            &mut self.parts,
        );
        ctx.gpu.queue.submit([enc.finish()]);
    }
}

impl Toy for Muskox {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let size = [ctx.width.max(1), ctx.height.max(1)];
        let stage = Layer::new(&ctx.gpu, size);
        let tracks = tracks::Tracks::new(&ctx.gpu);
        let set = Backdrop::textured(&ctx.gpu, "muskox set", SET, &tracks.map.view);
        let camera = Backdrop::textured(&ctx.gpu, "muskox camera", CAMERA, &stage.view);
        let world = World::new(106);
        Ok(Muskox {
            shown: world.clone(),
            world,
            room: Room::new(),
            view: View::new(size[0] as f64, size[1] as f64, ctx.ppp),
            parts: Parts::with_capacity(felt::MOST),
            felt: Felt::new(&ctx.gpu),
            stage,
            set,
            camera,
            tracks,
            sound: sound::Sound::default(),
            fx: Vec::with_capacity(24),
            finger: None,
            own_charge: None,
            t: 0.0,
            round: 1,
            size,
            ppp: ctx.ppp,
            still: ctx.reduce_motion,
        })
    }

    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        let a = self.set.ready();
        let b = self.camera.ready();
        let c = self.felt.ready();
        a && b && c
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size = [ctx.width.max(1), ctx.height.max(1)];
        self.ppp = ctx.ppp;
        self.stage = Layer::new(&ctx.gpu, self.size);
        self.camera = Backdrop::textured(&ctx.gpu, "muskox camera", CAMERA, &self.stage.view);
        self.view = View::new(self.size[0] as f64, self.size[1] as f64, self.ppp);
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.still = ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        if !(e.x.is_finite() && e.y.is_finite()) {
            return;
        }
        let p = [e.x, e.y];
        match e.phase {
            Touch::Down => {
                self.finger = Some(Finger {
                    id: e.id,
                    t0: if e.t.is_finite() { e.t } else { self.t },
                    from: p,
                    moved: 0.0,
                });
                if let Some(off) = self.aim_at(ctx, p) {
                    let k = slot_of(self.room.me);
                    let pan = self.pan(ox_at(k, &self.world.oxen[k]));
                    cues::touch(&mut self.sound, off, pan);
                }
                ctx.haptic();
            }
            Touch::Move => {
                if let Some(f) = self.finger.as_mut().filter(|f| f.id == e.id) {
                    f.moved = f.moved.max((p[0] - f.from[0]).hypot(p[1] - f.from[1]));
                    self.aim_at(ctx, p);
                }
            }
            Touch::Up | Touch::Cancel => {
                let Some(f) = self.finger.take().filter(|f| f.id == e.id) else {
                    return;
                };
                let t = if e.t.is_finite() { e.t } else { self.t };
                let tap = e.phase == Touch::Up && t - f.t0 < TAP && f.moved < SLOP;
                if tap {
                    if let Some(g) = self.view.ground([p[0] * self.ppp, p[1] * self.ppp]) {
                        let went = self.room.charge(&mut ctx.together, &mut self.world, g);
                        if went && !self.room.keeper {
                            self.played_at_once();
                        }
                    }
                }
                self.room.steer(&mut ctx.together, &mut self.world, None);
            }
        }
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        let t = if t.is_finite() { t } else { self.t };
        let dt = if dt.is_finite() {
            dt.clamp(0.0, 0.1)
        } else {
            0.0
        };
        self.t = t;
        self.room.run(&mut ctx.together, &mut self.world, t, dt);
        let k = if self.room.keeper {
            1.0
        } else {
            1.0 - (-dt * 14.0).exp()
        };
        room::ease(&mut self.shown, &self.world, k);
        self.happenings(ctx);
        self.arrivals();
        if self.world.round != self.round {
            self.round = self.world.round;
        }
        self.sound.drone(self.tension());
        self.sound.tick(t);
        self.tracks.step(&self.shown);
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        // the camera's shutter: the world as it was at this frame's moment, 24 a second
        let frame = (self.t * FRAMES).floor();
        self.draw_stage(ctx, frame / FRAMES);
        let (up, dip) = self.lamps();
        let k = if self.still { 0.0 } else { 1.0 };
        let flicker = 1.0 + 0.045 * k * (((frame * 12.9898).sin() * 43758.5453).fract() - 0.5);
        let params = BackdropParams {
            time: self.t as f32,
            scale: 1.0,
            center: [0.0, 0.0],
            p: [
                (frame % 100_000.0) as f32,
                flicker as f32,
                ((1.0 + 0.1 * up) * dip) as f32,
                if self.still { 1.0 } else { 0.0 },
                self.ppp as f32,
                0.0,
                0.0,
                0.0,
            ],
        };
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.camera
            .render(&ctx.gpu, &mut enc, target, [ctx.width, ctx.height], &params);
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn together(&self) -> Option<Together> {
        Some(Together::new("muskox", MOST))
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let mut out = Vec::new();
        let pt = |p: [f64; 2]| [p[0] / self.ppp, p[1] / self.ppp];
        for (i, w) in self.shown.pack.w.iter().enumerate() {
            if let Some((s, _)) = self.view.project([w.at[0], 0.4, w.at[1]]) {
                out.push((format!("wolf{i}"), pt(s)));
            }
        }
        let k = slot_of(self.room.me);
        let at = ox_at(k, &self.shown.oxen[k]);
        if let Some((s, _)) = self.view.project([at[0], 0.6, at[1]]) {
            out.push(("me".to_string(), pt(s)));
        }
        // the wolf nearest in front of my ox, where a tap would charge it
        let a = slot_angle(k);
        let near = self
            .shown
            .pack
            .w
            .iter()
            .filter(|w| wolves::shown(w) && turn(a, herd::bearing(at, w.at)).abs() < 1.4)
            .min_by(|x, y| herd::dist(x.at, at).total_cmp(&herd::dist(y.at, at)))
            .map(|w| w.at)
            .unwrap_or([at[0] + 3.0 * a.cos(), at[1] + 3.0 * a.sin()]);
        if let Some((s, _)) = self.view.project([near[0], 0.0, near[1]]) {
            out.push(("near".to_string(), pt(s)));
        }
        let a = slot_angle(k);
        let ahead = [at[0] + 3.0 * a.cos(), at[1] + 3.0 * a.sin()];
        for (name, off) in [("ahead", 0.0), ("left", -0.9), ("right", 0.9)] {
            let b = a + off;
            let p = [at[0] + 3.0 * b.cos(), at[1] + 3.0 * b.sin()];
            let p = if off == 0.0 { ahead } else { p };
            if let Some((s, _)) = self.view.project([p[0], 0.0, p[1]]) {
                out.push((name.to_string(), pt(s)));
            }
        }
        out
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let named = self.anchors();
        let get = |n: &str| named.iter().find(|(k, _)| k == n).map(|(_, p)| *p);
        let (l, r, a) = (get("left")?, get("right")?, get("ahead")?);
        Some(info::Demo::new(
            words::DEMO,
            vec![
                info::Stroke::drag(0.3, 1.4, l, r),
                info::Stroke::drag(1.9, 0.9, r, a),
                info::Stroke::tap(3.2, a),
            ],
        ))
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(words::rules())
    }

    fn style(&self) -> Option<info::Style> {
        Some(words::style())
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        words::museum()
    }

    fn switches(&self) -> Vec<toy_kit::switches::Switch> {
        toy_kit::switches::Switch::all(&herd::RULES, &self.world.on)
    }

    fn set_switch(&mut self, ctx: &mut Ctx, i: usize, on: bool) {
        self.room.switch(&mut ctx.together, &mut self.world, i, on);
    }
}

toy_kit::ios_shell!(Muskox);
