//! The ledge and the two rams on it: the clash as the textbook has it. Each ram backs away up its end of the
//! ledge while it is held (rearing as it goes), and runs at the other when let go, gaining speed with every
//! metre of run-up (v² = 2ad, up to a bighorn's 20 mph charge). When the horns meet, the two lock and move as
//! one body: what is left of their momentum (m₀v₀ − m₁v₁, over both masses) carries the pair toward the
//! weaker, and the hooves' grip on the rock (friction, μg) stops them. A ram whose hind feet go over its end
//! of the ledge has lost the round: it scrabbles down the scree and climbs back.
//!
//! Distances are metres. Each ram's `d` is how far its horns are from its own end of the ledge (its brink),
//! so "toward the middle" is +d for both; on the ledge's one axis `s` (from seat 0's end, −`BRINK`, to seat
//! 1's, +`BRINK`) ram 0's horns are at `−BRINK + d` and ram 1's at `BRINK − d`.

/// From the ledge's middle to either brink (m).
pub const BRINK: f64 = 3.8;
/// From the horns' front to the hind feet (m): a ram whose `d` falls below this has its hind feet over.
pub const BODY: f64 = 1.3;
/// How near its brink a ram will back (m from the brink to its horns): a body and a little.
pub const NEAREST: f64 = BODY + 0.3;
/// Where each ram stands when a round is counted in.
pub const START: f64 = 2.55;
/// Backing up, a walk (m/s).
const BACK_SPEED: f64 = 1.25;
/// A charge's acceleration (m/s²) and its top speed: about 20 mph.
const ACCEL: f64 = 8.5;
pub const TOP: f64 = 9.0;
/// With the run-up switched off, every charge goes at this speed whatever its run.
const FLAT: f64 = 4.2;
/// A ram (kg; a grown Ram Mountain ram in the rut).
pub const MASS: f64 = 110.0;
const G: f64 = 9.81;
/// The hooves' grip on the rock: the friction that stops a shove. Off, they slide as on ice.
const MU: f64 = 0.6;
const MU_ICE: f64 = 0.07;
/// How much better a ram standing braced grips (its four hooves planted, head down to take the blow), and
/// how much worse one caught up on its hind legs backing does: a charge into a braced ram gains little
/// ground, into a rearing one a great deal.
const BRACED: f64 = 2.0;
const REARING: f64 = 0.4;
/// Standing this long settles a ram into its brace (s).
pub const SETTLE: f64 = 0.3;
/// After a clash both stand, heads up, turning them to show their horns (s).
const REEL: f64 = 0.75;
/// How long a fallen ram takes to come back up its end (s).
const DOWN: f64 = 2.4;
/// How long a ram must be held to be up on its hind legs (s): let go sooner and it drops back onto its
/// forefeet with a stamp, and doesn't run. A hammering thumb only stamps.
pub const REAR_UP: f64 = 0.3;
/// How long a ram can stay up backing (s): held longer, it drops onto all fours, blown, and stands until
/// the finger lifts.
pub const HOLD_MAX: f64 = 1.6;
/// A charge's cost of breath, and how fast breath comes back standing (a second's worth).
const WIND_COST: f64 = 0.25;
const WIND_BACK: f64 = 0.3;
/// The footing: how much a clash's shove varies with the loose stones under the hooves (m/s).
const FOOTING: f64 = 0.3;
/// Where a ram shoved to its brink catches, its hind hooves on the lip (m of horns from the brink): a ram goes
/// over only when it is hit already standing near its end (`EDGE`), so it takes two meetings or more.
const LIP: f64 = BODY - 0.05;
pub const EDGE: f64 = NEAREST - 0.1;
/// Scrambling back up off the lip (m/s).
const SCRAMBLE: f64 = 0.9;

/// The real rules, in the sheet's switches.
pub const RULES: [&str; 4] = [
    "Momentum shoves",
    "The run-up builds speed",
    "Hooves grip the rock",
    "The valley echoes",
];
pub const MOMENTUM: usize = 0;
pub const RUNUP: usize = 1;
pub const GRIP: usize = 2;
pub const ECHO: usize = 3;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Act {
    /// Standing, head up.
    Stand,
    /// Held: backing away up its end, rearing.
    Back,
    /// Let go: charging.
    Run,
    /// Horns locked, the pair sliding together.
    Locked,
    /// After the blow: standing, showing its horns.
    Reel,
    /// Over its brink and down the scree.
    Fall,
    /// Walking to a place (the count-in), forward or back.
    Walk,
}

#[derive(Clone, Copy, Debug)]
pub struct Ram {
    /// Horns from its own brink (m).
    pub d: f64,
    /// Speed toward the middle (m/s; negative backing).
    pub v: f64,
    pub act: Act,
    /// Seconds in this act.
    pub since: f64,
    /// How far up on its hind legs (0 down, 1 reared).
    pub rear: f64,
    /// Head lowered for the blow (0 up, 1 down).
    pub duck: f64,
    /// Held back (by a finger, or its own mind).
    pub held: bool,
    /// The gait's phase (strides).
    pub stride: f64,
    /// Where `Walk` takes it.
    pub to: f64,
    /// How far down the drop (m), when fallen.
    pub down: f64,
    /// The speed it hit at last (m/s), for the drawing's dust and the sound.
    pub hit: f64,
    /// Rolled over as it tumbles down the scree (radians).
    pub roll: f64,
    /// Standing proud, reared at the brink, after shoving the other off (s left).
    pub proud: f64,
    /// Its breath (0 blown, 1 fresh): a charge spends it, standing gets it back; a blown ram runs slow.
    pub wind: f64,
    /// This charge's strength (0.45..1), from its breath when it went.
    pub power: f64,
    /// Held too long: down on all fours until the finger lifts.
    pub spent: bool,
    /// Let go before it was up: it stamped (for the sound), taken by the ledge.
    stamped: bool,
    /// When the rock at its end next gives (s), once a round has gone on too long, and how much of its
    /// end has gone (m): its brink is that much nearer the middle.
    slip: f64,
    pub lost: f64,
}

impl Ram {
    fn new() -> Ram {
        Ram {
            d: START,
            v: 0.0,
            act: Act::Stand,
            since: 0.0,
            rear: 0.0,
            duck: 0.0,
            held: false,
            stride: 0.0,
            to: START,
            down: 0.0,
            hit: 0.0,
            roll: 0.0,
            proud: 0.0,
            wind: 1.0,
            power: 1.0,
            spent: false,
            stamped: false,
            slip: 0.0,
            lost: 0.0,
        }
    }

    /// On its lip: the next shove puts it over, so it wants to charge its way off.
    pub fn teetering(&self) -> bool {
        self.d < EDGE + self.lost
    }

    /// Up on its hind legs, backed and ready to go when let go.
    pub fn loaded(&self) -> bool {
        self.act == Act::Back && self.since >= REAR_UP
    }

    /// Standing settled and braced, to take a blow.
    pub fn braced(&self) -> bool {
        self.act == Act::Stand && !self.spent && self.since >= SETTLE
    }

    /// How well its hooves hold the rock against a shove (times the rock's grip).
    fn grip(&self) -> f64 {
        if self.braced() {
            BRACED
        } else if self.act == Act::Back || self.spent {
            REARING
        } else {
            1.0
        }
    }

    /// How tired its hold is (0 fresh, 1 about to drop).
    pub fn strain(&self) -> f64 {
        if self.act == Act::Back {
            ((self.since - REAR_UP) / (HOLD_MAX - REAR_UP)).clamp(0.0, 1.0)
        } else {
            0.0
        }
    }

    fn set(&mut self, act: Act) {
        if self.act != act {
            self.act = act;
            self.since = 0.0;
        }
    }

    /// One step of what it is doing.
    fn act_step(&mut self, dt: f64, flat: bool) {
        if !self.held {
            self.spent = false;
        }
        if matches!(self.act, Act::Stand | Act::Reel | Act::Walk) {
            self.wind = (self.wind + WIND_BACK * dt).min(1.0);
        }
        match self.act {
            Act::Stand | Act::Reel => self.stand_step(dt),
            Act::Back => self.back_step(dt, flat),
            Act::Run => self.run_step(dt, flat),
            Act::Locked => {
                self.rear = ease_to(self.rear, 0.0, dt, 0.08);
                self.duck = 1.0;
            }
            Act::Fall => self.fall_step(dt),
            Act::Walk => self.walk_step(dt),
        }
    }

    /// Standing, or reeling after a blow: braced once settled; held, it backs.
    fn stand_step(&mut self, dt: f64) {
        self.v *= (-dt / 0.15).exp();
        self.d += self.v * dt;
        self.proud = (self.proud - dt).max(0.0);
        let up = if self.proud > 0.0 { 1.0 } else { 0.0 };
        self.rear = ease_to(self.rear, up, dt, 0.2);
        // braced, the head goes down to take a blow
        let head = if self.braced() && self.proud <= 0.0 {
            0.45
        } else {
            0.0
        };
        self.duck = ease_to(self.duck, head, dt, 0.25);
        if self.act == Act::Reel && self.since > REEL {
            self.set(Act::Stand);
        }
        if self.held && !self.spent && (self.act == Act::Stand || self.since > REEL * 0.5) {
            self.set(Act::Back);
        }
    }

    /// Held: backing and rearing; let go, it runs if it's up, stamps if not; held too long, it's blown.
    fn back_step(&mut self, dt: f64, flat: bool) {
        if self.teetering() {
            // on its lip it can't rear: held, it scrambles back up off it first, on all fours
            self.v = ease_to(self.v, SCRAMBLE, dt, 0.12);
            self.d += self.v * dt;
            self.since = 0.0;
            self.rear = ease_to(self.rear, 0.0, dt, 0.15);
            self.duck = ease_to(self.duck, 0.3, dt, 0.2);
            if !self.held {
                self.stamped = true;
                self.v = 0.0;
                self.set(Act::Stand);
            }
            return;
        }
        self.v = ease_to(self.v, -BACK_SPEED, dt, 0.12);
        // it backs no nearer its brink than a body and a little (a slip may put it nearer)
        let near = NEAREST + self.lost;
        let to = (self.d + self.v * dt).max(self.d.min(near));
        if to <= near {
            self.v = 0.0;
        }
        self.d = to;
        self.rear = ease_to(
            self.rear,
            if self.since > 0.25 { 1.0 } else { 0.25 },
            dt,
            0.3,
        );
        self.duck = ease_to(self.duck, 0.0, dt, 0.2);
        if !self.held && self.since >= REAR_UP {
            self.power = 0.45 + 0.55 * self.wind;
            self.wind = (self.wind - WIND_COST).max(0.0);
            self.v = if flat { FLAT * self.power } else { 0.4 };
            self.set(Act::Run);
        } else if !self.held {
            // not up yet: down onto its forefeet with a stamp
            self.stamped = true;
            self.v = 0.0;
            self.set(Act::Stand);
        } else if self.since > HOLD_MAX {
            // it can't stay up: down on all fours, blown, until the finger lifts
            self.spent = true;
            self.stamped = true;
            self.v = 0.0;
            self.set(Act::Stand);
        }
    }

    fn run_step(&mut self, dt: f64, flat: bool) {
        self.v = if flat {
            FLAT * self.power
        } else {
            (self.v.max(0.0) + ACCEL * self.power * dt).min(TOP * self.power.max(0.6))
        };
        self.d += self.v * dt;
        // up on the hind legs for the run, dropping the head into the blow
        self.rear = ease_to(self.rear, 0.7, dt, 0.15);
        self.duck = ease_to(self.duck, 1.0, dt, 0.18);
    }

    fn fall_step(&mut self, dt: f64) {
        // down the scree, then back up it (only out of play: see `places`)
        // tumbling over and over, slowing as the scree takes it
        if self.since < DOWN * 0.5 {
            let k = 1.0 - self.since / (DOWN * 0.5);
            self.down += 2.6 * dt;
            self.d -= 0.6 * dt;
            self.roll += 11.0 * k * dt;
        } else {
            self.down = (self.down - 4.0 * dt).max(0.0);
            self.roll = 0.0;
        }
        self.rear = 0.0;
        self.duck = 0.0;
    }

    fn walk_step(&mut self, dt: f64) {
        let go = self.to - self.d;
        self.v = ease_to(self.v, go.signum() * 1.3, dt, 0.15);
        if go.abs() < 0.04 {
            self.d = self.to;
            self.v = 0.0;
            self.set(Act::Stand);
        } else {
            self.d += self.v.abs().min(go.abs() / dt) * go.signum() * dt;
        }
        self.rear = ease_to(self.rear, 0.0, dt, 0.2);
        self.duck = ease_to(self.duck, 0.0, dt, 0.2);
    }

    /// Whether it can be told anything (not locked, fallen or walked).
    pub fn free(&self) -> bool {
        matches!(self.act, Act::Stand | Act::Back | Act::Run | Act::Reel)
    }

    pub fn fallen(&self) -> bool {
        self.act == Act::Fall
    }
}

/// What happened this step, for the sound, the haptics and the match.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ev {
    /// The horns met: the closing speed (m/s), the speed the pair slid at (+ toward seat 1), where (s).
    Clash { closing: f64, slide: f64, at: f64 },
    /// A hoof on the rock: which ram, how hard (0..1).
    Step { ram: usize, hard: f64 },
    /// Pushed to its brink: stones go over.
    Scree { ram: usize, amount: f64 },
    /// Over the brink: the round's lost.
    Fell { ram: usize },
    /// A rear onto the hind legs.
    Rear { ram: usize },
    /// Down onto its forefeet before it was up (let go too soon) or after too long up (blown).
    Stamp { ram: usize },
    /// Given up: it turns away (the round is the other's).
    Quit { ram: usize },
}

pub struct Ledge {
    pub rams: [Ram; 2],
    pub on: [bool; 4],
    pub events: Vec<Ev>,
    /// The pair's common speed while locked (+ toward seat 1).
    slide: f64,
    /// The loose stones' dice (a xorshift's state): the footing of each clash, the slips of a long round.
    dice: u64,
    /// The two rams' grip on the rock while locked (times the rock's own).
    grip: f64,
    /// Whether each ram was near its brink when the horns met: only then can this shove put it over.
    edge: [bool; 2],
}

impl Default for Ledge {
    fn default() -> Self {
        Ledge::new()
    }
}

impl Ledge {
    pub fn new() -> Ledge {
        Ledge {
            rams: [Ram::new(), Ram::new()],
            on: [true; 4],
            events: Vec::new(),
            slide: 0.0,
            dice: 0x9E37_79B9_7F4A_7C15,
            grip: 1.0,
            edge: [false; 2],
        }
    }

    /// The loose stones' dice from `seed`.
    pub fn seed(&mut self, seed: u64) {
        self.dice = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
    }

    /// A die's throw, 0..1.
    fn throw(&mut self) -> f64 {
        let mut x = self.dice;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.dice = x;
        (x >> 11) as f64 / (1u64 << 53) as f64
    }

    /// A round gone on too long: the rock at the ledge's ends gives, a bite at a time and each end its
    /// own, stones going over, so the ledge grows shorter until one ram goes with it (the one that has given
    /// more ground goes first).
    pub fn crumble(&mut self, dt: f64, hard: f64) {
        for i in 0..2 {
            let wait = self.throw();
            let bite = self.throw();
            let r = &mut self.rams[i];
            r.slip -= dt;
            if r.slip > 0.0 || r.lost > BRINK - 0.4 {
                continue;
            }
            r.slip = 0.45 + 0.6 * wait;
            r.lost += (0.09 + 0.1 * bite) * (1.0 + hard);
            self.events.push(Ev::Scree {
                ram: i,
                amount: 0.7,
            });
        }
    }

    /// Ram `i`'s horns on the ledge's axis (m, + toward seat 1).
    pub fn s(&self, i: usize) -> f64 {
        let d = self.rams[i].d;
        if i == 0 {
            -BRINK + d
        } else {
            BRINK - d
        }
    }

    /// The gap between the horns (m).
    pub fn gap(&self) -> f64 {
        2.0 * BRINK - self.rams[0].d - self.rams[1].d
    }

    /// Both walk to their places for a round (a fallen one climbs back first).
    pub fn places(&mut self) {
        for r in &mut self.rams {
            r.held = false;
            r.wind = 1.0;
            r.spent = false;
            r.slip = 0.0;
            r.lost = 0.0;
            if r.act != Act::Fall {
                r.to = START;
                r.set(Act::Walk);
            }
        }
    }

    /// Whether both stand in their places.
    pub fn placed(&self) -> bool {
        self.rams
            .iter()
            .all(|r| r.act != Act::Fall && r.act != Act::Walk)
    }

    /// One step of `dt` seconds. `falls` says whether a ram over its brink is out (in play), or only
    /// stopped at it (counted in, a result standing).
    pub fn step(&mut self, dt: f64, falls: bool) {
        let dt = dt.clamp(0.0, 0.05);
        for i in 0..2 {
            self.move_ram(i, dt);
        }
        self.slide_locked(dt);
        self.meet();
        for i in 0..2 {
            let r = &mut self.rams[i];
            if r.act == Act::Fall || r.act == Act::Walk {
                continue;
            }
            if r.d < BODY + 0.25 + r.lost && r.act == Act::Locked && self.slide.abs() > 0.05 {
                self.events.push(Ev::Scree {
                    ram: i,
                    amount: self.slide.abs().min(3.0) / 3.0,
                });
            }
            if r.d < BODY - 0.1 + r.lost && r.act == Act::Locked && !self.edge[i] {
                // shoved from well up its end, it catches on the lip, teetering, and the other stops a
                // hair off its horns
                let back = LIP + r.lost - r.d;
                r.d += back;
                self.rams[1 - i].d -= back + 0.03;
                self.slide = 0.0;
                for (k, r) in self.rams.iter_mut().enumerate() {
                    r.v = if k == i { 0.0 } else { -0.2 };
                    r.set(Act::Reel);
                }
                self.events.push(Ev::Scree {
                    ram: i,
                    amount: 1.0,
                });
                continue;
            }
            let r = &mut self.rams[i];
            if r.d < BODY - 0.1 + r.lost {
                if falls {
                    r.held = false;
                    r.v = -1.0;
                    r.set(Act::Fall);
                    self.events.push(Ev::Fell { ram: i });
                    // the other stops where it is
                    let o = &mut self.rams[1 - i];
                    if o.act == Act::Locked {
                        o.v = 0.0;
                        o.set(Act::Reel);
                    }
                    // the winner of the shove rears up where it stands
                    o.proud = 1.6;
                    self.slide = 0.0;
                } else {
                    r.d = BODY - 0.1 + r.lost;
                }
            }
        }
    }

    fn move_ram(&mut self, i: usize, dt: f64) {
        let flat = !self.on[RUNUP];
        let r = &mut self.rams[i];
        r.since += dt;
        let was_rear = r.rear;
        r.act_step(dt, flat);
        if r.rear > 0.6 && was_rear <= 0.6 {
            self.events.push(Ev::Rear { ram: i });
        }
        if std::mem::take(&mut r.stamped) {
            self.events.push(Ev::Stamp { ram: i });
        }
        // the gait: strides as far as it goes, a hoof down every half stride
        let pace = if r.act == Act::Run { 1.6 } else { 0.9 };
        let before = (r.stride * 2.0).floor();
        r.stride += r.v.abs() * dt / pace;
        if (r.stride * 2.0).floor() != before {
            let hard = (r.v.abs() / TOP).clamp(0.15, 1.0);
            self.events.push(Ev::Step { ram: i, hard });
        }
    }

    /// A fallen ram, out of play, climbs back up its end when the round is over.
    pub fn climb(&mut self, dt: f64) {
        for r in &mut self.rams {
            if r.act == Act::Fall && r.since > DOWN {
                r.down = 0.0;
                r.roll = 0.0;
                r.d = r.d.max(BODY);
                r.to = START;
                r.set(Act::Walk);
            }
            let _ = dt;
        }
    }

    fn slide_locked(&mut self, dt: f64) {
        let [a, b] = &mut self.rams;
        if a.act != Act::Locked || b.act != Act::Locked {
            return;
        }
        let mu = self.grip * if self.on[GRIP] { MU } else { MU_ICE };
        let u = self.slide;
        // ram 0's d grows with the pair's travel toward seat 1, ram 1's shrinks
        a.d += u * dt;
        b.d -= u * dt;
        a.v = u;
        b.v = -u;
        let slow = mu * G * dt;
        self.slide = if u.abs() <= slow {
            0.0
        } else {
            u - slow * u.signum()
        };
        let held_long = a.since > 0.18;
        if self.slide == 0.0 && held_long {
            for r in [a, b] {
                r.v = -0.35;
                r.set(Act::Reel);
            }
        }
    }

    /// The horns meet.
    fn meet(&mut self) {
        let gap = self.gap();
        if gap > 0.0 {
            return;
        }
        let [a, b] = &self.rams;
        let free = |r: &Ram| matches!(r.act, Act::Stand | Act::Back | Act::Run | Act::Reel);
        if !free(a) || !free(b) {
            // locked already: hold them horn to horn
            if a.act == Act::Locked && b.act == Act::Locked {
                let over = -gap * 0.5;
                self.rams[0].d -= over;
                self.rams[1].d -= over;
            } else {
                // one free and one not (walking back, down the scree): the free one stops at the other
                for i in 0..2 {
                    if free(&self.rams[i]) {
                        let r = &mut self.rams[i];
                        r.d += gap;
                        r.v = 0.0;
                        r.set(Act::Reel);
                        break;
                    }
                }
            }
            return;
        }
        let (va, vb) = (a.v, b.v);
        let closing = va + vb;
        let at = self.s(0) - gap * 0.5;
        // horn to horn
        let over = -gap * 0.5;
        self.rams[0].d -= over;
        self.rams[1].d -= over;
        if closing < 0.6 {
            // only touching: they push and stand (one on its lip holds there)
            for r in &mut self.rams {
                r.v = if r.teetering() { 0.0 } else { -0.3 };
                r.set(Act::Reel);
            }
            return;
        }
        let footing = (self.throw() * 2.0 - 1.0) * FOOTING;
        let slide = if self.on[MOMENTUM] {
            (MASS * va - MASS * vb) / (2.0 * MASS) + footing
        } else {
            0.0
        };
        self.slide = slide;
        // the one shoved back grips with its own footing, the shover with its own
        self.grip = 0.5 * (self.rams[0].grip() + self.rams[1].grip());
        for i in 0..2 {
            let r = &self.rams[i];
            self.edge[i] = r.teetering();
        }
        for r in &mut self.rams {
            r.hit = r.v.max(0.0);
            r.held = false;
            r.set(Act::Locked);
        }
        self.events.push(Ev::Clash {
            closing,
            slide: self.slide,
            at,
        });
    }

    /// Out of play (counted in, a result standing): a ram up on its hind legs comes down where it is
    /// rather than run.
    pub fn stand_down(&mut self) {
        for r in &mut self.rams {
            r.held = false;
            if r.act == Act::Back {
                r.v = 0.0;
                r.set(Act::Stand);
            }
        }
    }

    /// Ram `i` gives up and turns away; the other rears where it stands.
    pub fn turn_away(&mut self, i: usize) {
        let i = i.min(1);
        let r = &mut self.rams[i];
        r.held = false;
        r.v = -0.6;
        r.set(Act::Reel);
        self.rams[1 - i].proud = 1.6;
    }

    /// Takes a saved ledge's numbers (the rams' places), never anything outside the ledge.
    pub fn restore(&mut self, d: [f64; 2]) {
        if !d.iter().all(|v| v.is_finite()) {
            return;
        }
        let far = 2.0 * BRINK;
        let d = [d[0].clamp(0.0, far), d[1].clamp(0.0, far)];
        for (r, d) in self.rams.iter_mut().zip(d) {
            *r = Ram::new();
            r.d = d;
        }
        // two placed past each other are put back in their places (horn to horn, as locked, is kept)
        if self.gap() < -0.05 {
            for r in &mut self.rams {
                r.d = START;
            }
        }
    }
}

/// Eases `x` toward `to` with time constant `tau` (s).
fn ease_to(x: f64, to: f64, dt: f64, tau: f64) -> f64 {
    to + (x - to) * (-dt / tau.max(1e-3)).exp()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(l: &mut Ledge, secs: f64) {
        let n = (secs / 0.01) as usize;
        for _ in 0..n {
            l.step(0.01, true);
        }
    }

    #[test]
    fn the_longer_run_shoves_the_other_back() {
        let mut l = Ledge::new();
        l.rams[0].held = true;
        run(&mut l, 1.2);
        l.rams[0].held = false;
        run(&mut l, 3.0);
        let clash = l
            .events
            .iter()
            .find_map(|e| match e {
                Ev::Clash { slide, .. } => Some(*slide),
                _ => None,
            })
            .expect("a clash");
        assert!(
            clash > 0.5,
            "ram 0 ran, ram 1 stood: the pair goes toward seat 1 ({clash})"
        );
        assert!(
            l.rams[1].d < START - 0.5,
            "ram 1 shoved back: {}",
            l.rams[1].d
        );
    }

    #[test]
    fn equal_charges_stand_their_ground() {
        let mut l = Ledge::new();
        l.rams[0].held = true;
        l.rams[1].held = true;
        run(&mut l, 1.0);
        l.rams[0].held = false;
        l.rams[1].held = false;
        run(&mut l, 3.0);
        assert!((l.rams[0].d - l.rams[1].d).abs() < 0.05);
    }

    #[test]
    fn shoved_from_up_its_end_it_catches_on_the_lip() {
        let mut l = Ledge::new();
        l.rams[1].d = NEAREST;
        l.rams[0].d = 2.0 * BRINK - NEAREST - 3.4;
        l.rams[0].held = true;
        run(&mut l, 0.4);
        l.rams[0].held = false;
        run(&mut l, 3.0);
        assert!(!l.events.contains(&Ev::Fell { ram: 1 }));
        assert!(l.rams[1].teetering(), "on its lip: {}", l.rams[1].d);
    }

    #[test]
    fn shoved_from_its_lip_it_falls() {
        let mut l = Ledge::new();
        l.rams[1].d = LIP;
        l.rams[0].d = 2.0 * BRINK - LIP - 3.4;
        l.rams[0].held = true;
        run(&mut l, 0.4);
        l.rams[0].held = false;
        run(&mut l, 3.0);
        assert!(l.events.contains(&Ev::Fell { ram: 1 }));
    }

    #[test]
    fn without_momentum_no_one_is_shoved() {
        let mut l = Ledge::new();
        l.on[MOMENTUM] = false;
        l.rams[0].held = true;
        run(&mut l, 1.2);
        l.rams[0].held = false;
        run(&mut l, 3.0);
        assert!(l.rams[1].d > START - 0.6);
    }

    #[test]
    fn garbage_restores_to_places() {
        let mut l = Ledge::new();
        l.restore([f64::NAN, 1e9]);
        assert!(l.rams.iter().all(|r| r.d.is_finite() && r.d <= 2.0 * BRINK));
        assert!(l.gap() > 0.0);
    }
}
