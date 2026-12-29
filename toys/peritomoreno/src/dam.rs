//! The ice dam and the lake behind it: the Perito Moreno glacier's front pushed across the inner fjord onto
//! the Península de Magallanes, cutting the Brazo Rico off from the rest of Lago Argentino. The dammed arm
//! rises; water forced through the ice melts a conduit open while the ice's own weight squeezes it shut;
//! once the lake is high enough the melting wins, the conduit runs away into a tunnel, the lake drains
//! through it, and the roof over it, thinned by the water and by falling blocks, comes down. The glacier
//! goes on advancing and closes the gap again (Chinni and Warren, Journal of Glaciology, 2004; SOURCES.md).
//!
//! Time is shortened: a closure that takes months and a drain of days run here in about a minute. The
//! lengths are the real ones in metres: a front some 55 to 80 m high, a dammed arm that rises 10 to 26 m.
//! The rates are chosen so the sequence keeps its real order and shape (a slow rise, a sudden runaway, a
//! drain, a roof that falls later still).

/// The rules, as switches.
pub const RULES: [&str; 3] = [
    "Water melts ice",
    "Ice squeezes shut",
    "The glacier advances",
];

/// The front's height above the lake where it meets the peninsula (m).
pub const ICE: f64 = 62.0;
/// Where the tunnel opens: its middle, metres left of where the ice touches the shore.
pub const ARCH_X: f64 = -34.0;
/// The most the dammed arm can stand above the main lake before it spills (m).
pub const HEAD_MAX: f64 = 30.0;
/// The ice's furthest reach up the shore (m right of the contact).
pub const FRONT_MAX: f64 = 6.0;
/// The water from the mountains filling the closed arm (m/s, shortened).
const INFLOW: f64 = 2.2;
/// How fast moving water melts the walls of a conduit (per m/s of flow).
const MELT: f64 = 0.045;
/// How fast the ice closes a conduit (per metre of ice pressure not held off by the water).
const CREEP: f64 = 0.04;
/// The head at which the water holds the conduit open against the ice's weight (m).
const FLOAT: f64 = 26.0;
/// A seep: the conduit that is always there along the bed, a few tenths of a metre.
const SEEP: f64 = 0.3;
/// The glacier's advance (m/s, shortened from about two metres a day).
const ADVANCE: f64 = 5.0;
/// How fast the arm falls for a given discharge (m/s per m³/s, shortened).
const DRAIN: f64 = 3.0e-4;
/// The roof breaks when it is thinner than this (m).
const ROOF_MIN: f64 = 9.0;
/// How fast the front closes an open channel (m/s): quicker than its advance on the shore, because the
/// channel's ice walls also slump and calve into it (shortened further than the rest).
const CLOSE: f64 = 9.0;

/// Something that happened this step, for the drawing and the sound.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    /// a block came off (x m, y m above the lake, its size m)
    Block { x: f64, y: f64, size: f64 },
    /// the roof over the tunnel fell (its span m)
    Collapse { span: f64 },
    /// the ice touched the shore and the arm is cut off again
    Closed,
    /// the conduit broke through: water seen coming out the near side
    Breakthrough,
    /// a block landed in the water (x m, its size m)
    Splash { x: f64, size: f64 },
}

/// A block of ice falling or floating.
#[derive(Clone, Copy, Debug)]
pub struct Block {
    pub x: f64,
    pub y: f64,
    pub vx: f64,
    pub vy: f64,
    pub size: f64,
    pub turn: f64,
    pub spin: f64,
    /// seconds in the water (they drift off and are gone)
    pub wet: f64,
    /// seconds it still hangs where it broke (a roof's slabs go one after another)
    pub hold: f64,
    pub seed: u64,
}

/// The most blocks at once (a storm of taps can't grow it).
pub const MAX_BLOCKS: usize = 48;

pub struct Dam {
    /// the dammed arm's level above the main lake (m)
    pub head: f64,
    /// the main lake raised by the outburst (m), falling back
    pub surge: f64,
    /// the front's reach: metres past the contact with the shore (negative: a gap)
    pub front: f64,
    /// the tunnel: its height (m above the lake's surface at the bed) and half-width (m)
    pub arch: f64,
    pub half: f64,
    /// the ice left standing on the shore after a collapse (its right edge is the shore): how wide (m)
    pub pillar: f64,
    /// how far the ice has moved, for the drawing's crevasses (m)
    pub moved: f64,
    /// the discharge through the dam (m³/s) and the water's speed (m/s)
    pub flow: f64,
    pub speed: f64,
    /// seconds since the roof fell, and since the gap closed
    pub since_fall: f64,
    pub since_close: f64,
    pub on: [bool; 3],
    pub blocks: Vec<Block>,
    pub events: Vec<Event>,
    /// a finger raising the arm (m/s), set each frame by the toy
    pub fill: f64,
    /// a running count to seed what falls
    seed: u64,
    /// the roof's own clock to fall, once it is thin (s)
    strain: f64,
    broke: bool,
}

impl Default for Dam {
    fn default() -> Self {
        Self::new()
    }
}

impl Dam {
    /// Opens mid-outburst: the arm high, the tunnel open and roaring, the roof still thick.
    pub fn new() -> Dam {
        Dam {
            head: 16.0,
            surge: 0.4,
            front: 2.0,
            arch: 22.0,
            half: 13.6,
            pillar: 0.0,
            moved: 0.0,
            flow: 0.0,
            speed: 0.0,
            since_fall: 99.0,
            since_close: 99.0,
            on: [true; 3],
            blocks: Vec::with_capacity(MAX_BLOCKS),
            events: Vec::with_capacity(16),
            fill: 0.0,
            seed: 1,
            strain: 0.0,
            broke: true,
        }
    }

    /// The dam stands: the ice reaches the shore (whether or not a tunnel runs under it).
    pub fn closed(&self) -> bool {
        self.front >= 0.0
    }

    /// The roof's thickness over the tunnel (m).
    pub fn roof(&self) -> f64 {
        ICE - self.arch
    }

    /// The open gap after a collapse: from the front to the pillar's left edge (m), 0 when closed.
    pub fn gap(&self) -> f64 {
        (-self.front).max(0.0)
    }

    fn rand(&mut self) -> f64 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 7;
        self.seed ^= self.seed << 17;
        (self.seed >> 11) as f64 / (1u64 << 53) as f64
    }

    /// A block comes off at (x, y) (m), of `size`.
    pub fn drop_block(&mut self, x: f64, y: f64, size: f64) {
        let turn = self.rand() * 6.0;
        self.hang(x, y, size, 0.0, turn);
        self.events.push(Event::Block { x, y, size });
    }

    /// A block broken loose at (x, y) that hangs there `hold` seconds before it drops (its crack is heard
    /// when it goes), turned `turn`.
    fn hang(&mut self, x: f64, y: f64, size: f64, hold: f64, turn: f64) {
        if self.blocks.len() >= MAX_BLOCKS {
            self.blocks.remove(0);
        }
        let r = self.rand();
        self.seed = self.seed.wrapping_add(0x9E37);
        self.blocks.push(Block {
            x,
            y,
            vx: (r - 0.5) * 2.0,
            vy: 0.0,
            size,
            turn,
            spin: (r - 0.5) * 1.6,
            wet: -1.0,
            hold,
            seed: self.seed,
        });
    }

    /// A finger knocks the ice at (x, y) (m): over the tunnel the roof loses a slab from beneath; on the
    /// front, a block falls from the face.
    pub fn knock(&mut self, x: f64, y: f64) {
        let over = (x - ARCH_X).abs() < self.half + 4.0 && self.closed() && self.arch > 2.0;
        if over {
            let size = 5.0 + 3.0 * self.rand();
            self.arch = (self.arch + size * 0.35).min(ICE - 1.0);
            self.half = self.half.max(self.arch * 0.62);
            let bx = ARCH_X + (self.rand() - 0.5) * self.half;
            self.drop_block(bx, self.arch, size);
        } else {
            let size = 6.0 + 7.0 * self.rand();
            self.drop_block(x, y.clamp(4.0, ICE), size);
        }
    }

    pub fn run(&mut self, dt: f64) {
        let dt = dt.clamp(0.0, 0.1);
        if dt <= 0.0 {
            return;
        }
        let [melts, creeps, advances] = self.on;
        let g = 9.81;
        let head = self.head.max(0.0);
        // the water forced through: through the tunnel, or through the open gap
        let speed = (2.0 * g * head).sqrt();
        let area = if self.closed() {
            // a half ellipse of the tunnel's height and half-width, plus the seep along the bed
            std::f64::consts::FRAC_PI_2 * self.half * self.arch.max(0.0) + SEEP * 4.0
        } else {
            // a channel the gap's width, as deep as the bed lies below the lake
            self.gap() * 22.0
        };
        self.flow = 0.6 * area * speed;
        self.speed = speed;

        // the arm: filled from the mountains, and by a finger; emptied through the dam
        let inflow = INFLOW + self.fill;
        self.head = (self.head + (inflow - DRAIN * self.flow) * dt).clamp(0.0, HEAD_MAX);
        if !self.closed() {
            // a gap empties it quickly whatever the finger does
            self.head *= (-1.4 * dt).exp();
        }
        // the outburst lifts the main lake, which then spreads its water down the Río Santa Cruz
        self.surge = (self.surge + (self.flow * 1.6e-5 - self.surge * 0.12) * dt).clamp(0.0, 4.5);

        if self.closed() {
            self.tunnel(dt, speed, melts, creeps);
        } else {
            self.since_fall += dt;
        }
        // the front: it advances all the time, faster than it calves where it rests on the shore
        if advances {
            self.moved += ADVANCE * dt;
            let was = self.closed();
            if self.front < FRONT_MAX {
                // (an open channel waits a few seconds, while the roof's wreck goes down it)
                let v = if was {
                    ADVANCE
                } else if self.since_fall < 3.0 {
                    0.0
                } else {
                    CLOSE
                };
                self.front = (self.front + v * dt).min(FRONT_MAX);
            }
            if !was && self.closed() {
                self.close();
            }
            // the front calves now and then on its own, more while the arm presses on a shut dam
            let rate = if self.closed() && self.arch < 3.0 {
                0.9
            } else {
                0.35
            };
            if self.rand() < rate * dt {
                let x = -16.0 - 70.0 * self.rand();
                let y = ICE * (0.4 + 0.5 * self.rand());
                let size = 5.0 + 9.0 * self.rand();
                self.drop_block(x, y, size);
            }
            // an open channel's walls, undercut by the water running between them, slump into it
            if !self.closed() && self.rand() < 1.3 * dt {
                let side = self.rand() < 0.55;
                let x = if side {
                    self.front + 1.0 + 2.0 * self.rand()
                } else {
                    -self.pillar - 1.0 - 2.0 * self.rand()
                };
                let size = 3.0 + 5.0 * self.rand();
                let y = ICE * (0.35 + 0.5 * self.rand());
                self.drop_block(x, y, size);
            }
        }
        if self.closed() {
            self.since_close += dt;
        }
        self.fall(dt);
    }

    /// The gap is shut: the pillar and the front are one again, no tunnel, the seep along the bed only.
    fn close(&mut self) {
        self.front = self.front.max(0.0);
        self.pillar = 0.0;
        // without the ice's squeeze the old conduits along the shore stay open under the new dam
        self.arch = if self.on[1] { 0.0 } else { 1.5 };
        self.half = self.arch * 0.62;
        self.since_close = 0.0;
        self.strain = 0.0;
        self.broke = false;
        self.events.push(Event::Closed);
        // the front grinding onto the shore: ice crushed off where they meet
        for _ in 0..3 {
            let x = -2.0 - 10.0 * self.rand();
            let y = ICE * (0.3 + 0.5 * self.rand());
            let size = 4.0 + 5.0 * self.rand();
            self.drop_block(x, y, size);
        }
    }

    /// The conduit under the dam: opened by the melting of flowing water, closed by the ice's weight.
    fn tunnel(&mut self, dt: f64, speed: f64, melts: bool, creeps: bool) {
        // (bounded: a tunnel grows over hours, not in a moment)
        let melt = if melts {
            (MELT * speed * (self.arch + SEEP)).min(3.6)
        } else {
            0.0
        };
        // the ice presses in where the water's pressure doesn't hold it off; with the melting gone it
        // closes even a big tunnel (it is ice, it flows)
        let press = if melts {
            (FLOAT - self.head).max(0.0)
        } else {
            (FLOAT - self.head).max(8.0)
        };
        // the ice closes a conduit at the bed; a tunnel open to the air (broken through, taller than the
        // water) no longer feels the squeeze that matters within the hours it lasts
        let open_air = if self.broke && melts { 0.04 } else { 1.0 };
        let creep = if creeps {
            CREEP * self.arch * press * open_air
        } else {
            0.0
        };
        // once open, the water at the waterline and the blocks falling from the walls go on cutting it
        // larger, even as the flow falls off
        let cut = if self.broke && melts { 0.8 } else { 0.0 };
        self.arch = (self.arch + (melt + cut - creep) * dt).clamp(0.0, ICE - 1.0);
        // the tunnel widens with height, more at the waterline where the water cuts the walls
        let wide = self.arch * 0.62;
        if wide > self.half || !melts {
            self.half = self.half + (wide - self.half) * (1.0 - (-2.0 * dt).exp());
        }
        if !self.broke && self.arch > 3.0 {
            self.broke = true;
            self.events.push(Event::Breakthrough);
        }
        if self.arch < 0.5 {
            self.broke = false;
        }
        // blocks fall from the roof while the water runs under it
        if self.arch > 6.0 && self.rand() < (0.05 + self.flow * 2.0e-5).min(1.2) * dt {
            let size = 3.0 + 4.0 * self.rand();
            let x = ARCH_X + (self.rand() - 0.5) * self.half * 1.4;
            self.drop_block(x, self.arch, size);
            self.arch = (self.arch + 0.25 * size).min(ICE - 1.0);
        }
        // a thin roof is on borrowed time: the thinner, the sooner
        let roof = self.roof();
        if roof < 24.0 {
            self.strain += dt * ((24.0 - roof) / 6.0).powi(2);
        }
        if roof < ROOF_MIN || self.strain > 3.0 {
            self.collapse();
        }
    }

    /// The roof comes down: it cracks into slabs where it stands, two courses of them, and they go from
    /// the middle out over a second or two, a gap where it was, a wall left on the shore.
    fn collapse(&mut self) {
        let span = (self.half * 2.0).max(16.0);
        let left = ARCH_X - span * 0.5;
        let roof = (ICE - self.arch).max(6.0);
        let cols = ((span / 9.0).round() as usize).clamp(4, 9);
        let w = span / cols as f64;
        for row in 0..2 {
            for c in 0..cols {
                let x = left + w * (c as f64 + 0.5) + (self.rand() - 0.5) * w * 0.25;
                let y = self.arch + roof * (0.27 + 0.48 * row as f64);
                let size = w * (0.75 + 0.12 * self.rand());
                let out = ((x - ARCH_X).abs() / (span * 0.5)).min(1.0);
                let hold = 0.1 + 0.5 * out + 0.2 * row as f64 + 0.15 * self.rand();
                let turn = (self.rand() - 0.5) * 0.4;
                self.hang(x, y, size, hold, turn);
            }
        }
        // and the broken edges of the walls after them
        for _ in 0..4 {
            let side = if self.rand() < 0.5 { -0.5 } else { 0.5 };
            let x = ARCH_X + span * side + (self.rand() - 0.5) * 4.0;
            let y = self.arch * (0.4 + 0.6 * self.rand());
            let hold = 0.6 + 0.8 * self.rand();
            let turn = self.rand() * 6.0;
            let size = 2.5 + 3.0 * self.rand();
            self.hang(x, y, size, hold, turn);
        }
        self.pillar = (-(ARCH_X + span * 0.5)).max(4.0) + self.front.max(0.0);
        self.front = left;
        self.arch = 0.0;
        self.half = 0.0;
        self.since_fall = 0.0;
        self.events.push(Event::Collapse { span });
    }

    /// The blocks: falling, splashing, floating off on the current.
    fn fall(&mut self, dt: f64) {
        let current = (self.flow * 4.0e-4).min(12.0);
        let mut landed = std::mem::take(&mut self.events);
        for b in &mut self.blocks {
            if b.hold > 0.0 {
                b.hold -= dt;
                if b.hold <= 0.0 {
                    landed.push(Event::Block {
                        x: b.x,
                        y: b.y,
                        size: b.size,
                    });
                }
            } else if b.wet < 0.0 {
                b.vy -= 9.81 * 2.2 * dt;
                b.y += b.vy * dt;
                b.x += b.vx * dt;
                b.turn += b.spin * dt;
                if b.y <= b.size * 0.15 {
                    b.y = b.size * 0.15;
                    b.wet = 0.0;
                    b.vy = 0.0;
                    landed.push(Event::Splash {
                        x: b.x,
                        size: b.size,
                    });
                }
            } else {
                b.wet += dt;
                // they bob and drift out toward the viewer, carried by the outflow near the tunnel
                let near = (-(b.x - ARCH_X).abs() / 40.0).exp();
                b.vx = b.vx * (1.0 - dt) + 0.4 * dt;
                b.x += b.vx * dt;
                b.y = b.size * 0.15 + 0.5 * (b.wet * 2.0 + b.seed as f64).sin();
                b.vy = -(1.5 + current * near);
                b.turn += b.spin * 0.2 * dt;
            }
        }
        self.events = landed;
        self.blocks.retain(|b| b.wet < 9.0);
    }

    /// Back to a state from saved numbers, each held in its range.
    pub fn set(&mut self, head: f64, front: f64, arch: f64, pillar: f64) {
        self.head = head.clamp(0.0, HEAD_MAX);
        self.front = front.clamp(-120.0, FRONT_MAX);
        self.arch = arch.clamp(0.0, ICE - 1.0);
        self.half = self.arch * 0.62;
        self.pillar = pillar.clamp(0.0, 80.0);
        if !self.closed() {
            self.arch = 0.0;
            self.half = 0.0;
        } else {
            self.pillar = 0.0;
        }
        self.broke = self.arch > 3.0;
        self.strain = 0.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(d: &mut Dam, secs: f64) -> Vec<Event> {
        let mut all = Vec::new();
        for _ in 0..(secs * 60.0) as usize {
            d.run(1.0 / 60.0);
            all.append(&mut d.events);
        }
        all
    }

    #[test]
    fn it_opens_draining_and_the_roof_falls_then_the_ice_closes_and_the_arm_rises_and_breaks_again()
    {
        let mut d = Dam::new();
        let ev = run(&mut d, 40.0);
        let fell = ev.iter().position(|e| matches!(e, Event::Collapse { .. }));
        let closed = ev.iter().position(|e| matches!(e, Event::Closed));
        assert!(fell.is_some(), "the roof falls");
        assert!(closed > fell, "then the front closes the gap");
        let peak = (0..60 * 60)
            .map(|_| {
                d.run(1.0 / 60.0);
                d.head
            })
            .fold(0.0, f64::max);
        assert!(
            peak > 12.0 && peak < 27.0,
            "the arm rises 10 to 26 m: {peak}"
        );
    }

    #[test]
    fn without_the_ice_squeezing_the_lake_never_rises_far() {
        let mut d = Dam::new();
        d.on[1] = false;
        // past the opening's outburst and the gap's closing: the dam that forms without the squeeze
        let ev = run(&mut d, 30.0);
        assert!(ev.contains(&Event::Closed));
        let mut most: f64 = 0.0;
        for _ in 0..60 * 80 {
            d.run(1.0 / 60.0);
            if d.closed() {
                most = most.max(d.head);
            }
        }
        // with it, the arm stands 20 m and more before it breaks (the first test)
        assert!(most < 15.0, "{most}");
    }

    #[test]
    fn without_melting_the_tunnel_closes() {
        let mut d = Dam::new();
        d.on[0] = false;
        run(&mut d, 8.0);
        assert!(d.arch < 6.0, "{}", d.arch);
    }
}
