//! The Aral Sea (a working title): the sea between Kazakhstan and Uzbekistan that the two rivers feeding it
//! were taken from, for cotton and rice, from the 1960s. The map is the real ground and old seabed (SRTM's,
//! `map.rs`); the water is three basins filled by the rivers less what the canals take and emptied by the sun
//! (`sea.rs`), so the shore walks out across the flat seabed, the sea parts in two and then three, and the
//! water left grows salty. Moynaq's ships are left in the desert; the Kokaral dike goes up in 2005 and the
//! Small Aral fills behind it, its fish and Aralsk's boats come back (`life.rs`). A tap on a canal shuts its
//! gate (or opens it) and the river reaches the sea again; a tap on the dike lays it or bursts it.
//!
//! Drawn as Fyodor Khitruk's *Story of a Crime* (Soyuzmultfilm, 1962) was made, from Sergei Alimov's flat,
//! sharp designs: coloured paper cut with scissors and laid flat under the camera (`cut.rs`, `map.wgsl`,
//! `scene.rs`), shot on twos (`camera.rs`); its sound an optical track of the same years (`sound.rs`).

pub mod camera;
pub mod cut;
pub mod life;
pub mod map;
pub mod scene;
pub mod sea;
#[cfg(test)]
mod sea_tests;
pub mod sound;
pub mod works;

use camera::Camera;
use cut::Stand;
use life::{Happening, Life};
use map::{Map, Meta, View};
use scene::Shot;
use sea::{Event, Sea, EAST, NORTH, WEST};
use sound::{Cue, Sound};
use toy_kit::chrome::Haptic;
use toy_kit::info::{Demo, Rules, Stroke, Style};
use toy_kit::switches::Switch;
use toy_kit::{Ctx, Phase, PointerEvent, Synth, Toy};
use works::Works;

/// Moynaq (lon, lat).
pub const PLACE: (f64, f64) = (59.02, 43.77);
const SEED: u32 = 0xa2a1_1960;
/// A tap: quicker than this, and moving less than this many points.
const TAP_S: f64 = 0.4;
const TAP_PT: f64 = 18.0;
const FINGERS: usize = 5;

struct Finger {
    id: u64,
    down: [f64; 2],
    down_t: f64,
    travelled: f64,
}

pub struct Aral {
    map: Map,
    works: Works,
    sea: Sea,
    life: Life,
    camera: Camera,
    stand: Stand,
    sound: Sound,
    view: View,
    flows: [Vec<f32>; 2],
    fingers: Vec<Finger>,
    cues: Vec<Cue>,
    t: f64,
    steady: bool,
    laid: Option<i64>,
}

impl Aral {
    fn view(ctx: &Ctx, map: &Map) -> View {
        View::of(ctx.width, ctx.height, ctx.ppp, [map.w, map.h])
    }

    fn tap(&mut self, ctx: &mut Ctx, at: [f64; 2]) {
        let k = self.view.ppp;
        let p = [at[0] as f32 * k, at[1] as f32 * k];
        if self.works.on_dike(&self.view, p) {
            self.sea.touch_dike();
            ctx.feel(Haptic::Firm);
            return;
        }
        if let Some((r, c)) = self.works.canal_at(&self.view, p) {
            self.sea.toggle_gate(r, c);
            let shut = !self.sea.gates[r].get(c).copied().unwrap_or(true);
            let at = self.works.canals[r].get(c).map_or(0, |k| k.at);
            self.life.gate(r, c, at, shut);
            ctx.feel(Haptic::Tick);
            return;
        }
        let reach = self.view.pt(18.0);
        let ship = self.life.ships.iter().position(|s| {
            let q = self.view.px(s.at);
            (q[0] - p[0]).hypot(q[1] - p[1] + self.view.pt(3.0)) < reach
        });
        if let Some(i) = ship {
            self.life.knock(i);
            let aground = self.life.ships[i].aground;
            self.cues.push(Cue::Knock { aground });
            ctx.feel(Haptic::Soft);
        }
    }

    fn feel(&self, ctx: &mut Ctx) {
        let mut strongest: Option<Haptic> = None;
        for c in &self.cues {
            let h = match c {
                Cue::Sea(Event::DikeDone | Event::DikeBurst) => Haptic::Thud,
                Cue::Sea(Event::DikePiece(_)) => Haptic::Tick,
                Cue::Life(Happening::Aground(_)) => Haptic::Soft,
                _ => continue,
            };
            if strongest.is_none_or(|s| h as u8 > s as u8) {
                strongest = Some(h);
            }
        }
        if let Some(h) = strongest {
            ctx.feel(h);
        }
    }

    fn ears(&mut self) {
        let h = &self.map.hyps;
        let full = |b: usize| h.area(b, sea::LEVEL_1960).max(1.0);
        let now = |b: usize| h.area(b, self.sea.level[b]);
        let south = ((now(WEST) + now(EAST)) / (full(WEST) + full(EAST))) as f32;
        let north = (now(NORTH) / full(NORTH)) as f32;
        let all: f64 = (0..3).map(full).sum();
        let bare = (1.0 - (0..3).map(now).sum::<f64>() / all) as f32;
        let amu = (self.sea.river(0) / sea::AMU) as f32;
        let syr = (self.sea.river(1) / sea::SYR) as f32;
        let boats = self.life.boats.iter().any(|b| b.out);
        let storm: f32 = self.life.storms.len() as f32 * 0.25;
        self.sound.tell(&self.cues, |e| {
            e.south = south;
            e.north = north;
            e.amu = amu;
            e.syr = syr;
            e.bare = bare;
            e.boats = boats;
            e.storm = storm;
        });
        self.cues.clear();
    }

    fn anchor_list(&self) -> Vec<(String, [f32; 2])> {
        let mut out = Vec::with_capacity(16);
        for (r, name) in ["amu", "syr"].iter().enumerate() {
            for (c, k) in self.works.canals[r].iter().enumerate() {
                let field = [k.end[0] + k.out[0] * 6.0, k.end[1] + k.out[1] * 6.0];
                out.push((format!("{name}{}", c + 1), self.view.px(field)));
            }
        }
        out.push(("dike".into(), self.view.px(self.works.dike.0)));
        out.push(("moynaq".into(), self.view.px(self.map.moynaq)));
        out.push(("aralsk".into(), self.view.px(self.map.aralsk)));
        if let Some(s) = self.life.ships.first() {
            let q = self.view.px(s.at);
            out.push(("ship".into(), [q[0], q[1] - self.view.pt(3.0)]));
        }
        out.push(("sea".into(), self.view.px([200.0, 420.0])));
        out
    }
}

impl Toy for Aral {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let meta: Meta = serde_json::from_slice(&ctx.assets.read("aral.json")?)?;
        let map = Map::new(&meta, &ctx.assets.read("aral.png")?)?;
        let works = Works::new(&map);
        let sea = Sea::new(&map.hyps);
        let mut life = Life::new(&map, SEED);
        life.fill(&map, &sea);
        let view = Self::view(ctx, &map);
        let camera = Camera::new(
            &ctx.gpu,
            [ctx.width, ctx.height],
            [map.w as u32, map.h as u32],
            &map.cells(),
        );
        let course = [map.rivers[0].len(), map.rivers[1].len()];
        Ok(Aral {
            stand: Stand::new(ctx.ppp as f32),
            sound: Sound::default(),
            flows: course.map(Vec::with_capacity),
            fingers: Vec::with_capacity(FINGERS),
            cues: Vec::with_capacity(32),
            t: 0.0,
            steady: ctx.reduce_motion,
            laid: None,
            map,
            works,
            sea,
            life,
            camera,
            view,
        })
    }

    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.camera.ready()
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.view = Self::view(ctx, &self.map);
        self.stand = Stand::new(ctx.ppp as f32);
        self.camera.resize(&ctx.gpu, [ctx.width, ctx.height]);
        self.laid = None;
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.steady = ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        match e.phase {
            Phase::Down => {
                if self.fingers.len() >= FINGERS || self.fingers.iter().any(|f| f.id == e.id) {
                    return;
                }
                self.fingers.push(Finger {
                    id: e.id,
                    down: [e.x, e.y],
                    down_t: e.t,
                    travelled: 0.0,
                });
            }
            Phase::Move => {
                if let Some(f) = self.fingers.iter_mut().find(|f| f.id == e.id) {
                    f.travelled = f.travelled.max((e.x - f.down[0]).hypot(e.y - f.down[1]));
                }
            }
            Phase::Up | Phase::Cancel => {
                let Some(i) = self.fingers.iter().position(|f| f.id == e.id) else {
                    return;
                };
                let f = self.fingers.swap_remove(i);
                let quick = e.t - f.down_t < TAP_S && f.travelled < TAP_PT;
                if quick && e.phase == Phase::Up && e.x.is_finite() && e.y.is_finite() {
                    self.tap(ctx, f.down);
                }
            }
        }
    }

    fn update(&mut self, ctx: &mut Ctx, _t: f64, dt: f64) {
        let dt = dt.clamp(0.0, 0.1);
        self.t += dt;
        self.view = Self::view(ctx, &self.map);
        self.sea.step(&self.map.hyps, dt);
        self.life.step(&self.map, &self.sea, dt as f32, self.steady);
        for r in 0..2 {
            let natural = [sea::AMU, sea::SYR][r];
            let open: [bool; 4] = std::array::from_fn(|c| self.sea.canal_flows(r, c));
            let n = self.map.rivers[r].len();
            self.works.flows(r, natural, &open, n, &mut self.flows[r]);
        }
        self.cues.extend(self.sea.events.drain(..).map(Cue::Sea));
        self.cues
            .extend(self.life.happened.drain(..).map(Cue::Life));
        self.feel(ctx);
        self.ears();
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        let e = Camera::due(self.t);
        // the animator moves the pieces every second exposure
        let d = e / 2;
        if self.laid != Some(d) {
            let shot = Shot {
                map: &self.map,
                sea: &self.sea,
                life: &self.life,
                works: &self.works,
                view: self.view,
                drawing: d,
                flows: &self.flows,
            };
            shot.lay(&mut self.stand);
            self.camera.load(&ctx.gpu, &self.stand);
            let l = self.sea.level;
            let levels = [
                l[NORTH] as f32,
                l[WEST] as f32,
                l[EAST] as f32,
                sea::LEVEL_1960 as f32,
            ];
            self.camera.shoot(&ctx.gpu, &self.view, levels, d);
            self.laid = Some(d);
        }
        self.camera
            .print(&ctx.gpu, target, e, self.view.ppp, self.steady);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn save(&self) -> Option<String> {
        serde_json::to_string(&self.sea).ok()
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        if let Ok(mut s) = serde_json::from_str::<Sea>(saved) {
            s.mend(&self.map.hyps);
            self.sea = s;
            self.life.fish.clear();
            self.life.fill(&self.map, &self.sea);
            self.laid = None;
        }
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let k = self.view.ppp as f64;
        if k <= 0.0 {
            return Vec::new();
        }
        self.anchor_list()
            .into_iter()
            .map(|(n, p)| (n, [p[0] as f64 / k, p[1] as f64 / k]))
            .collect()
    }

    fn demo(&self, _ctx: &Ctx) -> Option<Demo> {
        let a = self.anchors();
        let get = |n: &str| a.iter().find(|(k, _)| k == n).map(|(_, p)| *p);
        Some(Demo::new(
            "The Aral Sea, draining. Tap a red gate to shut its canal.",
            vec![
                Stroke::tap(0.5, get("amu1")?),
                Stroke::tap(1.3, get("amu2")?),
                Stroke::tap(2.1, get("amu3")?),
                Stroke::tap(2.9, get("amu4")?),
            ],
        ))
    }

    fn rules(&self) -> Option<Rules> {
        Some(Rules::lines(&[
            "Two rivers fed the Aral Sea. Since the 1960s, canals take them for cotton and rice.",
            "Where did the sea go? Into the air, faster than the rivers' last water refills it. The salt stays. The rules are above.",
            "Tap a red gate to shut its canal. Tap the dike to hold the north.",
        ]))
    }

    fn style(&self) -> Option<Style> {
        Some(Style {
            name: "Story of a Crime",
            maker: "Fyodor Khitruk",
            place: "Soyuzmultfilm, Moscow",
            year: 1962,
        })
    }

    fn museum(&self) -> Vec<toy_kit::info::Exhibit> {
        museum()
    }

    fn switches(&self) -> Vec<Switch> {
        Switch::all(&sea::RULES, &self.sea.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        self.sea.set(i, on);
    }
}

/// The museum card (`Toy::museum`), and where each label comes from for its wing's globe in Terra.
pub fn museum() -> Vec<toy_kit::info::Exhibit> {
    use toy_kit::info::Exhibit;
    vec![
        Exhibit::look(
            "Story of a Crime",
            "Fyodor Khitruk and Sergei Alimov, Soyuzmultfilm, Moscow, 1962",
            "Eccentric shapes, flat perspective, spare movement: graphic design set in motion. Here the sea is cut again each time its shore moves.",
        ).at(37.62, 55.75)
        .see("Read about Khitruk at the BFI", "https://www.bfi.org.uk/sight-and-sound/news/fyodor-khitruk-1917-2012"),
        Exhibit::sound(
            "The kobyz and the dombra",
            "Karakalpak zhyraus and Kazakh dombra kuy, on an optical track of the 1960s",
            "The southern sea is a bowed horsehair drone that thins as the water goes. The northern one is a dombra, heard while Aralsk's boats are out.",
        ).here()
        .see("Watch the kobyz played at UNESCO", "https://ich.unesco.org/en/USL/art-of-crafting-and-playing-kobyz-02329"),
        Exhibit::real(
            "World of Change: Shrinking Aral Sea",
            "NASA Earth Observatory, from the Terra satellite, 2000 to 2018",
            "A picture a year. In 2014 the eastern lobe of the southern sea was gone; behind the Kok-Aral dike, the northern one held.",
        ).at(-76.85, 38.99)
        .see("See the pictures at NASA", "https://science.nasa.gov/earth/earth-observatory/world-of-change/aral-sea"),
        Exhibit::place(
            "Moynaq, Karakalpakstan",
            "Uzbekistan, 200 km from Nukus",
            "Once a port. Its ships lie in the sand by the old shore, and the water is now far out of sight.",
        )
        .see("Plan a visit on Uzbekistan's tourism portal", "https://uzbekistan.travel/en/i/muynak/"),
    ]
}

toy_kit::ios_shell!(Aral);
