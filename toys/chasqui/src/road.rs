//! The road: a round's stages, hut to hut, between Cusco and Quito on the Qhapaq Ñan's northern road
//! (Chinchaysuyu). Each stage is one page: it starts at a relay hut set on high ground, runs down into a
//! valley or a gorge and climbs to the next hut, in sight of the first (Garcilaso: "ponían las chozas en
//! alto... de manera que se viesen las unas a las otras"). Every phone lays the same road from the round's
//! seed, so friends run the same ground.
//!
//! Lengths are in figure heights (a runner stands 1 tall). A stage is shortened for the screen: a real one
//! was a quarter league to half a league (about 1.4 to 2.8 km); here it is `LEN`.

/// Stages a round: Cusco to Quito, or back.
pub const STAGES: usize = 6;
/// A stage, hut to hut.
pub const LEN: f32 = 18.0;
/// Height samples along a stage.
const N: usize = 14;

/// What a page shows below and around the road.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Terraces stepped down the slope (andenes).
    Terraces,
    /// A gorge crossed by a rope bridge.
    Bridge,
    /// A wide valley of fields and a river.
    Valley,
    /// The high plateau of Huánuco Pampa: its storehouses, snow coming down.
    Puna,
    /// The hot springs by Cajamarca, steaming below the road.
    Springs,
    /// The far north: a river under the road, a great snow mountain over the range.
    Volcano,
}

/// The pages from Cusco north, each named as its heading is drawn (capitals, V for U), and its ground.
pub const PAGES: [(&str, Kind); STAGES] = [
    ("CVSCO", Kind::Terraces),
    ("APVRIMAC", Kind::Bridge),
    ("XAVXA", Kind::Valley),
    ("HVANVCO", Kind::Puna),
    ("CAXAMARCA", Kind::Springs),
    ("TOMEBAMBA", Kind::Volcano),
];
/// Where the road ends, each way.
pub const NORTH_END: &str = "QVITO";
pub const SOUTH_END: &str = "CVSCO";

/// A small, fast generator (xorshift), the same on every phone.
#[derive(Clone, Copy, Debug)]
pub struct Rng(pub u64);

impl Rng {
    pub fn bits(&mut self) -> u64 {
        let mut x = self.0 | 1;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
    /// Uniform in 0..1.
    pub fn f(&mut self) -> f32 {
        (self.bits() >> 40) as f32 / (1u64 << 24) as f32
    }
    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.f()
    }
}

/// One stage's ground.
#[derive(Clone, Debug)]
pub struct Stage {
    /// Which page (an index into `PAGES`).
    pub page: usize,
    pub kind: Kind,
    /// Heights at `N` even steps from hut to hut (up is positive).
    h: [f32; N],
    /// The rope bridge's span, if the page has one.
    pub bridge: Option<(f32, f32)>,
    /// The stage's own seed, for what is drawn along it.
    pub seed: u64,
}

impl Stage {
    /// The `i`th stage of a round (`north`: from Cusco), from the round's seed.
    pub fn new(round_seed: u64, i: usize, north: bool) -> Stage {
        let i = i.min(STAGES - 1);
        let page = if north { i } else { STAGES - 1 - i };
        let (_, kind) = PAGES[page];
        let seed = round_seed ^ (0x9e37_79b9_7f4a_7c15u64.wrapping_mul(page as u64 + 1));
        let mut r = Rng(seed);
        // down from the hut on its rise, into the low ground, and up to the next
        // each page's own ground: the gorge deep, the plateau and the broad valley nearly level
        let low = match kind {
            Kind::Bridge => r.range(2.6, 3.2),
            Kind::Puna => r.range(0.3, 0.5),
            Kind::Valley => r.range(0.7, 1.0),
            Kind::Springs => r.range(1.2, 1.6),
            Kind::Terraces => r.range(1.9, 2.4),
            Kind::Volcano => r.range(1.6, 2.1),
        };
        let bottom = r.range(0.38, 0.55);
        let mut h = [0.0; N];
        for (k, v) in h.iter_mut().enumerate() {
            let s = k as f32 / (N - 1) as f32;
            // a smooth valley: cosine down to the bottom and back up, with a little roll in it
            let u = if s < bottom {
                s / bottom * 0.5
            } else {
                0.5 + (s - bottom) / (1.0 - bottom) * 0.5
            };
            let base = -low * 0.5 * (1.0 - (u * std::f32::consts::TAU).cos());
            let roll = if k == 0 || k == N - 1 {
                0.0
            } else {
                r.range(-0.18, 0.18)
            };
            *v = base + roll;
        }
        let bridge = (kind == Kind::Bridge).then(|| {
            let mid = bottom * LEN;
            (mid - 2.6, mid + 2.6)
        });
        Stage {
            page,
            kind,
            h,
            bridge,
            seed,
        }
    }

    /// The ground's height at `x` (outside the stage, level with its ends).
    pub fn height(&self, x: f32) -> f32 {
        if let Some((a, b)) = self.bridge {
            if x > a && x < b {
                // the bridge sags between its anchors
                let ha = self.ground(a);
                let hb = self.ground(b);
                let s = (x - a) / (b - a);
                return ha + (hb - ha) * s - SAG * (std::f32::consts::PI * s).sin();
            }
        }
        self.ground(x)
    }

    /// The ground itself (under a bridge: the gorge's floor is far below, not this).
    fn ground(&self, x: f32) -> f32 {
        let s = (x / LEN).clamp(0.0, 1.0) * (N - 1) as f32;
        let k = (s.floor() as usize).min(N - 2);
        let f = s - k as f32;
        // smoothstep between samples, so the road has no corners
        let w = f * f * (3.0 - 2.0 * f);
        self.h[k] + (self.h[k + 1] - self.h[k]) * w
    }

    /// The slope at `x` (rise over run; positive is uphill).
    pub fn slope(&self, x: f32) -> f32 {
        (self.height(x + 0.2) - self.height(x - 0.2)) / 0.4
    }

    /// Whether `x` is on the bridge.
    pub fn on_bridge(&self, x: f32) -> bool {
        self.bridge.is_some_and(|(a, b)| x > a && x < b)
    }

    /// The page's heading.
    pub fn name(&self) -> &'static str {
        PAGES[self.page].0
    }
}

/// How far the bridge sags at its middle.
pub const SAG: f32 = 0.45;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_stage_starts_and_ends_on_its_huts_and_is_the_same_everywhere() {
        for seed in [1u64, 77, 0xdead_beef] {
            for i in 0..STAGES {
                for north in [true, false] {
                    let s = Stage::new(seed, i, north);
                    assert!(s.height(0.0).abs() < 1e-4);
                    assert!(s.height(LEN).abs() < 1e-4);
                    let t = Stage::new(seed, i, north);
                    assert_eq!(s.height(9.3), t.height(9.3));
                    for k in 0..100 {
                        let x = k as f32 * LEN / 99.0;
                        assert!(s.height(x).is_finite() && s.slope(x).abs() < 1.5);
                    }
                }
            }
        }
    }

    #[test]
    fn the_way_back_runs_the_pages_backward() {
        assert_eq!(Stage::new(5, 0, true).name(), "CVSCO");
        assert_eq!(Stage::new(5, 0, false).name(), "TOMEBAMBA");
        assert!(Stage::new(5, 1, true).bridge.is_some());
    }
}
