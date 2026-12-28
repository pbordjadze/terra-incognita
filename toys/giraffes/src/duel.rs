//! The fight: two giraffe bulls necking, each standing on its own player's edge of the board with its long
//! neck reaching over the middle, where the two necks meet. Each bull's neck swings about its withers
//! (`Bull::th`, radians from upright, + toward the other bull), driven toward an aim (a finger's, or the
//! bull's own when no one holds its half) through a heavy skull's inertia. The rules are the real ones:
//! a blow is the ossicones landing on the other's neck, its power the skull's weight times the arc's speed
//! (`power`); a bull dodges by leaning away, which is also how it winds up for the counter; two heads meeting
//! crack and bounce; front legs spread brace a bull against a blow. Three good blows and a bull gives up and
//! walks away.
//!
//! Everything is in each bull's own frame (`toy_kit::seats::Seat`): x across from its player's left, y in
//! from its player's edge, points. The other bull's neck is brought into it through the two seats.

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
/// Seconds without a finger in its half before a bull fights on its own.
pub const ALONE_S: f64 = 2.0;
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
        // drawn to the seat's depth, held to its width on a wide short seat
        let unit = (0.8 * deep).min(across);
        let ground = 0.085 * deep;
        let neck = NECK * unit;
        let gap = (0.3 * across).min(0.38 * neck);
        Geom {
            across,
            deep,
            px: (across - gap) * 0.5,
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

/// What a bull does when no one holds its half.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Plan {
    /// leaning away to wind up (or to dodge)
    Lean,
    /// the swing
    Swing,
    /// back to upright, watching
    Watch,
}

#[derive(Clone, Debug)]
pub struct Bull {
    /// the neck's angle and its speed (radians, radians a second; + toward the other bull)
    pub th: f64,
    pub om: f64,
    /// where it aims its neck
    pub aim: f64,
    /// the stagger a blow gives it, across its frame (points) and its speed
    pub sway: f64,
    sway_v: f64,
    /// blows taken this round (a good blow is one)
    pub hurt: f64,
    /// walking: how far it has walked off (units of its drawing; 0 home, < 0 walked away), where it is going,
    /// and its stride's phase
    pub walk: f64,
    pub walk_to: f64,
    pub stride: f64,
    /// a blow's or a clash's seconds of grace before its head can land again
    cool: f64,
    /// the head knocked askew by a blow taken (radians, springing back) and its speed; seconds left dazed
    /// (its eye shut)
    pub jolt: f64,
    jolt_v: f64,
    pub daze: f64,
    /// the round won: it stands tall, its neck upright
    pub tall: bool,
    /// the last time a finger was in its half (its clock), and the finger steering it
    pub held_at: f64,
    pub finger: Option<u64>,
    plan: Plan,
    plan_left: f64,
    /// how many steps of its guitar's run it has swung through (the sound's), and its last step
    pub step: i32,
    seed: u32,
}

impl Bull {
    fn new(seed: u32) -> Bull {
        Bull {
            th: 0.0,
            om: 0.0,
            aim: 0.0,
            sway: 0.0,
            sway_v: 0.0,
            hurt: 0.0,
            walk: 0.0,
            walk_to: 0.0,
            stride: 0.0,
            cool: 0.0,
            jolt: 0.0,
            jolt_v: 0.0,
            daze: 0.0,
            tall: false,
            held_at: f64::NEG_INFINITY,
            finger: None,
            plan: Plan::Watch,
            plan_left: 0.5 + (seed % 7) as f64 * 0.1,
            step: 0,
            seed,
        }
    }

    /// A bull as the toy opens, already fighting: one leaning back to wind up, the other's swing coming in.
    fn opening(seed: u32, swinging: bool) -> Bull {
        let mut b = Bull::new(seed);
        if swinging {
            (b.th, b.om, b.plan, b.plan_left) = (-0.2, 2.5, Plan::Swing, 0.3);
        } else {
            (b.th, b.plan, b.plan_left) = (-0.3, Plan::Lean, 0.5);
        }
        b
    }

    fn rand(&mut self) -> f64 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        self.seed as f64 / u32::MAX as f64
    }

    /// Whether a person is steering it now.
    pub fn held(&self, t: f64) -> bool {
        self.finger.is_some() || t - self.held_at < ALONE_S
    }

    /// The withers in its own frame (points), staggered and walked.
    pub fn withers(&self, g: &Geom) -> [f64; 2] {
        let sag = (self.hurt / ENOUGH).clamp(0.0, 1.0) * 0.025 * g.unit;
        [g.px + self.sway + self.walk * g.unit, g.py - sag]
    }

    /// The head (the ossicones' end of the neck) in its own frame.
    pub fn head(&self, g: &Geom) -> [f64; 2] {
        let w = self.withers(g);
        [w[0] + g.neck * self.th.sin(), w[1] + g.neck * self.th.cos()]
    }

    /// Whether it is out of the fight (walking off, or away).
    pub fn gone(&self) -> bool {
        self.walk_to < -0.01 || self.walk < -0.05
    }

    /// Pressed against the other's neck: when it next thinks, it leans away to part.
    fn part(&mut self) {
        if self.plan != Plan::Lean {
            self.plan = Plan::Lean;
            self.plan_left = 0.3 + self.rand() * 0.35;
        }
    }

    /// Its own aim when no one holds its half: lean away and wind up, swing, watch; and dodge a swing it
    /// sees coming (`threat`: the other bull's head moving at it, 0..1).
    fn think(&mut self, dt: f64, threat: f64, dodge: bool) {
        self.plan_left -= dt;
        if dodge && threat > 0.55 && self.plan != Plan::Lean && self.rand() < 0.5 * dt * 10.0 {
            self.plan = Plan::Lean;
            self.plan_left = 0.35 + self.rand() * 0.4;
        }
        if self.plan_left <= 0.0 {
            let r = self.rand();
            (self.plan, self.plan_left) = match self.plan {
                Plan::Watch => (Plan::Lean, 0.45 + r * 0.7),
                Plan::Lean => (Plan::Swing, 0.38),
                Plan::Swing => (Plan::Watch, 0.35 + r * 0.9),
            };
        }
        self.aim = match self.plan {
            Plan::Lean => {
                if dodge {
                    BACK * 0.9
                } else {
                    0.0
                }
            }
            Plan::Swing => FORE,
            Plan::Watch => 0.06,
        };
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
}

impl Duel {
    pub fn new(size: [f64; 2]) -> Duel {
        Duel {
            bulls: [
                Bull::opening(0x9E37_79B9, false),
                Bull::opening(0x85EB_CA6B, true),
            ],
            geom: Geom::new(size),
            on: [true; 3],
            puffs: Vec::with_capacity(8),
            heard: Vec::with_capacity(16),
            fighting: true,
            since_blow: 9.0,
            blow_power: 0.0,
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
    pub fn steer(&mut self, i: usize, local: [f64; 2], t: f64) {
        let g = self.geom;
        let dodge = self.on[DODGE];
        if let Some(b) = self.bulls.get_mut(i) {
            b.held_at = t;
            if !local[0].is_finite() {
                return;
            }
            let aim = (local[0] - g.px) / (0.42 * g.across) * 1.05;
            b.aim = aim.clamp(if dodge { BACK } else { -0.05 }, FORE);
        }
    }

    pub fn step(&mut self, seats: [&Seat; 2], dt: f64, t: f64) {
        let dt = finite(dt, 0.0).clamp(0.0, 0.05);
        if dt <= 0.0 {
            return;
        }
        for i in 0..2 {
            let threat = self.threat(seats, i);
            let alone = !self.bulls[i].held(t);
            let dodge = self.on[DODGE];
            if alone && !self.bulls[i].tall {
                self.bulls[i].think(dt, threat, dodge);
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
        for i in 0..2 {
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
        if self.bulls[i].cool <= 0.0 && om > 0.9 {
            self.blow(seats, i, om, head, along);
        } else if om > 0.0 {
            // pressing, not striking: the necks lean on each other, and a bull left to itself parts to
            // wind up again ("slamming, parting, clinging, pushing")
            let b = &mut self.bulls[i];
            b.om = -0.3 * om;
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
        let power = self.power(om);
        let brace = self.on[BRACE];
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
