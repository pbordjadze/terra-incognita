//! Saltstraumen (a working title): the strongest tidal current in the world, at Saltstraumen near Bodø,
//! Norway, seen from the bridge over its narrows and painted as Witold Giersz painted his films, in oil on
//! one board repainted phase by phase. The race is a vortex method (`flow.rs`): the jet leaves the narrows
//! between two sheets of spin that roll up into whirlpools, which drift, pair, merge, pull the surface down
//! and die; the tide runs it through flood, slack and ebb. The painting is `glass.rs` (the board, wiped,
//! dragged and repainted) with what is painted on it in `land.rs`, `scene.rs`, `pools.rs` and `birds.rs`;
//! the sound is the Polish Radio Experimental Studio's kit, `sound.rs`. A finger in the water is a rock the
//! race sheds whirlpools past; a tap brings eiders down; a drag of the moon runs the tide.

pub mod birds;
pub mod brush;
pub mod flow;
pub mod glass;
mod go;
pub mod land;
pub mod pools;
pub mod scene;
pub mod sound;
pub mod view;

use birds::Birds;
use brush::{hash, Hand};
use flow::{Flow, U_MAX};
use glass::Glass;
use land::Facing;
use scene::{Grid, Water, PHASE};
use sound::{Sound, VOICES};
use std::f64::consts::{PI, TAU};
use toy_kit::{info, Ctx, Phase, PointerEvent, Toy};
use view::Camera;

/// Where it is (lon, lat): the narrows of Saltstraumen (Wikipedia).
pub const PLACE: (f64, f64) = (14.616, 67.228);

/// How many touches of the brush ride the water.
const TOUCHES: usize = 430;
/// How long the race runs before the toy opens, so the whirlpools are already rolling, s.
const WARM: f64 = 95.0;
/// A tap: down and up this quickly, this close.
const TAP_SECONDS: f64 = 0.3;
const TAP_POINTS: f64 = 14.0;
/// How many phases lay down a bare board.
const PRIME: u32 = 4;

struct Finger {
    id: u64,
    down_t: f64,
    down: [f64; 2],
    at: [f64; 2],
    last_t: f64,
    moved: f64,
    /// over the sea, m/s
    vel: [f64; 2],
}

struct MoonDrag {
    id: u64,
    x0: f64,
    theta0: f64,
}

pub struct Maelstrom {
    flow: Flow,
    birds: Birds,
    water: Water,
    grid: Grid,
    glass: Glass,
    hand: Hand,
    cam: Camera,
    sound: Sound,
    size_pt: [f64; 2],
    t: f64,
    /// the phase painted last, and the one due
    painted: Option<u64>,
    due: u64,
    warmed: f64,
    fingers: Vec<Finger>,
    moon: Option<MoonDrag>,
    /// the tide moved by a dragged moon since the last update (radians)
    tide_push: f64,
    voices: [u32; VOICES],
    turns: u32,
    primed: u32,
    /// eiders came down for this slack water
    slack_birds: bool,
    /// The challenge: its go, the boat, the finger steering it (and where it is), the finger that touched
    /// the moored boat, and where a good helmsman would steer now (the plans' `skim`).
    go: toy_kit::challenge::Challenge,
    boat: Option<go::Boat>,
    steer: Option<(u64, [f64; 2])>,
    boat_finger: Option<u64>,
    skim: Option<[f64; 2]>,
}

fn board_size(ctx: &Ctx) -> ([u32; 2], f32) {
    let bppp = if ctx.ppp.is_finite() {
        ctx.ppp.clamp(0.5, 1.5)
    } else {
        1.0
    };
    let p = ctx.points();
    (
        [
            ((p[0] * bppp).round() as u32).max(1),
            ((p[1] * bppp).round() as u32).max(1),
        ],
        bppp as f32,
    )
}

/// An angle brought into -π..π: how far the tide must go to reach `want` the short way round (theta
/// itself wraps at 2π).
fn wrap(a: f64) -> f64 {
    (a + PI).rem_euclid(TAU) - PI
}

fn grid_size(p: [f64; 2]) -> (usize, usize) {
    let cols = 30usize;
    let rows = ((cols as f64 * p[1] / p[0].max(1.0)).round() as usize).clamp(16, 96);
    (cols, rows)
}

impl Maelstrom {
    fn facing(&self) -> Facing {
        if self.flow.dir > 0.0 {
            Facing::Fjord
        } else {
            Facing::Sea
        }
    }

    /// The moon's place across the sky: the tide's phase, one whole cycle across the screen (the moon
    /// goes over in about twelve and a half hours, two tides).
    fn moon_x(&self) -> f64 {
        let u = (0.5 + (self.flow.theta - PI * 0.5) / TAU).rem_euclid(1.0);
        u * self.size_pt[0]
    }

    /// At slack water the eiders come down to feed in the strait (drawn).
    fn slack(&mut self) {
        let u = self.flow.flowing();
        if u.abs() < 0.2 * U_MAX && !self.slack_birds {
            self.slack_birds = true;
            self.birds.land([-35.0, 55.0]);
        } else if u > 0.5 * U_MAX {
            self.slack_birds = false;
        }
    }

    fn in_sky(&self, y: f64) -> bool {
        y < self.cam.horizon() + 26.0
    }

    /// One phase of the painting: the board wiped and dragged, then painted over.
    fn paint_phase(&mut self, ctx: &mut Ctx, phase: u64, quota: f32) {
        let ph = phase as u32;
        self.grid
            .solve(&self.flow, &self.cam, self.glass.ppp as f64);
        self.water.ride(&self.grid, &self.cam, TOUCHES, ph);
        self.hand.clear();
        let sky = land::sky_at(0.12);
        let (facing, moon) = (self.facing(), self.moon_x());
        land::paint(&mut self.hand, &self.cam, facing, quota, ph);
        land::moon(&mut self.hand, &self.cam, moon, ph);
        scene::ground(
            &mut self.hand,
            &self.grid,
            &self.cam,
            facing,
            quota.max(0.3),
            ph,
        );
        scene::moon_path(&mut self.hand, &self.grid, &self.cam, moon, land::MOON, ph);
        self.water
            .paint(&mut self.hand, &self.grid, &self.cam, facing, ph);
        pools::paint(&mut self.hand, &self.cam, &self.flow, sky, ph);
        self.birds.paint(&mut self.hand, &self.cam, ph);
        pools::rocks(&mut self.hand, &self.cam, &self.flow.rocks, ph);
        let mooring = self.mooring();
        go::paint(
            &mut self.hand,
            &self.cam,
            &self.go,
            self.boat.as_ref(),
            mooring,
            ph,
        );
        self.glass
            .phase(&ctx.gpu, &self.grid.gpu, &self.hand.segs, ph);
    }

    /// The board, painted up to the phase due: on a bare board everything laid down a few times over;
    /// after a long frame, two phases at most.
    fn board(&mut self, ctx: &mut Ctx) {
        if self.glass.fresh || self.painted.is_none() {
            for k in 0..PRIME as u64 {
                self.paint_phase(ctx, self.due.wrapping_add(k), 1.0);
            }
            self.painted = Some(self.due);
            return;
        }
        if let Some(p) = self.painted {
            if self.due != p {
                let gap = self.due.saturating_sub(p).clamp(1, 2);
                for k in 0..gap {
                    self.paint_phase(ctx, self.due - (gap - 1 - k), 0.15);
                }
                self.painted = Some(self.due);
            }
        }
    }

    /// The fingers in the water are rocks in the race.
    fn rocks(&mut self, dt: f64) {
        let mut n = 0;
        let cam = self.cam;
        for f in &mut self.fingers {
            // a finger held still slows to a stop
            if self.t - f.last_t > 0.06 {
                let k = (-dt / 0.08).exp();
                f.vel = [f.vel[0] * k, f.vel[1] * k];
            }
            if let Some(w) = cam.unproject(f.at, scene::FAR) {
                if w[0].abs() <= flow::shore(w[1]) {
                    self.flow.put_rock(n, w, f.vel);
                    n += 1;
                }
            }
        }
        self.flow.rocks.truncate(n);
    }

    /// The whirlpools that have a voice: the strongest, nearest ones, each keeping its voice while it lasts.
    fn voice(&mut self) {
        let s = &self.sound.0;
        let race = (self.flow.speed() / U_MAX) as f32;
        s.race.set(race);
        s.capstan.set(0.55 + 0.45 * race);
        let mut best: Vec<(f64, usize)> = Vec::new();
        for (i, v) in self.flow.vortices.iter().enumerate() {
            if let Some((p, k)) = self.cam.sea(v.x, v.y) {
                if p[0] > -20.0 && p[0] < self.size_pt[0] + 20.0 && p[1] < self.size_pt[1] + 20.0 {
                    best.push((v.swirl() * (k / 8.0).min(1.0), i));
                }
            }
        }
        best.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
        best.truncate(VOICES);
        let ids: Vec<u32> = best.iter().map(|b| self.flow.vortices[b.1].id).collect();
        for slot in self.voices.iter_mut() {
            if !ids.contains(slot) {
                *slot = 0;
            }
        }
        for id in &ids {
            if !self.voices.contains(id) {
                if let Some(free) = self.voices.iter_mut().find(|v| **v == 0) {
                    *free = *id;
                }
            }
        }
        for (k, slot) in self.voices.iter().enumerate() {
            let found = self
                .flow
                .vortices
                .iter()
                .find(|v| v.id == *slot && *slot != 0);
            match found.and_then(|v| self.cam.sea(v.x, v.y).map(|(p, kk)| (v, p, kk))) {
                Some((v, p, kk)) => {
                    let dip = if self.flow.on[flow::DIP] {
                        v.dip()
                    } else {
                        0.4
                    };
                    s.hz[k].set((70.0 + 75.0 * v.spin().abs()) as f32);
                    s.amp[k].set(((0.25 + dip / 3.0).min(1.0) * (kk / 8.0).min(1.0)) as f32);
                    s.pan[k].set((p[0] / self.size_pt[0] * 2.0 - 1.0) as f32);
                    s.rate[k].set((v.spin().abs() / TAU * 2.0) as f32);
                }
                None => {
                    s.amp[k].set(0.0);
                    s.rate[k].set(0.0);
                }
            }
        }
        let finger = self
            .flow
            .rocks
            .iter()
            .map(|r| (r.past[0].hypot(r.past[1]) / 14.0).min(1.0))
            .fold(0.0, f64::max);
        s.finger.set(finger as f32);
        let take = |n: &mut u32| std::mem::take(n) as f32;
        s.sheds.add(take(&mut self.flow.sheds));
        s.gulps.add(take(&mut self.flow.gulps));
        s.merges.add(take(&mut self.flow.merges));
        s.landings.add(take(&mut self.birds.landed));
        s.dives.add(take(&mut self.birds.dived));
        if self.flow.turns != self.turns {
            self.turns = self.flow.turns;
            s.turns.add(1.0);
        }
    }

    fn lift(&mut self, ctx: &mut Ctx, e: &PointerEvent, tap: bool) {
        if self.moon.as_ref().is_some_and(|m| m.id == e.id) {
            self.moon = None;
            self.tide_push = 0.0;
            return;
        }
        if let Some(i) = self.fingers.iter().position(|f| f.id == e.id) {
            let f = self.fingers.remove(i);
            if tap && e.t - f.down_t < TAP_SECONDS && f.moved < TAP_POINTS {
                if let Some(w) = self.cam.unproject(f.down, scene::FAR) {
                    if w[0].abs() <= flow::shore(w[1]) {
                        self.birds.land(w);
                        ctx.haptic();
                    }
                }
            }
        }
    }
}

impl Toy for Maelstrom {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let size_pt = ctx.points();
        let (bsize, bppp) = board_size(ctx);
        let (cols, rows) = grid_size(size_pt);
        Ok(Maelstrom {
            flow: Flow::new(),
            birds: Birds::default(),
            water: Water::new(),
            grid: Grid::new(cols, rows),
            glass: Glass::new(&ctx.gpu, bsize, bppp, [cols as u32, rows as u32]),
            hand: Hand::new(bppp),
            cam: Camera::new(size_pt),
            sound: Sound::default(),
            size_pt,
            t: 0.0,
            painted: None,
            due: 0,
            warmed: 0.0,
            fingers: Vec::new(),
            moon: None,
            tide_push: 0.0,
            voices: [0; VOICES],
            turns: 0,
            slack_birds: false,
            primed: 0,
            go: toy_kit::challenge::Challenge::new(None),
            boat: None,
            steer: None,
            boat_finger: None,
            skim: None,
        })
    }

    fn warm(&mut self, ctx: &mut Ctx) -> bool {
        // the race runs on its own a while (its tide held at full flood), so the toy opens on whirlpools
        // already rolling; then the bare board is laid down, a phase a slice
        if !self.flow.warm(WARM, 240, &mut self.warmed) {
            return false;
        }
        if self.primed < PRIME {
            self.paint_phase(ctx, self.primed as u64, 1.0);
            self.primed += 1;
            self.painted = Some(0);
        }
        self.primed >= PRIME
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size_pt = ctx.points();
        self.cam = Camera::new(self.size_pt);
        let (bsize, bppp) = board_size(ctx);
        let (cols, rows) = grid_size(self.size_pt);
        if [cols as u32, rows as u32] != self.glass.grid() {
            self.grid = Grid::new(cols, rows);
            self.glass = Glass::new(&ctx.gpu, bsize, bppp, [cols as u32, rows as u32]);
        } else {
            self.glass.resize(&ctx.gpu, bsize, bppp);
        }
        self.hand = Hand::new(bppp);
        self.water = Water::new();
        self.painted = None;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        if !e.x.is_finite() || !e.y.is_finite() {
            return;
        }
        if self.challenge_pointer(&e) {
            return;
        }
        match e.phase {
            Phase::Down => {
                if self.in_sky(e.y) {
                    if self.moon.is_none() {
                        self.tide_push = 0.0;
                        self.moon = Some(MoonDrag {
                            id: e.id,
                            x0: e.x,
                            theta0: self.flow.theta,
                        });
                    }
                } else if self.fingers.len() < 5 && !self.fingers.iter().any(|f| f.id == e.id) {
                    self.fingers.push(Finger {
                        id: e.id,
                        down_t: e.t,
                        down: [e.x, e.y],
                        at: [e.x, e.y],
                        last_t: e.t,
                        moved: 0.0,
                        vel: [0.0; 2],
                    });
                }
            }
            Phase::Move => {
                if let Some(m) = self.moon.as_ref().filter(|m| m.id == e.id) {
                    let want = m.theta0 + TAU * (e.x - m.x0) / self.size_pt[0].max(1.0);
                    self.tide_push = wrap(want - self.flow.theta);
                    return;
                }
                let cam = self.cam;
                if let Some(f) = self.fingers.iter_mut().find(|f| f.id == e.id) {
                    let dt = (e.t - f.last_t).max(1e-3);
                    let to = [e.x, e.y];
                    f.moved = f.moved.max((to[0] - f.down[0]).hypot(to[1] - f.down[1]));
                    if let (Some(a), Some(b)) = (
                        cam.unproject(f.at, scene::FAR),
                        cam.unproject(to, scene::FAR),
                    ) {
                        let v = [(b[0] - a[0]) / dt, (b[1] - a[1]) / dt];
                        let k = (dt / 0.05).min(1.0);
                        f.vel = [
                            f.vel[0] + (v[0] - f.vel[0]) * k,
                            f.vel[1] + (v[1] - f.vel[1]) * k,
                        ];
                    }
                    f.at = to;
                    f.last_t = e.t;
                }
            }
            Phase::Up => self.lift(ctx, &e, true),
            Phase::Cancel => self.lift(ctx, &e, false),
        }
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        let dt = if dt.is_finite() {
            dt.clamp(0.0, 0.1)
        } else {
            0.0
        };
        self.t = t;
        self.rocks(dt);
        let tide = if self.go.on() {
            0.0
        } else if self.moon.is_some() {
            std::mem::take(&mut self.tide_push).clamp(-PI * 0.5, PI * 0.5)
        } else {
            dt * self.flow.tide_rate()
        };
        let facing = self.facing();
        self.flow.run(dt, tide);
        self.slack();
        if self.facing() != facing {
            // across the bridge: the eiders we watched are behind us; on this side some are down already
            self.birds.eiders.clear();
            self.birds.land([-30.0, 40.0]);
        }
        self.birds.update(&self.flow, dt);
        self.challenge_step(ctx, t, dt);
        self.voice();
        if t.is_finite() && t >= 0.0 {
            self.due = (t / PHASE) as u64;
        }
        self.board(ctx);
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        // the board as the last update left it (painted there, so what it holds never depends on how
        // often it is photographed); a draw before any update finds it bare and lays it down
        if self.glass.fresh || self.painted.is_none() {
            self.board(ctx);
        }
        let frame = (self.t * 24.0).max(0.0) as u32;
        let flick = (hash(frame, 77) - 0.5) * 0.035;
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.glass.shoot(&ctx.gpu, &mut enc, target, frame, flick);
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn synth(&mut self) -> Option<Box<dyn toy_kit::Synth>> {
        Some(self.sound.synth())
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let mut out = Vec::new();
        let mut name = |n: &str, x: f64, y: f64| {
            if let Some((p, _)) = self.cam.sea(x, y) {
                out.push((n.to_string(), p));
            }
        };
        name("shear", -flow::HALF, 70.0);
        name("jet", 0.0, 120.0);
        name("still", -88.0, 70.0);
        name("near", -flow::HALF + 8.0, 20.0);
        out.push(("moon".into(), [self.moon_x(), self.cam.horizon() * 0.38]));
        out.push(("boat".into(), self.boat_on_screen()));
        if let Some(s) = self.skim {
            out.push(("skim".into(), s));
        }
        out
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let s = self.size_pt;
        Some(info::Demo::new(
            "The tide races through Saltstraumen. Touch the water.",
            vec![info::Stroke::drag(
                0.3,
                1.5,
                [s[0] * 0.2, s[1] * 0.7],
                [s[0] * 0.8, s[1] * 0.6],
            )],
        ))
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "At Saltstraumen, every six hours the tide forces 400 million m³ of sea through a strait 150 m wide.",
            "Where the race shears past still water it rolls up into whirlpools up to 10 m across. The rules are above.",
            "Hold a finger in the water to set a rock in the race. Tap for eiders. Drag the moon to turn the tide.",
            "Touch the boat by the shore and steer it: how many whirlpools can it pass?",
        ]))
    }

    fn kept(&self) -> Option<String> {
        self.go.kept()
    }

    fn take_kept(&mut self, kept: &str) {
        self.go.take_kept(kept);
    }

    fn buttons(&self, _ctx: &Ctx) -> Vec<(String, [f64; 2])> {
        let say = if self.go.on() {
            format!("Stop: {}", self.go.say("whirlpools"))
        } else {
            format!("Take the boat out, {}", self.go.say("whirlpools"))
        };
        vec![(say, self.boat_on_screen())]
    }

    fn press(&mut self, _ctx: &mut Ctx, i: usize, t: f64) {
        if i == 0 {
            self.start_or_stop(t);
        }
    }

    fn museum(&self) -> Vec<toy_kit::info::Exhibit> {
        use toy_kit::info::Exhibit;
        vec![
            Exhibit::look(
                "Koń (The Horse)",
                "Witold Giersz, Poland, 1967",
                "Oil paint pushed around on glass under the camera, each frame painted over the last.",
            )
            .see("Read Giersz on painting animation", "https://www.bfi.org.uk/sight-and-sound/interviews/wild-horses-witold-giersz-art-animation"),
            Exhibit::sound(
                "The Polish Radio Experimental Studio",
                "Warsaw, founded 1957",
                "Tone generators, filters and tape played backward, at other speeds and through multiplied reverberation.",
            )
            .see("Read about the Studio at MoMA", "https://post.moma.org/?p=3578"),
            Exhibit::real(
                "Saltstraumen",
                "Skjerstad Fjord, Nordland, Norway",
                "Every six hours the tide forces a whole fjord through a strait 150 m wide. The race rolls up into whirlpools.",
            )
            .see("Read about Saltstraumen", "https://en.wikipedia.org/wiki/Saltstraumen"),
            Exhibit::place(
                "Saltstraumen, near Bodø",
                "At high or low tide, from the bridge or the shore",
                "About 10 km southeast of Bodø. Every six hours the race turns and runs again.",
            )
            .see("Plan a visit", "https://www.visitnorway.com/listings/saltstraumen/502043/"),
        ]
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "Koń",
            maker: "Witold Giersz",
            place: "Studio Miniatur Filmowych",
            year: 1967,
        })
    }

    fn switches(&self) -> Vec<toy_kit::switches::Switch> {
        toy_kit::switches::Switch::all(&flow::RULES, &self.flow.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(o) = self.flow.on.get_mut(i) {
            if *o != on {
                *o = on;
                // the race runs ahead a few seconds, so what the rule held together shows at once
                if i != flow::DIP {
                    self.flow.hurry = 4.0;
                }
            }
        }
    }

    fn about(&self, _ctx: &Ctx) -> Option<toy_kit::chrome::About> {
        Some(toy_kit::chrome::About {
            name: "Saltstraumen".into(),
            place: "Saltstraumen, near Bodø, Norway".into(),
            line: "The strongest tidal current rolls up into whirlpools.".into(),
        })
    }
}

toy_kit::ios_shell!(Maelstrom);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_moon_dragged_past_the_wrap_moves_the_tide_a_little() {
        // theta just past 2π wraps to near 0; the moon wants just under 2π: a small step back
        let d = wrap(TAU - 0.05 - 0.02);
        assert!((d + 0.07).abs() < 1e-9, "{d}");
        assert!((wrap(0.3) - 0.3).abs() < 1e-12);
    }
}
