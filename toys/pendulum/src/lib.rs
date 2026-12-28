//! Foucault's Pendulum (a working title): the Panthéon, Paris, 1851, where Léon Foucault hung a 28 kg bob
//! on a 67 m wire from the dome and showed the Earth turning. The swing keeps its plane; the floor turns
//! under it (at Paris 11.3° an hour), and the bob knocks over a ring of pegs one by one, as at the Griffith
//! Observatory (`swing.rs`). The phone is the floor: turn it and the floor turns faster, and the swing stays
//! where it was in the room. A finger dragged round the ring turns the floor too. Knock the ring down and
//! the round's swings are kept as a mark in the player's colour; pass the phone on.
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

use scene::{Cam, History, Look};
use sound::{Ears, Hit, RATIOS};
use std::f32::consts::PI;
use std::sync::Arc;
use swing::{Event, Swing, RULES};
use toy_kit::switches::Switch;
use toy_kit::{info, Ctx, Haptic, Phase, PointerEvent, Toy};

/// Where it is: the Panthéon, Paris (lon, lat).
pub const PLACE: (f64, f64) = (2.3463, 48.8462);
/// How far the phone must turn (degrees) from where it has lately rested before a round is the player's.
const START_TURN: f32 = 6.0;
/// How quickly "where it has lately rested" follows the phone (s): a compass's slow wander or jitter never
/// gets 6° from it, a hand's turn does.
const REST: f32 = 2.5;
/// The compass eased this quickly (s): its readings jitter.
const SETTLE: f32 = 0.12;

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
            t: 0.0,
            ppp: ctx.ppp.max(0.1),
            ears: Arc::default(),
        })
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.cam = Cam::new([ctx.width as f32, ctx.height as f32]);
        self.ppp = ctx.ppp.max(0.1);
        self.finger = None;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        let s = [(e.x * ctx.ppp) as f32, (e.y * ctx.ppp) as f32];
        // the finger's place on the floor as the picture shows it (turned by what the finger turned)
        let angle = self
            .cam
            .floor(s)
            .filter(|q| q[0].hypot(q[1]) > 1.2)
            .map(|q| q[1].atan2(q[0]));
        match e.phase {
            Phase::Down => {
                if self.finger.is_none() {
                    self.finger = angle.map(|a| (e.id, a));
                    self.swing.begin(self.swing.t);
                    self.ears.hit(Hit::Drop);
                }
            }
            Phase::Move => {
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
        let by_touch = std::mem::take(&mut self.finger_turn);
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
                "The Panthéon, Paris, 1851: a 28 kg bob on a 67 m wire. Why does its swing turn?",
                "It doesn't: the Earth turns the floor under it, 11° an hour at Paris, a tick on the floor. Here an hour takes six seconds. The rules are above.",
                "Turn the phone, or drag the ring, to bring a standing peg under each swing as it comes. Spin it and the bob falls between them. Fewest swings, then pass it on.",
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
