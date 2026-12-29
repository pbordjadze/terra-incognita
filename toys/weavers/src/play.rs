//! Everything that happens at the tree, without pictures: the day, the colony, your bird and everyone
//! else's, the shared nest, and what the pen is to ink next. The toy (`lib.rs`) draws it and plays it; the
//! world's tests (`world_tests.rs`) step it with forty strangers.

use crate::birds::{Bird, Colony, Did, Falcon, Feel, Leg, Who};
use crate::day::{self, Day};
use crate::ink::{Ink, Stroke};
use crate::nest::{self, Whose, ADDED_MAX, CELLS, ROWS};
use crate::scene;
use crate::sound::{Hit, Sound};
use crate::world::{Net, World};

/// The most of everyone else's birds drawn at once (their straws all count).
pub const MAX_DRAWN: usize = 24;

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
        pick(&self.base, &self.world.view(), p)
    }

    pub fn night(&self) -> bool {
        day::light(self.day.hour) < 0.3
    }

    /// A tap at `p` (m): your bird takes a straw there, or by night lines its chamber.
    pub fn tap(&mut self, p: [f64; 2]) {
        let x = ((p[0] + 3.4) / 6.8) as f32;
        self.sound.hit(Hit::Call { x });
        self.me.heard = 0.6;
        if self.night() {
            if let Some(c) = self.target(self.me.home) {
                self.me.line(c);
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
        let k = 3 * (view[c] + self.me.next.iter().filter(|&&n| n == c).count() as u8);
        for j in 0..3 {
            let mut s = straw(c, k + j, Whose::People, false);
            s.ink = Ink::Pencil;
            s.dark = 0.75;
            s.weight = 0.9;
            if self.pencil.len() < 24 {
                self.pencil.push(s);
            }
        }
        // and the animator's quick loop round the place, as a key drawing marks where the action goes
        let p = nest::centre(c);
        let tilt = (c % 7) as f64 * 0.3;
        let pts: Vec<[f64; 2]> = (0..=12)
            .map(|i| {
                let a = tilt + i as f64 / 12.0 * 6.0;
                [p[0] + 0.16 * a.cos(), p[1] + 0.12 * a.sin()]
            })
            .collect();
        let mut ring = Stroke::new(pts, 0.8, 0.7, c as u64 ^ 0x100F);
        ring.ink = Ink::Pencil;
        if self.pencil.len() < 24 {
            self.pencil.push(ring);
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
        if b.straws == 0 && b.pos[1] < 0.5 {
            b.straws = b.bunch();
        }
    }

    /// The finger let your bird go at `p`: the straw goes in there if the nest is near, and it goes home.
    pub fn drop_at(&mut self, p: [f64; 2]) {
        let near = self.target(p).filter(|&c| {
            let q = nest::centre(c);
            ((q[0] - p[0]).powi(2) + (q[1] - p[1]).powi(2)).sqrt() < 0.9
        });
        let b = &mut self.me;
        b.flying = false;
        match near {
            Some(c) if b.straws > 0 => {
                b.ask(c);
                self.guide(c);
            }
            _ => {
                b.push(Leg::Fly {
                    to: b.home,
                    ret: true,
                });
            }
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
            self.falcon.run(dt);
            if self.falcon.called {
                self.sound.hit(Hit::Falcon);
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
            if self.others.len() >= MAX_DRAWN
                || self.others.iter().any(|b| b.who == Who::Seat(seat))
            {
                continue;
            }
            let site = nest::site_of(seat);
            let mut home = nest::site(site);
            // two or three can share a site: each its own perch along it
            home[0] += ((seat * 37) % 9) as f64 * 0.04 - 0.16;
            home[1] -= ((seat * 11) % 3) as f64 * 0.05;
            let mut b = Bird::new(Who::Seat(seat), home, 31 + seat as u64);
            b.straws = b.bunch();
            b.chamber = Some(site);
            // it flies in from far off over the dunes
            b.pos = [if home[0] > 0.0 { 4.6 } else { -4.6 }, 7.5];
            b.push(Leg::Fly {
                to: home,
                ret: false,
            });
            self.others.push(b);
            self.door(site);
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

    /// Into the chambers at nightfall, out at dawn; a new sheet each morning.
    fn night_and_day(&mut self) {
        let light = day::light(self.day.hour);
        let night = light < 0.3;
        for b in std::iter::once(&mut self.me).chain(self.others.iter_mut()) {
            if night && !b.inside && b.legs.is_empty() {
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
            // morning: the night's sheet is put aside and the drawing made again on a clean one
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
                for j in 0..3 {
                    self.orders
                        .push(straw(c, 3 * k + j, Whose::People, edges[c]));
                }
                self.inked[1][c] += 1;
            }
            if self.inked[1][c] > view[c] {
                // a straw taken back (the keeper never had it): the sheet is drawn again
                self.new_sheet = true;
            }
        }
    }

    /// A new sheet: everything inked again in the pen's order, the ground first, the grass last.
    pub fn sheet(&mut self) -> Vec<Stroke> {
        self.new_sheet = false;
        if self.scenery_for != self.bottom || self.scenery.is_empty() {
            let mut seed = 1;
            let mut s = scene::ground(self.bottom, &mut seed);
            s.extend(scene::tree(&mut seed));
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
            for k in 0..3 * view[c] {
                out.push(straw(c, k, Whose::People, edges[c]));
            }
            self.inked[1][c] = view[c];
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
        for k in 0..3 {
            let r = 0.05 - 0.013 * k as f64;
            let pts: Vec<[f64; 2]> = (0..=10)
                .map(|i| {
                    let a = i as f64 / 10.0 * std::f64::consts::TAU;
                    [e[0] + r * a.cos(), e[1] + 0.05 + r * 0.8 * a.sin()]
                })
                .collect();
            self.orders
                .push(Stroke::new(pts, 1.5, 0.95, 90_000 + site as u64 * 10 + k));
        }
    }
}

/// The cell a straw goes into for a finger at `p` (m): the nearest one the nest reaches that has room.
/// What a stranger weaving into the nest might send now, for the kit's check (`Toy::stranger`): asked about
/// once a second, a straw near its own chamber a fifth of the time; as keeper, the nest as this phone has it.
/// Sequence numbers from the clock, so each stranger's only rise.
pub fn stranger(p: &Play, seat: u32, keeper: bool, roll: u64) -> Option<String> {
    if keeper {
        return roll.is_multiple_of(2).then(|| p.world.nest_text());
    }
    if !roll.is_multiple_of(5) {
        return None;
    }
    let home = nest::site(nest::site_of(seat));
    let u = |k: u32| ((roll >> k) & 0xffff) as f64 / 65535.0;
    let at = [home[0] + 0.4 * (2.0 * u(8) - 1.0), home[1] + 0.6 * u(24)];
    let c = pick(&p.base, &p.world.view(), at)? as u16;
    let s = (p.t.max(0.0) * 100.0) as u32 + 1;
    Some(crate::world::encode(&crate::world::Msg::Weave {
        s,
        c: vec![c],
    }))
}

pub fn pick(base: &[u8; CELLS], view: &[u8; CELLS], p: [f64; 2]) -> Option<usize> {
    let counts = |c: usize| base[c] + view[c];
    let mut best = None;
    let mut bd = f64::INFINITY;
    for c in 0..CELLS {
        if view[c] >= ADDED_MAX || !nest::reachable(&counts, c) {
            continue;
        }
        let q = nest::centre(c);
        // a little preference for the nest's outside, where a straw makes it bigger
        let d =
            ((q[0] - p[0]).powi(2) + (q[1] - p[1]).powi(2)).sqrt() + 0.04 * f64::from(counts(c));
        if d < bd {
            bd = d;
            best = Some(c);
        }
    }
    best
}

/// One straw as the pen inks it: the colony's in black, a little lighter on the sunlit top; people's in
/// the golden-brown.
pub fn straw(c: usize, k: u8, whose: Whose, edge: bool) -> Stroke {
    let mut pts = nest::straw(c, k, whose).to_vec();
    if edge {
        // the outside's straws hang longer: they make the haystack's ragged outline
        let (a, b) = (pts[0], pts[2]);
        pts[2] = [a[0] + (b[0] - a[0]) * 1.5, a[1] + (b[1] - a[1]) * 1.5];
        pts[1] = [(a[0] + pts[2][0]) * 0.5, (a[1] + pts[2][1]) * 0.5];
    }
    let row = (c / nest::COLS) as f64 / ROWS as f64;
    let seed = c as u64 * 64 + k as u64 + if whose == Whose::People { 1 << 30 } else { 0 };
    match whose {
        Whose::Colony => {
            // the sunlit top lighter, the underside dark; inside the thatch, only a texture
            let dark = (0.92 - 0.45 * row) * if edge { 1.0 } else { 0.7 };
            Stroke::new(pts, if edge { 0.95 } else { 0.55 }, dark, seed)
        }
        Whose::People => {
            let mut s = Stroke::new(pts, if edge { 1.5 } else { 1.3 }, 0.95, seed);
            s.ink = Ink::Gold;
            s
        }
    }
}
