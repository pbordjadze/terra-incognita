//! The Raz de Sein at night, as the game plays it: two lights on their rocks, fog banks drifting over the
//! sea, the tide race running through the passage and turning once a night, and ships coming up from the
//! south that must pass either outside Ar-Men or through the Raz by La Vieille.
//!
//! Places are on a plane seen from the south: `x` across (west −, east +), `d` into the distance (0 at the
//! foot of the screen, 1 past the rocks, where a ship is through). The distances are squeezed to fit a
//! phone; the order of things is the real order (Ar-Men at the west end of the Chaussée de Sein, the
//! island, the Raz, La Vieille off the Pointe du Raz, Tévennec to the north).
//!
//! A ship steers by what it sees and hears (`ships.rs`). Each light shows its own character (Ar-Men three
//! white flashes every 20 s, La Vieille white, red and green with three eclipses every 12 s), turned by
//! clockwork a keeper winds; in fog a light is lost within a short distance, and its horn, sounded in its
//! own pattern, is heard much further.

use crate::ships::{Fate, Ship};

pub const AR_MEN: usize = 0;
pub const VIEILLE: usize = 1;
pub const LIGHTS: usize = 2;

/// A night, and the dawn after it (seconds).
pub const NIGHT: f32 = 150.0;
pub const DAWN: f32 = 10.0;
/// No ship sets out after this, so the last can come through before dawn.
pub const LAST_SHIP: f32 = NIGHT - 40.0;
pub const MAX_SHIPS: usize = 10;
pub const MAX_BANKS: usize = 8;
pub const MAX_RINGS: usize = 12;
pub const MAX_EVENTS: usize = 32;

/// The rules, as the sheet's switches.
pub const RULES: [&str; 4] = [
    "Red over the rocks",
    "Each light its own rhythm",
    "Horns carry through fog",
    "The tide race",
];
pub const SECTORS: usize = 0;
pub const CHARACTER: usize = 1;
pub const CARRY: usize = 2;
pub const TIDE: usize = 3;

/// The lights' places on the plane.
pub const AT: [[f32; 2]; LIGHTS] = [[-0.62, 0.56], [0.46, 0.5]];
/// Tévennec, which has kept itself since 1910 (a quick light, no horn, no keeper).
pub const TEVENNEC: [f32; 2] = [0.3, 0.86];

/// How far a horn's sound spreads (plane units a second), and how far it is heard at full air: through
/// fog, or (that rule off) no further than a light is seen in it.
const RING_SPEED: f32 = 0.42;
pub const HORN_REACH: f32 = 1.05;
pub const FOG_SIGHT: f32 = 0.2;
/// Each light's blasts, seconds into its group (Ar-Men three, La Vieille two and one), and each blast's
/// length; the group's whole length.
pub const BLASTS: [[f32; 3]; LIGHTS] = [[0.0, 2.0, 4.0], [0.0, 1.9, 4.6]];
pub const BLAST: f32 = 1.25;
pub const GROUP: f32 = 6.2;
/// The clockwork: a full winding lasts this long; holding winds it this fast (a second).
pub const RUN: f32 = 48.0;
const WIND: f32 = 0.75;
/// The horn's engine fills the air this fast (a second).
const AIR: f32 = 0.11;

/// Who keeps a light now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Keep {
    /// You.
    Me,
    /// A friend on their own phone.
    Friend,
    /// No one: it keeps itself (as both have since they were automated).
    Itself,
}

#[derive(Clone, Debug)]
pub struct Light {
    pub at: [f32; 2],
    /// The clockwork's weight: 1 wound, 0 run down (the lens stops).
    pub wound: f32,
    pub winding: bool,
    /// The horn's air (its engine fills it).
    pub air: f32,
    /// Seconds into the horn's group, or below 0 when it is quiet; the air it was given.
    pub horn: f32,
    pub power: f32,
    pub kept: Keep,
    /// Seconds since the light last kept itself (wound, sounded).
    idle: f32,
}

/// A horn's blast spreading over the sea.
#[derive(Clone, Copy, Debug)]
pub struct Ring {
    pub light: usize,
    pub age: f32,
    pub power: f32,
    /// The night's second it was sounded (each ring is torn its own way).
    pub born: f32,
    /// The first blast of its group: the one whose ring is drawn on the sea (the rest are heard, and
    /// seen leaving the horn's mouth).
    pub lead: bool,
}

impl Ring {
    pub fn radius(&self) -> f32 {
        self.age * RING_SPEED
    }
}

/// A bank of fog: an ellipse on the plane, thickest at its middle.
#[derive(Clone, Copy, Debug)]
pub struct Bank {
    pub x: f32,
    pub d: f32,
    pub rx: f32,
    pub rd: f32,
    pub thick: f32,
    pub seed: f32,
}

/// What happened, for the ear and the hand.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    /// A blast of a light's horn began (its power, and whether it was yours).
    Blast {
        light: usize,
        power: f32,
        mine: bool,
    },
    /// A light's flash (its brightness rose past half).
    Flash {
        light: usize,
    },
    /// A tooth of the clockwork's ratchet as it is wound.
    Click {
        light: usize,
    },
    /// A ship came through, or struck.
    Through {
        x: f32,
    },
    /// A ship struck, in the waters of light `light` (the one whose passage it was making for).
    Wreck {
        x: f32,
        light: usize,
    },
    /// A ship saw a light's red or green and turned.
    Turned {
        x: f32,
    },
    /// A ship unsure of itself sounded its whistle.
    Whistle {
        x: f32,
        d: f32,
        light: usize,
    },
    /// A friend came to keep a light, or left it.
    Came {
        light: usize,
    },
    Went {
        light: usize,
    },
    Dawn,
    Dusk,
}

/// Rocks a ship strikes: ellipses (x, d, rx, rd). Ar-Men's rock and the Chaussée de Sein running east to
/// the island, the island's own shore, La Vieille's Gorlebella and La Plate, the Pointe du Raz.
pub const ROCKS: [[f32; 4]; 13] = [
    [-0.62, 0.555, 0.05, 0.022],
    [-0.53, 0.575, 0.04, 0.016],
    [-0.45, 0.585, 0.045, 0.017],
    [-0.37, 0.592, 0.04, 0.016],
    [-0.29, 0.6, 0.05, 0.018],
    [-0.14, 0.63, 0.17, 0.03],
    [0.0, 0.625, 0.055, 0.02],
    [0.46, 0.497, 0.045, 0.02],
    [0.38, 0.472, 0.025, 0.012],
    [0.6, 0.47, 0.06, 0.05],
    [0.78, 0.5, 0.2, 0.12],
    [0.62, 0.66, 0.12, 0.13],
    [0.52, 0.76, 0.12, 0.09],
];

pub fn on_rock(x: f32, d: f32) -> bool {
    ROCKS.iter().any(|r| {
        let (u, v) = ((x - r[0]) / r[2], (d - r[1]) / r[3]);
        u * u + v * v < 1.0
    })
}

/// A small seeded generator (xorshift): the same seed, the same night.
#[derive(Clone, Debug)]
pub struct Rng(pub u32);

impl Rng {
    pub fn unit(&mut self) -> f32 {
        let mut x = self.0.max(1);
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        (x >> 8) as f32 / (1u32 << 24) as f32
    }
    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.unit()
    }
}

/// One light's brightness at `t` (0..1) by its character: Ar-Men Fl(3) W 20 s, La Vieille Oc(2+1) 12 s,
/// Tévennec (index 2) quick. With the rule off, every light shows the same steady light.
pub fn shine(light: usize, t: f32, character: bool) -> f32 {
    if !character {
        return 0.85;
    }
    let bump = |p: f32, at: f32, w: f32| {
        let u = ((p - at) / w).abs();
        (1.0 - u * u).max(0.0)
    };
    match light {
        AR_MEN => {
            let p = t.rem_euclid(20.0);
            bump(p, 0.5, 0.42)
                .max(bump(p, 2.8, 0.42))
                .max(bump(p, 5.1, 0.42))
        }
        VIEILLE => {
            let p = t.rem_euclid(12.0);
            let dark = |a: f32| smooth01((p - a) / 0.12) * smooth01((a + 0.7 - p) / 0.12);
            1.0 - dark(0.0).max(dark(1.6)).max(dark(4.2))
        }
        _ => bump(t.rem_euclid(1.0), 0.15, 0.14),
    }
}

pub fn smooth01(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// Which of La Vieille's sectors a place south of it is in: −1 red (west, towards the island and the
/// Chaussée), 0 white (the Raz), 1 green (east, towards La Plate and the Pointe).
pub fn sector(x: f32, d: f32) -> i32 {
    let [lx, ld] = AT[VIEILLE];
    let a = (x - lx).atan2((ld - d).max(0.02) * SQUASH);
    if a < SECTOR_EDGES[0] {
        -1
    } else if a > SECTOR_EDGES[1] {
        1
    } else {
        0
    }
}

/// The sector's edges (angles from due south of the light, as `sector` reads them), and how much the
/// plane's distance is stretched to measure them (it is drawn foreshortened).
pub const SECTOR_EDGES: [f32; 2] = [-1.0, -0.12];
pub const SQUASH: f32 = 3.0;

pub struct World {
    pub lights: Vec<Light>,
    pub ships: Vec<Ship>,
    pub banks: Vec<Bank>,
    pub rings: Vec<Ring>,
    pub events: Vec<Event>,
    pub on: [bool; 4],
    /// The night's number and the seconds into it (the dawn after `NIGHT`).
    pub night: u32,
    pub t: f32,
    /// The wind across the sea (plane units a second, + east), which carries the fog.
    pub wind: f32,
    /// Ships through and lost tonight; the most through in a night.
    pub through: u32,
    pub lost: u32,
    pub best: u32,
    /// Seconds since the last ship came through (the newest at anchor rises into its place).
    pub arrived: f32,
    pub rng: Rng,
    /// A friend's phone keeps the shared world: this one sends no ships or fog of its own.
    pub follow: bool,
    next_ship: f32,
    next_id: u16,
    /// Each light's brightness last step (a flash is its rise past half).
    shine_was: [f32; 3],
}

impl World {
    pub fn new(seed: u32) -> World {
        let lights = AT
            .iter()
            .map(|&at| Light {
                at,
                wound: 0.8,
                winding: false,
                air: 1.0,
                horn: -1.0,
                power: 0.0,
                kept: Keep::Itself,
                idle: 0.0,
            })
            .collect();
        let mut w = World {
            lights,
            ships: Vec::with_capacity(MAX_SHIPS),
            banks: Vec::with_capacity(MAX_BANKS),
            rings: Vec::with_capacity(MAX_RINGS),
            events: Vec::with_capacity(MAX_EVENTS),
            on: [true; 4],
            night: 0,
            t: 0.0,
            wind: 0.026,
            through: 0,
            lost: 0,
            best: 0,
            arrived: 9.0,
            rng: Rng(seed),
            follow: false,
            next_ship: 0.0,
            next_id: 1,
            shine_was: [0.0; 3],
        };
        w.lights[AR_MEN].wound = 0.55;
        // the night already under way: ships on their courses, fog coming in from the west
        w.t = 18.0;
        w.next_ship = w.t + 3.0;
        for (x, d, route) in [(-0.45, 0.32, 0u8), (0.2, 0.24, 1), (0.04, 0.13, 1)] {
            w.launch(x, d, route);
        }
        for (x, d) in [(-0.45, 0.4), (0.05, 0.8)] {
            let b = w.bank(x, d);
            w.banks.push(b);
        }
        w
    }

    pub fn dark(&self) -> bool {
        self.t < NIGHT
    }

    /// How far into the dawn (0 in the night, 1 at full day).
    pub fn day(&self) -> f32 {
        smooth01((self.t - NIGHT) / (DAWN * 0.6))
    }

    pub fn set(&mut self, i: usize, on: bool) {
        if let Some(r) = self.on.get_mut(i) {
            *r = on;
        }
    }

    /// The light's brightness now: its character while its clockwork turns it, a dim steady glow once
    /// run down, nothing by day.
    pub fn bright(&self, i: usize) -> f32 {
        let night = 1.0 - self.day();
        if i >= LIGHTS {
            return shine(2, self.t, self.on[CHARACTER]) * night;
        }
        let l = &self.lights[i];
        let turning = smooth01(l.wound / 0.04);
        let s = shine(i, self.t, self.on[CHARACTER]);
        (turning * s + (1.0 - turning) * 0.22) * night
    }

    /// How well a ship can tell which light this is (its character, while it turns).
    pub fn known(&self, i: usize) -> f32 {
        let turning = smooth01(self.lights[i].wound / 0.04);
        let c = if self.on[CHARACTER] { 1.0 } else { 0.45 };
        (turning * c + (1.0 - turning) * 0.15) * (1.0 - self.day())
    }

    /// The fog's thickness at a place.
    pub fn fog(&self, x: f32, d: f32) -> f32 {
        let mut f = 0.0;
        for b in &self.banks {
            let (u, v) = ((x - b.x) / b.rx, (d - b.d) / b.rd);
            let q = 1.0 - (u * u + v * v);
            if q > 0.0 {
                f += b.thick * q * q.sqrt();
            }
        }
        f * (1.0 - self.day())
    }

    /// How much of a light reaches a place through the fog between (0..1).
    pub fn seen(&self, i: usize, x: f32, d: f32) -> f32 {
        let at = self.lights[i].at;
        let len = (x - at[0]).hypot((d - at[1]) * 1.6);
        if len > 1.9 {
            return 0.0;
        }
        let mut sum = 0.0;
        const N: usize = 7;
        for k in 0..N {
            let s = (k as f32 + 0.5) / N as f32;
            sum += self.fog(x + (at[0] - x) * s, d + (at[1] - d) * s);
        }
        let through = sum / N as f32 * len;
        (-through * 14.0).exp()
    }

    /// The tide race's set across the sea at a place (plane units a second, + east): strongest in the Raz,
    /// turning once a night.
    pub fn current(&self, x: f32, d: f32) -> f32 {
        if !self.on[TIDE] {
            return 0.0;
        }
        let turn = (std::f32::consts::TAU * (self.t / NIGHT) + 0.4).cos();
        let (u, v) = ((x - 0.24) / 0.3, (d - 0.5) / 0.2);
        let raz = (-(u * u + v * v)).exp();
        turn * (0.014 + 0.06 * raz)
    }

    fn bank(&mut self, x: f32, d: f32) -> Bank {
        let grow = (self.night as f32 * 0.12).min(0.5);
        Bank {
            x,
            d,
            rx: self.rng.range(0.45, 0.8),
            rd: self.rng.range(0.09, 0.17),
            thick: self.rng.range(0.7, 1.15) + grow,
            // to a tenth, as the keeper's snapshot says it, so a bank is torn the same on both phones
            seed: (self.rng.range(0.0, 100.0) * 10.0).round() / 10.0,
        }
    }

    fn launch(&mut self, x: f32, d: f32, route: u8) {
        if self.ships.len() >= MAX_SHIPS {
            return;
        }
        let id = self.next_id;
        self.next_id = self.next_id.wrapping_add(1).max(1);
        // from its id, as a friend's phone makes it from the keeper's snapshot (`net::apply_ships`)
        let seed = crate::cut::hash(id as f32, 7.0) * 1000.0;
        let kind = (self.rng.unit() * 3.0) as u8;
        self.ships.push(Ship::new(id, x, d, route, seed, kind));
    }

    /// A tap on light `i`'s tower: its horn, in its own pattern, as strong as the air it has.
    pub fn sound(&mut self, i: usize, mine: bool) -> bool {
        let Some(l) = self.lights.get_mut(i) else {
            return false;
        };
        if l.horn >= 0.0 {
            return false;
        }
        l.power = l.air.max(0.2);
        l.air = 0.0;
        l.horn = 0.0;
        l.idle = 0.0;
        let power = l.power;
        self.blast(i, power, mine, true);
        true
    }

    fn blast(&mut self, i: usize, power: f32, mine: bool, lead: bool) {
        if self.rings.len() < MAX_RINGS {
            self.rings.push(Ring {
                light: i,
                age: 0.0,
                power,
                born: self.t,
                lead,
            });
        }
        self.event(Event::Blast {
            light: i,
            power,
            mine,
        });
    }

    pub fn event(&mut self, e: Event) {
        if self.events.len() < MAX_EVENTS {
            self.events.push(e);
        }
    }

    /// A finger winding light `i`'s clockwork, or letting it go.
    pub fn wind(&mut self, i: usize, on: bool) {
        if let Some(l) = self.lights.get_mut(i) {
            l.winding = on;
            l.idle = 0.0;
        }
    }

    pub fn step(&mut self, dt: f32) {
        let dt = dt.clamp(0.0, 0.1);
        let was_dark = self.dark();
        self.t += dt;
        self.arrived = (self.arrived + dt).min(9.0);
        if self.dark() != was_dark {
            self.event(Event::Dawn);
        }
        if self.t >= NIGHT + DAWN {
            self.new_night();
        }
        self.step_lights(dt);
        self.step_rings(dt);
        self.step_fog(dt);
        self.step_ships(dt);
        self.send_ships();
    }

    fn new_night(&mut self) {
        self.best = self.best.max(self.through);
        self.night = self.night.saturating_add(1);
        self.t = 0.0;
        self.through = 0;
        self.lost = 0;
        self.ships.retain(|s| s.fate == Fate::Sailing);
        self.next_ship = 2.0;
        self.wind = if self.rng.unit() < 0.7 { 1.0 } else { -1.0 } * self.rng.range(0.022, 0.034);
        for l in &mut self.lights {
            l.wound = l.wound.max(0.6);
        }
        self.event(Event::Dusk);
    }

    fn step_lights(&mut self, dt: f32) {
        for i in 0..LIGHTS {
            self.step_light(i, dt);
        }
        for i in 0..3 {
            let b = self.bright(i);
            if i < LIGHTS && b > 0.5 && self.shine_was[i] <= 0.5 {
                self.event(Event::Flash { light: i });
            }
            self.shine_was[i] = b;
        }
    }

    /// One light: its horn's engine, its clockwork (wound by hand, or by itself when no one keeps it),
    /// and the blasts of a group under way.
    fn step_light(&mut self, i: usize, dt: f32) {
        let fog_here = self.fog(AT[i][0], AT[i][1] - 0.08);
        let dark = self.dark();
        let l = &mut self.lights[i];
        l.idle += dt;
        l.air = (l.air + AIR * dt).min(1.0);
        if l.kept == Keep::Itself {
            if l.wound < 0.12 {
                l.winding = true;
            } else if l.wound > 0.9 {
                l.winding = false;
            }
        }
        let before = l.wound;
        if l.winding {
            l.wound = (l.wound + WIND * dt).min(1.0);
        } else if dark {
            l.wound = (l.wound - dt / RUN).max(0.0);
        }
        let teeth = |w: f32| (w * 12.0).floor();
        let click = l.winding && teeth(l.wound) != teeth(before);
        let auto_horn =
            l.kept == Keep::Itself && dark && fog_here > 0.25 && l.horn < 0.0 && l.idle > 30.0;
        let mut blasts = 0;
        if l.horn >= 0.0 {
            let h0 = l.horn;
            l.horn += dt;
            blasts = BLASTS[i]
                .iter()
                .skip(1)
                .filter(|&&b| h0 < b && l.horn >= b)
                .count();
            if l.horn > GROUP {
                l.horn = -1.0;
            }
        }
        let power = l.power;
        if click {
            self.event(Event::Click { light: i });
        }
        for _ in 0..blasts {
            self.blast(i, power, false, false);
        }
        if auto_horn {
            self.sound(i, false);
        }
    }

    /// How far a horn of full air is heard now.
    pub fn reach(&self) -> f32 {
        if self.on[CARRY] {
            HORN_REACH
        } else {
            FOG_SIGHT
        }
    }

    fn step_rings(&mut self, dt: f32) {
        let reach = self.reach();
        for r in &mut self.rings {
            let r0 = r.radius();
            r.age += dt;
            let r1 = r.radius();
            let far = reach * (0.35 + 0.65 * r.power);
            let at = AT[r.light];
            for s in self.ships.iter_mut().filter(|s| s.fate == Fate::Sailing) {
                let dist = (s.x - at[0]).hypot((s.d - at[1]) * 1.6);
                if dist > r0 && dist <= r1 && dist < far {
                    s.hear(r.power);
                }
            }
        }
        self.rings
            .retain(|r| r.radius() < reach * (0.35 + 0.65 * r.power) + 0.05);
    }

    fn step_fog(&mut self, dt: f32) {
        let wind = self.wind;
        for b in &mut self.banks {
            b.x += wind * dt;
            b.d += 0.002 * (b.seed * 0.7 + self.t * 0.05).sin() * dt;
        }
        let edge = 1.5;
        self.banks.retain(|b| b.x.abs() < edge + 0.1);
        // the fog thickens as the night goes on, and each night more than the last
        let want = if self.dark() {
            (1.5 + 5.0 * (self.t / NIGHT) + self.night as f32 * 0.6).min(MAX_BANKS as f32)
        } else {
            0.0
        };
        if !self.follow && (self.banks.len() as f32) + 1.0 <= want {
            let x = -(0.7 + self.rng.range(0.0, 0.5)) * self.wind.signum();
            let d = self.rng.range(0.2, 0.92);
            let b = self.bank(x, d);
            self.banks.push(b);
        }
        if !self.dark() {
            for b in &mut self.banks {
                b.thick *= 1.0 - 0.4 * dt;
            }
        }
    }

    fn send_ships(&mut self) {
        if self.follow || !self.dark() || self.t < self.next_ship || self.t > LAST_SHIP {
            return;
        }
        self.next_ship = self.t + self.rng.range(8.0, 12.0);
        let raz = self.rng.unit() < 0.6;
        // (they come up over the foot of the screen, near the middle, and part for their passages)
        let x = if raz {
            self.rng.range(-0.02, 0.2)
        } else {
            self.rng.range(-0.22, -0.06)
        };
        self.launch(x, 0.035, raz as u8);
    }

    fn step_ships(&mut self, dt: f32) {
        let mut ships = std::mem::take(&mut self.ships);
        for s in &mut ships {
            let before = s.fate;
            let did = s.step(self, dt);
            if did.turned {
                self.event(Event::Turned { x: s.x });
            }
            if did.whistled {
                self.event(Event::Whistle {
                    x: s.x,
                    d: s.d,
                    light: s.light(),
                });
            }
            if before == Fate::Sailing && s.fate == Fate::Through {
                self.through = self.through.saturating_add(1);
                self.arrived = 0.0;
                self.event(Event::Through { x: s.x });
            }
            if before == Fate::Sailing && s.fate == Fate::Wrecked {
                self.lost = self.lost.saturating_add(1);
                self.event(Event::Wreck {
                    x: s.x,
                    light: s.light(),
                });
            }
        }
        ships.retain(|s| s.age < 6.0 || s.fate == Fate::Sailing);
        self.ships = ships;
    }

    /// The light kept by a person who left goes back to keeping itself, and so on: who keeps each light.
    pub fn keep(&mut self, i: usize, k: Keep) {
        if let Some(l) = self.lights.get_mut(i) {
            if l.kept != k {
                let was = l.kept;
                l.kept = k;
                l.idle = 0.0;
                if k == Keep::Itself {
                    l.winding = false;
                }
                if k == Keep::Friend && was != Keep::Friend {
                    self.event(Event::Came { light: i });
                }
                if was == Keep::Friend && k != Keep::Friend {
                    self.event(Event::Went { light: i });
                }
            }
        }
    }

    /// Tonight's best so far (what the tally marks).
    pub fn best_yet(&self) -> u32 {
        self.best
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn night(w: &mut World, seconds: f32) {
        let n = (seconds * 30.0) as usize;
        for _ in 0..n {
            w.step(1.0 / 30.0);
        }
    }

    #[test]
    fn a_kept_night_brings_more_through_than_a_neglected_one() {
        let through = |w: &mut World| {
            let n = w
                .events
                .iter()
                .filter(|e| matches!(e, Event::Through { .. }))
                .count();
            w.events.clear();
            n
        };
        let (mut kept, mut left) = (0, 0);
        for seed in 1..6 {
            let mut a = World::new(seed);
            let mut b = World::new(seed);
            for w in [&mut a, &mut b] {
                w.keep(VIEILLE, Keep::Me);
                w.keep(AR_MEN, Keep::Me);
            }
            for _ in 0..(2 * NIGHT as usize) {
                for _ in 0..30 {
                    a.step(1.0 / 30.0);
                    b.step(1.0 / 30.0);
                    kept += through(&mut a);
                    left += through(&mut b);
                }
                for i in 0..LIGHTS {
                    a.wind(i, a.lights[i].wound < 0.5);
                    if a.lights[i].air > 0.8 {
                        a.sound(i, true);
                    }
                }
            }
        }
        assert!(kept > left + left / 5, "kept {kept}, left {left}");
    }

    #[test]
    fn the_lights_show_their_characters() {
        // Ar-Men: three flashes in a group, then dark to the 20th second
        let lit = |t: f32| shine(AR_MEN, t, true) > 0.5;
        assert!(lit(0.5) && lit(2.8) && lit(5.1));
        assert!(!lit(1.6) && !lit(10.0) && !lit(18.0));
        // La Vieille: light, with eclipses
        assert!(shine(VIEILLE, 0.3, true) < 0.2 && shine(VIEILLE, 3.0, true) > 0.9);
    }

    #[test]
    fn a_night_ends_in_dawn_and_begins_again() {
        let mut w = World::new(3);
        night(&mut w, NIGHT + DAWN);
        assert_eq!(w.night, 1);
        assert!(w.ships.len() <= MAX_SHIPS && w.banks.len() <= MAX_BANKS);
    }
}
