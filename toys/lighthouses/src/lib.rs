//! Lighthouses (a working title): the Raz de Sein, off the Pointe du Raz in Finistère, at night. Ar-Men
//! stands at the west end of the Chaussée de Sein, La Vieille on its rock in the Raz; ships come up from
//! the south and pass outside Ar-Men or through the Raz, steering by what they see and hear (`sea.rs`,
//! `ships.rs`). Fog banks drift in and thicken as the night goes on, and the tide race runs through the
//! passage. A tap sounds your light's fog horn in its own pattern; a hold winds the clockwork that turns its
//! lens. A night lasts two and a half minutes; the ships brought through ride at anchor on the horizon.
//!
//! Alone, you keep La Vieille and Ar-Men keeps itself (you may lend it a hand); two friends on their own
//! phones keep one light each (`net.rs`). Drawn as Jean-François Laguionie made his first films: cut-out
//! figures over landscapes painted in gouache, under the rostrum camera (`scene.rs`, `cut.rs`); its sound
//! a cello over the sea, with the horns (`sound.rs`).

pub mod boats;
pub mod camera;
pub mod cut;
pub mod fog;
pub mod horns;
pub mod keepers;
pub mod net;
pub mod scene;
pub mod sea;
pub mod ships;
pub mod sound;
pub mod touch;
pub mod towers;

use camera::Camera;
use cut::Stand;
use scene::{Layout, Shot, View};
use sea::{Event, Keep, World, AR_MEN, LIGHTS, VIEILLE};
use toy_kit::chrome::Haptic;
use toy_kit::info::{Demo, Exhibit, Rules, Stroke, Style};
use toy_kit::switches::Switch;
use toy_kit::together::{News, Together};
use toy_kit::{Ctx, Phase, PointerEvent, Synth, Toy};

/// La Vieille (lon, lat).
pub const PLACE: (f64, f64) = (-4.7564, 48.0406);
pub const SEED: u32 = 0x1887_0915;

/// A hold: longer than this and it winds; quicker is a tap, the horn.
const HOLD_S: f64 = 0.28;
const FINGERS: usize = 4;
/// The keeper's world this often, a light's winding this often (seconds).
const SNAP_S: f64 = 0.25;
const WIND_S: f64 = 0.5;

struct Finger {
    id: u64,
    light: usize,
    down_t: f64,
    winding: bool,
}

pub struct Lighthouses {
    world: World,
    camera: Camera,
    stand: Stand,
    touches: touch::Touches,
    /// The host's clock at the last update (the fingers' events are on it).
    now: f64,
    sound: sound::Sound,
    fingers: Vec<Finger>,
    at: Layout,
    size: [u32; 2],
    ppp: f64,
    t: f64,
    steady: bool,
    laid: Option<i64>,
    /// The light this phone keeps.
    mine: usize,
    snap_t: f64,
    wind_t: f64,
    /// Who kept each light last frame, who kept it before that, and when it changed hands (a keeper
    /// climbing up to the gallery, or going down).
    kept: [Keep; LIGHTS],
    was: [Keep; LIGHTS],
    changed_t: [f64; LIGHTS],
}

impl Lighthouses {
    fn layout(ctx: &Ctx) -> Layout {
        Layout::of(ctx.width as f32, ctx.height as f32, ctx.ppp as f32)
    }

    fn view(&self) -> View {
        View {
            mine: Some(self.mine),
            steady: self.steady,
            since: self.changed_t.map(|c| (self.t - c).clamp(0.0, 99.0) as f32),
            was: self.was,
        }
    }

    fn shot(&self) -> Shot<'_> {
        Shot::new(&self.world, self.at, self.laid.unwrap_or(0), self.view())
    }

    /// Notes each light changing hands.
    fn handed(&mut self) {
        for i in 0..LIGHTS {
            let k = self.world.lights[i].kept;
            if k != self.kept[i] {
                self.was[i] = self.kept[i];
                self.kept[i] = k;
                self.changed_t[i] = self.t;
            }
        }
    }

    /// Whether this phone may work light `i` (its own, or one that keeps itself).
    fn may(&self, i: usize) -> bool {
        i == self.mine || self.world.lights[i].kept == Keep::Itself
    }

    /// The light a finger at `q` (px) works: a tower it is on (if this phone may work it), else its own.
    fn light_at(&self, q: [f32; 2]) -> usize {
        let shot = self.shot();
        let slack = 26.0 * self.ppp as f32;
        for i in 0..LIGHTS {
            let [cx, top, foot, hw] = shot.tower_box(i);
            let on =
                (q[0] - cx).abs() < hw * 2.0 + slack && q[1] > top - slack && q[1] < foot + slack;
            if on && self.may(i) {
                return i;
            }
        }
        self.mine
    }

    fn horn(&mut self, ctx: &mut Ctx, i: usize) {
        if self.world.sound(i, true) {
            ctx.together.send(format!("{{\"h\":{i}}}"));
        } else {
            // the horn is still sounding its group: the lever clicks under the hand
            self.world.event(Event::Click { light: i });
        }
    }

    fn wind(&mut self, ctx: &mut Ctx, i: usize, on: bool) {
        self.world.wind(i, on);
        self.send_wind(ctx, i);
    }

    fn send_wind(&mut self, ctx: &mut Ctx, i: usize) {
        if ctx.together.with_friends() {
            let l = &self.world.lights[i];
            ctx.together.send(format!(
                "{{\"w\":{i},\"on\":{},\"v\":{:.3}}}",
                l.winding, l.wound
            ));
        }
    }

    /// Who is here, what they said, and who keeps which light now.
    fn together(&mut self, ctx: &mut Ctx) {
        let line = &mut ctx.together;
        for n in line.take_news() {
            if let News::Parted = n {
                self.world.follow = false;
            }
        }
        let keepers = net::keepers(line.me(), line.here());
        let me = line.me();
        self.mine = (0..LIGHTS)
            .find(|&i| keepers[i] == Keep::Me)
            .unwrap_or(VIEILLE);
        for (i, k) in keepers.iter().enumerate() {
            self.world.keep(i, *k);
        }
        let friends = line.with_friends();
        self.world.follow = friends && !line.keeper();
        let keeper_seat = line.here().first().copied();
        for m in line.take() {
            self.heard(&m, me, keeper_seat);
        }
        if !friends {
            return;
        }
        if line.keeper() && self.t - self.snap_t >= SNAP_S {
            self.snap_t = self.t;
            line.send(net::snapshot(&self.world));
        }
        if self.t - self.wind_t >= WIND_S {
            self.wind_t = self.t;
            let i = self.mine;
            self.send_wind(ctx, i);
        }
    }

    /// One message from a friend, checked and used.
    fn heard(&mut self, m: &toy_kit::together::Msg, me: Option<u8>, keeper_seat: Option<u8>) {
        let Some(msg) = net::read(&m.text) else {
            return;
        };
        if Some(m.from) == me {
            return;
        }
        let theirs = net::light_of(m.from);
        if let Some(i) = net::horn(&msg) {
            if theirs == Some(i) || self.world.lights[i].kept == Keep::Itself {
                self.world.sound(i, false);
            }
        }
        if let Some((i, on, v)) = net::winding(&msg) {
            if theirs == Some(i) {
                self.world.lights[i].winding = on;
                self.world.lights[i].wound = v;
            }
        }
        if let Some((i, on)) = net::rule(&msg) {
            self.world.set(i, on);
        }
        if let Some(s) = &msg.s {
            if self.world.follow && Some(m.from) == keeper_seat {
                net::apply(&mut self.world, s, Some(self.mine));
            }
        }
    }

    fn feel(&self, ctx: &mut Ctx, events: &[Event]) {
        let mut strongest: Option<Haptic> = None;
        for e in events {
            let h = match e {
                Event::Blast { mine: true, .. } => Haptic::Firm,
                Event::Wreck { .. } => Haptic::Soft,
                Event::Click { light } if *light == self.mine => Haptic::Tick,
                Event::Through { .. } => Haptic::Tick,
                _ => continue,
            };
            if strongest.is_none_or(|s| (h as u8) > (s as u8)) {
                strongest = Some(h);
            }
        }
        if let Some(h) = strongest {
            ctx.feel(h);
        }
    }
}

impl Toy for Lighthouses {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let mut world = World::new(SEED);
        world.keep(VIEILLE, Keep::Me);
        world.events.clear();
        Ok(Lighthouses {
            world,
            camera: Camera::new(&ctx.gpu),
            stand: Stand::new(ctx.ppp as f32),
            touches: touch::Touches::new(),
            now: 0.0,
            sound: sound::Sound::default(),
            fingers: Vec::with_capacity(FINGERS),
            at: Self::layout(ctx),
            size: [ctx.width, ctx.height],
            ppp: ctx.ppp,
            t: 0.0,
            steady: ctx.reduce_motion,
            laid: None,
            mine: VIEILLE,
            snap_t: 0.0,
            wind_t: 0.0,
            kept: [Keep::Itself, Keep::Me],
            was: [Keep::Itself; LIGHTS],
            changed_t: [-99.0; LIGHTS],
        })
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.at = Self::layout(ctx);
        self.size = [ctx.width, ctx.height];
        self.ppp = ctx.ppp;
        self.stand = Stand::new(ctx.ppp as f32);
        self.laid = None;
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.steady = ctx.reduce_motion;
        self.laid = None;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        let k = self.ppp as f32;
        match e.phase {
            Phase::Down => {
                if self.fingers.len() >= FINGERS || self.fingers.iter().any(|f| f.id == e.id) {
                    return;
                }
                let q = [e.x as f32 * k, e.y as f32 * k];
                let light = self.light_at(q);
                self.touches.down(e.id, q, light, e.t);
                self.laid = None;
                self.fingers.push(Finger {
                    id: e.id,
                    light,
                    down_t: e.t,
                    winding: false,
                });
            }
            Phase::Move => {
                self.touches
                    .moved(e.id, [e.x as f32 * k, e.y as f32 * k], e.t);
            }
            Phase::Up | Phase::Cancel => {
                self.touches.up(e.id, e.t);
                self.laid = None;
                let Some(i) = self.fingers.iter().position(|f| f.id == e.id) else {
                    return;
                };
                let f = self.fingers.swap_remove(i);
                if f.winding {
                    if !self.fingers.iter().any(|o| o.light == f.light && o.winding) {
                        self.wind(ctx, f.light, false);
                    }
                } else if e.phase == Phase::Up && e.t - f.down_t < HOLD_S * 2.0 {
                    self.horn(ctx, f.light);
                }
            }
        }
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        let dt = dt.clamp(0.0, 0.1);
        self.t += dt;
        self.now = t;
        self.touches.age(t);
        self.at = Self::layout(ctx);
        for k in 0..self.fingers.len() {
            let f = &self.fingers[k];
            if !f.winding && t - f.down_t >= HOLD_S {
                let light = f.light;
                self.fingers[k].winding = true;
                self.wind(ctx, light, true);
            }
        }
        self.together(ctx);
        self.handed();
        self.world.step(dt as f32);
        let events = std::mem::take(&mut self.world.events);
        self.feel(ctx, &events);
        let fog = self.world.fog(0.0, 0.45).min(1.5) / 1.5;
        self.sound.tell(&events, fog, self.world.day());
        self.world.events = events;
        self.world.events.clear();
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        let d = (self.t * camera::HZ).floor() as i64;
        if self.laid != Some(d) {
            self.laid = Some(d);
            let shot = Shot::new(&self.world, self.at, d, self.view());
            shot.lay(&mut self.stand);
            self.touches.lay(&shot, &mut self.stand, self.now);
            self.camera.load(&ctx.gpu, &self.stand);
        }
        self.camera
            .shoot(&ctx.gpu, target, self.size, self.ppp as f32, d);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn save(&self) -> Option<String> {
        Some(format!(
            "{{\"best\":{}}}",
            self.world.best.max(self.world.through)
        ))
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        if let Ok(v) = serde_json::from_str::<serde_json::Value>(saved) {
            if let Some(b) = v.get("best").and_then(|b| b.as_u64()) {
                self.world.best = b.min(1000) as u32;
            }
        }
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let k = self.ppp;
        if k <= 0.0 {
            return Vec::new();
        }
        let pt = |q: [f32; 2]| [q[0] as f64 / k, q[1] as f64 / k];
        let shot = self.shot();
        let mid = |i: usize| {
            let [cx, top, foot, _] = shot.tower_box(i);
            pt([cx, top + (foot - top) * 0.5])
        };
        vec![
            ("la vieille".into(), mid(VIEILLE)),
            ("ar-men".into(), mid(AR_MEN)),
            ("sea".into(), pt(self.at.px(0.0, 0.08, 0.0))),
        ]
    }

    fn demo(&self, _ctx: &Ctx) -> Option<Demo> {
        let a = self.anchors();
        let get = |n: &str| a.iter().find(|(k, _)| k == n).map(|(_, p)| *p);
        let tower = get("la vieille")?;
        Some(Demo::new(
            "Keep La Vieille lit. Tap for the horn; hold to wind.",
            vec![Stroke::tap(0.5, tower), Stroke::hold(2.2, 2.0, tower)],
        ))
    }

    fn rules(&self) -> Option<Rules> {
        Some(Rules::lines(&[
            "Ar-Men stands far out, La Vieille by the cliff. In fog, what guides a ship?",
            "Each light's own rhythm, and its horn's. The rules are above: what if both kept one rhythm?",
            "Tap your tower for its horn; hold to wind its clockwork.",
        ]))
    }

    fn style(&self) -> Option<Style> {
        Some(Style {
            name: "La Demoiselle et le violoncelliste",
            maker: "Jean-François Laguionie",
            place: "Paris",
            year: 1965,
        })
    }

    fn museum(&self) -> Vec<Exhibit> {
        museum()
    }

    fn switches(&self) -> Vec<Switch> {
        Switch::all(&sea::RULES, &self.world.on)
    }

    fn set_switch(&mut self, ctx: &mut Ctx, i: usize, on: bool) {
        self.world.set(i, on);
        ctx.together.send(format!("{{\"r\":[{i},{on}]}}"));
    }

    fn together(&self) -> Option<Together> {
        Some(Together::new("lighthouses", 2))
    }
}

/// The museum card (`Toy::museum`), free so a host reads it without opening the toy (Terra's wings).
pub fn museum() -> Vec<Exhibit> {
    vec![
        Exhibit::look(
            "La Demoiselle et le violoncelliste",
            "Jean-François Laguionie, 1965",
            "His first film, made in Paul Grimault's studio: cut-out figures over painted seascapes. A cellist by the sea sets off a storm.",
        ).at(2.35, 48.86)
        .see("Read about it at Premiers Plans", "https://www.premiersplans.org/en/film/la-demoiselle-et-le-violoncelliste"),
        Exhibit::sound(
            "Cello Concerto in D minor",
            "Édouard Lalo, 1876; the music of Laguionie's first film",
            "Here a cello plucks each light's flashes as you see them, and bows each ship home.",
        ).at(2.35, 48.86)
        .see("Read about the concerto", "https://en.wikipedia.org/wiki/Cello_Concerto_(Lalo)"),
        Exhibit::real(
            "Sector lights and fog signals",
            "Ar-Men, 1881; La Vieille, 1887",
            "La Vieille shows white, red and green sectors. Each horn has its own pattern, so a ship can tell them apart.",
        ).here()
        .see("Read about La Vieille", "https://en.wikipedia.org/wiki/La_Vieille"),
        Exhibit::place(
            "The Pointe du Raz",
            "Plogoff, Finistère; a Grand Site de France",
            "A headland more than 70 m high over the Raz, with La Vieille just off it. Walkers come in free.",
        )
        .see("Read Le Routard's guide to Plogoff", "https://www.routard.com/fr/guide/france/bretagne/finistere/pointe-du-raz/plogoff-plougon"),
    ]
}

toy_kit::ios_shell!(Lighthouses);
