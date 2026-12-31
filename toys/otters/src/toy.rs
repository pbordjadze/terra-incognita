//! Otters as a toy: the kit's side (`Toy`), its words and its museum.

use crate::{game, Otters};
use toy_kit::info::{Demo, Exhibit, Rules, Stroke, Style};
use toy_kit::rounds::Match;
use toy_kit::switches::Switch;
use toy_kit::{Ctx, PointerEvent, Synth, Toy};

impl Toy for Otters {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        Ok(Otters::create(ctx))
    }

    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.camera.ready()
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.camera
            .resize(&ctx.gpu, [ctx.width, ctx.height], ctx.ppp as f32);
        self.lay_out(ctx);
        self.laid = None;
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.steady = ctx.reduce_motion;
    }

    fn pointer(&mut self, _ctx: &mut Ctx, e: PointerEvent) {
        if e.x.is_finite() && e.y.is_finite() && e.t.is_finite() {
            self.pointer_at(e);
        }
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        let dt = if dt.is_finite() {
            dt.clamp(0.0, 0.1)
        } else {
            0.0
        };
        self.t += dt;
        self.bell += dt as f32;
        self.step(ctx, t, dt);
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        self.frame(ctx, target);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn save(&self) -> Option<String> {
        Some(serde_json::json!({ "match": self.d.m.save() }).to_string())
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        let Ok(v) = serde_json::from_str::<serde_json::Value>(saved) else {
            return;
        };
        if let Some(m) = v
            .get("match")
            .and_then(|m| m.as_str())
            .and_then(Match::restored)
        {
            if m.players() == 2 {
                self.d.m = m;
                self.d.game.new_round();
            }
        }
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        self.places()
    }

    fn demo(&self, _ctx: &Ctx) -> Option<Demo> {
        let a = self.places();
        let get = |n: &str| a.iter().find(|(k, _)| k == n).map(|(_, p)| *p);
        let (near, far) = (get("near otter")?, get("far otter")?);
        let mut strokes = Vec::with_capacity(12);
        // two thumbs at once, each knocking two a second, a little apart
        for k in 0..6 {
            strokes.push(Stroke::tap(0.4 + 0.5 * k as f64, near));
            strokes.push(Stroke::tap(0.65 + 0.5 * k as f64, far));
        }
        // then the near one reaches across
        let to = [near[0], near[1] - 80.0];
        strokes.push(Stroke::drag(3.6, 0.3, near, to));
        Some(Demo::new(
            "Two of you, an otter each. Knock in time; swipe across to steal.",
            strokes,
        ))
    }

    fn rules(&self) -> Option<Rules> {
        Some(Rules::lines(&[
            "Sea otters in Elkhorn Slough crack shells on a stone held on the chest, and steal from each other all the time.",
            "How fast should you knock? Two blows a second, so the paws come all the way up. The rules are above.",
            "Tap your half to knock, then tap to eat. Swipe toward the middle to grab the shell your neighbour is eating. When the tide turns, whoever ate more wins the round.",
        ]))
    }

    fn style(&self) -> Option<Style> {
        Some(Style {
            name: "ComiColor Cartoons",
            maker: "Ub Iwerks",
            place: "Beverly Hills",
            year: 1933,
        })
    }

    fn museum(&self) -> Vec<Exhibit> {
        museum()
    }

    fn switches(&self) -> Vec<Switch> {
        Switch::all(&game::RULES, &self.d.game.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        self.d.game.set(i, on);
        self.now = true;
    }
}

/// The museum card (`Toy::museum`), for Terra's wings too.
pub fn museum() -> Vec<Exhibit> {
    vec![
        Exhibit::look(
            "ComiColor Cartoons",
            "Ub Iwerks' studio, Beverly Hills, 1933–36",
            "Inked and painted cels, shot in Cinecolor: two strips of film, printed in red-orange and blue-green.",
        ).at(-118.40, 34.07)
        .see(
            "Watch The Brave Tin Soldier at the Internet Archive",
            "https://archive.org/details/comi-color-cartoons-1934x-02-the-brave-tin-soldier",
        ),
        Exhibit::sound(
            "Carl Stalling's cartoon scores",
            "The music for Iwerks' studio, early 1930s",
            "A small band plays the picture. Every blow is a note, a theft the bulb horn, a dive bubbles.",
        ).at(-118.40, 34.07)
        .see("Read about Carl Stalling", "https://en.wikipedia.org/wiki/Carl_Stalling"),
        Exhibit::real(
            "Tool use in southern sea otters",
            "Law, Tinker, Fujii and others, Science, 2024",
            "Of 196 tagged otters in California, those using stones, mostly females, opened bigger, harder shells and wore their teeth less.",
        ).here()
        .see(
            "Read the paper's record at the USGS",
            "https://www.usgs.gov/publications/tool-use-increases-mechanical-foraging-success-and-tooth-health-southern-sea-otters",
        ),
        Exhibit::place(
            "Elkhorn Slough, Moss Landing",
            "Any time of year",
            "Otters rest by the harbour at Moss Landing. Watch from shore, or by kayak from Kirby Park, and keep well back.",
        )
        .see(
            "Plan a visit with the Elkhorn Slough Foundation",
            "https://www.elkhornslough.org/visit/",
        ),
    ]
}
