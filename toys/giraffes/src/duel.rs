//! The fight: two giraffe bulls necking, each standing on its own player's edge of the board with its long
//! neck reaching over the middle, where the two necks meet. Each bull's neck swings about its withers
//! (`Bull::th`, radians from upright, + toward the other bull), driven toward an aim (a finger's, or the
//! bull's own when no one holds its half) through a heavy skull's inertia. The rules are the real ones:
//! a blow is the ossicones landing on the other's neck, its power the skull's weight times the arc's speed
//! (`power`); a bull dodges by leaning away, which is also how it winds up for the counter; two heads meeting
//! crack and bounce; front legs spread brace a bull standing still against a blow. Three good blows and a bull
//! gives up and walks away. What a thumb hammering away pays for (the toy's, after the sources' "slamming,
//! parting, clinging, pushing"): a neck held out tires, a swing at nothing leaves it open, a lean held is a
//! wind-up and no dodge.
//!
//! Everything is in each bull's own frame (`toy_kit::seats::Seat`): x across from its player's left, y in
//! from its player's edge, points. The other bull's neck is brought into it through the two seats.

pub use crate::bull::{Bull, Mind};
use toy_kit::seats::Seat;

/// The rules that can be switched off (the sheet's switches), in order.
pub const RULES: [&str; 3] = [
    "A heavier skull lands a harder blow",
    "Front legs spread to brace",
    "Lean away to dodge",
];
pub const HEAVY: usize = 0;
pub const BRACE: usize = 1;
pub const DODGE: usize = 2;

/// Blows a bull takes before it gives up (a good blow is one; a weak one a part).
pub const ENOUGH: f64 = 3.0;
/// The neck's reach: upright to leaning away, and toward (radians).
pub const BACK: f64 = -0.42;
pub const FORE: f64 = 0.62;
/// The arc's speed (radians a second) of a heavy skull that makes one good blow.
const GOOD_OMEGA: f64 = 2.3;
/// The neck's length, in units of the bull's drawing (`enamel.wgsl`'s NECK): Tingatinga's giraffes are
/// mostly neck.
pub const NECK: f64 = 0.95;
/// The narrowest gap kept between a head's drawing and the board's side (points).
pub(crate) const MARGIN: f64 = 6.0;
/// How far the head's drawing reaches behind its ossicones' end (the ear, the skull) and in front of it (the
/// muzzle), in units of the bull's drawing (`enamel.wgsl`'s `head_of`).
pub(crate) const HEAD_BACK: f64 = 0.15;
pub(crate) const HEAD_FORE: f64 = 0.23;
/// The least aim (radians toward) of a neck swung to strike: a neck springing back upright, or held at
/// rest, lands no blow.
pub(crate) const MEANT: f64 = 0.35;
/// A neck leant this far away (radians) rides a blow, which lands with only `1 - RIDES` of its power.
const LEANT: f64 = 0.28;
const RIDES: f64 = 0.75;
/// A lean dodges for this long after it starts (seconds); held longer, it is a wind-up.
const DODGE_S: f64 = 0.5;
/// A neck swinging toward faster than this (radians a second) is not braced: its legs are moving under it
/// (one leaning back, rearing, keeps them spread).
const STILL_OM: f64 = 1.1;
/// How fast a bull walks off, or back in (units of its drawing a second).
const WALK: f64 = 2.2;

/// Where a bull stands in its own frame, from the size of its seat.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Geom {
    /// its seat: across and deep (points)
    pub across: f64,
    pub deep: f64,
    /// the withers (the neck's pivot): across, and up from the edge
    pub px: f64,
    pub py: f64,
    /// the ground line, up from the edge
    pub ground: f64,
    /// the neck's length, its half-width at the head, the head's radius
    pub neck: f64,
    pub neck_r: f64,
    pub head_r: f64,
    /// the size the bull is drawn at (points a unit of its drawing)
    pub unit: f64,
}

impl Geom {
    pub fn new(size: [f64; 2]) -> Geom {
        let across = finite(size[0], 390.0).max(40.0);
        let deep = finite(size[1], 420.0).max(40.0);
        // drawn to the seat's depth (the necks must reach each other over the middle), held to its width on
        // a wide short seat
        let unit = (0.8 * deep).min(across);
        let ground = 0.085 * deep;
        let neck = NECK * unit;
        // the withers far enough in that the head leant well away is still on the board (`move_bull` holds
        // it there past that)
        let back = MARGIN + HEAD_BACK * unit + neck * 0.3f64.sin();
        let gap = (0.3 * across).min(0.38 * neck);
        Geom {
            across,
            deep,
            px: ((across - gap) * 0.5).max(back).min(0.5 * across),
            py: ground + 0.30 * unit,
            ground,
            neck,
            neck_r: 0.028 * unit,
            head_r: 0.06 * unit,
            unit,
        }
    }
}

fn finite(x: f64, or: f64) -> f64 {
    if x.is_finite() {
        x
    } else {
        or
    }
}

/// Something heard or felt in the fight, for the sound and the haptics.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Heard {
    /// a bull's ossicones landed on the other's neck: the striker, the power (1 is a good blow)
    Blow { by: usize, power: f64 },
    /// the two heads met
    Clash { power: f64 },
    /// a bull's neck swung through a step of its run (its guitar's next note): the bull, the step
    Step { by: usize, step: i32 },
    /// a bull has had enough and walks away
    Gives { who: usize },
}

/// A puff of dust (or the paint's dots of one) where a blow landed, on the screen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Puff {
    pub at: [f64; 2],
    pub age: f64,
    pub size: f64,
    /// the bull that struck (painted in its colours; 2 for two heads meeting), and whether the blow was good
    pub by: usize,
    pub good: bool,
}

pub struct Duel {
    pub bulls: [Bull; 2],
    pub geom: Geom,
    /// the rules, on or off
    pub on: [bool; 3],
    pub puffs: Vec<Puff>,
    pub heard: Vec<Heard>,
    /// whether blows count (a round being played, or the bulls playing alone before the first touch)
    pub fighting: bool,
    /// seconds since the last blow or clash, and its power (the birds start at it)
    pub since_blow: f64,
    pub blow_power: f64,
    /// steps taken: which bull's head is looked at first alternates, so neither seat strikes first
    frames: u64,
}

impl Duel {
    pub fn new(size: [f64; 2]) -> Duel {
        Duel::seeded(size, 0)
    }

    /// A duel whose bulls think with their own seeds from `seed` (the tests play many).
    pub fn seeded(size: [f64; 2], seed: u64) -> Duel {
        let mix = |k: u64| {
            let x = (seed ^ k).wrapping_mul(0x9E37_79B9_7F4A_7C15);
            ((x >> 32) as u32) | 1
        };
        Duel {
            bulls: [
                Bull::opening(mix(0x9E37_79B9), false),
                Bull::opening(mix(0x85EB_CA6B), true),
            ],
            geom: Geom::new(size),
            on: [true; 3],
            puffs: Vec::with_capacity(8),
            heard: Vec::with_capacity(16),
            fighting: true,
            since_blow: 9.0,
            blow_power: 0.0,
            frames: 0,
        }
    }

    /// The skull's weight against a heavy bull's (1), and how quickly its neck can move.
    fn skull(&self) -> f64 {
        if self.on[HEAVY] {
            1.0
        } else {
            0.42
        }
    }

    /// A blow's power from the arc's speed: the skull's weight times the swing (1 is a good blow).
    pub fn power(&self, om: f64) -> f64 {
        self.skull() * om.max(0.0) / GOOD_OMEGA
    }

    /// A new round: both bulls back to upright, unhurt; one that walked off walks back in.
    pub fn new_round(&mut self) {
        for b in &mut self.bulls {
            b.hurt = 0.0;
            b.tired = 0.0;
            b.spent = false;
            b.pushed = 0.0;
            b.over = 0.0;
            b.walk_to = 0.0;
            b.cool = 0.4;
            b.tall = false;
        }
    }

    /// Bull `i` gives up and walks away.
    pub fn give_up(&mut self, i: usize) {
        if let Some(b) = self.bulls.get_mut(i) {
            if !b.gone() {
                b.walk_to = -3.2;
                self.heard.push(Heard::Gives { who: i });
            }
        }
    }

    /// A finger steering bull `i` at `local` (its own frame).
    pub fn steer(&mut self, i: usize, local: [f64; 2]) {
        let g = self.geom;
        let dodge = self.on[DODGE];
        if let Some(b) = self.bulls.get_mut(i) {
            if !local[0].is_finite() {
                return;
            }
            let aim = (local[0] - g.px) / (0.42 * g.across) * 1.05;
            b.aim = aim.clamp(if dodge { BACK } else { -0.05 }, FORE);
        }
    }

    /// Whether bull `i` is braced: the rule on, and its neck still enough that its front legs are spread
    /// (a bull mid-swing is caught with its legs moving).
    pub fn braced(&self, i: usize) -> bool {
        self.on[BRACE]
            && self
                .bulls
                .get(i)
                .is_some_and(|b| b.om < STILL_OM && b.over <= 0.0 && !b.gone())
    }

    pub fn step(&mut self, seats: [&Seat; 2], dt: f64, minds: [Mind; 2]) {
        let dt = finite(dt, 0.0).clamp(0.0, 0.05);
        if dt <= 0.0 {
            return;
        }
        self.frames = self.frames.wrapping_add(1);
        for (i, mind) in minds.into_iter().enumerate() {
            let threat = self.threat(seats, i);
            let open = self.bulls[1 - i].spent;
            let dodge = self.on[DODGE];
            let b = &mut self.bulls[i];
            match mind {
                _ if b.tall => {}
                Mind::Person => {
                    // a lifted thumb leaves the neck to settle upright, watching
                    if b.finger.is_none() {
                        b.aim += (0.06 - b.aim) * (3.0 * dt).min(1.0);
                    }
                }
                Mind::Strong | Mind::Weak => b.think(dt, (threat, open), dodge, mind == Mind::Weak),
            }
            self.move_bull(i, dt);
        }
        if self.fighting {
            self.contact(seats);
        }
        for p in &mut self.puffs {
            p.age += dt;
        }
        self.since_blow = (self.since_blow + dt).min(60.0);
        self.puffs.retain(|p| p.age < 1.4);
    }

    /// One bull's neck, stagger and walk, a step on.
    fn move_bull(&mut self, i: usize, dt: f64) {
        let skull = self.skull();
        let brace = self.on[BRACE];
        let g = self.geom;
        let b = &mut self.bulls[i];
        b.cool = (b.cool - dt).max(0.0);
        let gone = b.gone();
        // a bull walking off hangs its head; the round's winner stands tall
        let aim = if gone {
            -0.05
        } else if b.tall {
            -0.08
        } else {
            b.aim
        };
        // a heavy skull answers slowly and swings far; a light one is quick and whippy
        let (k, c) = (
            58.0 / skull.max(0.3).sqrt(),
            7.5 / skull.max(0.3).powf(0.25),
        );
        b.tire(dt);
        let aim = if b.spent {
            aim.min(-0.05)
        } else if b.over > 0.0 {
            FORE
        } else {
            aim
        };
        let droop = if b.tall {
            0.0
        } else {
            (b.hurt / ENOUGH).clamp(0.0, 1.0) * 0.12
        };
        let alpha = (k * (aim - droop - b.th) - c * b.om).clamp(-140.0, 140.0);
        b.om += alpha * dt;
        b.th += b.om * dt;
        if b.th < BACK - 0.05 {
            b.th = BACK - 0.05;
            b.om = b.om.max(0.0) * 0.3;
        } else if b.th > FORE + 0.12 {
            b.th = FORE + 0.12;
            b.om = b.om.min(0.0) * 0.3;
        }
        if !gone {
            b.keep_on_board(&g);
        }
        b.over = (b.over - dt).max(0.0);
        // the stagger springs back; braced legs take it sooner
        let (ks, cs) = if brace { (60.0, 11.0) } else { (22.0, 5.0) };
        b.sway_v += (-ks * b.sway - cs * b.sway_v) * dt;
        b.sway += b.sway_v * dt;
        b.sway = b.sway.clamp(-0.4 * g.unit, 0.2 * g.unit);
        // the knocked head springs back; the daze wears off
        b.jolt_v += (-90.0 * b.jolt - 9.0 * b.jolt_v) * dt;
        b.jolt = (b.jolt + b.jolt_v * dt).clamp(-0.9, 0.9);
        b.daze = (b.daze - dt).max(0.0);
        // walking off, or back in
        let dw = b.walk_to - b.walk;
        if dw.abs() > 1e-3 {
            let v = dw.signum() * (WALK * dt).min(dw.abs());
            b.walk += v;
            b.stride += v.abs() * 7.0;
        }
        if b.stride > 1000.0 {
            b.stride -= 1000.0;
        }
        // the run its neck swings through: a step each 0.11 rad
        let s = (b.th / 0.11).round() as i32;
        if s != b.step {
            b.step = s;
            self.heard.push(Heard::Step { by: i, step: s });
        }
    }

    /// Bull `of`'s head brought into bull `into`'s frame.
    fn head_in(&self, seats: [&Seat; 2], of: usize, into: usize) -> [f64; 2] {
        let h = self.bulls[of].head(&self.geom);
        seats[into].to_local(seats[of].to_screen(h))
    }

    /// How hard the other bull's head is coming at bull `i` (0..1).
    fn threat(&self, seats: [&Seat; 2], i: usize) -> f64 {
        let o = &self.bulls[1 - i];
        if o.gone() {
            return 0.0;
        }
        let near = {
            let h = self.head_in(seats, 1 - i, i);
            let me = self.bulls[i].withers(&self.geom);
            let d = (h[0] - me[0]).abs();
            (1.0 - d / (0.5 * self.geom.across)).clamp(0.0, 1.0)
        };
        let coming = (o.om / 3.0).clamp(0.0, 1.0) + if o.th < -0.3 { 0.3 } else { 0.0 };
        (near * coming).min(1.0)
    }

    /// The heads and necks meeting: blows, clashes, and necks kept from passing through each other.
    fn contact(&mut self, seats: [&Seat; 2]) {
        if self.clash(seats) {
            return;
        }
        let first = (self.frames % 2) as usize;
        for i in [first, 1 - first] {
            if !(self.bulls[i].gone() || self.bulls[1 - i].gone()) {
                self.against(seats, i);
            }
        }
    }

    /// The two heads meeting, both swinging in: a crack, and both bounce. Whether they did.
    fn clash(&mut self, seats: [&Seat; 2]) -> bool {
        let g = self.geom;
        let head = self.bulls[0].head(&g);
        let other = self.head_in(seats, 1, 0);
        let d = (head[0] - other[0]).hypot(head[1] - other[1]);
        let ready = self
            .bulls
            .iter()
            .all(|b| b.cool <= 0.0 && !b.gone() && b.om > 0.5);
        let closing = self.bulls[0].om.max(0.0) + self.bulls[1].om.max(0.0);
        if d >= 1.3 * g.head_r || !ready || closing <= 1.6 {
            return false;
        }
        let power = self.power(closing * 0.5);
        for b in &mut self.bulls {
            b.om = -b.om.abs() * 0.55 - 0.8;
            b.cool = 0.25;
        }
        let at = seats[0].to_screen(mid(head, other));
        self.puff(at, 0.5 + power.min(1.5) * 0.3, 2, false);
        self.startle(power * 0.6);
        self.heard.push(Heard::Clash { power });
        true
    }

    /// Bull `i`'s head against the other's neck: a blow if it swings in fast enough, a lean if not, and
    /// never through it.
    fn against(&mut self, seats: [&Seat; 2], i: usize) {
        let g = self.geom;
        let j = 1 - i;
        // the other bull's neck, from its withers to its head, in this bull's frame
        let a = seats[i].to_local(seats[j].to_screen(self.bulls[j].withers(&g)));
        let b = self.head_in(seats, j, i);
        let head = self.bulls[i].head(&g);
        let mine = side(a, b, self.bulls[i].withers(&g));
        let (dist, along) = to_segment(head, a, b);
        let crossed = along > 0.0 && along < 1.0 && side(a, b, head) != mine;
        if (dist > g.neck_r + g.head_r && !crossed) || along < 0.2 {
            return;
        }
        let om = self.bulls[i].om;
        // a blow is meant: the neck driven at the other's (its aim well over), not one springing back
        // upright after a blow of its own taken
        let meant = self.bulls[i].aim >= MEANT;
        if self.bulls[i].cool <= 0.0 && om > 0.9 && meant {
            self.blow(seats, i, om, head, along);
        } else if om > 0.0 {
            // pressing, not striking: the necks lean on each other, and a bull left to itself parts to
            // wind up again ("slamming, parting, clinging, pushing")
            let b = &mut self.bulls[i];
            b.om = -0.3 * om;
            if b.aim > b.th {
                b.pushed += 1.0 / 60.0;
            }
            b.part();
        }
        // back to this bull's side of the other's neck
        for _ in 0..24 {
            let h = self.bulls[i].head(&g);
            let (d, u) = to_segment(h, a, b);
            let over = u > 0.0 && u < 1.0 && side(a, b, h) != mine;
            if !over && d >= 0.9 * (g.neck_r + g.head_r) {
                break;
            }
            self.bulls[i].th -= 0.015;
        }
    }

    fn blow(&mut self, seats: [&Seat; 2], i: usize, om: f64, head: [f64; 2], along: f64) {
        let j = 1 - i;
        // a neck leaning away just in time (meaning to, not knocked back) rides the blow: it lands glancing,
        // the further leant the less; one held leaning, wound up to swing, is open to it
        let o = &self.bulls[j];
        let lean = if self.on[DODGE] && o.aim < -0.1 && o.leant < DODGE_S {
            (-self.bulls[j].th / LEANT).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let power = self.power(om) * (1.0 - RIDES * lean);
        let brace = self.braced(j);
        let g = self.geom;
        // a good blow is one of the three; a weak one a part; unbraced legs give way to more
        let hurt_by = power.min(1.0) * if brace { 1.0 } else { 1.6 };
        {
            let s = &mut self.bulls[i];
            s.om = -0.35 * om;
            s.cool = 0.45;
        }
        {
            let o = &mut self.bulls[j];
            // pushed away from the striker: toward the other bull's own -x (its back), the neck swung back
            o.sway_v -= power * g.unit * if brace { 1.1 } else { 2.6 };
            o.om -= power * 2.8 * (0.5 + along);
            o.hurt += hurt_by;
            o.cool = o.cool.max(0.15);
            // the struck head is knocked back on its neck, and its eye shut for a beat
            o.jolt_v -= 6.0 + 10.0 * power.min(1.6);
            o.daze = o.daze.max(0.35 + 0.45 * power.min(1.5));
        }
        // the burst where the ossicones land on the other's neck
        let a = seats[i].to_local(seats[j].to_screen(self.bulls[j].withers(&g)));
        let b = self.head_in(seats, j, i);
        let at = [a[0] + (b[0] - a[0]) * along, a[1] + (b[1] - a[1]) * along];
        let at = mid(at, head);
        self.puff(
            seats[i].to_screen(at),
            0.4 + power.min(1.5) * 0.5,
            i,
            power >= 1.0,
        );
        self.startle(power);
        self.heard.push(Heard::Blow { by: i, power });
    }

    fn puff(&mut self, at: [f64; 2], size: f64, by: usize, good: bool) {
        if !(at[0].is_finite() && at[1].is_finite()) {
            return;
        }
        if self.puffs.len() >= 6 {
            self.puffs.remove(0);
        }
        self.puffs.push(Puff {
            at,
            age: 0.0,
            size,
            by,
            good,
        });
    }

    /// The birds in the branches start at a blow.
    fn startle(&mut self, power: f64) {
        if power.is_finite() {
            self.blow_power = power.clamp(0.0, 2.0);
            self.since_blow = 0.0;
        }
    }

    /// The round's winner stands tall (or none does).
    pub fn crown(&mut self, winner: Option<usize>) {
        for (i, b) in self.bulls.iter_mut().enumerate() {
            b.tall = Some(i) == winner;
        }
    }

    /// The bull that has had enough, if one has (the more hurt, if both).
    pub fn beaten(&self) -> Option<usize> {
        let [a, b] = [self.bulls[0].hurt, self.bulls[1].hurt];
        if a.max(b) < ENOUGH {
            None
        } else if a >= b {
            Some(0)
        } else {
            Some(1)
        }
    }
}

/// Which side of the line `a`–`b` the point `p` is on.
fn side(a: [f64; 2], b: [f64; 2], p: [f64; 2]) -> bool {
    (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0]) >= 0.0
}

fn mid(a: [f64; 2], b: [f64; 2]) -> [f64; 2] {
    [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5]
}

/// The distance from `p` to the segment `a`–`b`, and how far along it (0 at `a`, 1 at `b`) the nearest point is.
fn to_segment(p: [f64; 2], a: [f64; 2], b: [f64; 2]) -> (f64, f64) {
    let ab = [b[0] - a[0], b[1] - a[1]];
    let l2 = ab[0] * ab[0] + ab[1] * ab[1];
    let u = if l2 > 1e-9 {
        (((p[0] - a[0]) * ab[0] + (p[1] - a[1]) * ab[1]) / l2).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let q = [a[0] + ab[0] * u, a[1] + ab[1] * u];
    let d = (p[0] - q[0]).hypot(p[1] - q[1]);
    (if d.is_finite() { d } else { f64::MAX }, u)
}
