//! A go: one autumn at one dam. It is won when the pond stands over the lodge's door (the beavers can come
//! and go under the ice all winter, to the food they have sunk by it), and lost when the ice closes over a
//! pond still too shallow, or when a spate tears the dam open. Then, a little while after, the next go is
//! laid out: from a seed, never the one before, harder after a win (a wider valley, more hidden gaps, a
//! spate and a third beaver).

use crate::beaver::{Colony, LODGE_Z};
use crate::rng::Rng;
use crate::sim::{Stream, COL_W, FREEZE, HEAR, ROWS, ROW_H};

/// How long an ending plays before the next go is laid (s), and the lamp's fade between them.
pub const ENDING: f64 = 8.0;
pub const FADE: f64 = 0.9;
/// How far over the door's top the water must stand (m), and for how long (s).
const OVER: f64 = 0.05;
const HOLD: f64 = 2.0;
/// The pond's floor by the lodge (m), and how much taller heights there are drawn (`Go::lifted`).
pub const POND_BED: f64 = 0.3;
const LIFT: f64 = 2.6;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum End {
    /// the door under water when the ice closed
    Won,
    /// the ice closed over a shallow pond: the lodge stands dry
    Froze,
    /// a spate tore the dam open and the pond ran out
    Broke,
    /// with the freeze switched off, the season simply turned
    Passed,
}

pub struct Go {
    pub n: u64,
    pub hard: usize,
    pub wins: u32,
    pub seed: u64,
    pub t: f64,
    pub freeze_at: f64,
    pub stream: Stream,
    pub colony: Colony,
    /// the top of the lodge's door (m above the bed)
    pub door: f64,
    /// how far the ice has come in from each bank (0 open, 1 closed)
    pub ice: f64,
    pub end: Option<(End, f64)>,
    /// the column the water broke through, and when it last tore a cell away
    breach: Option<(usize, f64)>,
    covered: f64,
}

impl Go {
    pub fn new(n: u64, hard: usize, wins: u32, seed: u64) -> Go {
        let mut rng = Rng::new(seed ^ n.wrapping_mul(0x9E37_79B9));
        let k = hard.min(4);
        let cols = 9 + 2 * k.min(3);
        let mut stream = Stream::new(cols);
        let quiet = [1, 1, 2, 2, 2][k];
        stream.lay(&mut rng, k, quiet);
        stream.base = 0.0105 + 0.0012 * k as f64;
        stream.level = 0.46 + 0.06 * rng.unit() - 0.02 * k as f64;
        stream.tail = 0.09;
        if k >= 2 && rng.unit() < 0.75 {
            stream.spate = Some((46.0 + 16.0 * rng.unit(), 3.8 + 0.6 * (k - 2) as f64));
        }
        let beavers = if k >= 3 { 3 } else { 2 };
        Go {
            n,
            hard,
            wins,
            seed,
            t: 0.0,
            freeze_at: (94.0 - 4.0 * k as f64).max(80.0),
            stream,
            colony: Colony::new(beavers),
            door: 5.0 * ROW_H,
            ice: 0.0,
            end: None,
            breach: None,
            covered: 0.0,
        }
    }

    /// The pond's half width at its surface, at the dam (m): the valley's sides rise as the bed's
    /// cross-section does in `Stream::lay`.
    pub fn half(&self) -> f64 {
        let w = self.stream.cols as f64 * COL_W * 0.5;
        let top = (ROWS as f64 + 1.0) * ROW_H;
        w * (self.stream.level / top).clamp(0.0, 1.0).powf(1.0 / 2.2)
    }

    /// The pond's half width `z` m upstream of the dam: it spreads over the valley's floor behind it.
    pub fn half_at(&self, z: f64) -> f64 {
        let l = (self.stream.level / 0.8).clamp(0.0, 1.4);
        self.half() + z.max(0.0) * 1.1 * l
    }

    /// How far upstream the pond reaches (m): its bed rises gently away from the dam.
    pub fn far(&self) -> f64 {
        LODGE_Z + 1.2 + self.stream.level * 4.0
    }

    /// How far a height `y` (m) at depth `z` is drawn raised: the pond's far reach, the lodge and its door
    /// stand up in the picture as the dam's face does (`view::VEX`), more so the further back, so that the
    /// water climbing the door can be seen across a room.
    pub fn lifted(y: f64, z: f64) -> f64 {
        let w = (z / LODGE_Z).clamp(0.0, 1.0);
        let w = w * w * (3.0 - 2.0 * w);
        y + (y - POND_BED).max(0.0) * (LIFT - 1.0) * w
    }

    /// The pond's surface as drawn at depth `z` (m).
    pub fn surf(&self, z: f64) -> f64 {
        Go::lifted(self.stream.level, z)
    }

    /// Whether the door is under water.
    pub fn door_under(&self) -> bool {
        self.stream.level >= self.door + OVER
    }

    /// One step of `dt` seconds.
    pub fn step(&mut self, dt: f64) {
        self.t += dt;
        let t = self.t;
        self.colony.hear = self.stream.on[HEAR];
        let still = self.end.is_some();
        let half = (self.half(), self.half_at(1.0) - self.half());
        self.stream.step(t, dt);
        self.colony.step(&mut self.stream, dt, half, still);
        match self.end {
            None => self.play(dt),
            Some((end, at)) => self.ending(end, t - at, dt),
        }
    }

    fn play(&mut self, dt: f64) {
        let t = self.t;
        if self.stream.on[FREEZE] {
            let want = (t / self.freeze_at).clamp(0.0, 1.0).powf(1.1);
            self.ice = self.ice.max(want);
        } else {
            self.ice = (self.ice - dt * 0.3).max(0.0);
        }
        // (the spate's water passing over doesn't count: the pond must stand over the door on the stream's
        // own flow)
        if self.door_under() && self.stream.inflow < self.stream.base * 1.3 {
            self.covered += dt;
        } else {
            self.covered = 0.0;
        }
        if self.covered >= HOLD {
            self.end = Some((End::Won, t));
        } else if let Some(c) = self.stream.breached() {
            self.breach = Some((c, t));
            self.end = Some((End::Broke, t));
        } else if self.ice >= 1.0 {
            self.end = Some((End::Froze, t));
        } else if !self.stream.on[FREEZE] && t >= self.freeze_at {
            self.end = Some((End::Passed, t));
        }
    }

    fn ending(&mut self, end: End, since: f64, dt: f64) {
        match end {
            End::Won => {
                // the ice comes in over them now they are safe under it
                if self.stream.on[FREEZE] {
                    self.ice = (self.ice + dt / 2.5).min(1.0);
                }
                // under the ice the pond stands still, over the door with the lodge's top out of it
                self.stream.level = self.stream.level.min(self.door + OVER + 0.08);
                self.colony.home(dt, false);
            }
            End::Froze | End::Passed => self.colony.home(dt, true),
            End::Broke => {
                if let Some((c, last)) = self.breach {
                    if self.t - last > 0.22 && self.stream.wash(c) {
                        self.breach = Some((c, self.t));
                    }
                }
                self.colony.home(dt, true);
            }
        }
        let _ = since;
    }

    /// How long the ending has played, if it has.
    pub fn since_end(&self) -> Option<f64> {
        self.end.map(|(_, at)| self.t - at)
    }

    /// The next go, once this one's ending has played: harder after a win.
    pub fn next(&self) -> Go {
        let won = matches!(self.end, Some((End::Won, _)));
        let hard = if won { self.hard + 1 } else { self.hard };
        let wins = self.wins + u32::from(won);
        let mut g = Go::new(self.n + 1, hard, wins, self.seed);
        g.stream.on = self.stream.on;
        g
    }

    /// The go as words: its number, how hard, the wins, the seed, its time, the pond, the ice, the dam.
    pub fn save(&self) -> String {
        format!(
            "{} {} {} {} {:.3} {:.4} {:.4} {}",
            self.n,
            self.hard,
            self.wins,
            self.seed,
            self.t,
            self.stream.level,
            self.ice,
            self.stream.code()
        )
    }

    /// The go saved by `save`, or None if the words aren't one.
    pub fn restore(saved: &str, on: [bool; 3]) -> Option<Go> {
        let w: Vec<&str> = saved.split_whitespace().collect();
        if w.len() != 8 {
            return None;
        }
        let n: u64 = w[0].parse().ok()?;
        let hard: usize = w[1].parse().ok()?;
        let wins: u32 = w[2].parse().ok()?;
        let seed: u64 = w[3].parse().ok()?;
        let t: f64 = w[4].parse().ok().filter(|x: &f64| x.is_finite())?;
        let level: f64 = w[5].parse().ok().filter(|x: &f64| x.is_finite())?;
        let ice: f64 = w[6].parse().ok().filter(|x: &f64| x.is_finite())?;
        let mut g = Go::new(n.min(1 << 40), hard.min(40), wins.min(100_000), seed);
        if !g.stream.decode(w[7]) {
            return None;
        }
        g.stream.on = on;
        g.t = t.clamp(0.0, g.freeze_at - 1.0);
        g.stream.level = level.clamp(0.0, ROWS as f64 * ROW_H);
        g.ice = ice.clamp(0.0, 0.98);
        Some(g)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Plays a go with no finger until it ends; returns how and when.
    fn alone(n: u64, hard: usize, seed: u64) -> (End, f64, f64) {
        let mut g = Go::new(n, hard, 0, seed);
        for _ in 0..(200 * 60) {
            g.step(1.0 / 60.0);
            if let Some((e, at)) = g.end {
                return (e, at, g.stream.level);
            }
        }
        panic!("a go with no finger never ended");
    }

    #[test]
    fn every_go_ends_by_itself() {
        for seed in 1..12 {
            for hard in 0..6 {
                let (_, at, _) = alone(seed, hard, seed * 77);
                assert!(at < 130.0, "seed {seed} hard {hard}: {at}");
            }
        }
    }

    /// A player who points the beavers at the leak taking the most water, every `every` seconds.
    fn helped(n: u64, hard: usize, seed: u64, every: f64) -> (End, f64, f64) {
        let mut g = Go::new(n, hard, 0, seed);
        let mut next = 2.0;
        for _ in 0..(200 * 60) {
            g.step(1.0 / 60.0);
            if g.t > next {
                next += every;
                let mut best = None;
                let mut most = 0.0;
                for c in 0..g.stream.cols {
                    for r in 0..ROWS {
                        let q = g.stream.leaks[c][r].q;
                        if q > most {
                            most = q;
                            best = Some((c, r));
                        }
                    }
                }
                if let Some((c, r)) = best {
                    g.colony.ask(c, r);
                }
            }
            if let Some((e, at)) = g.end {
                return (e, at, g.stream.level);
            }
        }
        panic!("never ended");
    }

    #[test]
    #[ignore]
    fn opening_go_with_quiet_taps() {
        let mut g = Go::new(0, 0, 0, 0x5EED_B1EB);
        for _ in 0..120 {
            g.step(1.0 / 60.0);
        }
        let mut next = 1.0;
        let t0 = g.t;
        for i in 0..(120 * 60) {
            g.step(1.0 / 60.0);
            if g.t - t0 > next && g.t - t0 < 37.0 {
                next += 3.2;
                let mut best = (0, 0);
                let mut most = -1.0;
                for c in 0..g.stream.cols {
                    for r in 0..ROWS {
                        let l = g.stream.leaks[c][r];
                        let q = l.q * if l.fall < 0.03 { 10.0 } else { 1.0 };
                        if l.q > 1e-5 && q > most {
                            most = q;
                            best = (c, r);
                        }
                    }
                }
                g.colony.ask(best.0, best.1);
            }
            if i % 300 == 0 {
                println!(
                    "t {:.0} L {:.2} door {:.2} out {:.4} ice {:.2} low {:.2} end {:?}",
                    g.t,
                    g.stream.level,
                    g.door,
                    g.stream.out,
                    g.ice,
                    g.stream.low(),
                    g.end
                );
            }
            if g.end.is_some() {
                println!("end {:?} at {:.1} L {:.2}", g.end, g.t, g.stream.level);
                break;
            }
        }
    }

    /// Prints saves for the plans: a go about to freeze shallow, one about to win, one before its spate.
    #[test]
    #[ignore]
    fn saves_for_plans() {
        let mut g = Go::new(0, 0, 0, 0x5EED_B1EB);
        for _ in 0..(84 * 60) {
            g.step(1.0 / 60.0);
        }
        println!("froze: {}", g.save());
        let (e, _, _) = helped(0, 0, 0x5EED_B1EB, 3.0);
        let mut g = Go::new(0, 0, 0, 0x5EED_B1EB);
        let mut next = 2.0;
        while g.stream.level < g.door - 0.03 && g.t < 100.0 {
            g.step(1.0 / 60.0);
            if g.t > next {
                next += 3.0;
                if let Some(c) = (0..g.stream.cols)
                    .flat_map(|c| (0..ROWS).map(move |r| (c, r)))
                    .max_by(|a, b| {
                        g.stream.leaks[a.0][a.1]
                            .q
                            .total_cmp(&g.stream.leaks[b.0][b.1].q)
                    })
                {
                    g.colony.ask(c.0, c.1);
                }
            }
        }
        println!("won ({e:?}): {}", g.save());
        // A helped go at hard 4 whose spate breaks the dam, saved some seconds before the breach, which a
        // go left alone from there still comes to.
        for seed in 1..40u64 {
            let (e, at, _) = helped(2, 4, seed * 77, 3.0);
            if e != End::Broke {
                continue;
            }
            let mut g = Go::new(2, 4, 3, seed * 77);
            let mut next = 2.0;
            while g.t < at - 16.0 {
                g.step(1.0 / 60.0);
                if g.t > next {
                    next += 3.0;
                    if let Some(c) = (0..g.stream.cols)
                        .flat_map(|c| (0..ROWS).map(move |r| (c, r)))
                        .max_by(|a, b| {
                            g.stream.leaks[a.0][a.1]
                                .q
                                .total_cmp(&g.stream.leaks[b.0][b.1].q)
                        })
                    {
                        g.colony.ask(c.0, c.1);
                    }
                }
            }
            let mut h = Go::restore(&g.save(), [true; 3]).expect("restores");
            while h.end.is_none() && h.t < 140.0 {
                h.step(1.0 / 60.0);
            }
            if let Some((End::Broke, when)) = h.end {
                println!(
                    "spate: {} (breaks at {:.1}, {:.1} s in)",
                    g.save(),
                    when,
                    when - g.t
                );
                break;
            }
        }
    }

    #[test]
    #[ignore]
    fn tune() {
        for hard in 0..6 {
            let mut line = format!("hard {hard}:");
            for seed in 1..9 {
                let a = alone(seed, hard, seed * 77);
                let h = helped(seed, hard, seed * 77, 3.0);
                let f = |e: End| match e {
                    End::Won => 'W',
                    End::Froze => 'f',
                    End::Broke => 'B',
                    End::Passed => 'p',
                };
                line += &format!(" {}{:.0}/{}{:.0}", f(a.0), a.1, f(h.0), h.1);
            }
            println!("{line}");
        }
    }

    /// How the plans' saved goes end when left alone.
    #[test]
    #[ignore]
    fn plan_saves_end() {
        for (name, s) in [("froze", "0 0 0 1592635883 84.000 0.3310 0.8447 bbbbbbboobbbbmmooobmmmmmmoommsmmooooossmmmmoommsmossoobsmmmmooobbbbmmmoobbbbbbboo"), ("won", "0 0 0 1592635883 53.300 0.7701 0.4270 bbbbbbboobbbbmmooobmmmmmmoommmmmsooommmmmmmoommmmosssobmmmmmooobbbbmmmoobbbbbbboo"), ("spate", "2 4 3 308 44.983 0.6461 0.4216 bbbbbbbbobbbbbbooobbbbmmooobbmsomooobmmmmomoommmmmmooommmsmoooomsmmssooommmmmsmoommsmommoobmmsmmsoobbmmssooobbbbmmsoobbbbbbsoobbbbbbbbo")] {
            let mut g = Go::restore(s, [true; 3]).expect("restores");
            for _ in 0..(120 * 60) {
                g.step(1.0 / 60.0);
                if let Some((e, at)) = g.end {
                    println!("{name}: {e:?} at {at:.1}");
                    break;
                }
            }
        }
    }

    #[test]
    fn save_and_restore_keep_the_go() {
        let mut g = Go::new(3, 2, 1, 99);
        for _ in 0..600 {
            g.step(1.0 / 60.0);
        }
        let s = g.save();
        let h = Go::restore(&s, [true; 3]).expect("restores");
        assert_eq!(h.stream.code(), g.stream.code());
        assert!((h.stream.level - g.stream.level).abs() < 1e-3);
        assert!(Go::restore("nonsense", [true; 3]).is_none());
        assert!(Go::restore("1 2 3 4 NaN 0.5 0.1 ooo", [true; 3]).is_none());
    }
}
