//! The squid boats out on the strait, and the switching drum.
//!
//! Hakodate's squid boats fish at night under rows of big lamps strung bow to stern over the deck, to draw the
//! surume-ika up; seen from the cape they are bright beads on the horizon. A finger lights one or puts it out.
//!
//! Left alone, the lamps are switched by a drum, as the lamps of Moholy-Nagy's Light Prop were: "Solitary bulbs
//! flash up in various places according to a pre-arranged plan", one turn of the drum lasting two minutes in 31
//! phases (*Die Form* 5, 1930, pp. 297–299). Here the drum's contacts are the boats' berths: each phase throws
//! one switch, so the fleet keeps changing while nobody touches it.

/// At most this many lit boats (the scene's lamp table holds as many).
pub const MAX_BOATS: usize = 10;
/// The drum's one turn (s) and its phases (Die Form, 1930).
const DRUM_TURN: f64 = 120.0;
const DRUM_PHASES: usize = 31;
/// The drum turns from the opening; a finger stops it, and it takes over again after this long untouched (s).
const IDLE: f64 = 12.0;
/// A lamp comes up to full in about this long (s): carbon-arc and metal-halide alike take a moment.
const WARM: f32 = 0.35;

/// A lamp's light, in linear RGB, its strength and its name in the sound.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Lamp {
    /// metal halide, the squid boats' white
    White,
    /// the green of the newer LED lamps
    Green,
    /// the harbour's sodium orange
    Sodium,
}

impl Lamp {
    pub fn rgb(self) -> [f32; 3] {
        match self {
            Lamp::White => [0.93, 1.0, 0.95],
            Lamp::Green => [0.22, 1.0, 0.42],
            Lamp::Sodium => [1.0, 0.52, 0.10],
        }
    }
    pub fn power(self) -> f32 {
        match self {
            Lamp::White => 1.0,
            Lamp::Green => 0.75,
            Lamp::Sodium => 0.8,
        }
    }
    pub fn next(self) -> Lamp {
        match self {
            Lamp::White => Lamp::Green,
            Lamp::Green => Lamp::Sodium,
            Lamp::Sodium => Lamp::White,
        }
    }
    pub fn index(self) -> usize {
        self as usize
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Boat {
    /// azimuth (a tangent) and distance out (m)
    pub a: f32,
    pub d: f32,
    pub lamp: Lamp,
    /// on now; and how far its lamps have come up (0..1)
    pub on: bool,
    pub level: f32,
    /// its heading across the line of sight (radians), so its row of lamps has a length on screen
    pub heading: f32,
    /// its own number, for the sound to keep track of it
    pub id: u32,
}

impl Boat {
    /// Where its lamps are (m).
    pub fn pos(&self) -> [f32; 3] {
        [self.a * self.d, crate::optics::Y_LAMP, self.d]
    }
    /// Its lamps' strength now.
    pub fn strength(&self) -> f32 {
        self.level * self.lamp.power()
    }
}

/// The berths the drum switches: azimuth, distance (m), lamp.
const BERTHS: [(f32, f32, Lamp); 8] = [
    (-0.10, 1500.0, Lamp::White),
    (-0.045, 2600.0, Lamp::White),
    (0.03, 1100.0, Lamp::Green),
    (0.085, 1900.0, Lamp::White),
    (0.13, 3400.0, Lamp::White),
    (-0.13, 800.0, Lamp::Sodium),
    (0.06, 4200.0, Lamp::Green),
    (-0.075, 3000.0, Lamp::White),
];

/// What the fleet did this step, for the sound and the air.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Switched {
    /// a boat's lamps, by its id
    On(u32),
    Off(u32),
    /// the drum moved on a phase (its contact's click)
    Phase,
}

pub struct Fleet {
    pub boats: Vec<Boat>,
    next_lamp: Lamp,
    next_id: u32,
    /// when a finger last touched (s), and the drum's phase
    touched: f64,
    phase: usize,
    phase_at: f64,
    pub events: Vec<Switched>,
}

impl Fleet {
    /// The opening: three boats already fishing.
    pub fn new() -> Fleet {
        let mut f = Fleet {
            boats: Vec::with_capacity(MAX_BOATS),
            next_lamp: Lamp::White,
            next_id: 1,
            touched: -IDLE,
            phase: 0,
            phase_at: 0.0,
            events: Vec::new(),
        };
        // three lit when you come, with dark sea between them for a boat of yours
        for &i in &[0usize, 3, 5] {
            let (a, d, lamp) = BERTHS[i];
            f.light(a, d, lamp);
        }
        for b in &mut f.boats {
            b.level = 1.0;
        }
        f.events.clear();
        f
    }

    fn light(&mut self, a: f32, d: f32, lamp: Lamp) -> usize {
        if self.boats.iter().filter(|b| b.on).count() >= MAX_BOATS {
            if let Some(i) = self.boats.iter().position(|b| b.on) {
                self.boats[i].on = false;
                self.events.push(Switched::Off(self.boats[i].id));
            }
        }
        // a boat that has gone dark gives its slot up
        self.boats.retain(|b| b.on || b.level > 0.01);
        if self.boats.len() >= MAX_BOATS {
            if let Some(i) = self.boats.iter().position(|b| !b.on) {
                self.boats.remove(i);
            }
        }
        let id = self.next_id;
        self.next_id = self.next_id.wrapping_add(1);
        let heading = ((id as f32) * 2.399).sin() * 1.3;
        self.boats.push(Boat {
            a: a.clamp(-1.0, 1.0),
            d: d.clamp(600.0, 12_000.0),
            lamp,
            on: true,
            level: 0.0,
            heading,
            id,
        });
        self.events.push(Switched::On(id));
        self.boats.len() - 1
    }

    /// The lit boat whose lamps or pillar are under a finger, if any (`ray` the finger's ray; `px` points a
    /// radian on screen).
    pub fn under(&self, ray: [f32; 2], px: f32) -> Option<usize> {
        let mut best = None;
        let mut best_d = f32::MAX;
        for (i, b) in self.boats.iter().enumerate().filter(|(_, b)| b.on) {
            let e_lamp = -(crate::optics::H_EYE - crate::optics::Y_LAMP) / b.d;
            let dx = (ray[0] - b.a).abs() * px;
            let dy = (ray[1] - e_lamp) * px;
            // the lamp itself, or anywhere up its pillar
            let d = if dy > 0.0 && dy < 300.0 {
                dx
            } else {
                dx.hypot(dy)
            };
            if d < 22.0 && d < best_d {
                best_d = d;
                best = Some(i);
            }
        }
        best
    }

    /// A tap at `ray`: puts out the boat there, or lights one (out at `sea` metres if the tap was on the sea).
    pub fn tap(&mut self, ray: [f32; 2], sea: Option<f32>, px: f32, t: f64, seed: u32) {
        self.touched = t;
        if let Some(i) = self.under(ray, px) {
            self.boats[i].on = false;
            self.events.push(Switched::Off(self.boats[i].id));
            return;
        }
        let d = sea.unwrap_or(2200.0 + (seed % 4000) as f32);
        let lamp = self.next_lamp;
        self.next_lamp = lamp.next();
        self.light(ray[0], d, lamp);
    }

    /// A finger is on the glass (the drum waits).
    pub fn touch(&mut self, t: f64) {
        self.touched = t;
    }

    pub fn step(&mut self, t: f64, dt: f32) {
        let k = 1.0 - (-dt / WARM).exp();
        for b in &mut self.boats {
            let target = if b.on { 1.0 } else { 0.0 };
            b.level += (target - b.level) * k;
        }
        if t - self.touched < IDLE {
            self.phase_at = t;
            return;
        }
        let every = DRUM_TURN / DRUM_PHASES as f64;
        if t - self.phase_at >= every {
            self.phase_at = t;
            self.phase = (self.phase + 1) % DRUM_PHASES;
            self.events.push(Switched::Phase);
            self.drum_contacts();
        }
    }

    /// One phase of the drum's plan: two contacts, berths `(phase * 5 + 1) mod 8` and `(phase * 3 + 4) mod 8`,
    /// each thrown on if dark and off if lit, keeping three to seven lit.
    fn drum_contacts(&mut self) {
        let n = BERTHS.len();
        self.throw((self.phase * 5 + 1) % n);
        self.throw((self.phase * 3 + 4) % n);
    }

    fn throw(&mut self, berth: usize) {
        let (a, d, lamp) = BERTHS[berth];
        let lit = self.boats.iter().filter(|b| b.on).count();
        let here = self
            .boats
            .iter()
            .position(|b| b.on && (b.a - a).abs() < 0.01 && (b.d - d).abs() < 50.0);
        match here {
            Some(i) if lit > 3 => {
                self.boats[i].on = false;
                self.events.push(Switched::Off(self.boats[i].id));
            }
            None if lit < 7 => {
                self.light(a, d, lamp);
            }
            _ => {}
        }
    }

    /// Whether the drum is switching the lamps now (nobody has touched for a while), and its phase.
    pub fn drumming(&self, t: f64) -> Option<usize> {
        (t - self.touched >= IDLE).then_some(self.phase)
    }

    pub fn lit(&self) -> usize {
        self.boats.iter().filter(|b| b.on).count()
    }
}

impl Default for Fleet {
    fn default() -> Self {
        Fleet::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_drum_keeps_the_fleet_between_three_and_seven() {
        let mut f = Fleet::new();
        let mut t = 0.0;
        for _ in 0..(400 * 30) {
            t += 1.0 / 30.0;
            f.step(t, 1.0 / 30.0);
            let n = f.lit();
            assert!((3..=7).contains(&n), "{n} lit at {t}");
        }
        assert!(f.events.contains(&Switched::Phase));
    }

    #[test]
    fn taps_never_overfill() {
        let mut f = Fleet::new();
        for i in 0..40 {
            let a = (i as f32 * 0.37).sin() * 0.2;
            f.tap([a, -0.01], Some(3000.0), 1000.0, i as f64, i);
            assert!(f.boats.len() <= MAX_BOATS && f.lit() <= MAX_BOATS);
        }
    }
}
