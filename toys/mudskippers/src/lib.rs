//! Mudskippers (a working title): a duel for two on one phone. Low tide on the mudflat at Kuala Selangor,
//! where the Selangor river meets the Straits of Malacca; two male mudskippers, neighbours, each holding his
//! mud-walled patch by display. A finger in your half coils your fish; let go and he leaps, the longer the
//! coil the higher. Up at the same moment, the higher keeps the ground and the wall between them goes back
//! toward the lower one's burrow; leaping dries him, so the next leap is lower until he rests (`flat.rs`).
//! The tide comes back over the flat and ends each round: whoever holds more of it wins the round, and a
//! male pushed back to his own burrow has lost it already. First to three. A side no one is touching plays
//! itself (`ai.rs`), so before anyone touches it the two fish are already at it.
//!
//! It is played as the Kelantan shadow play, Wayang Kulit Siam, is: cut and punched cowhide figures on
//! sticks between a kerosene pressure lamp and a white cloth, seen from the shadow side (`kelir.wgsl`): a
//! leaping fish is lifted off the cloth toward the lamp, so his shadow grows and softens. The pohon beringin
//! opens each round and closes the match. The sound is the play's own ensemble (`sound.rs`).

pub mod ai;
pub mod duel;
pub mod flat;
pub mod screen;
pub mod sound;

use duel::Duel;
use flat::Act;
use toy_kit::rounds::Stage;
use toy_kit::{info, Ctx, PointerEvent, Synth, Toy};

/// Where it is: the mudflats at the mouth of the Selangor river, by Kuala Selangor Nature Park (lon, lat).
pub const PLACE: (f64, f64) = (101.2440, 3.3410);

pub struct Mudskippers {
    duel: Duel,
    sound: sound::Sound,
    screen: screen::Screen,
    size: [f64; 2],
    ppp: f64,
    still: bool,
}

/// The duel's frame on the screen: the middle, seat 0's "toward the middle" and its right hand (screen
/// directions), and a duel unit in points.
#[derive(Clone, Copy)]
struct Geo {
    c: [f64; 2],
    up: [f64; 2],
    right: [f64; 2],
    unit: f64,
    across: f64,
}

impl Geo {
    fn pt(&self, x: f64, s: f64) -> [f64; 2] {
        [
            self.c[0] + (self.up[0] * s + self.right[0] * x) * self.unit,
            self.c[1] + (self.up[1] * s + self.right[1] * x) * self.unit,
        ]
    }
}

impl Mudskippers {
    fn geo(&self) -> Geo {
        let s0 = self.duel.seats.seat(0);
        let up = s0.edge.up();
        let [across, deep] = s0.size();
        let unit = deep.max(1.0);
        Geo {
            c: [self.size[0] * 0.5, self.size[1] * 0.5],
            up,
            right: [-up[1], up[0]],
            unit,
            across: across * 0.5 / unit,
        }
    }

    /// Each fish's slots: his figure, his fins and mouth, his piece on the mud.
    fn fish_scene(&self, v: &mut screen::Scene) {
        let d = &self.duel;
        for i in 0..2 {
            let f = &d.flat.fish[i];
            let fig = d.figure(i);
            let fin = f.fin.max(if d.winner == Some(i) { 1.0 } else { 0.0 });
            v[6 + 2 * i] = [fig.s as f32, fig.x as f32, fig.z as f32, f.coil() as f32];
            v[7 + 2 * i] = [fin as f32, f.gape as f32, f.cowed as f32, f.down as f32];
            // his piece on the mud, pressed sharp, under where he left it
            v[13 + i] = [
                d.flat.place(i) as f32,
                f.x as f32,
                f.z() as f32,
                f.sag as f32,
            ];
        }
    }

    fn scene(&self) -> screen::Scene {
        let d = &self.duel;
        let g = self.geo();
        let p = self.ppp as f32;
        let unit = (g.unit * self.ppp) as f32;
        let mut v = [[0f32; 4]; screen::VEC4S];
        v[0] = [
            (self.size[0] * self.ppp) as f32,
            (self.size[1] * self.ppp) as f32,
            d.t.rem_euclid(1000.0) as f32,
            p,
        ];
        v[1] = [
            (g.c[0] * self.ppp) as f32,
            (g.c[1] * self.ppp) as f32,
            unit,
            g.across as f32,
        ];
        v[2] = [
            g.up[0] as f32,
            g.up[1] as f32,
            g.right[0] as f32,
            g.right[1] as f32,
        ];
        let k = if self.still { 0.0 } else { 1.0 };
        // the pressure lamp burns steady, with a slow breath in its mantle
        let flick = 1.0 + k * (0.012 * (d.t * 1.3).sin() + 0.008 * (d.t * 3.7).sin());
        // the tide in, it laps round the two of them while the stand-off goes on
        let lap = if d.flat.sudden_death() {
            0.025 * (1.0 + (d.t * 2.2 * k).sin())
        } else {
            0.0
        };
        // the match won, the wall is swept back over the loser's burrow: the flat is the winner's
        let wall = match d.winner {
            Some(w) => d.flat.wall + (-flat::side(w) * 0.72 - d.flat.wall) * d.parade,
            None => d.flat.wall,
        };
        v[3] = [
            wall as f32,
            (d.flat.tide * flat::TIDE_IN + lap) as f32,
            flick as f32,
            k as f32,
        ];
        let rock = k * 0.04 * (d.t * 0.9).sin();
        v[4] = [0.0, d.tree.lift as f32, d.tree.shown as f32, rock as f32];
        // the lamp hangs at the cloth's middle, swaying a hair on its cord
        let sway = k * 1.5 * (d.t * 0.7).sin();
        v[5] = [
            ((g.c[0] + sway) * self.ppp) as f32,
            (g.c[1] * self.ppp) as f32,
            7.0 * p,
            14.0 * p,
        ];
        self.fish_scene(&mut v);
        // how wet each is (his drops), and how hard each figure is pressed to the cloth
        let wet = |i: usize| {
            if d.flat.on[flat::TIRE] {
                d.flat.fish[i].breath
            } else {
                1.0
            }
        };
        v[15] = [
            wet(0) as f32,
            wet(1) as f32,
            d.figure(0).press as f32,
            d.figure(1).press as f32,
        ];
        let first = d.m.rules().first_to.min(3);
        let score = |i: usize| d.m.scores().get(i).copied().unwrap_or(0).min(first);
        let age = |i: usize| (d.t - d.scored_at[i]).clamp(0.0, 9.0);
        v[10] = [
            score(0) as f32,
            age(0) as f32,
            score(1) as f32,
            age(1) as f32,
        ];
        v[11] = [first as f32, 0.0, 0.0, 0.0];
        v[12] = [d.cue[0] as f32, d.cue[1] as f32, 0.0, 0.0];
        v[16] = [
            d.parade as f32,
            d.winner.unwrap_or(0) as f32,
            0.0,
            d.standoff as f32,
        ];
        v[17] = [
            (d.t * k).rem_euclid(1000.0) as f32,
            1.0,
            d.standoff_w as f32,
            0.0,
        ];
        v
    }
}

impl Toy for Mudskippers {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let size = ctx.points();
        Ok(Mudskippers {
            duel: Duel::new(size),
            sound: sound::Sound::default(),
            screen: screen::Screen::new(&ctx.gpu),
            size,
            ppp: ctx.ppp,
            still: ctx.reduce_motion,
        })
    }

    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.screen.ready()
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size = ctx.points();
        self.ppp = ctx.ppp;
        self.duel.resize(self.size);
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.still = ctx.reduce_motion;
    }

    fn pointer(&mut self, _ctx: &mut Ctx, e: PointerEvent) {
        self.duel.pointer(e);
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        let d = &mut self.duel;
        d.update(t, dt);
        for h in d.hits.drain(..) {
            self.sound.hit(h);
        }
        for _ in 0..std::mem::take(&mut d.haptics).min(2) {
            ctx.haptic();
        }
        let ears = &self.sound.ears;
        for i in 0..2 {
            let f = &d.flat.fish[i];
            ears.coil[i].set(f.coil() as f32 * f32::from(matches!(f.act, Act::Coil { .. })));
        }
        ears.tide.set(d.flat.tide as f32);
        let level = if matches!(d.m.stage(), Stage::Ready) {
            0.7
        } else {
            1.0
        };
        ears.level.set(level);
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        let scene = self.scene();
        self.screen.render(&ctx.gpu, target, &scene);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn paused(&mut self) {
        self.duel.paused();
    }

    fn save(&self) -> Option<String> {
        Some(self.duel.save())
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        self.duel.restore(saved);
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let g = self.geo();
        let f = &self.duel.flat;
        vec![
            ("seat0".into(), g.pt(0.25, -0.5)),
            ("seat1".into(), g.pt(-0.25, 0.5)),
            ("fish0".into(), g.pt(f.fish[0].x, f.place(0))),
            ("fish1".into(), g.pt(f.fish[1].x, f.place(1))),
        ]
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let g = self.geo();
        let (a, b) = (g.pt(0.3, -0.6), g.pt(-0.3, 0.6));
        let strokes = vec![
            info::Stroke::tap(0.3, a),
            info::Stroke::hold(3.9, 0.8, a),
            info::Stroke::hold(4.0, 0.45, b),
            info::Stroke::hold(5.8, 0.35, a),
            info::Stroke::hold(5.75, 0.85, b),
        ];
        Some(info::Demo::new(
            "Two of you. Hold your half, let go to leap higher.",
            strokes,
        ))
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "Low tide on the Kuala Selangor mudflat. Each male mudskipper holds his walled patch by leaping, fins up.",
            "When neighbours leap at once, the higher one keeps the ground. Let go after the other is up and you leap lower. Each leap dries him: a drop beside him empties, and rest on the mud fills it.",
            "The rules are above.",
            "One half each: hold to coil, let go to leap. Hold too long and he gives out. When the tide comes in, whoever holds more of the flat wins the round. First to three.",
        ]))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "Wayang Kulit Siam",
            maker: "the shadow play's dalang",
            place: "Kelantan, Malaysia",
            year: 1982,
        })
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        museum()
    }

    fn switches(&self) -> Vec<toy_kit::switches::Switch> {
        toy_kit::switches::Switch::all(&flat::RULES, &self.duel.flat.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(o) = self.duel.flat.on.get_mut(i) {
            *o = on;
        }
    }
}

pub fn museum() -> Vec<info::Exhibit> {
    use info::Exhibit;
    vec![
        Exhibit::look(
            "Wayang Kulit Siam",
            "The Kelantan shadow play, Malaysia",
            "Cowhide dried in the sun, punched with nails and a hammer, painted, and moved on sticks between a lamp and a white cloth.",
        ).at(102.24, 6.13)
        .see(
            "Read about a puppet maker",
            "https://bernama.com/en/bfokus/news.php?id=2613594",
        ),
        Exhibit::sound(
            "Musical Instruments and Musicians of the Malay Shadow Puppet Theater",
            "Patricia Matusky, 1982",
            "The serunai's reed, the drums' dong, chap and ting, two gongs, two canang, the kesi, and the dalang's clapper for battles.",
        ).at(102.24, 6.13)
        .see("Read the paper", "https://amis.mircat.org/jamis/1982_038.pdf"),
        Exhibit::real(
            "Boddart's goggle-eyed goby",
            "Boleophthalmus boddarti",
            "At low tide males fight for their burrows with dorsal fins raised, and leap into the air, fins up, to court.",
        ).here()
        .see(
            "Read about it",
            "https://en.wikipedia.org/wiki/Boleophthalmus_boddarti",
        ),
        Exhibit::place(
            "Kuala Selangor Nature Park, Malaysia",
            "Where the Selangor river meets the Straits of Malacca",
            "Its mangrove walkway runs 1.5 km through the mud. Come when the tide is out, and stand still.",
        )
        .see(
            "Read about it",
            "https://en.wikipedia.org/wiki/Kuala_Selangor_Nature_Park",
        ),
    ]
}

toy_kit::ios_shell!(Mudskippers);
