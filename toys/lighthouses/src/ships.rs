//! The ships: each comes up from the south meaning to pass either outside Ar-Men or through the Raz, and
//! steers by what it can see and hear. Its `fix` is how sure it is of where it is: a light seen and known
//! by its character raises it, a horn heard raises it, and it fades in the dark. A sure ship steers for
//! its passage and allows for the tide; an unsure one wanders and is set by the race. Bound for the Raz,
//! a ship that sees La Vieille's red or green knows it is over the rocks and turns back into the white.

use crate::sea::{on_rock, sector, World, AR_MEN, AT, SECTORS, VIEILLE};

/// The ships' speed (plane units a second): a passage takes about forty seconds.
pub const SPEED: f32 = 0.026;
/// Past this a ship is through.
pub const THROUGH: f32 = 1.05;

/// Where a ship steers, in turn: outside Ar-Men (0), or through the Raz (1).
const ROUTES: [[[f32; 2]; 3]; 2] = [
    [[-0.86, 0.5], [-0.82, 0.78], [-0.6, 1.2]],
    [[0.22, 0.43], [0.22, 0.64], [0.12, 1.2]],
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fate {
    Sailing,
    Through,
    Wrecked,
}

#[derive(Clone, Debug)]
pub struct Ship {
    pub id: u16,
    pub x: f32,
    pub d: f32,
    /// The heading, from north (into the distance) towards east (radians).
    pub h: f32,
    pub fix: f32,
    pub route: u8,
    pub leg: u8,
    pub fate: Fate,
    /// Seconds in its fate (for a wreck's sinking, a ship's fading over the horizon).
    pub age: f32,
    /// How lately it saw red or green and turned (1 just now).
    pub warned: f32,
    /// How lately a horn reached it (1 just now).
    pub heard: f32,
    pub seed: f32,
    pub kind: u8,
    /// How lately it whistled (1 just now).
    pub called: f32,
}

/// What a ship did this step that is heard.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Did {
    pub turned: bool,
    pub whistled: bool,
}

/// The shortest turn from `a` to `b` (radians).
pub fn turn(a: f32, b: f32) -> f32 {
    let mut d = (b - a).rem_euclid(std::f32::consts::TAU);
    if d > std::f32::consts::PI {
        d -= std::f32::consts::TAU;
    }
    d
}

impl Ship {
    pub fn new(id: u16, x: f32, d: f32, route: u8, seed: f32, kind: u8) -> Ship {
        let route = route.min(1);
        let to = ROUTES[route as usize][0];
        Ship {
            id,
            x,
            d,
            h: (to[0] - x).atan2(to[1] - d),
            fix: 0.7,
            route,
            leg: 0,
            fate: Fate::Sailing,
            age: 0.0,
            warned: 0.0,
            heard: 0.0,
            seed,
            kind: kind % 3,
            called: 0.0,
        }
    }

    /// The light whose waters this ship is making for (its route: outside Ar-Men, or through the Raz by
    /// La Vieille), so whose keeper it calls when it is lost.
    pub fn light(&self) -> usize {
        if self.route == 0 {
            AR_MEN
        } else {
            VIEILLE
        }
    }

    pub fn target(&self) -> [f32; 2] {
        ROUTES[self.route.min(1) as usize][(self.leg as usize).min(2)]
    }

    /// A horn's ring passing over this ship.
    pub fn hear(&mut self, power: f32) {
        self.fix = (self.fix + 0.4 * power).min(1.0);
        self.heard = 1.0;
    }

    /// One step: whether it saw red or green and turned, and whether it sounded its whistle.
    pub fn step(&mut self, w: &World, dt: f32) -> Did {
        self.warned = (self.warned - dt * 0.8).max(0.0);
        self.heard = (self.heard - dt * 0.7).max(0.0);
        self.called = (self.called - dt).max(0.0);
        if self.fate != Fate::Sailing {
            self.age += dt;
            return Did::default();
        }
        self.age += dt;
        let to = self.target();
        if (to[0] - self.x).hypot(to[1] - self.d) < 0.07 && self.leg < 2 {
            self.leg += 1;
        }
        let to = self.target();
        let mut want = (to[0] - self.x).atan2(to[1] - self.d);
        // the lights it can see and tell apart
        let mut sight = 0.0f32;
        for i in 0..w.lights.len() {
            let seen = w.seen(i, self.x, self.d) * w.known(i);
            sight = sight.max(seen);
        }
        self.fix = (self.fix + sight * 0.4 * dt - 0.14 * dt).clamp(0.0, 1.0);
        // La Vieille's coloured sectors: over the rocks, turn into the white
        let mut turned = false;
        let red = w.on[SECTORS] && self.route == 1 && self.d < AT[VIEILLE][1] - 0.02;
        if red && w.seen(VIEILLE, self.x, self.d) * w.bright(VIEILLE).max(0.3) > 0.25 {
            let s = sector(self.x, self.d);
            if s != 0 {
                want = if s < 0 { 0.9 } else { -0.9 };
                self.fix = (self.fix + 0.6 * dt).min(1.0);
                turned = self.warned < 0.05;
                self.warned = 1.0;
            }
        }
        // a sure ship turns for its mark; an unsure one wanders
        let wander = (crate::cut::hash(self.seed, (self.age * 0.3).floor()) - 0.5) * 3.0;
        let lost = 1.0 - self.fix;
        let rate = 0.25 + 1.1 * self.fix + if self.warned > 0.9 { 1.0 } else { 0.0 };
        let goal = want + wander * lost * lost;
        self.h += turn(self.h, goal).clamp(-rate * dt, rate * dt);
        self.h = self.h.clamp(-1.4, 1.4);
        let set = w.current(self.x, self.d) * (1.0 - 0.85 * self.fix);
        self.x += (self.h.sin() * SPEED + set) * dt;
        self.d += self.h.cos() * SPEED * dt;
        self.x = self.x.clamp(-1.4, 1.4);
        if on_rock(self.x, self.d) {
            self.fate = Fate::Wrecked;
            self.age = 0.0;
        } else if self.d > THROUGH {
            self.fate = Fate::Through;
            self.age = 0.0;
        }
        // unsure in the dark, it sounds its whistle now and then: on the night's clock, every few seconds
        // its own (its seed is its id's), so it whistles at the same moment on both phones
        let period = 5.0 + 3.0 * crate::cut::hash(self.seed, 1.0);
        let beat = |t: f32| ((t + period * crate::cut::hash(self.seed, 2.0)) / period).floor();
        let mut whistled = false;
        if self.fix < 0.3 && w.dark() && beat(w.t) != beat(w.t - dt) {
            whistled = true;
            self.called = 1.0;
        }
        Did { turned, whistled }
    }
}
