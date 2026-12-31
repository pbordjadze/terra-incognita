//! The cairn as it stands: the hill (fixed), the loose stones on it, what each is, and what the weather does
//! to them; and the cairn in a link's few bytes.
//!
//! A link (`gift`): a version byte, the sending time (u32 minutes since 2026-01-01 UTC), the count of loose
//! stones (u8, at most `MOST`), then each stone's seed (u16), the day it was laid (u16, days since 1950) and
//! where it rests, x, y and turn (16 bits each in their ranges): ten bytes a stone, the last the sender's.
//! The rest poses are kept exactly, not re-dropped: the friend's phone shows the cairn as it stood.

use crate::physics::{self, Body, World, V2};
use crate::stones::{self, Meta, Who};
use toy_kit::gift::{Reader, Writer};

/// The most loose stones a cairn keeps (a link of 6 + 10 × 90 bytes: about 1,250 characters).
pub const MOST: usize = 90;
const VERSION: u8 = 1;
/// How fast the summit's snow and gravel take a stone's speed once it is down off the cairn (1/s).
const GROUND_DRAG: f64 = 4.0;
/// 2026-01-01 00:00 UTC, in seconds since 1970.
pub const EPOCH_2026: f64 = 1_767_225_600.0;
const Y_LO: f64 = -1.5;
const Y_HI: f64 = 3.5;
/// How far out from the cairn's middle (m) the hill's walkers' stones are left lying: inside a phone's
/// picture.
const FOOT: f64 = 1.15;

#[derive(Clone, Debug)]
pub struct Heap {
    pub world: World,
    /// what each body is, in the world's order
    pub metas: Vec<Meta>,
}

impl Heap {
    /// The hill alone: ground and core.
    pub fn bare() -> Heap {
        let mut world = World::default();
        let metas = stones::lay_hill(&mut world);
        Heap { world, metas }
    }

    /// Nothing yet: the hill still being made.
    pub fn empty() -> Heap {
        Heap {
            world: World::default(),
            metas: Vec::new(),
        }
    }

    /// The loose stones' indices.
    pub fn loose(&self) -> impl Iterator<Item = usize> + '_ {
        (0..self.metas.len()).filter(|&i| !matches!(self.metas[i].who, Who::Hill | Who::Ground))
    }

    pub fn count(&self) -> usize {
        self.loose().count()
    }

    /// A stone put down at (x, y): raised until it clears everything, then, if what is under it is within
    /// `set` (m), lowered onto it as a hand sets a stone; else let go where it is, to fall and knock and
    /// come to rest where its weight finds support. Its index.
    pub fn put(&mut self, meta: Meta, p: V2, a: f64, set: f64) -> usize {
        let mut b = stones::body(meta.seed, p, a);
        let mut tries = 0;
        while self.world.overlaps(&b) && tries < 400 {
            b.p[1] += 0.01;
            tries += 1;
        }
        let free = |y: f64, w: &World| {
            let mut c = b;
            c.p[1] = y;
            !w.overlaps(&c)
        };
        let near = b.p[1] - set;
        if set > 0.0 && !free(near, &self.world) {
            let (mut lo, mut hi) = (near, b.p[1]);
            for _ in 0..16 {
                let mid = 0.5 * (lo + hi);
                if free(mid, &self.world) {
                    hi = mid;
                } else {
                    lo = mid;
                }
            }
            b.p[1] = hi + 0.001;
        }
        // a full cairn lets its oldest loose stone go to make room
        if self.count() >= MOST {
            if let Some(old) = self.loose().min_by_key(|&i| (self.metas[i].day, i)) {
                self.remove(old);
            }
        }
        self.metas.push(meta);
        self.world.add(b)
    }

    fn remove(&mut self, i: usize) {
        self.metas.remove(i);
        self.world.bodies.remove(i);
        self.world.forget();
        for b in self.world.bodies.iter_mut() {
            b.wake();
        }
    }

    /// One step, and the stones that have rolled off the hill taken away. True if any was.
    pub fn step(&mut self) -> bool {
        self.step_on(true)
    }

    /// One step; `wedged`: the stones at rest are held by the ones round them (`World::wedged`; not while
    /// the hill's own walkers' stones are first laid, which jostle into place).
    pub fn step_on(&mut self, wedged: bool) -> bool {
        // a stone come down off the cairn onto the summit's snow and gravel: they take its speed (it
        // ploughs in and stops within a stride or two of the foot, instead of skating away down the hill)
        let held = (-physics::STEP * GROUND_DRAG).exp();
        let tumble = (-physics::STEP * 2.5).exp();
        for i in 0..self.metas.len() {
            if matches!(self.metas[i].who, Who::Hill | Who::Ground) {
                continue;
            }
            let b = &mut self.world.bodies[i];
            let low = b.p[1] - stones::ground(b.p[0]) < 2.0 * b.shape.r;
            let moving = b.v[0].hypot(b.v[1]) > 0.08;
            if !b.asleep && moving && low && b.p[0].abs() > stones::CORE_HALF - 0.05 {
                b.v = [b.v[0] * held, b.v[1].min(0.0) + b.v[1].max(0.0) * held];
                b.w *= held;
            } else if !b.asleep && b.p[0].abs() > 0.45 && b.v[0].hypot(b.v[1]) > 0.9 {
                // (tumbling down the cairn's rough flank, each knock on its blocks takes some of it)
                b.v = [b.v[0] * tumble, b.v[1] * tumble];
                b.w *= tumble;
            }
        }
        self.world.wedged = wedged;
        self.world.step();
        self.world.listen();
        let gone: Vec<usize> = self
            .loose()
            .filter(|&i| {
                let b = &self.world.bodies[i];
                b.p[0].abs() > stones::REACH + 0.3 || b.p[1] < stones::ground(b.p[0]) - 1.0
            })
            .collect();
        for &i in gone.iter().rev() {
            self.metas.remove(i);
            self.world.bodies.remove(i);
        }
        if !gone.is_empty() {
            self.world.forget();
        }
        !gone.is_empty()
    }

    /// The hill's own walkers' stones, one more laid (in turn): false once all are down. Each is set
    /// into a hollow near its place and left to settle a while.
    pub fn walker(&mut self, k: usize) -> bool {
        let Some(&(m, x, a)) = stones::walkers().get(k) else {
            return false;
        };
        // a walker sets a stone into the lowest hollow near where they stand, as the core was laid
        let shape = stones::stone(m.seed).0;
        let p = match stones::settle(&self.world, shape, x, a) {
            Some(b) => [b.p[0], b.p[1] + 0.004],
            None => [x, stones::drop_height(&self.world, x, shape.r) - 0.04],
        };
        self.put(m, p, a, 0.25);
        true
    }

    /// The hill's own walkers' stones that rolled off the cairn out to the picture's edge, taken away (a
    /// walker puts a fallen stone back up, or it lies out of sight down the slope): what is left of them
    /// is on the cairn or at its foot.
    pub fn clear_foot(&mut self) {
        let off: Vec<usize> = self
            .loose()
            .filter(|&i| {
                let b = &self.world.bodies[i];
                self.metas[i].who == Who::Walker && b.p[0].abs() + b.shape.r > FOOT
            })
            .collect();
        for &i in off.iter().rev() {
            self.remove(i);
        }
    }

    /// Which loose stones have nothing resting on them: the ones the wind can reach.
    fn exposed(&self) -> Vec<usize> {
        let loose: Vec<usize> = self.loose().collect();
        loose
            .iter()
            .copied()
            .filter(|&i| {
                let b = &self.world.bodies[i];
                !loose.iter().any(|&j| {
                    let o = &self.world.bodies[j];
                    j != i
                        && (o.p[0] - b.p[0]).abs() < 0.6 * (o.shape.r + b.shape.r)
                        && o.p[1] > b.p[1] + 0.5 * b.shape.r
                })
            })
            .collect()
    }

    /// A gust from the west at `speed` (m/s) on every exposed stone: the drag on its face, pushing above
    /// its middle. With `wake`, a sleeping stone the gust could move is woken by it; without, only stones
    /// already moving feel it.
    pub fn gust(&mut self, speed: f64, wake: bool) {
        for i in self.exposed() {
            push(&mut self.world.bodies[i], speed, wake);
        }
    }

    /// A frost: the ice growing under one stone heaves it up a centimetre or two and, as it thaws, lets it
    /// down askew (frost heave: a winter of them walks a loose stone off a cairn).
    pub fn frost(&mut self, pick: u64) {
        let loose: Vec<usize> = self.loose().collect();
        if loose.is_empty() {
            return;
        }
        let i = loose[(pick % loose.len() as u64) as usize];
        let b = &mut self.world.bodies[i];
        b.wake();
        b.p[1] += 0.012 + 0.01 * ((pick >> 8) & 0xff) as f64 / 255.0;
        b.a += if pick & 1 << 20 == 0 { 0.07 } else { -0.07 };
    }

    /// Wakes the loose stones that touch nothing (a link's stone hung in the air, or sunk in another): the
    /// solver lets them fall or eases them out.
    pub fn wake_unsupported(&mut self) {
        let loose: Vec<usize> = self.loose().collect();
        for i in loose {
            let b = self.world.bodies[i];
            let mut lifted = b;
            lifted.p[1] -= 0.006;
            // nothing under it: lowered a few millimetres, it still overlaps nothing
            if !self.world.overlaps_except(&lifted, i) || self.world.overlaps_except(&b, i) {
                self.world.bodies[i].wake();
            }
        }
    }

    /// The cairn as a link's bytes, sent at `sent` (seconds since 1970).
    pub fn encode(&self, sent: f64) -> Vec<u8> {
        let mut w = Writer::default();
        let minutes = ((sent - EPOCH_2026) / 60.0).clamp(0.0, u32::MAX as f64) as u32;
        let mut loose: Vec<usize> = self.loose().collect();
        // the oldest first, the newest (the sender's) last
        loose.sort_by_key(|&i| (self.metas[i].day, self.metas[i].who == Who::Mine, i));
        let skip = loose.len().saturating_sub(MOST);
        w.u8(VERSION).u32(minutes).u8((loose.len() - skip) as u8);
        // (no stone laid after the sending, as the link reads it back: the clock may have been put back)
        let sent_day = crate::weather::day_of(EPOCH_2026 + minutes as f64 * 60.0)
            .clamp(0.0, u16::MAX as f64) as u16;
        for &i in &loose[skip..] {
            let (b, m) = (&self.world.bodies[i], &self.metas[i]);
            w.u16(m.seed)
                .u16(m.day.min(sent_day))
                .unit(b.p[0], -stones::REACH, stones::REACH)
                .unit(b.p[1], Y_LO, Y_HI)
                .unit(
                    b.a.rem_euclid(std::f64::consts::TAU),
                    0.0,
                    std::f64::consts::TAU,
                );
        }
        w.0
    }

    /// A cairn from a link's bytes, and when it was sent (seconds since 1970), or None if they don't hold
    /// one. `now` bounds the time: a link from the future is taken as sent now.
    pub fn decode(bytes: &[u8], now: f64) -> Option<(Heap, f64)> {
        let mut r = Reader::new(bytes);
        if r.u8()? != VERSION {
            return None;
        }
        let minutes = r.u32()?;
        let mut sent = EPOCH_2026 + minutes as f64 * 60.0;
        if now.is_finite() && now > EPOCH_2026 && sent > now {
            sent = now;
        }
        let n = r.u8()? as usize;
        if n > MOST || r.left() < n * 10 {
            return None;
        }
        let sent_day = crate::weather::day_of(sent).clamp(0.0, u16::MAX as f64) as u16;
        let mut c = Heap::bare();
        for k in 0..n {
            let seed = r.u16()?;
            let day = r.u16()?.min(sent_day);
            let x = r.unit(-stones::REACH, stones::REACH)?;
            let y = r.unit(Y_LO, Y_HI)?.max(stones::ground(x) - 0.2);
            let a = r.unit(0.0, std::f64::consts::TAU)?;
            let who = if k + 1 == n { Who::Sender } else { Who::Walker };
            let mut b: Body = stones::body(seed, [x, y], a);
            // it rests as the link left it, until something moves it
            b.asleep = true;
            c.metas.push(Meta { seed, day, who });
            c.world.add(b);
        }
        c.wake_unsupported();
        Some((c, sent))
    }
}

/// The wind's push on one stone in the open: woken by it only if `wake` and it could tip it.
pub fn push(b: &mut Body, speed: f64, wake: bool) {
    let tall = b.top() - b.bottom();
    let depth = 1.6 * b.shape.r * 0.6;
    // ½ ρ C_d A U², air at 1,245 m about 1.1 kg/m³
    let f = 0.5 * 1.1 * 1.1 * tall * depth * speed * speed;
    // the weight that holds it, and the push that would tip it
    let w = b.mass() * crate::physics::G;
    let could = f * tall * 0.5 > w * 0.25 * b.shape.r || f > 0.6 * w;
    if b.asleep && wake && could {
        b.wake();
    }
    // (a push too weak to slide or tip it is taken by friction: a settling stone is not nudged along by it)
    if !b.asleep && could {
        // (the camera looks north-west: a westerly comes from ahead on the left, and pushes across the picture
        // to the right)
        b.force[0] += f * 0.7;
        b.torque -= f * 0.7 * tall * 0.25;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn built() -> Heap {
        let mut c = Heap::bare();
        for k in 0..6 {
            c.walker(k);
            for _ in 0..240 {
                c.step();
            }
        }
        for _ in 0..1200 {
            c.step();
        }
        c
    }

    #[test]
    fn a_cairn_comes_back_from_its_link_where_it_stood() {
        let c = built();
        let sent = EPOCH_2026 + 361.5 * 86_400.0;
        let bytes = c.encode(sent);
        assert_eq!(bytes.len(), 6 + 10 * c.count());
        let (d, when) = Heap::decode(&bytes, sent + 86_400.0).unwrap();
        assert!((when - sent).abs() < 60.0);
        assert_eq!(d.count(), c.count());
        let a: Vec<V2> = c.loose().map(|i| c.world.bodies[i].p).collect();
        let b: Vec<V2> = d.loose().map(|i| d.world.bodies[i].p).collect();
        for p in &a {
            assert!(
                b.iter().any(|q| (q[0] - p[0]).hypot(q[1] - p[1]) < 0.001),
                "{p:?}"
            );
        }
    }

    #[test]
    fn what_it_saves_given_back_saves_the_same() {
        let mut c = built();
        let sent = EPOCH_2026 + 361.5 * 86_400.0;
        let at = [0.1, stones::core_top(0.1) + 0.3];
        c.put(
            Meta {
                seed: 4242,
                day: crate::weather::day_of(sent) as u16,
                who: Who::Mine,
            },
            at,
            0.3,
            0.2,
        );
        let bytes = c.encode(sent);
        let (d, _) = Heap::decode(&bytes, sent).unwrap();
        assert_eq!(d.encode(sent), bytes);
    }

    #[test]
    fn junk_never_panics() {
        let mut r = stones::Rng::new(3);
        for n in 0..400 {
            let bytes: Vec<u8> = (0..(n % 300)).map(|_| r.u64() as u8).collect();
            let _ = Heap::decode(&bytes, EPOCH_2026 + 1e7);
            let mut b = bytes.clone();
            if !b.is_empty() {
                b[0] = 1;
            }
            if let Some((mut c, _)) = Heap::decode(&b, f64::NAN) {
                for _ in 0..30 {
                    c.step();
                }
            }
        }
    }
}
