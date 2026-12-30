//! Fog Beetle (a working title): the fog-basking beetle on a dune by Gobabeb, in the Namib (`dune.rs`).
//! Before dawn the fog blows in and the beetle stands on the crest on its head into the wind; the fog's
//! drops gather on its back as beads and run down to its mouth once its back is steep enough, until the
//! sun burns the fog off. Tilt the phone (or drag up) to tip it: level, it drinks almost nothing; too steep
//! in a gust, it tumbles down the slip face. When the fog has gone it comes forward, its belly as full as it
//! drank, and is kept at the dune's foot, its joints in its player's enamel, and the next morning is the next player's.
//! Left alone, it plays its own mornings. A puppet film photographed a frame at a time (`set.wgsl`,
//! `puppet.rs`), heard on an accordion (`sound.rs`).

pub mod dune;
pub mod puppet;
mod sound;
mod words;

use dune::{Bead, Dune, Mote, Phase, BEADS, MOTES, RULES};
use std::sync::Arc;
use toy_kit::backdrop::{Backdrop, BackdropParams};
use toy_kit::chrome::Haptic;
use toy_kit::paint::Painter;
use toy_kit::switches::Switch;
use toy_kit::{info, Ctx, Phase as Touch, PointerEvent, Toy};

/// Where it is: Gobabeb, Namibia (lon, lat).
pub const PLACE: (f64, f64) = (15.042, -23.561);
pub const SEED: u64 = 0xF06_BEE7;
/// Photographs a second: the puppet is moved, and the set photographed, this often (on twos, as the
/// Prague studio's puppet films mostly were).
const PHOTOGRAPHS_HZ: f64 = 12.0;
/// The beetle's angle (degrees) for each degree the phone is tipped: a small tilt is enough.
const GAIN: f64 = 1.7;
/// A tip of the phone smaller than this (degrees of the beetle) is a hand's tremble, not a player.
const TREMBLE: f64 = 6.0;
/// How fast the phone's lean taken as level follows it (s): quickly in a round's first second and while
/// the phone is handed on, then slowly, a player shifting on the sofa.
const NEUTRAL_QUICK: f64 = 0.25;
const NEUTRAL_SLOW: f64 = 180.0;
/// A finger's drag up the screen, as a part of its height, that tips the beetle 45°.
const DRAG: f64 = 0.3;
/// How quickly a stance a finger let go of sinks back level (s).
const HELD: f64 = 2.5;
/// The morning run before the first frame (s): it opens on the crest in the fog, beads on its back.
const OPENING: f64 = 9.0;

/// One photograph of the set: everything that moves, as it stood when the shutter opened.
struct Shot {
    pose: puppet::Pose,
    air: puppet::Air,
    motes: [Mote; MOTES],
    beads: [Bead; BEADS],
    sun: f64,
    blown: f64,
    slip: f64,
    catching: f64,
    sip: f64,
    sip_drops: f64,
    pool: f64,
    /// The next gust's front: how long before it reaches the beetle (s), and how strong.
    front: Option<(f64, f64)>,
    number: i64,
}

pub struct FogBeetle {
    dune: Dune,
    set: Backdrop,
    painter: Painter,
    view: puppet::View,
    /// The phone's lean taken as level (sideways), the lean now, and how long since it was taken.
    neutral: Option<f64>,
    lean: f64,
    neutral_age: f64,
    /// A finger down: its id, where it went down (px down the screen) and the angle then.
    finger: Option<(u64, f64, f64)>,
    /// The angle a finger left it at, and the lean then: kept until the phone is tipped from there.
    held: Option<(f64, f64)>,
    asked: f64,
    round: u32,
    seen: [u32; 3],
    shown_at: Option<f64>,
    t: f64,
    origin: Option<f64>,
    shot: Option<Shot>,
    ears: Arc<sound::Ears>,
    last_angle: f64,
}

impl FogBeetle {
    /// The angle asked of the beetle now (degrees, head down positive).
    fn steer(&mut self, ctx: &Ctx, dt: f64) -> f64 {
        let quick = self.neutral_age < 1.0 || matches!(self.dune.phase, Phase::Show(_));
        self.neutral_age += dt;
        let mut tilt = None;
        if let Some(g) = ctx.sensors.downhill() {
            let now = if g[0].is_finite() { g[0] } else { 0.0 };
            let n = *self.neutral.get_or_insert(now);
            let tau = if quick { NEUTRAL_QUICK } else { NEUTRAL_SLOW };
            let n = n + (now - n) * (1.0 - (-dt / tau).exp());
            self.neutral = Some(n);
            self.lean = now - n;
            // left side down puts its head down into the wind (from the left)
            tilt = Some(-self.lean.clamp(-1.0, 1.0).asin().to_degrees() * GAIN);
        }
        // a finger down always wins
        if self.finger.is_some() {
            return self.asked;
        }
        if let Some((angle, lean)) = self.held {
            if (self.lean - lean).abs() * 57.3 * GAIN < TREMBLE || tilt.is_none() {
                // let go, the puppet sinks back level within a few seconds: a stance is held, not set
                let angle = angle * (-dt / HELD).exp();
                self.held = Some((angle, lean));
                return angle;
            }
            self.held = None;
        }
        if let Some(a) = tilt {
            if a.abs() > TREMBLE && !quick {
                self.dune.claim();
            }
            if self.dune.player.is_some() {
                return a;
            }
        }
        if self.dune.player.is_some() {
            // theirs, but nothing moves it: it stands as it was left, level
            return self.asked;
        }
        self.dune.pilot()
    }

    /// What a new morning, a tumble, a payoff are felt as; the level taken again at each morning.
    fn events(&mut self, ctx: &mut Ctx) {
        let d = &self.dune;
        if d.round != self.round {
            self.round = d.round;
            self.neutral = ctx
                .sensors
                .downhill()
                .map(|g| g[0])
                .filter(|g| g.is_finite());
            self.neutral_age = 0.0;
            self.lean = 0.0;
            self.held = None;
            self.asked = 0.0;
            self.shown_at = None;
        }
        if d.tumbles != self.seen[0] {
            self.seen[0] = d.tumbles;
            ctx.feel(Haptic::Thud);
        }
        if let Phase::Show(at) = d.phase {
            if self.shown_at != Some(at) {
                self.shown_at = Some(at);
                if d.player.is_some() {
                    ctx.feel(Haptic::Soft);
                }
                self.ears.full.set((d.drank / puppet::FULL) as f32);
                self.ears.shows.add(1.0);
            }
        }
    }

    fn hear(&mut self, dt: f64) {
        let d = &self.dune;
        let e = &self.ears;
        e.fog.set(d.fog() as f32);
        let facing = if d.standing() {
            d.angle.to_radians().sin().max(0.0) * 1.6
        } else {
            0.0
        };
        e.facing.set(facing.min(1.0) as f32);
        // a gust is heard coming over the dunes before it arrives
        let coming = d.gust_front().map_or(0.0, |(until, peak)| {
            peak * (1.0 - until / dune::GUST_LEAD).clamp(0.0, 1.0)
        });
        e.gust.set(d.gust.max(0.4 * coming) as f32);
        let speed = if dt > 0.0 {
            (d.angle - self.last_angle).abs() / dt / 90.0
        } else {
            0.0
        };
        self.last_angle = d.angle;
        e.creak.set(speed.clamp(0.0, 1.0) as f32);
        e.slip.set(d.slip.clamp(0.0, 1.0) as f32);
        if !matches!(d.phase, Phase::Show(_)) {
            e.full.set((d.drank / puppet::FULL) as f32);
        }
        e.caught.set((d.caught % 100_000) as f32);
        e.gulps.set((d.gulps % 100_000) as f32);
        e.tumbles.set((d.tumbles % 100_000) as f32);
    }

    /// Photographs the set if one is due.
    fn photograph(&mut self) {
        let n = (self.t * PHOTOGRAPHS_HZ).floor() as i64;
        if self.shot.as_ref().is_some_and(|s| s.number == n) {
            return;
        }
        let d = &self.dune;
        let mut pose = puppet::pose(&self.view, d, d.angle);
        // the hand that moved the puppet is never quite exact
        let j = |k: f64| ((n as f64 * k).sin() * 43_758.545).fract() - 0.5;
        pose.angle += j(1.37) * 0.5;
        pose.at[0] += j(2.11) * 0.6;
        pose.at[1] += j(3.07) * 0.4;
        // a swallow swells its belly a moment as the drop goes down
        if d.standing() {
            let k = ((d.sip - dune::GULP * 0.85) / 0.6).clamp(0.0, 1.0);
            pose.belly +=
                0.08 * (k * std::f64::consts::PI).sin() * (d.sip_drops.min(6.0) / 6.0).sqrt();
        }
        // losing its hold, it shakes
        pose.angle += d.slip * 3.0 * (n as f64 * 2.1).sin();
        self.shot = Some(Shot {
            pose,
            air: puppet::Air {
                wind: d.wind(),
                gust: d.gust,
                fog: d.fog().max(if d.phase == Phase::Climb { 1.0 } else { 0.0 }),
            },
            motes: d.motes,
            beads: d.beads,
            sun: d.sun(),
            blown: d.blown,
            slip: d.slip,
            catching: d.catching,
            sip: d.sip,
            sip_drops: d.sip_drops,
            pool: d.pool,
            front: d.gust_front(),
            number: n,
        });
    }
}

impl Toy for FogBeetle {
    fn senses(&self) -> toy_kit::Senses {
        // the phone's sideways tilt tips the beetle (`Sensors::downhill`)
        toy_kit::Senses {
            shake: false,
            gravity: true,
            field: false,
            heading: false,
        }
    }

    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.set.ready()
    }

    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let mut dune = Dune::new(SEED);
        dune.begin();
        for _ in 0..(OPENING * 30.0) as usize {
            let a = dune.pilot();
            dune.step(1.0 / 30.0, a);
        }
        Ok(FogBeetle {
            seen: [dune.tumbles, 0, 0],
            round: dune.round,
            last_angle: dune.angle,
            dune,
            set: Backdrop::new(&ctx.gpu, "fogbeetle-set", include_str!("set.wgsl")),
            painter: Painter::new(&ctx.gpu),
            view: puppet::View {
                size: [ctx.width as f64, ctx.height as f64],
            },
            neutral: None,
            lean: 0.0,
            neutral_age: 0.0,
            finger: None,
            held: None,
            asked: 0.0,
            shown_at: None,
            t: 0.0,
            origin: None,
            shot: None,
            ears: Default::default(),
        })
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.view = puppet::View {
            size: [ctx.width as f64, ctx.height as f64],
        };
        self.shot = None;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        let y = e.y * ctx.ppp;
        let h = self.view.size[1].max(1.0);
        match e.phase {
            Touch::Down => {
                // a touch once the payoff has been seen starts the next morning at once
                if let Phase::Show(at) = self.dune.phase {
                    if self.dune.t - at > 2.0 {
                        self.dune.begin(); // (events() sees the new round and retakes the level)
                        self.neutral_age = 0.0;
                        self.asked = 0.0;
                        self.shown_at = None;
                    }
                }
                // a beetle no one had yet is taken up level: its stance is all the player's own
                let base = if self.dune.player.is_none() {
                    0.0
                } else {
                    self.dune.angle
                };
                self.finger = Some((e.id, y, base));
                self.asked = base;
                self.held = None;
                self.dune.claim();
                self.ears.touch.add(1.0);
                ctx.feel(Haptic::Tick);
            }
            Touch::Move => {
                if let Some((_, y0, base)) = self.finger.filter(|f| f.0 == e.id) {
                    self.asked = (base + (y0 - y) / (h * DRAG) * 45.0).clamp(-60.0, 75.0);
                    self.dune.claim();
                }
            }
            _ => {
                if self.finger.is_some_and(|f| f.0 == e.id) {
                    self.finger = None;
                    self.held = Some((self.asked, self.lean));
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
        let asked = self.steer(ctx, dt);
        if self.finger.is_none() {
            self.asked = asked;
        }
        // a firm tip of the phone once the payoff has been seen starts the next morning
        if let Phase::Show(at) = self.dune.phase {
            if self.dune.t - at > 2.5 && (self.lean.abs() * 57.3 * GAIN) > TREMBLE * 2.5 {
                self.dune.begin();
            }
            if self.dune.t - at > dune::SHOW {
                self.dune.begin();
            }
        }
        self.dune.step(dt, asked);
        self.events(ctx);
        self.hear(dt);
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        self.photograph();
        let Some(s) = self.shot.as_ref() else {
            return;
        };
        let size = [ctx.width, ctx.height];
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        let pose = &s.pose;
        let params = BackdropParams {
            time: (s.number % 100_000) as f32,
            scale: pose.length as f32,
            center: [pose.at[0] as f32, pose.at[1] as f32],
            p: [
                (pose.angle.to_radians() + pose.spin.unwrap_or(0.0)) as f32,
                pose.belly as f32,
                s.sun as f32,
                s.air.fog as f32,
                s.air.gust as f32,
                (s.blown % 1000.0) as f32,
                s.slip as f32,
                pose.lamps as f32,
            ],
        };
        self.set.render(&ctx.gpu, &mut enc, target, size, &params);
        let p = &mut self.painter;
        let view = self.view;
        // on the crest its feet are on the dune; brought forward, on the near sand under it
        let front = matches!(self.dune.phase, Phase::Show(_));
        let floor = pose.at[1] + (dune::STANCE + 0.22 * pose.belly) * pose.length;
        puppet::legs(p, pose, |x| if front { floor } else { view.dune_y(x) });
        puppet::beads(p, pose, &s.beads);
        if self.dune.standing() {
            puppet::drinking(p, pose, (s.catching, s.air.fog), s.sip, s.sip_drops, s.pool);
        }
        puppet::trickle(p, &view, pose, s.slip, s.number);
        let middle = [
            view.stand(),
            view.dune_y(view.stand()) - self.dune.lift() * view.length(),
        ];
        puppet::motes(p, &view, middle, &s.air, &s.motes, s.blown);
        if let Some((until, peak)) = s.front {
            puppet::squall(p, &view, middle, until, peak, s.air.fog);
        }
        // the beetles kept at the dune's foot, in front of the fog on their own small lamps
        let showing = match self.dune.phase {
            Phase::Show(at) if self.dune.t - at < 5.2 => self.dune.player,
            _ => None,
        };
        // the ones further back first
        for k in (1..dune::PLAYERS)
            .step_by(2)
            .chain((0..dune::PLAYERS).step_by(2))
        {
            let (at, l) = view.slot(k);
            if let Some(m) = self.dune.marks[k].filter(|_| showing != Some(k)) {
                puppet::kept(p, at, l, m.drank, k, pose.lamps);
            }
        }
        p.render(&ctx.gpu, &mut enc, target, size, None);
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn demo(&self, ctx: &Ctx) -> Option<info::Demo> {
        // (in points: the view is in pixels)
        let v = &self.view;
        let k = 1.0 / ctx.ppp.max(0.1);
        let h = v.size[1];
        let x = (v.stand() + v.length() * 0.35) * k;
        let y = v.dune_y(v.stand()) * k;
        Some(info::Demo::new(
            words::DEMO,
            vec![info::Stroke::drag(
                0.4,
                2.2,
                [x, y + h * k * 0.1],
                [x, y - h * k * 0.07],
            )],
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
        Switch::all(&RULES, &self.dune.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(o) = self.dune.on.get_mut(i) {
            *o = on;
        }
    }

    fn save(&self) -> Option<String> {
        Some(words::save(&self.dune))
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        words::restore(&mut self.dune, saved);
    }
}

toy_kit::ios_shell!(FogBeetle);
