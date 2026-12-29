//! The kit's invariants (steam press 3, Nov 30 2026): property and fuzz tests of what every toy stands on. Each
//! test throws thousands of seeded cases at one part of the kit (ordinary values, edges, and values no platform
//! should send but one might: NaN, infinities, zero, huge) and holds it to what must always be true: no
//! panic, no NaN out of good numbers in, bounds held, round trips exact. A failure prints its seed and case.
//!
//! `cargo test -p toy-kit --lib invariants` runs them (a few seconds); `INVARIANT_CASES=1000000` runs each
//! with that many cases instead of its default, for a deeper sweep; `INVARIANT_SEED=n` runs the case a failure
//! named, alone.
//!
//! - `math`: the globe's geometry (places, the camera, the disc), the date, a demo's strokes, a shake.
//! - `sound`: the voices' pieces and the bells at any rate, input and setting; a WAV file's reader on junk.
//! - `host`: a toy on the host, played by everything a frame can send (fingers, the chrome's `In` as JSON,
//!   the clock, sizes, Reduce Motion): the fingers the toy is handed are always whole, the chrome is always
//!   JSON a frame can read.

mod frames;
mod host;
mod kotlin;
mod math;
mod sound;

/// splitmix64, seeded: the same cases on every machine.
pub(crate) struct Rng(u64);

impl Rng {
    pub(crate) fn new(seed: u64) -> Rng {
        Rng(seed ^ 0x51EE_D0F0_1A7E_5EED)
    }
    pub(crate) fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    /// In [0, 1).
    pub(crate) fn f(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }
    pub(crate) fn range(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.f()
    }
    pub(crate) fn below(&mut self, n: usize) -> usize {
        (self.next() % n.max(1) as u64) as usize
    }
    pub(crate) fn chance(&mut self, p: f64) -> bool {
        self.f() < p
    }
    /// A number from `lo..hi` most of the time, and now and then one of the edges a platform or a simulation
    /// could hand over: the bounds themselves, zero, negative zero, tiny, huge, infinities, NaN.
    pub(crate) fn wild(&mut self, lo: f64, hi: f64) -> f64 {
        if self.chance(0.85) {
            return self.range(lo, hi);
        }
        const EDGES: [f64; 12] = [
            0.0,
            -0.0,
            1e-300,
            -1e-300,
            1e300,
            -1e300,
            f64::INFINITY,
            f64::NEG_INFINITY,
            f64::NAN,
            f64::MIN_POSITIVE,
            f64::EPSILON,
            -1.0,
        ];
        match self.below(EDGES.len() + 2) {
            i if i < EDGES.len() => EDGES[i],
            i if i == EDGES.len() => lo,
            _ => hi,
        }
    }
    /// A number from `lo..hi`, ordinary or at its bounds: no NaN or infinity (what a toy may rightly send).
    pub(crate) fn tame(&mut self, lo: f64, hi: f64) -> f64 {
        match self.below(20) {
            0 => lo,
            1 => hi,
            _ => self.range(lo, hi),
        }
    }
}

/// How many cases a test runs: its own default, or `INVARIANT_CASES`.
pub(crate) fn cases(default: usize) -> usize {
    std::env::var("INVARIANT_CASES")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(default)
}

/// Runs `case` for each seed, naming the seed of a case that panics.
pub(crate) fn each(name: &str, default: usize, mut case: impl FnMut(&mut Rng)) {
    // (`INVARIANT_SEED=n`: that case alone, to follow a failure)
    let one = std::env::var("INVARIANT_SEED")
        .ok()
        .and_then(|v| v.parse::<u64>().ok());
    let seeds = match one {
        Some(s) => s..s + 1,
        None => 0..cases(default) as u64,
    };
    for seed in seeds {
        let mut r = Rng::new(seed);
        let caught = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| case(&mut r)));
        if let Err(e) = caught {
            let msg = e
                .downcast_ref::<String>()
                .cloned()
                .or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string()))
                .unwrap_or_default();
            panic!("{name}: seed {seed}: {msg}");
        }
    }
}

/// Whether `a` and `b` are within `tol` of each other, element by element.
pub(crate) fn near<const N: usize>(a: [f64; N], b: [f64; N], tol: f64) -> bool {
    a.iter().zip(&b).all(|(x, y)| (x - y).abs() <= tol)
}
