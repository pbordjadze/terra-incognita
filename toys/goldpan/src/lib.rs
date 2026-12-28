//! Gold Pan (a working title): panning for gold on Bonanza Creek in the Klondike, Yukon, in August 1896,
//! where Keish (Skookum Jim Mason), Káa Goox (Tagish Charlie) and George Carmack found the gold that began
//! the rush. A round is one pan of pay dirt (`pan.rs`, `round.rs`): shake the phone and the heavy gold sinks
//! under the gravel and the black sand; tip it and the water washes the light top over the lip; tip too
//! far too soon and the gold goes with it. What is left in the bottom is weighed on the scale on the rock
//! and poured into a poke, and each round's poke stays there beside its weights for the next player to beat.
//!
//! It is shown the way the American Mutoscope Company showed its pictures from 1895: photographs printed on
//! cards, mounted round a drum and flipped past a stop by a hand crank, about fourteen a second, seen lit
//! through a hood (`scene.rs` paints each card's photograph, `card.wgsl` prints it and flips it). The
//! sound is the machine's own and the pan's (`sound.rs`).

pub mod pan;
pub mod rock;
pub mod round;
pub mod scene;
mod sound;

use round::{Hands, Round, Stage};
use std::sync::Arc;
use toy_kit::backdrop::{Backdrop, BackdropParams};
use toy_kit::layer::Layer;
use toy_kit::paint::Painter;
use toy_kit::{info, Ctx, Haptic, Phase, PointerEvent, Synth, Toy};

/// Where it is: the Discovery Claim on Bonanza Creek, south-southeast of Dawson City (lon, lat).
pub const PLACE: (f64, f64) = (-139.317, 63.9168);
/// Cards a second: a reel of 800 to 850 cards ran about a minute.
const CARDS: f64 = 14.0;
/// How far the phone leans from where it was held, as the sine of the angle, for the pan's full tip.
const LEAN: f64 = 0.22;
/// Below this lean the phone is only being held (a hand on a sofa trembles).
const DEAD: f64 = 0.035;
/// How slowly the held position follows the phone during a round (s), and while no one pans (s).
const NEUTRAL_EASE: f64 = 25.0;
const IDLE_EASE: f64 = 0.8;
/// A finger dragged this share of the screen's width tips the pan fully.
const DRAG: f64 = 0.22;

const CARD: &str = include_str!("card.wgsl");

struct Finger {
    id: u64,
    down: [f64; 2],
    at: [f64; 2],
    /// where it is, eased (a rub's back and forth averages out; a drag doesn't)
    held: [f64; 2],
    last: [f64; 2],
    last_t: f64,
}

pub struct Goldpan {
    round: Round,
    painter: Painter,
    sheet: Layer,
    viewer: Backdrop,
    order: Vec<u32>,
    ears: Arc<sound::Ears>,
    t: f64,
    drawn: Option<i64>,
    size: [u32; 2],
    ppp: f64,
    still: bool,
    neutral: Option<[f64; 3]>,
    finger: Option<Finger>,
    /// how hard the finger rubs (0..), and the pan's jolt from the hand
    rub: f64,
    jolt: [f32; 2],
    hands: Hands,
    motion_last: Option<[f64; 3]>,
    motion_age: f64,
}

impl Goldpan {
    fn place(&self) -> scene::Place {
        scene::Place::new(self.size, self.ppp)
    }

    fn card(&self) -> i64 {
        let rate = if self.still { CARDS / 2.0 } else { CARDS };
        (self.t * rate).floor() as i64
    }

    /// The person's hands now: the phone's lean from where it was held and its shake, and a finger's
    /// drag and rub, together.
    fn read_hands(&mut self, ctx: &Ctx, dt: f64) -> Hands {
        let mut tilt = [0.0f64; 2];
        let panning_person = matches!(self.round.stage, Stage::Panning { who: Some(_), .. });
        if let Some(g) = ctx
            .sensors
            .gravity
            .filter(|g| g.iter().all(|x| x.is_finite()))
        {
            let n = self.neutral.get_or_insert(g);
            let ease = if panning_person {
                NEUTRAL_EASE
            } else {
                IDLE_EASE
            };
            let k = 1.0 - (-dt / ease).exp();
            for i in 0..3 {
                n[i] += (g[i] - n[i]) * k;
            }
            let d = [g[0] - n[0], -(g[1] - n[1])];
            let m = d[0].hypot(d[1]);
            if m > DEAD {
                let s = (m - DEAD) / LEAN / m;
                tilt = [d[0] * s, d[1] * s];
            }
        }
        // (the shake's level is held between the motion's samples: when they stop coming, a platform that
        // stopped sending them, the hand has let go)
        let m = ctx.sensors.motion;
        if m != self.motion_last {
            self.motion_last = m;
            self.motion_age = 0.0;
        } else {
            self.motion_age += dt;
        }
        let mut shake = ctx
            .sensors
            .shaking
            .filter(|s| s.is_finite() && self.motion_age < 0.2)
            .map_or(0.0, |s| ((s - 0.12) / 1.1).clamp(0.0, 1.5));
        let w = self.size[0] as f64 / self.ppp;
        if let Some(f) = self.finger.as_mut() {
            let k = 1.0 - (-dt / 0.3).exp();
            f.held[0] += (f.at[0] - f.held[0]) * k;
            f.held[1] += (f.at[1] - f.held[1]) * k;
            tilt[0] += (f.held[0] - f.down[0]) / (DRAG * w);
            tilt[1] += (f.held[1] - f.down[1]) / (DRAG * w);
        }
        self.rub *= (-dt / 0.2).exp();
        shake = shake.max(self.rub);
        let m = tilt[0].hypot(tilt[1]);
        if m > 1.0 {
            tilt = [tilt[0] / m, tilt[1] / m];
        }
        let busy = m > 0.12 || shake > 0.15 || self.finger.is_some();
        Hands {
            tilt: [tilt[0] as f32, tilt[1] as f32],
            shake: shake as f32,
            busy,
        }
    }

    fn tell(&mut self, ctx: &mut Ctx) {
        let told = self.round.told;
        let h = self.round.pan.heard;
        let e = &self.ears;
        e.shake.set(self.round.pan.shake);
        e.run.set(h.run);
        e.bed.set(self.round.pan.light_left);
        e.washed.add(h.washed);
        e.pebbles.add(h.pebbles);
        e.gold.add(h.gold_lost);
        e.cards
            .set(if self.still { CARDS / 2.0 } else { CARDS } as f32);
        if told.nugget_seen {
            e.nugget.add(1.0);
            ctx.feel(Haptic::Firm);
        }
        if told.weight_dropped {
            e.clink.add(1.0);
            ctx.feel(Haptic::Tick);
        }
        if told.poured {
            e.pour.add(1.0);
        }
        if told.scooped {
            e.scoop.add(1.0);
            ctx.feel(Haptic::Soft);
        }
    }

    fn paint_card(&mut self, ctx: &mut Ctx, card: i64) {
        let at = self.place();
        self.round.pan.order(&mut self.order);
        let stage_t = match self.round.stage {
            Stage::Panning { t0, .. }
            | Stage::Tail { t0, .. }
            | Stage::Weigh { t0, .. }
            | Stage::Fill { t0 }
            | Stage::Waiting { t0 } => self.t - t0,
        };
        let look = scene::Look {
            grains: &self.round.pan.grains,
            order: &self.order,
            stage: self.round.stage,
            marks: &self.round.marks,
            weighing: self.round.weighing,
            weights_on: self.round.weights_on(stage_t),
            t: stage_t,
            card,
            water: self.round.pan.water,
            tilt: self.round.pan.tilt,
            shake: self.round.pan.shake,
            jolt: if self.still { [0.0; 2] } else { self.jolt },
        };
        scene::paint(&mut self.painter, at, &look);
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.painter.render(
            &ctx.gpu,
            &mut enc,
            &self.sheet.view,
            self.sheet.size,
            Some([0.33, 0.33, 0.33, 1.0]),
        );
        ctx.gpu.queue.submit([enc.finish()]);
    }

    /// The pan's middle on screen, in points (for the demo and the plans).
    fn pan_pt(&self) -> [f64; 2] {
        let at = self.place();
        [at.c[0] as f64 / self.ppp, at.c[1] as f64 / self.ppp]
    }
}

impl Toy for Goldpan {
    fn senses(&self) -> toy_kit::Senses {
        // the phone's lean tips the pan (gravity); its shake settles it (always on)
        toy_kit::Senses {
            shake: true,
            gravity: true,
            field: false,
            heading: false,
        }
    }

    // (its viewer's pipeline is made on a thread of its own: toy_kit::backdrop)
    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.viewer.ready()
    }

    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let size = [ctx.width.max(1), ctx.height.max(1)];
        let sheet = Layer::new(&ctx.gpu, size);
        let viewer = Backdrop::textured(&ctx.gpu, "goldpan card", CARD, &sheet.view);
        let mut round = Round::new(0x1896);
        // it opens with the old hand some seconds into his pan: shaken down, the first wash going over
        let mut t = 0.0;
        while t < 5.2 {
            round.step(t, 1.0 / 30.0, Hands::default());
            t += 1.0 / 30.0;
        }
        round.stage = Stage::Panning {
            t0: -5.2,
            who: None,
        };
        Ok(Goldpan {
            round,
            painter: Painter::new(&ctx.gpu),
            sheet,
            viewer,
            order: Vec::with_capacity(1400),
            ears: Arc::new(sound::Ears::default()),
            t: 0.0,
            drawn: None,
            size,
            ppp: ctx.ppp,
            still: ctx.reduce_motion,
            neutral: None,
            finger: None,
            rub: 0.0,
            jolt: [0.0; 2],
            hands: Hands::default(),
            motion_last: None,
            motion_age: 0.0,
        })
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size = [ctx.width.max(1), ctx.height.max(1)];
        self.ppp = ctx.ppp;
        self.sheet = Layer::new(&ctx.gpu, self.size);
        self.viewer = Backdrop::textured(&ctx.gpu, "goldpan card", CARD, &self.sheet.view);
        self.drawn = None;
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.still = ctx.reduce_motion;
    }

    fn pointer(&mut self, _ctx: &mut Ctx, e: PointerEvent) {
        let p = [e.x, e.y];
        match e.phase {
            Phase::Down => {
                if self.finger.is_none() {
                    self.finger = Some(Finger {
                        id: e.id,
                        down: p,
                        at: p,
                        held: p,
                        last: p,
                        last_t: e.t,
                    });
                }
            }
            Phase::Move => {
                if let Some(f) = self.finger.as_mut().filter(|f| f.id == e.id) {
                    let dt = (e.t - f.last_t).max(1.0 / 240.0);
                    let v = (p[0] - f.last[0]).hypot(p[1] - f.last[1]) / dt;
                    // a rub is a quick back and forth: the faster, the harder the shake
                    let r = ((v - 220.0) / 800.0).clamp(0.0, 1.4);
                    self.rub = self.rub.max(r);
                    let j = [(p[0] - f.last[0]) as f32, (p[1] - f.last[1]) as f32];
                    self.jolt = [
                        (j[0] * 0.05).clamp(-1.0, 1.0),
                        (j[1] * 0.05).clamp(-1.0, 1.0),
                    ];
                    f.last = p;
                    f.last_t = e.t;
                    f.at = p;
                }
            }
            Phase::Up | Phase::Cancel => {
                if self.finger.as_ref().is_some_and(|f| f.id == e.id) {
                    self.finger = None;
                }
            }
        }
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        self.t = t;
        self.hands = self.read_hands(ctx, dt);
        if let Some(m) = ctx
            .sensors
            .motion
            .filter(|m| self.motion_age < 0.2 && m.iter().all(|x| x.is_finite()))
        {
            self.jolt = [
                (m[0] as f32).clamp(-1.0, 1.0),
                (-m[1] as f32).clamp(-1.0, 1.0),
            ];
        } else {
            let k = (-dt / 0.08).exp() as f32;
            self.jolt = [self.jolt[0] * k, self.jolt[1] * k];
        }
        self.round.step(t, dt, self.hands);
        self.tell(ctx);
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        let card = self.card();
        if self.drawn != Some(card) {
            self.paint_card(ctx, card);
            self.drawn = Some(card);
        }
        let rate = if self.still { CARDS / 2.0 } else { CARDS };
        let flip = (self.t * rate).fract();
        // each card as it was mounted on the drum and printed: its own shift, turn and density
        let mut r = pan::Rng::new(card.rem_euclid(1 << 30) as u64 ^ 0xCA2D);
        let ppp = self.ppp as f32;
        let params = BackdropParams {
            time: self.t as f32,
            scale: 1.0,
            center: [0.0, 0.0],
            p: [
                r.signed() * 1.4 * ppp,
                r.signed() * 1.8 * ppp,
                r.signed() * 0.0015,
                (card.rem_euclid(9973)) as f32,
                flip as f32,
                1.0 + 0.045 * r.signed(),
                ppp,
                if self.still { 1.0 } else { 0.0 },
            ],
        };
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.viewer
            .render(&ctx.gpu, &mut enc, target, [ctx.width, ctx.height], &params);
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(Box::new(sound::Sound::new(self.ears.clone())))
    }

    fn save(&self) -> Option<String> {
        Some(self.round.save())
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        self.round.restore(saved);
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        vec![("pan".into(), self.pan_pt())]
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let c = self.pan_pt();
        let w = self.size[0] as f64 / self.ppp;
        let d = w * 0.09;
        let rub: Vec<[f64; 2]> = (0..12)
            .map(|i| {
                [
                    c[0] + if i % 2 == 0 { -d } else { d },
                    c[1] + 0.3 * d * (i as f64 * 0.7).sin(),
                ]
            })
            .collect();
        Some(info::Demo::new(
            "Shake to settle the gold, tip to wash. Or rub, then drag.",
            vec![
                info::Stroke {
                    start: 0.3,
                    seconds: 2.4,
                    path: rub,
                },
                info::Stroke::drag(3.0, 2.2, c, [c[0], c[1] - w * 0.2]),
            ],
        ))
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "Bonanza Creek, the Klondike, August 1896. Gold is about seven times as heavy as the gravel it lies in.",
            "Shaken under water, the gold sinks to the bottom. Tipped, the water carries the light gravel over the lip. Tip too far too soon and the gold goes too.",
            "The rules are above.",
            "Shake the phone to settle it; tip it away from you to wash. Or rub the pan, then drag. Each pan's gold is weighed into a poke for the next to beat.",
        ]))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "the Mutoscope",
            maker: "the American Mutoscope Company",
            place: "New York",
            year: 1895,
        })
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        use toy_kit::info::Exhibit;
        vec![
            Exhibit::look(
                "The Mutoscope",
                "Herman Casler, patented 1895; the American Mutoscope Company",
                "Photographs printed on cards round a drum, flipped by a hand crank. A reel of about 850 ran a minute.",
            )
            .see(
                "See one at the Science Museum Group",
                "https://collection.sciencemuseumgroup.org.uk/objects/co8208535/mutoscope-mutoscope",
            ),
            Exhibit::sound(
                "The Mutoscope's own sound",
                "Penny arcades, from 1895",
                "The machine had no sound but its works: the crank, and the cards snapping past. Here, those and the pan.",
            )
            .see("Read about it", "https://en.wikipedia.org/wiki/Mutoscope"),
            Exhibit::real(
                "Gold, by weight",
                "U.S. Geological Survey",
                "Gold as it is found is 16 to 18 times as heavy as water; the rock round it about 2.5. A pan sorts them.",
            )
            .see(
                "Read the USGS on gold",
                "https://pubs.usgs.gov/gip/prospect1/goldgip.html",
            ),
            Exhibit::place(
                "Bonanza Creek, near Dawson City, Yukon",
                "Free Claim #6, May to September",
                "Anyone may pan here and keep what they find. Bring a pan, or borrow one at Dawson's visitor centre.",
            )
            .see(
                "Plan a visit with Travel Yukon",
                "https://travelyukon.com/en/see-and-do/experience-providers/free-claim-6",
            ),
        ]
    }

    fn switches(&self) -> Vec<toy_kit::switches::Switch> {
        toy_kit::switches::Switch::all(&pan::RULES, &self.round.pan.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(o) = self.round.pan.on.get_mut(i) {
            *o = on;
        }
    }
}

toy_kit::ios_shell!(Goldpan);
