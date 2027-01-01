//! Xiangqi (a working title): Chinese chess as it is played on the benches of the Long Corridor in the
//! Temple of Heaven park, Beijing, by the Asian Xiangqi Federation's laws (`game`), for two people facing
//! each other across a phone flat on a table, or one against the toy (`engine`, thinking in slices of a
//! frame). Before a touch the toy plays itself, a puppet's hand on a rod for each side.
//!
//! It is made as the shadow troupes of Hua County, Shaanxi, make their plays: every disc, the board, the
//! hands and the lamp are pieces of scraped ox hide, carved and dyed (tools/toys/xiangqi/build.py), laid
//! against a cloth screen lit from behind by an oil lamp (`screen`, `lay`). A disc lifted off the cloth goes
//! soft and pale, as a figure held toward the lamp does. The sound is the discs' and the troupe's band
//! (`sound`).

pub mod banded;
pub mod discs;
pub mod engine;
pub mod game;
pub mod hands;
pub mod lay;
pub mod layout;
pub mod play;
pub mod screen;
pub mod sound;

use game::Side;
use lay::{Lay, Sheet};
use layout::Layout;
use play::{Play, Who};
use screen::{Laid, Screen};
use toy_kit::backdrop::BackdropParams;
use toy_kit::{info, Ctx, Phase, PointerEvent, Synth, Toy};

/// Where it is: the Long Corridor of the Temple of Heaven park, Beijing (lon, lat).
pub const PLACE: (f64, f64) = (116.4117, 39.8836);

/// The laws a reader may switch off, as the sheet names them.
pub const LAWS: [&str; 4] = [
    "The generals never face",
    "The elephant's eye",
    "The horse's leg",
    "The cannon's screen",
];

/// The museum card (`Toy::museum`), and where each label comes from for its wing's globe in Terra.
pub fn museum() -> Vec<info::Exhibit> {
    use info::Exhibit;
    vec![
        Exhibit::look(
            "Huaxian shadow puppets",
            "Wang Tianxi, Hua County, Shaanxi, 2006",
            "Ox hide scraped thin, carved by moving the hide under a still knife, dyed red, green and black.",
        )
        .see(
            "See his figures",
            "https://artsandculture.google.com/story/YQXxSQbOimSrJA",
        )
        // Hua County (now Huazhou), Weinan, Shaanxi
        .at(109.76, 34.51),
        Exhibit::sound(
            "Wanwanqiang, the bowl melody",
            "The shadow troupes of Hua County, Shaanxi",
            "Five players and a dozen instruments: the yueqin, the clappers, the copper bowl it is named for.",
        )
        .see(
            "Read about the busy five",
            "https://en.chinaculture.org/chineseway/2014-09/26/content_566002.htm",
        )
        // Hua County (now Huazhou), Weinan, Shaanxi
        .at(109.76, 34.51),
        Exhibit::real(
            "The laws of xiangqi",
            "The World Xiangqi Federation's rules, 2018",
            "Mate or stalemate the general. In a repetition, the side that checked or chased with every move loses.",
        )
        .see(
            "Read the federation's rules",
            "https://www.wxf-xiangqi.org/images/wxf-rules/2018_World_XiangQi_Rules_English2018.pdf",
        )
        // Beijing, where the World Xiangqi Federation was founded in 1993
        .at(116.40, 39.90),
        Exhibit::place(
            "The Long Corridor, Temple of Heaven, Beijing",
            "Seventy-two rooms opened into one gallery in 1937",
            "Come before nine in the morning: the retired regulars play cards and chess along its red frames.",
        )
        .see(
            "Read about it",
            "https://www.travelchinaguide.com/attraction/beijing/temple-of-heaven/long-corridor.htm",
        ),
    ]
}

pub struct Xiangqi {
    screen: Screen,
    sheet: Sheet,
    lay: Layout,
    play: Play,
    sound: sound::Sound,
    laid: Vec<Laid>,
    size: [u32; 2],
    ppp: f64,
    still: bool,
    t: f64,
    /// when the last slap shook the cloth
    slap: ([f64; 2], f64),
}

impl Xiangqi {
    fn points(&self) -> [f64; 2] {
        [
            self.size[0] as f64 / self.ppp,
            self.size[1] as f64 / self.ppp,
        ]
    }

    fn seat_of(&self, s: [f64; 2]) -> Side {
        if self.lay.seats.seat(1).contains(s) {
            Side::Black
        } else {
            Side::Red
        }
    }

    /// The toy's lamp a finger is on, if any.
    fn lamp_at(&self, s: [f64; 2]) -> Option<Side> {
        [Side::Red, Side::Black].into_iter().find(|&side| {
            let mut out = Vec::new();
            let l = Lay {
                sheet: &self.sheet,
                lay: &self.lay,
                ppp: self.ppp,
                out: &mut out,
            };
            let at = l.lamp_at(side);
            self.play.who[side.index()] == Who::Toy
                && (s[0] - at[0]).hypot(s[1] - at[1]) < self.lay.g * 1.1
        })
    }

    fn flush_cues(&mut self) {
        for c in self.play.cues.drain(..) {
            if let play::Cue::Slap { loud, .. } = c {
                if loud > 0.6 {
                    self.slap.1 = self.t;
                }
            }
            self.sound.cue(c);
        }
    }
}

impl Toy for Xiangqi {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let size = [ctx.width.max(1), ctx.height.max(1)];
        let sheet = Sheet::load(&ctx.assets.read("xiangqi-hide.json")?)?;
        let png = ctx.assets.read("xiangqi-hide.png")?;
        let mut screen = Screen::new(&ctx.gpu, png);
        screen.resized(&ctx.gpu, size);
        let lay = Layout::new([size[0] as f64 / ctx.ppp, size[1] as f64 / ctx.ppp]);
        let play = Play::new(&lay);
        Ok(Xiangqi {
            screen,
            sheet,
            play,
            lay,
            sound: sound::Sound::default(),
            laid: Vec::with_capacity(screen::MOST),
            size,
            ppp: ctx.ppp,
            still: ctx.reduce_motion,
            t: 0.0,
            slap: ([0.0; 2], -10.0),
        })
    }

    fn warm(&mut self, ctx: &mut Ctx) -> bool {
        self.screen.warm(&ctx.gpu)
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size = [ctx.width.max(1), ctx.height.max(1)];
        self.ppp = ctx.ppp;
        self.lay = Layout::new(self.points());
        self.play.lifted = None;
        for d in &mut self.play.discs.d {
            if d.home == discs::Home::Held {
                d.home = discs::Home::Point(0);
            }
        }
        // every disc back on its point, at once
        let pos = self.play.game.pos.clone();
        self.play.discs.reset(&pos);
        for i in 0..self.play.discs.d.len() {
            if let Some(t) = self.play.discs.target(i, &self.lay) {
                self.play.discs.d[i].pos = t;
            }
        }
        self.screen.resized(&ctx.gpu, self.size);
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.still = ctx.reduce_motion;
    }

    fn pointer(&mut self, _ctx: &mut Ctx, e: PointerEvent) {
        let s = [e.x, e.y];
        if !s.iter().all(|v| v.is_finite()) {
            return;
        }
        match e.phase {
            Phase::Down => {
                if let Some(side) = self.lamp_at(s) {
                    self.play.brighter(side);
                } else {
                    let seat = self.seat_of(s);
                    self.play.down(&self.lay, e.id, s, seat, e.t);
                }
            }
            Phase::Move => self.play.follow(&self.lay, e.id, s),
            Phase::Up => self.play.up(&self.lay, e.id, false),
            Phase::Cancel => self.play.up(&self.lay, e.id, true),
        }
        self.flush_cues();
    }

    fn update(&mut self, _ctx: &mut Ctx, t: f64, dt: f64) {
        self.t = t;
        self.play.update(&self.lay, t, dt);
        self.flush_cues();
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        let mut laid = std::mem::take(&mut self.laid);
        laid.clear();
        {
            let mut l = Lay {
                sheet: &self.sheet,
                lay: &self.lay,
                ppp: self.ppp,
                out: &mut laid,
            };
            l.all(&self.play, self.t);
        }
        // the lamp leans toward whose turn it is
        let light = self.lay.board(4.0, 4.5 + (self.play.lean - 0.5) * 6.0);
        let k = if self.still { 0.0 } else { 1.0 };
        let flick = ((self.t * 7.3).sin() * 0.6 + (self.t * 17.1).sin() * 0.4) * k;
        let age = (self.t - self.slap.1).clamp(0.0, 10.0);
        let at = self.play.slap_at;
        // and its light falls on the mover's side of the table, the other side in the dusk: -1 Red's, 1 Black's
        let tilt = self.play.lean * 2.0 - 1.0;
        let params = BackdropParams {
            // (the lamp has no use for the clock here: `time` carries its flare at a win, lamp.wgsl)
            time: self.play.flare() as f32,
            scale: (5.2 * self.lay.g * self.ppp) as f32,
            center: [
                (self.lay.up[0] * tilt) as f32,
                (self.lay.up[1] * tilt) as f32,
            ],
            p: [
                (light[0] * self.ppp) as f32,
                (light[1] * self.ppp) as f32,
                flick as f32,
                if self.still { 1.0 } else { 0.0 },
                (at[0] * self.ppp) as f32,
                (at[1] * self.ppp) as f32,
                age as f32,
                self.ppp as f32,
            ],
        };
        self.screen
            .draw(&ctx.gpu, target, [ctx.width, ctx.height], &laid, &params);
        self.laid = laid;
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn save(&self) -> Option<String> {
        let v = serde_json::json!({
            "lines": self.play.game.lines(),
            "who": self.play.who,
            "strength": self.play.strength,
            "laws": self.play.laws.as_array(),
            "match": self.play.matched.save(),
        });
        Some(v.to_string())
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        let Ok(v) = serde_json::from_str::<serde_json::Value>(saved) else {
            return;
        };
        let mut laws = game::Laws::default();
        if let Some(a) = v["laws"].as_array() {
            for (i, on) in a.iter().take(4).enumerate() {
                laws.set(i, on.as_bool().unwrap_or(true));
            }
        }
        let lines = v["lines"].as_str().unwrap_or("");
        let Some(g) = game::Game::from_lines(laws, lines) else {
            return;
        };
        self.play.laws = laws;
        self.play.game = g;
        if let Ok(who) = serde_json::from_value::<[Who; 2]>(v["who"].clone()) {
            self.play.who = who;
        }
        if let Some(s) = v["strength"].as_array() {
            for (i, x) in s.iter().take(2).enumerate() {
                self.play.strength[i] =
                    (x.as_u64().unwrap_or(2) as u8).clamp(1, engine::Strength::MOST);
            }
        }
        if let Some(m) = v["match"]
            .as_str()
            .and_then(toy_kit::rounds::Match::restored)
        {
            if m.players() == 2 {
                self.play.matched = m;
            }
        }
        let pos = self.play.game.pos.clone();
        self.play.discs = discs::Discs::new(&pos, &self.lay);
        self.play.restored();
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let mut out: Vec<(String, [f64; 2])> = (0..game::POINTS)
            .map(|p| (game::point_name(p), self.lay.point(p)))
            .collect();
        let mut v = Vec::new();
        let l = Lay {
            sheet: &self.sheet,
            lay: &self.lay,
            ppp: self.ppp,
            out: &mut v,
        };
        out.push(("lamp-red".into(), l.lamp_at(Side::Red)));
        out.push(("lamp-black".into(), l.lamp_at(Side::Black)));
        out.push((
            "red-half".into(),
            self.lay.strip(Side::Red, 0.5, self.lay.strip_depth() * 0.3),
        ));
        out.push((
            "black-half".into(),
            self.lay
                .strip(Side::Black, 0.5, self.lay.strip_depth() * 0.3),
        ));
        out
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        // take Red, then the central cannon: h2 to e2, the opening the park plays most
        let half = self.lay.strip(Side::Red, 0.5, self.lay.strip_depth() * 0.3);
        let (a, b) = (self.lay.point(7 + 2 * 9), self.lay.point(4 + 2 * 9));
        Some(info::Demo::new(
            "Beijing's park chess. Lift a disc; set it down.",
            vec![
                info::Stroke::tap(0.3, half),
                info::Stroke::drag(1.7, 1.0, a, b),
            ],
        ))
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "Xiangqi as it is played in the Long Corridor of Beijing's Temple of Heaven. Red moves first. Mate or stalemate the other general.",
            "Generals and advisors keep to the palace, elephants to their side of the river. A cannon takes only by jumping one disc.",
            "Switch a law off and the game goes on without it. The rules are above.",
            "The light falls on the side to move. Touch your half to play against the puppet's hand; a friend takes the other side by moving its disc. Tap the hand's lamp to light another wick: each flame makes the toy a stronger player.",
        ]))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "Huaxian shadow puppets",
            maker: "Wang Tianxi",
            place: "Hua County, Shaanxi",
            year: 2006,
        })
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        crate::museum()
    }

    fn switches(&self) -> Vec<toy_kit::switches::Switch> {
        toy_kit::switches::Switch::all(&LAWS, &self.play.laws.as_array())
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if i < LAWS.len() {
            self.play.set_law(i, on, self.t);
            self.flush_cues();
        }
    }
}

toy_kit::ios_shell!(Xiangqi);
