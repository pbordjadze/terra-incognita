//! Dung Beetles (a working title): a duel for two people on one phone, each on their own half. Night on
//! the veld near Vryburg, North West, South Africa, under the Milky Way: two dung beetles shape balls at
//! the pile in the middle and roll them away, each toward its own player's edge, in the straight line the
//! Milky Way lets them hold (`game.rs`). A finger steers its beetle; a cloud over the Milky Way sets both
//! wandering; a beetle that meets the other wrestles for a ball, and the faster tapper throws the other
//! off. First ball home wins the round, first to three the match (`toy_kit::rounds`). Before anyone
//! touches, and in any half no finger has landed in, the veld plays itself (`ai.rs`).
//!
//! Shown as the Royal Observatory at the Cape of Good Hope made its astrographic plates for the Carte du
//! Ciel (`plate.rs`): a fresh glass negative a round, the sky on it in three graded exposures shifted
//! north, the réseau impressed, the beetles' paths building up on it as the exposure runs.

pub mod ai;
pub mod beetle;
pub mod duel;
pub mod game;
pub mod ink;
pub mod plate;
pub mod sound;

use beetle::Doing;
use duel::Duel;
use ink::Score;
use plate::Plate;
use sound::Sound;
use toy_kit::rounds::Match;
use toy_kit::switches::Switch;
use toy_kit::{info, Ctx, Haptic, PointerEvent, Synth, Toy};

/// Near Vryburg (lon, lat).
pub const PLACE: (f64, f64) = (24.73, -26.96);

pub struct DungBeetles {
    duel: Duel,
    plate: Plate,
    sound: Sound,
    t: f64,
}

#[derive(serde::Serialize, serde::Deserialize)]
struct Saved {
    m: String,
    on: [bool; 3],
}

fn points(ctx: &Ctx) -> [f64; 2] {
    let k = ctx.ppp.max(0.01);
    [ctx.width as f64 / k, ctx.height as f64 / k]
}

impl DungBeetles {
    /// Play what the duel cued: its sound's strikes, the hand's taps, a fresh plate.
    fn cue(&mut self, ctx: &mut Ctx) {
        let c = self.duel.take_cues();
        let e = &self.sound.0;
        e.beat.add(c.beat as f32);
        e.pat.add(c.pat as f32);
        e.cap.add(c.cap as f32);
        e.won.add(c.won as f32);
        if c.firm {
            ctx.feel(Haptic::Firm);
        } else if c.thud {
            ctx.feel(Haptic::Thud);
        } else if c.tick {
            ctx.feel(Haptic::Tick);
        }
        if c.fresh {
            self.plate.seed = self.duel.round_no.wrapping_mul(2654435761) ^ 0x5eed;
            self.plate.fresh = true;
        }
    }

    /// Tell the sound what the game did this step.
    fn hear(&mut self) {
        let e = &self.sound.0;
        let g = &mut self.duel.game;
        let h = std::mem::take(&mut g.heard);
        for i in 0..2 {
            e.clack[i].add(h.clack[i] as f32);
            let b = &g.beetles[i];
            let rolling = matches!(b.doing, Doing::Rolling) as u8 as f32;
            e.roll[i].set(rolling);
            let dancing = matches!(b.doing, Doing::Dancing { .. }) || self.duel.dancer == Some(i);
            e.dance[i].set(if dancing { 1.0 } else { 0.0 });
        }
        e.flung.add(h.flung as f32);
        e.knock.add(h.knock as f32);
        e.home.add(h.home as f32);
        e.took.add(h.took as f32);
        e.pat.add(h.pat as f32);
        e.cloud.set(g.cover as f32);
        use toy_kit::rounds::Stage;
        let running = matches!(self.duel.m.stage(), Stage::Playing { .. } | Stage::Ready)
            && self.duel.rest.is_none();
        e.clock.set(if running { 1.0 } else { 0.0 });
    }
}

impl Toy for DungBeetles {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        Ok(DungBeetles {
            duel: Duel::new(points(ctx), 0x00D0_0B1E),
            plate: Plate::new(ctx),
            sound: Sound::default(),
            t: 0.0,
        })
    }

    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.plate.ready()
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.duel.game.resize(points(ctx));
        self.plate.resize(ctx);
        use toy_kit::rounds::Stage;
        if matches!(self.duel.m.stage(), Stage::Playing { .. } | Stage::Ready) {
            self.duel.game.go();
        }
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        self.duel.pointer(e);
        self.cue(ctx);
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        self.t = t;
        self.duel.update(t, dt);
        self.cue(ctx);
        self.hear();
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        let score = Score {
            dancer: self.duel.dancer,
            scores: self.duel.scores(),
            first_to: self.duel.m.rules().first_to,
            cheer: self.duel.cheer,
        };
        self.plate
            .draw(ctx, &self.duel.game, &score, self.duel.dancer, target);
        self.duel.game.trails.clear();
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn save(&self) -> Option<String> {
        serde_json::to_string(&Saved {
            m: self.duel.m.save(),
            on: self.duel.game.on,
        })
        .ok()
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        let Ok(s) = serde_json::from_str::<Saved>(saved) else {
            return;
        };
        self.duel.game.on = s.on;
        if let Some(m) = Match::restored(&s.m).filter(|m| m.players() == 2) {
            self.duel.restored(m);
        }
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let g = &self.duel.game;
        let s0 = g.seats.seat(0);
        let s1 = g.seats.seat(1);
        let d = s0.size()[1];
        let w = s0.size()[0];
        vec![
            ("pile".into(), g.middle()),
            ("near".into(), s0.to_screen([w * 0.5, d * 0.45])),
            ("near-home".into(), s0.to_screen([w * 0.3, d * 0.12])),
            ("near-left".into(), s0.to_screen([w * 0.15, d * 0.55])),
            ("far".into(), s1.to_screen([w * 0.5, d * 0.45])),
            ("far-home".into(), s1.to_screen([w * 0.7, d * 0.12])),
            ("far-right".into(), s1.to_screen([w * 0.85, d * 0.55])),
        ]
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let g = &self.duel.game;
        let s0 = g.seats.seat(0);
        let s1 = g.seats.seat(1);
        let [w, d] = s0.size();
        Some(info::Demo::new(
            "Two of you, a half each. Steer your beetle's ball home.",
            vec![
                // a touch starts the match; after the count-in both steer at once
                info::Stroke::tap(0.2, s0.to_screen([w * 0.55, d * 0.6])),
                info::Stroke::drag(
                    3.5,
                    2.6,
                    s0.to_screen([w * 0.55, d * 0.6]),
                    s0.to_screen([w * 0.35, d * 0.12]),
                ),
                info::Stroke::drag(
                    3.5,
                    2.6,
                    s1.to_screen([w * 0.55, d * 0.6]),
                    s1.to_screen([w * 0.35, d * 0.12]),
                ),
            ],
        ))
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "Near Vryburg at night, a dung beetle rolls its ball away from the pile in a straight line, by the Milky Way. The rules are above.",
            "Why so straight? At the pile, rivals steal balls. Under cloud they wander, and take three times as long.",
            "Two of you, a half each. Hold and drag to steer your ball to your edge; let go and it stops to dance. Drag onto the other ball to steal it; tap fast to wrestle. First to three.",
        ]))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "Cape Astrographic Zones",
            maker: "the Royal Observatory",
            place: "Cape of Good Hope",
            year: 1897,
        })
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        museum()
    }

    fn switches(&self) -> Vec<Switch> {
        Switch::all(&game::RULES, &self.duel.game.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        self.duel.set_switch(i, on);
    }

    fn about(&self, _ctx: &Ctx) -> Option<toy_kit::chrome::About> {
        Some(toy_kit::chrome::About {
            name: "Dung Beetles".into(),
            place: "Near Vryburg, South Africa".into(),
            line: format!("Two beetles roll for home. Rounds: {}.", self.duel.m.say()),
        })
    }

    fn paused(&mut self) {
        self.duel.paused();
    }
}

toy_kit::ios_shell!(DungBeetles);

/// The museum card (`Toy::museum`), for Terra's wings too.
pub fn museum() -> Vec<info::Exhibit> {
    use toy_kit::info::Exhibit;
    vec![
        Exhibit::look(
            "Cape Astrographic Zones",
            "The Royal Observatory, Cape of Good Hope, 1897 to 1904",
            "Each glass plate took three exposures, 6 minutes, 3 minutes and 20 seconds, moved north between them. Every star shows three times.",
        ).at(18.48, -33.93)
        .see("Read the Cape zone's own account", "https://archive.org/details/capeastrographic04capeuoft"),
        Exhibit::sound(
            "The astrograph's driving clock",
            "The Royal Observatory, Cape of Good Hope",
            "A clockwork drive turned the telescope with the sky while a plate was exposed. Its log notes when the clock drove badly.",
        ).at(18.48, -33.93)
        .see("Read how the telescope was driven", "https://archive.org/details/capeastrographic07capeuoft"),
        Exhibit::real(
            "Dung beetles steer by the Milky Way",
            "Dacke and others, Current Biology, 2013",
            "Scarabaeus satyrus rolls its ball straight under the stars, and with only the Milky Way. Under cloud it can't hold a line.",
        ).here()
        .see("Read the study", "https://lup.lub.lu.se/record/3438257"),
        Exhibit::place(
            "Near Vryburg, North West, South Africa",
            "A clear night with no moon",
            "Go out on a clear night with no moon, far from town lights. Find the dung first, then look up.",
        )
        .see("Read about Vryburg", "https://en.wikipedia.org/wiki/Vryburg"),
    ]
}
