//! Everything that happens at the tree, without pictures: the day, the colony, your bird and everyone
//! else's, the shared nest, and what the pen is to ink next. The toy (`lib.rs`) draws it and plays it; the
//! world's tests (`world_tests.rs`) step it with forty strangers.

use crate::birds::{Bird, Colony, Did, Feel, Leg, Who};
use crate::day::{self, Day};
use crate::falcon::{Falcon, Lizard};
use crate::ink::{Ink, Stroke};
use crate::nest::{self, Whose, ADDED_MAX, CELLS, ROWS};
use crate::scene;
use crate::sound::{Hit, Sound};
use crate::world::{Net, World};

/// The most of everyone else's birds drawn at once (their straws all count), and the most perched at one
/// chamber's mouth: the rest wait out on the boughs.
pub const MAX_DRAWN: usize = 12;
pub const MAX_PERCHED: usize = 6;

/// Where everyone else's birds wait when their chamber's mouth is taken: the boughs' ends, out of the way.
const BOUGHS: [[f64; 2]; 8] = [
    [-3.3, 4.6],
    [3.4, 4.65],
    [-2.6, 5.85],
    [2.8, 5.85],
    [-1.15, 6.2],
    [1.45, 6.25],
    [-2.95, 3.95],
    [3.05, 4.0],
];

/// The rules, as switches.
pub const RULES: [&str; 3] = [
    "The colony builds",
    "A pygmy falcon lodges",
    "Deep thatch keeps it mild",
];

pub struct Play {
    pub net: Box<dyn Net>,
    pub world: World,
    pub day: Day,
    pub colony: Colony,
    pub me: Bird,
    pub others: Vec<Bird>,
    pub falcon: Falcon,
    pub lizard: Lizard,
    /// my own straws in each cell (inked red), and how many of them are on the sheet
    pub mine: [u8; CELLS],
    mine_inked: [u8; CELLS],
    pub on: [bool; 3],
    pub sound: Sound,
    /// the colony's straws: what its nest will hold, and what it holds now (it opens still thatching)
    pub base: [u8; CELLS],
    pub colony_now: [u8; CELLS],
    /// what is inked on the sheet now: the colony's straws and people's
    pub inked: [[u8; CELLS]; 2],
    /// cells whose new straws wait for the bird bringing them (until when)
    hold: Vec<(usize, f64)>,
    /// the chambers' mouths inked for newcomers (sites)
    doors: Vec<usize>,
    /// what the pen is to ink next, and whether it starts a new sheet first
    pub orders: Vec<Stroke>,
    /// pencil guidelines to lay at once (where a finger asked for a straw)
    pub pencil: Vec<Stroke>,
    pub new_sheet: bool,
    pub hatched: bool,
    pub bottom: f64,
    pub top: f64,
    /// the ground, the tree and the grass, made once for a screen (they never change)
    scenery: Vec<Stroke>,
    grass: Vec<Stroke>,
    scenery_for: f64,
    pub t: f64,
    chip: f64,
}

impl Play {
    pub fn new(net: Box<dyn Net>, sound: Sound) -> Play {
        let base = nest::base();
        let mut colony_now = base;
        for (c, lack) in nest::gaps(&base) {
            colony_now[c] -= lack;
        }
        let me_seat = net.me();
        let home = nest::site(nest::site_of(me_seat));
        let mut me = Bird::new(Who::Me, home, 7);
        me.straws = me.bunch();
        me.chamber = Some(nest::site_of(me_seat));
        Play {
            net,
            world: World::new(),
            day: Day::new(),
            colony: Colony::new(),
            me,
            others: Vec::new(),
            falcon: Falcon::new(),
            lizard: Lizard::new(),
            mine: [0; CELLS],
            mine_inked: [0; CELLS],
            on: [true; 3],
            sound,
            base,
            colony_now,
            inked: [[0; CELLS]; 2],
            hold: Vec::new(),
            doors: Vec::new(),
            orders: Vec::new(),
            pencil: Vec::new(),
            new_sheet: true,
            hatched: false,
            bottom: -3.0,
            top: 11.0,
            scenery: Vec::new(),
            grass: Vec::new(),
            scenery_for: f64::NAN,
            t: 0.0,
            chip: 0.0,
        }
    }

    /// The cell a straw goes into for a finger at `p` (m): the nearest one the nest reaches that has room.
    pub fn target(&self, p: [f64; 2]) -> Option<usize> {
        pick(&self.base, &self.world.view(), p, &[])
    }

    /// Up to `n` cells near `p` for a bunch of straws, the nearest first, none twice.
    pub fn targets(&self, p: [f64; 2], n: usize) -> Vec<usize> {
        let view = self.world.view();
        let mut out = Vec::new();
        for _ in 0..n {
            match pick(&self.base, &view, p, &out) {
                Some(c) => out.push(c),
                None => break,
            }
        }
        out
    }

    /// A finger came down at `p`: your bird shows it heard at once, and whistles.
    pub fn touch(&mut self, p: [f64; 2]) {
        let x = ((p[0] + 3.4) / 6.8) as f32;
        self.sound.hit(Hit::Call { x });
        self.me.heard = 0.6;
    }

    /// Whether a point is down on the sand, where the grass is.
    pub fn on_ground(p: [f64; 2]) -> bool {
        p[1] < scene::horizon(p[0]) + 0.1
    }

    pub fn night(&self) -> bool {
        day::light(self.day.hour) < 0.3
    }

    /// A tap at `p` (m): your bird takes a straw there, or by night lines its chamber.
    /// On the grass, it goes down for a bunch of straws there and weaves them in by its chamber; on the
    /// nest, it weaves one where the finger was.
    pub fn tap(&mut self, p: [f64; 2]) {
        if self.night() {
            if let Some(c) = self.target(self.me.home) {
                self.me.line(c);
            }
        } else if Play::on_ground(p) {
            let home = self.me.home;
            let cells = self.targets([home[0], home[1] + 0.1], self.me.bunch() as usize);
            if let Some(&c) = cells.first() {
                self.me.fetch(Bird::tuft_near(p), c);
                for &n in &cells[1..] {
                    self.me.next.push(n);
                }
                for c in cells {
                    self.guide(c);
                }
            }
        } else if let Some(c) = self.target(p) {
            self.me.ask(c);
            self.guide(c);
        }
    }

    /// A pencilled guide where a straw is to go: drawn at once, faint, and inked over when the bird gets
    /// there, as a drawtoon's ink went over its rubbed-out pencil.
    fn guide(&mut self, c: usize) {
        let view = self.world.view();
        let k = STROKES * (view[c] + self.me.next.iter().filter(|&&n| n == c).count() as u8);
        for j in 0..STROKES - 1 {
            let mut s = people_straw(c, k + j, false, true);
            s.ink = Ink::Pencil;
            s.dark = 0.75;
            s.weight = 0.9;
            if self.pencil.len() < 24 {
                self.pencil.push(s);
            }
        }
    }

    /// A finger carrying your bird: it flies where the finger is.
    pub fn carry(&mut self, p: [f64; 2], dt: f64) {
        let b = &mut self.me;
        b.legs.clear();
        b.next.clear();
        b.inside = false;
        let k = (dt * 14.0).min(1.0);
        let to = [p[0], p[1].max(-0.2)];
        let dx = to[0] - b.pos[0];
        if dx.abs() > 0.01 {
            b.face = dx.signum();
        }
        b.pos = [b.pos[0] + dx * k, b.pos[1] + (to[1] - b.pos[1]) * k];
        b.flying = true;
        if b.straws < b.bunch() && Play::on_ground(b.pos) {
            // a straw pulled from the grass where the finger is
            b.straws = b.bunch();
        }
    }

    /// The finger let your bird go at `p`: the straw goes in there if the nest is near, and it goes home.
    /// The finger let your bird go at `p`: what's in its bill goes into the nest nearest there, and it
    /// goes home.
    pub fn drop_at(&mut self, p: [f64; 2]) {
        self.me.flying = false;
        let cells = if self.me.straws > 0 && !self.night() {
            self.targets(p, self.me.straws as usize)
        } else {
            Vec::new()
        };
        if cells.is_empty() {
            let home = self.me.home;
            self.me.push(Leg::Fly {
                to: home,
                ret: true,
            });
            return;
        }
        for c in cells {
            self.me.ask(c);
            self.guide(c);
        }
    }

    /// The world gave me another seat (joining it, or coming back after a drop): my chamber is that seat's,
    /// where the others see me, and my bird makes for it.
    fn reseat(&mut self) {
        let site = nest::site_of(self.net.me());
        if self.me.chamber.is_some() && self.me.chamber != Some(site) {
            self.me.chamber = Some(site);
            self.me.home = nest::site(site);
        }
    }

    /// One step of the world.
    pub fn update(&mut self, t: f64, dt: f64) {
        self.t = t;
        self.reseat();
        self.day.run(dt);
        self.world.step(self.net.as_mut(), t);
        self.people();
        self.night_and_day();
        let busy = day::busy(self.day.hour);
        let gaps: Vec<usize> = (0..CELLS)
            .filter(|&c| self.colony_now[c] < self.base[c])
            .collect();
        let tend: Vec<usize> = (0..CELLS)
            .filter(|&c| self.base[c] > 0 && c / nest::COLS >= ROWS / 3)
            .step_by(3)
            .collect();
        self.colony.choose(busy, self.on[0], &gaps, &tend);
        let mut did = Vec::new();
        for b in self.colony.birds.iter_mut() {
            b.run(dt, &mut did);
        }
        self.me.run(dt, &mut did);
        for b in self.others.iter_mut() {
            b.run(dt, &mut did);
        }
        self.others.retain(|b| !b.gone);
        if self.on[1] {
            self.lizard.run(dt);
            self.falcon.run(dt, &mut self.lizard);
            if self.falcon.called {
                self.sound.hit(Hit::Falcon);
                if matches!(self.falcon.doing, crate::falcon::Doing::Stoop { .. }) {
                    self.colony.scatter(self.falcon.perch);
                }
            }
        }
        for d in did {
            self.did(d, t);
        }
        self.feel();
        self.ink_news(t);
        self.sound.0.light.set(day::light(self.day.hour) as f32);
        self.sound
            .0
            .busy
            .set((busy * if self.on[0] { 1.0 } else { 0.2 }) as f32);
    }

    /// Who came and went; what the others wove.
    fn people(&mut self) {
        for seat in std::mem::take(&mut self.world.arrived) {
            self.arrive(seat);
        }
        for seat in std::mem::take(&mut self.world.left) {
            if let Some(b) = self.others.iter_mut().find(|b| b.who == Who::Seat(seat)) {
                b.legs.clear();
                b.next.clear();
                b.inside = false;
                let away = [if b.pos[0] > 0.0 { 4.8 } else { -4.8 }, 8.0];
                b.push(Leg::Away { to: away });
            }
        }
        let night = self.night();
        for (seat, cell) in std::mem::take(&mut self.world.events) {
            if !self.others.iter().any(|b| b.who == Who::Seat(seat)) {
                // someone not drawn yet: in, if there's room in the picture
                self.arrive(seat);
            }
            match self.others.iter_mut().find(|b| b.who == Who::Seat(seat)) {
                Some(b) if b.legs.len() < 10 => {
                    if night {
                        b.line(cell as usize);
                    } else {
                        b.errand(cell as usize);
                    }
                    if self.hold.len() < 128 {
                        self.hold.push((cell as usize, self.t + 6.0));
                    }
                }
                _ => {}
            }
        }
    }

    /// Someone new: their weaver flies in from over the dunes to their chamber's mouth, or, with that
    /// taken, to a bough's end to wait; with the picture full, it isn't drawn (its straws still go in).
    fn arrive(&mut self, seat: u32) {
        if self.others.len() >= MAX_DRAWN || self.others.iter().any(|b| b.who == Who::Seat(seat)) {
            return;
        }
        let site = nest::site_of(seat);
        let taken = |h: [f64; 2], others: &[Bird], me: &Bird| {
            std::iter::once(me)
                .chain(others.iter())
                .any(|b| (b.home[0] - h[0]).abs() < 0.2 && (b.home[1] - h[1]).abs() < 0.2)
        };
        let mut home = nest::site(site);
        let perched = self.others.iter().filter(|b| b.chamber.is_some()).count();
        let mut perch = true;
        if perched >= MAX_PERCHED || taken(home, &self.others, &self.me) {
            let Some(&h) = BOUGHS.iter().find(|&&h| !taken(h, &self.others, &self.me)) else {
                return;
            };
            home = h;
            perch = false;
        }
        let mut b = Bird::new(Who::Seat(seat), home, 31 + seat as u64);
        b.straws = b.bunch();
        b.chamber = perch.then_some(site);
        b.pos = [if home[0] > 0.0 { 4.6 } else { -4.6 }, 7.5];
        b.push(Leg::Fly {
            to: home,
            ret: false,
        });
        self.others.push(b);
        if perch {
            self.door(site);
        }
    }

    /// Into the chambers at nightfall, out at dawn; a new sheet each morning.
    fn night_and_day(&mut self) {
        let light = day::light(self.day.hour);
        let night = light < 0.3;
        for b in std::iter::once(&mut self.me).chain(self.others.iter_mut()) {
            if night && !b.inside && b.legs.is_empty() && b.chamber.is_some() {
                let home = b.home;
                b.push(Leg::Fly {
                    to: home,
                    ret: true,
                });
                b.push(Leg::Enter);
            } else if !night && b.inside && b.legs.is_empty() {
                b.push(Leg::Leave);
            }
        }
        if light < 0.35 && !self.hatched && (self.day.hour >= 12.0 || light < 0.2) {
            self.hatched = true;
            self.orders.extend(crate::sky::hatching(self, self.bottom));
        }
        if light > 0.2 && self.hatched && self.day.hour < 12.0 {
            // morning: the night's sheet is put aside and the drawing, made again on a clean one under the
            // camera's shutter, comes up whole (`Weavers::new_sheet`), never a blank page re-inked
            self.hatched = false;
            self.new_sheet = true;
        }
    }

    fn did(&mut self, d: Did, t: f64) {
        match d {
            Did::Wove { who, cell, at } => {
                let x = ((at[0] + 3.4) / 6.8) as f32;
                let pan = ((at[0] / 3.4) as f32).clamp(-1.0, 1.0);
                match who {
                    Who::Colony => {
                        if self.colony_now[cell] < self.base[cell] {
                            self.colony_now[cell] += 1;
                        }
                        if t - self.chip > 0.12 {
                            self.chip = t;
                            self.sound.hit(Hit::Straw { who: 2, x, pan });
                        }
                    }
                    Who::Me => {
                        if self.world.weave(self.net.as_ref(), cell, t) {
                            self.mine[cell] = (self.mine[cell] + 1).min(ADDED_MAX);
                            self.sound.hit(Hit::Straw {
                                who: 0,
                                x,
                                pan: 0.0,
                            });
                        }
                    }
                    Who::Seat(_) => {
                        self.hold.retain(|h| h.0 != cell);
                        self.sound.hit(Hit::Straw {
                            who: 1,
                            x,
                            pan: pan * 0.8,
                        });
                    }
                }
            }
            Did::TookOff { .. } | Did::Picked { .. } => {}
        }
    }

    /// How each bird feels in its chamber or on its perch: cold or hot as thin as its thatch is.
    fn feel(&mut self) {
        let view = self.world.view();
        let thatch = self.on[2];
        let out = self.day.outside();
        let counts = |c: usize| self.colony_now[c] + view[c];
        let judge = |at: [f64; 2], inside: bool| {
            let d = if thatch {
                nest::depth(&counts, at)
            } else {
                0.0
            };
            let t = if inside || !day::light(self.day.hour).gt(&0.3) {
                nest::chamber(out, d, true)
            } else {
                // perched in the open: the shade of the nest, no more
                nest::chamber(out, d * 0.4, false)
            };
            if t < 8.0 {
                Feel::Cold
            } else if t > 33.0 {
                Feel::Hot
            } else {
                Feel::Snug
            }
        };
        self.me.feel = judge(self.me.home, self.me.inside);
        for b in self.others.iter_mut() {
            b.feel = judge(b.home, b.inside);
        }
        for b in self.colony.birds.iter_mut() {
            b.feel = judge(b.home, b.inside);
        }
    }

    /// What the pen inks next: straws now in the nest that aren't on the sheet yet.
    fn ink_news(&mut self, t: f64) {
        self.hold.retain(|h| h.1 > t);
        if self.new_sheet {
            return;
        }
        let view = self.world.view();
        let counts = |c: usize| self.colony_now[c] + view[c];
        let edges: Vec<bool> = (0..CELLS).map(|c| nest::edge(&counts, c)).collect();
        for c in 0..CELLS {
            while self.inked[0][c] < self.colony_now[c] {
                let k = self.inked[0][c];
                self.orders.push(straw(c, k, Whose::Colony, edges[c]));
                self.inked[0][c] += 1;
            }
            if self.hold.iter().any(|h| h.0 == c) {
                continue;
            }
            while self.inked[1][c] < view[c] {
                let k = self.inked[1][c];
                let red = self.mine_inked[c] < self.mine[c];
                if red {
                    self.mine_inked[c] += 1;
                }
                if k < INKED_MAX {
                    for j in 0..STROKES {
                        self.orders
                            .push(people_straw(c, STROKES * k + j, edges[c], red));
                    }
                }
                self.inked[1][c] += 1;
            }
            // A straw inked here that the keeper's nest doesn't hold yet (a phone's own straw on its way, or
            // one the keeper never had) stays: ink isn't taken back mid-scene, and drawing the sheet again
            // here wiped the whole tree off the friend's phone each time a nest crossed a straw in flight.
            // The next straws here are inked once the nest holds more than the sheet shows.
        }
    }

    /// A new sheet: everything inked again in the pen's order, the ground first, the grass last.
    pub fn sheet(&mut self) -> Vec<Stroke> {
        self.new_sheet = false;
        if self.scenery_for != self.bottom || self.scenery.is_empty() {
            let mut seed = 1;
            let ground = scene::ground(self.bottom, &mut seed);
            let (tree, trunk) = scene::tree(&mut seed);
            let mut s = scene::hidden_by(ground, &trunk);
            s.extend(tree);
            s.extend(scene::nest_lines(&mut seed));
            self.scenery = s;
            self.grass.clear();
            for (i, t) in scene::tufts().iter().enumerate() {
                let size = 0.45 + 0.12 * (-t[1]).max(0.0);
                let mut seed = 5000 + i as u64 * 100;
                self.grass.extend(scene::tuft(*t, size, &mut seed));
            }
            self.scenery_for = self.bottom;
        }
        let mut out = self.scenery.clone();
        let view = self.world.view();
        let counts = |c: usize| self.colony_now[c].max(self.base[c].min(1)) + view[c];
        let edges: Vec<bool> = (0..CELLS).map(|c| nest::edge(&counts, c)).collect();
        for c in 0..CELLS {
            for k in 0..self.colony_now[c] {
                out.push(straw(c, k, Whose::Colony, edges[c]));
            }
            self.inked[0][c] = self.colony_now[c];
            self.mine[c] = self.mine[c].min(view[c]);
            for k in 0..STROKES * view[c].min(INKED_MAX) {
                out.push(people_straw(c, k, edges[c], k / STROKES < self.mine[c]));
            }
            self.inked[1][c] = view[c];
            self.mine_inked[c] = self.mine[c];
        }
        self.orders.clear();
        let doors = std::mem::take(&mut self.doors);
        let mine = nest::site_of(self.net.me());
        for s in std::iter::once(mine).chain(doors) {
            self.door(s);
        }
        out.append(&mut self.orders);
        out.extend(self.grass.iter().cloned());
        if self.hatched {
            out.extend(crate::sky::hatching(self, self.bottom));
        }
        out
    }

    /// A chamber's mouth for a newcomer's site, inked once a sheet.
    fn door(&mut self, site: usize) {
        if self.doors.contains(&site) {
            return;
        }
        self.doors.push(site);
        let e = nest::site(site);
        let mut m = scene::mouth(e, 0.8, 90_000 + site as u64 * 10);
        self.orders.append(&mut m);
    }
}

/// What a stranger weaving into the nest might send now, for the kit's check (`Toy::stranger`): asked about
/// once a second, a bunch of two straws a third of the time, by its own chamber or out on the nest's rim;
/// as keeper, the nest as this phone has it.
/// Sequence numbers from the clock, so each stranger's only rise.
pub fn stranger(p: &Play, seat: u32, keeper: bool, roll: u64) -> Option<String> {
    if keeper {
        return roll.is_multiple_of(2).then(|| p.world.nest_text());
    }
    if !roll.is_multiple_of(3) {
        return None;
    }
    let home = nest::site(nest::site_of(seat));
    let u = |k: u32| ((roll >> k) & 0xffff) as f64 / 65535.0;
    let at = if u(40) < 0.5 {
        // by its own chamber, under the nest
        [home[0] + 0.4 * (2.0 * u(8) - 1.0), home[1] + 0.6 * u(24)]
    } else {
        // or out at the nest's ends and crown, where a real nest's new lobes go
        let a = std::f64::consts::TAU * u(8);
        [2.7 * a.cos(), 4.15 + 1.25 * a.sin()]
    };
    // a bunch of two, as a bird carries them
    let c: Vec<u16> = p.targets(at, 2).into_iter().map(|c| c as u16).collect();
    if c.is_empty() {
        return None;
    }
    let s = (p.t.max(0.0) * 100.0) as u32 + 1;
    Some(crate::world::encode(&crate::world::Msg::Weave { s, c }))
}

/// The cell a straw goes into for a finger at `p` (m): the nearest outside the colony's thatch that the
/// nest reaches and has room.
pub fn pick(base: &[u8; CELLS], view: &[u8; CELLS], p: [f64; 2], not: &[usize]) -> Option<usize> {
    let counts = |c: usize| base[c] + view[c];
    let mut best = None;
    let mut bd = f64::INFINITY;
    for c in 0..CELLS {
        // a straw brought goes on the nest's outside, past the colony's thatch, so the haystack swells
        // where it's laid: the cells beyond the colony's that touch the nest, the emptier the likelier
        // (above the chamber line and off the limbs, so the underside stays clean and the limbs clear)
        if base[c] > 0
            || view[c] >= ADDED_MAX
            || not.contains(&c)
            || !nest::open(c)
            || !nest::reachable(&counts, c)
        {
            continue;
        }
        let q = nest::centre(c);
        let d =
            ((q[0] - p[0]).powi(2) + (q[1] - p[1]).powi(2)).sqrt() + SPREAD * f64::from(view[c]);
        if d < bd {
            bd = d;
            best = Some(c);
        }
    }
    best
}

/// How far (m) a straw would rather go than add to a cell that already holds one more: people's thatch
/// spreads out a few straws deep, as a nest's new lobes do, rather than piling up in one place.
const SPREAD: f64 = 0.22;

/// The most straws someone brought that the pen inks in one cell: past it a cell is full and the straws
/// still count (the nest is as deep, the chambers as warm), but the top stays a drawing, not a scribble.
pub const INKED_MAX: u8 = 3;

/// One straw as the pen inks it: the colony's in black, a little lighter on the sunlit top and only a
/// texture inside the thatch.
pub fn straw(c: usize, k: u8, whose: Whose, edge: bool) -> Stroke {
    let mut pts = nest::straw(c, k, whose).to_vec();
    if edge {
        // the outside's straws hang longer: they make the haystack's ragged outline
        let (a, b) = (pts[0], pts[2]);
        pts[2] = [a[0] + (b[0] - a[0]) * 1.5, a[1] + (b[1] - a[1]) * 1.5];
        pts[1] = [(a[0] + pts[2][0]) * 0.5, (a[1] + pts[2][1]) * 0.5];
    }
    if whose == Whose::Colony {
        // the colony's hanging straws stop just under its chamber line: an even fringe, not a beard
        for p in pts.iter_mut() {
            p[1] = p[1].max(nest::floor_line(p[0]) - 0.07);
        }
    }
    let row = (c / nest::COLS) as f64 / ROWS as f64;
    let seed = c as u64 * 64 + k as u64 + if whose == Whose::People { 1 << 30 } else { 0 };
    match whose {
        Whose::Colony => {
            let dark = (0.92 - 0.45 * row) * if edge { 1.0 } else { 0.7 };
            Stroke::new(pts, if edge { 0.95 } else { 0.55 }, dark, seed)
        }
        // people's thatch is new grass on the nest's outside: firm, dark, hanging
        // (lighter on the sunlit top, as the colony's)
        // (on the crown a finer, lighter line, so the top of a busy nest stays readable)
        Whose::People => {
            let top = nest::centre(c)[1] > 4.6;
            let w = if edge { 1.0 } else { 0.85 } * if top { 0.8 } else { 1.0 };
            Stroke::new(
                pts,
                w,
                (0.95 - 0.35 * row) * if top { 0.85 } else { 1.0 },
                seed,
            )
        }
    }
}

/// The pen strokes of one straw someone brought: a bunch of grass blades and, the last, a stroke of the
/// shadow under it where it hangs below the nest's middle, so that new thatch beyond the colony's reads as more of the haystack's body (its
/// close dark underside), not a fringe.
pub const STROKES: u8 = 5;

/// A straw someone brought: in the thatch's own black ink, or in red if it is one of yours.
pub fn people_straw(c: usize, k: u8, edge: bool, mine: bool) -> Stroke {
    let under = nest::centre(c)[1] < 3.9;
    let mut s = if under && k % STROKES == STROKES - 1 {
        shadow(c, k)
    } else {
        straw(c, k, Whose::People, edge)
    };
    // nothing of it below the chamber line: the lobes keep the nest's clean underside
    for p in s.pts.iter_mut() {
        p[1] = p[1].max(nest::floor_line(p[0]));
    }
    if mine {
        s.ink = Ink::Rust;
        s.dark = 0.9;
        s.weight *= 0.85;
    }
    s
}

/// The shade under new thatch: a short stroke straight down through the cell, as `scene::nest_lines`
/// shades the colony's floor.
fn shadow(c: usize, k: u8) -> Stroke {
    let mut r = crate::ink::Rng::new(c as u64 * 977 + k as u64 * 31 + 0xD0D);
    let p = nest::centre(c);
    let x = p[0] + r.signed() * nest::CW * 0.5;
    let y = p[1] + nest::CH * (0.3 + 0.2 * r.unit());
    let len = nest::CH * (0.9 + 0.7 * r.unit());
    let pts = vec![[x, y], [x + 0.01 * r.signed(), y - len]];
    Stroke::new(pts, 0.65, 0.85, 0x5AD0_0000 + c as u64 * 64 + k as u64)
}
