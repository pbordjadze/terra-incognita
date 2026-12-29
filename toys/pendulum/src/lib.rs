//! Foucault's Pendulum (a working title): the Panthéon, Paris, 1851, where Léon Foucault hung a 28 kg bob
//! on a 67 m wire from the dome and showed the Earth turning. The swing keeps its plane; the floor turns
//! under it (at Paris 11.3° an hour), and the bob knocks over a ring of pegs one by one, as at the Griffith
//! Observatory (`swing.rs`). The phone is the floor: turn it and the floor turns faster, and the swing stays
//! where it was in the room. A finger dragged round the ring turns the floor too, and a tap on the floor
//! nudges it, the spot tapped a step toward the swing. Knock the ring down and the round's passes are kept
//! as a mark in the player's colour, its misses scratched under it; pass the phone on.
//!
//! Drawn as Alexeieff and Parker's totalisation (Paris, from 1947): in the dark, a light on a pendulum filmed
//! with the shutter held open, so its path is a solid of light on every frame (`scene.rs`, `plate.rs`).

#[cfg(test)]
mod aimed;
mod hall;
pub mod plate;
mod plates;
pub mod scene;
mod sound;
pub mod swing;

use scene::{Cam, History, Look, Tap};
use sound::{Ears, Hit, RATIOS};
use std::f32::consts::PI;
use std::sync::Arc;
use swing::{Event, Swing, RULES};
use toy_kit::switches::Switch;
use toy_kit::{info, Ctx, Haptic, Phase, PointerEvent, Toy};

/// Where it is: the Panthéon, Paris (lon, lat).
pub const PLACE: (f64, f64) = (2.3463, 48.8462);
/// The touches' lights kept at once.
const TAPS: usize = 6;
/// How far the phone must turn (degrees) from where it has lately rested before a round is the player's.
const START_TURN: f32 = 6.0;
/// How quickly "where it has lately rested" follows the phone (s): a compass's slow wander or jitter never
/// gets 6° from it, a hand's turn does.
const REST: f32 = 2.5;
/// The compass eased this quickly (s): its readings jitter.
const SETTLE: f32 = 0.12;
/// How far from where it lately rested the phone is turned (degrees) while its player is at it.
const PLAY_TURN: f32 = 2.0;
/// A tap's nudge: at most this far (radians of floor, half a peg's spacing), given over about `NUDGE_EASE` s.
const NOTCH: f32 = 0.16;
const NUDGE_EASE: f32 = 0.1;
/// A touch that lifts within this long (s), having moved less than this (points), is a tap.
const TAP_TIME: f64 = 0.4;
const TAP_MOVE: f32 = 14.0;

/// A finger down: which, when, where (px), the floor under it (the picture's frame) and how far it went.
#[derive(Clone, Copy)]
struct Press {
    id: u64,
    at: f64,
    floor: Option<[f32; 2]>,
    moved: f32,
    last: [f32; 2],
}

pub struct Pendulum {
    swing: Swing,
    plate: plate::Plate,
    sand: Vec<([f32; 2], f32)>,
    history: History,
    cam: Cam,
    /// The heading last read and the eased turn of the phone since the ring stood (degrees).
    heading: Option<f32>,
    eased: f32,
    wanted: f32,
    rest: f32,
    /// The finger on the ring: its id and the floor angle it holds.
    finger: Option<(u64, f32)>,
    finger_turn: f32,
    press: Option<Press>,
    /// A tap's nudge still to give the floor (radians).
    nudge: f32,
    /// The touches' lights on the floor, newest last.
    taps: Vec<Tap>,
    t: f64,
    ppp: f64,
    ears: Arc<Ears>,
}

impl Pendulum {
    fn sounds(&mut self, ctx: &mut Ctx) {
        let events = std::mem::take(&mut self.swing.events);
        for e in &events {
            match *e {
                Event::Knock(i, v) => {
                    let pan = self.pan_of(i);
                    self.ears.hit(Hit::Knock {
                        ratio: RATIOS[(i * 5) % RATIOS.len()],
                        vel: v,
                        pan,
                    });
                    ctx.feel(Haptic::Firm);
                }
                Event::Land(i, v) => {
                    let pan = self.pan_of(i);
                    self.ears.hit(Hit::Land { vel: v, pan });
                }
                Event::Miss(a) => {
                    let pan = (a + self.swing.touch).cos().clamp(-1.0, 1.0);
                    self.ears.hit(Hit::Scrape { pan });
                }
                Event::Cleared(marked) => {
                    self.ears.hit(Hit::Lift);
                    if marked {
                        ctx.feel(Haptic::Thud);
                    }
                }
                Event::Stood => {
                    self.ears.hit(Hit::Drop);
                    self.rest = self.eased;
                }
                Event::Began => {}
            }
        }
        self.swing.events = events;
        self.swing.events.clear();
    }

    /// A touch came down at `s` (px), over `floor` (the picture's frame, m) if it looks onto the floor.
    fn touched(&mut self, s: [f32; 2], floor: Option<[f32; 2]>, width: f32) {
        if self.taps.len() >= TAPS {
            self.taps.remove(0);
        }
        // kept in the floor's own frame, so the light turns with the floor it was put on
        let back = -self.swing.touch;
        let q = floor.map(|q| {
            let (sn, cs) = back.sin_cos();
            [q[0] * cs - q[1] * sn, q[0] * sn + q[1] * cs]
        });
        self.taps.push(Tap {
            q,
            s,
            at: self.swing.t,
        });
        let pan = (s[0] / width.max(1.0) * 2.0 - 1.0).clamp(-1.0, 1.0);
        self.ears.hit(Hit::Tick { pan });
    }

    /// A tap on the floor: the floor is nudged to bring the spot tapped a step toward the nearer end of the
    /// swing (half a peg's spacing at most).
    fn tapped(&mut self, floor: Option<[f32; 2]>) {
        let Some(q) = floor.filter(|q| (0.8..11.0).contains(&q[0].hypot(q[1]))) else {
            return;
        };
        let a = q[1].atan2(q[0]);
        let end = self.swing.alpha + self.swing.touch;
        let d = [swing::wrap(end - a), swing::wrap(end + PI - a)]
            .into_iter()
            .min_by(|x, y| x.abs().total_cmp(&y.abs()))
            .unwrap_or(0.0);
        self.nudge = (self.nudge + d.clamp(-NOTCH, NOTCH)).clamp(-2.0 * NOTCH, 2.0 * NOTCH);
        self.swing.play();
    }

    /// Where peg `i` is across the screen, -1..1.
    fn pan_of(&self, i: usize) -> f32 {
        let p = self.swing.pegs.get(i).map_or(0.0, |p| p.psi) + self.swing.touch;
        (p.cos()).clamp(-1.0, 1.0)
    }

    /// The phone's turn this step (radians of floor), from the compass.
    fn phone(&mut self, ctx: &Ctx, dt: f32) -> f32 {
        let Some(h) = ctx
            .sensors
            .heading
            .map(|h| h as f32)
            .filter(|h| h.is_finite())
        else {
            self.heading = None;
            self.rest = self.eased;
            return 0.0;
        };
        if let Some(last) = self.heading {
            let d = (h - last + 180.0).rem_euclid(360.0) - 180.0;
            // a jump no hand makes in a frame is the compass settling, not a turn
            if d.abs() < 60.0 {
                self.wanted += d;
            }
        }
        self.heading = Some(h);
        let k = 1.0 - (-dt / SETTLE).exp();
        let step = (self.wanted - self.eased) * k;
        self.eased += step;
        self.rest += (self.eased - self.rest) * (1.0 - (-dt / REST).exp());
        // the top of the phone turned clockwise (seen from above) turns the floor clockwise
        -step.to_radians()
    }
}

impl Toy for Pendulum {
    fn senses(&self) -> toy_kit::Senses {
        toy_kit::Senses {
            shake: false,
            gravity: false,
            field: false,
            heading: true,
        }
    }

    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let size = [ctx.width as f32, ctx.height as f32];
        Ok(Pendulum {
            swing: Swing::new(),
            plate: plate::Plate::new(&ctx.gpu),
            sand: scene::sand(0x5A1D_F00C),
            history: History::default(),
            cam: Cam::new(size),
            heading: None,
            eased: 0.0,
            wanted: 0.0,
            rest: 0.0,
            finger: None,
            finger_turn: 0.0,
            press: None,
            nudge: 0.0,
            taps: Vec::with_capacity(TAPS),
            t: 0.0,
            ppp: ctx.ppp.max(0.1),
            ears: Arc::default(),
        })
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.cam = Cam::new([ctx.width as f32, ctx.height as f32]);
        self.ppp = ctx.ppp.max(0.1);
        self.finger = None;
        self.press = None;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        let s = [(e.x * ctx.ppp) as f32, (e.y * ctx.ppp) as f32];
        // the finger's place on the floor as the picture shows it (turned by what the finger turned)
        let floor = self.cam.floor(s);
        let angle = floor
            .filter(|q| q[0].hypot(q[1]) > 1.2)
            .map(|q| q[1].atan2(q[0]));
        match e.phase {
            Phase::Down => {
                // every touch is answered at once: a light where it came down, and its tick on the stone
                self.touched(s, floor, ctx.width as f32);
                if self.finger.is_none() {
                    self.finger = angle.map(|a| (e.id, a));
                    self.press = Some(Press {
                        id: e.id,
                        at: self.t,
                        floor,
                        moved: 0.0,
                        last: s,
                    });
                    self.swing.begin(self.swing.t);
                }
            }
            Phase::Move => {
                if let Some(p) = self.press.as_mut().filter(|p| p.id == e.id) {
                    p.moved += (s[0] - p.last[0]).hypot(s[1] - p.last[1]) / self.ppp as f32;
                    p.last = s;
                }
                if let (Some((id, last)), Some(a)) = (self.finger, angle) {
                    if id == e.id {
                        let d = swing::wrap(a - last).clamp(-0.6, 0.6);
                        self.finger_turn += d;
                        self.finger = Some((id, a));
                    }
                }
            }
            _ => {
                if self.finger.is_some_and(|f| f.0 == e.id) {
                    self.finger = None;
                }
                if let Some(p) = self.press.take_if(|p| p.id == e.id) {
                    if self.t - p.at < TAP_TIME && p.moved < TAP_MOVE {
                        self.tapped(p.floor);
                    }
                }
            }
        }
    }

    fn synth(&mut self) -> Option<Box<dyn toy_kit::Synth>> {
        Some(Box::new(sound::Sound::new(self.ears.clone())))
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        self.t = t;
        let dts = (dt as f32).clamp(0.0, 0.1);
        let phone = self.phone(ctx, dts);
        if (self.eased - self.rest).abs() > START_TURN {
            self.swing.begin(self.swing.t);
        }
        if (self.eased - self.rest).abs() > PLAY_TURN {
            self.swing.play();
        }
        let dragged = std::mem::take(&mut self.finger_turn);
        if dragged.abs() > 1e-3 {
            self.swing.play();
        }
        // a tap's nudge, given over a tenth of a second
        let give = self.nudge * (1.0 - (-dts / NUDGE_EASE).exp());
        self.nudge = if (self.nudge - give).abs() < 1e-4 {
            0.0
        } else {
            self.nudge - give
        };
        let by_touch = dragged + give;
        // the picture turns with the finger: the floor under it turns the same, beyond the picture
        self.swing.step(dt, phone + by_touch, by_touch);
        self.history
            .push(self.swing.t, self.swing.alpha + self.swing.touch);
        self.sounds(ctx);
        let w = (swing::omega() * self.swing.t) as f32;
        self.ears.speed.set(-w.sin());
        let a = self.swing.alpha + self.swing.touch;
        self.ears.pan.set(w.cos() * a.cos());
        let rate = if dts > 0.0 {
            (phone + by_touch).abs() / dts
        } else {
            0.0
        };
        self.ears.turn.set(rate);
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        let size = [ctx.width, ctx.height];
        let frame = (self.swing.t * scene::FPS).floor() as i64;
        let expose = self.plate.due(&ctx.gpu, size, frame);
        if expose {
            let look = Look {
                cam: &self.cam,
                sand: &self.sand,
                history: &self.history,
                taps: &self.taps,
                t: frame as f64 / scene::FPS,
                ppp: ctx.ppp as f32,
                size: [ctx.width as f32, ctx.height as f32],
            };
            scene::expose(&mut self.plate.painter, &self.swing, &look);
        }
        self.plate
            .print(&ctx.gpu, target, size, ctx.ppp as f32, frame, expose);
    }

    fn save(&self) -> Option<String> {
        Some(self.swing.save())
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        self.swing.restore(saved);
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let o = self.cam.project([0.0, 0.0, 0.0]);
        let e = self.cam.project([0.0, -swing::RING, 0.0]);
        let w = self.cam.project([swing::RING, 0.0, 0.0]);
        // (the camera works in pixels, a plan in points)
        let pt = |s: [f32; 2]| [s[0] as f64 / self.ppp, s[1] as f64 / self.ppp];
        let mut v = vec![
            ("centre".into(), pt(o)),
            ("near".into(), pt(e)),
            ("east".into(), pt(w)),
        ];
        // round the near half of the ring, just outside it, from the east (0) to the west (8)
        for k in 0..=8 {
            let a = -PI * k as f32 / 8.0;
            let q = [
                swing::RING * 1.08 * a.cos(),
                swing::RING * 1.08 * a.sin(),
                0.0,
            ];
            v.push((format!("ring-{k}"), pt(self.cam.project(q))));
        }
        v
    }

    fn demo(&self, ctx: &Ctx) -> Option<info::Demo> {
        // a finger round the near side of the ring, from the right to the left
        let ppp = ctx.ppp.max(0.1);
        let path: Vec<[f64; 2]> = (0..=8)
            .map(|k| {
                let a = -0.25 * PI - 0.5 * PI * k as f32 / 8.0;
                let q = [
                    swing::RING * 1.05 * a.cos(),
                    swing::RING * 1.05 * a.sin(),
                    0.0,
                ];
                let s = self.cam.project(q);
                [s[0] as f64 / ppp, s[1] as f64 / ppp]
            })
            .collect();
        Some(info::Demo::new(
            "Turn the phone to turn the floor. Or drag round the ring.",
            vec![info::Stroke {
                start: 0.4,
                seconds: 2.6,
                path,
            }],
        ))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "Totalisation",
            maker: "Alexandre Alexeieff and Claire Parker",
            place: "Paris",
            year: 1947,
        })
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        use toy_kit::info::Exhibit;
        vec![
            Exhibit::look("Totalisation", "Alexandre Alexeieff and Claire Parker, Paris, from 1947", "A moving light filmed with the shutter held open, so its path looks solid. A swinging pendulum becomes a half disc.")
                .see("Read about it on Wikipedia", "https://en.wikipedia.org/wiki/Alexandre_Alexeieff"),
            Exhibit::sound("Cinq études de bruits", "Pierre Schaeffer, Studio d'Essai, Paris, 1948", "Five pieces for phonograph, made from records of trains, toy tops, saucepans and a piano.")
                .see("Read about it on Wikipedia", "https://en.wikipedia.org/wiki/Cinq_%C3%A9tudes_de_bruits"),
            Exhibit::real("Foucault's pendulum", "Léon Foucault, the Panthéon, Paris, 1851", "A 28 kg bob on a 67 m steel wire from the dome. A stylus under it traced each swing in sand.")
                .see("Watch its return in 1995, at INA", "https://mediaclip.ina.fr/en/pac9510051069-foucault-s-pendulum-returns-to-the-pantheon.html"),
            Exhibit::place("The Panthéon, Paris", "Open every day", "A copy of the pendulum has swung under the dome since 1995. Stand by it a while and watch the floor turn.")
                .see("Read about it at the Panthéon", "https://www.paris-pantheon.fr/en/discover/foucault-s-pendulum"),
        ]
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::new(
            &[
                "The Panthéon, Paris, 1851. The swing keeps its plane; the Earth turns the floor under it, 11° an hour.",
                "Here an hour is six seconds. The rules are above.",
                "Turn the phone, or drag the ring. Too fast and the bob falls between pegs. Fewest misses, then pass it on.",
            ],
            "",
        ))
    }

    fn switches(&self) -> Vec<Switch> {
        Switch::all(&RULES, &self.swing.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(o) = self.swing.on.get_mut(i) {
            *o = on;
        }
    }
}

toy_kit::ios_shell!(Pendulum);
