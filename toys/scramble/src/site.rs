//! The crossing as OpenStreetMap has it (`shibuya.json`, built by tools/toys/scramble/build.py): its
//! crosswalks and corners, the sidewalks people come in by, the buildings round it with their heights, the
//! streets' kerbs, and the eye on MAGNET's roof. Metres east (x) and north (y) of the crossing; z up.

use serde::Deserialize;

pub type V2 = [f32; 2];

#[derive(Deserialize, Clone)]
pub struct Crosswalk {
    pub id: String,
    pub a: V2,
    pub b: V2,
    /// painted (the four sides and the one diagonal), or walked though nothing is painted
    pub marked: bool,
    /// the corners at `a` and `b`
    pub ca: usize,
    pub cb: usize,
}

impl Crosswalk {
    /// The corner at its `b` end (true) or its `a` end.
    pub fn corner_at(&self, b: bool) -> usize {
        if b {
            self.cb
        } else {
            self.ca
        }
    }
}

#[derive(Deserialize, Clone)]
pub struct Corner {
    pub id: String,
    pub at: V2,
    /// the sidewalks in and out: (near the corner, far along the street)
    pub arms: Vec<[V2; 2]>,
}

#[derive(Deserialize, Clone)]
pub struct Building {
    pub h: f32,
    pub pts: Vec<V2>,
}

#[derive(Deserialize, Clone)]
pub struct Lane {
    pub a: V2,
    pub b: V2,
}

#[derive(Deserialize)]
pub struct Site {
    pub crosswalks: Vec<Crosswalk>,
    pub corners: Vec<Corner>,
    pub buildings: Vec<Building>,
    pub kerbs: Vec<Vec<V2>>,
    pub lanes: Vec<Lane>,
    pub camera: [f32; 3],
    pub roads: Vec<crate::road::Street>,
    pub junction: Vec<V2>,
    /// where the road is, laid out from `roads` and `junction` on loading
    #[serde(skip)]
    pub road: crate::road::Road,
}

/// One way across: the crosswalk, and whether it is walked from `b` to `a`.
#[derive(Clone, Copy, Debug)]
pub struct Way {
    pub walk: usize,
    pub back: bool,
}

impl Site {
    pub fn load(bytes: &[u8]) -> anyhow::Result<Site> {
        let mut s: Site = serde_json::from_slice(bytes)?;
        anyhow::ensure!(s.corners.len() == 4, "four corners");
        s.road = crate::road::Road::new(&s.roads, &s.junction);
        Ok(s)
    }

    /// The ways from corner `from` to corner `to`, if a crosswalk joins them.
    pub fn way(&self, from: usize, to: usize) -> Option<Way> {
        self.crosswalks.iter().enumerate().find_map(|(i, w)| {
            match (w.ca == from, w.cb == to, w.cb == from, w.ca == to) {
                (true, true, _, _) => Some(Way {
                    walk: i,
                    back: false,
                }),
                (_, _, true, true) => Some(Way {
                    walk: i,
                    back: true,
                }),
                _ => None,
            }
        })
    }

    /// A way's two ends: where it starts and where it ends.
    pub fn ends(&self, w: Way) -> (V2, V2) {
        let c = &self.crosswalks[w.walk];
        if w.back {
            (c.b, c.a)
        } else {
            (c.a, c.b)
        }
    }

    /// The middle of the crossing.
    pub fn middle(&self) -> V2 {
        let n = self.corners.len() as f32;
        let s = self
            .corners
            .iter()
            .fold([0.0, 0.0], |s, c| [s[0] + c.at[0], s[1] + c.at[1]]);
        [s[0] / n, s[1] / n]
    }
}

pub fn sub(a: V2, b: V2) -> V2 {
    [a[0] - b[0], a[1] - b[1]]
}
pub fn add(a: V2, b: V2) -> V2 {
    [a[0] + b[0], a[1] + b[1]]
}
pub fn mul(a: V2, k: f32) -> V2 {
    [a[0] * k, a[1] * k]
}
pub fn dot(a: V2, b: V2) -> f32 {
    a[0] * b[0] + a[1] * b[1]
}
pub fn len(a: V2) -> f32 {
    a[0].hypot(a[1])
}
pub fn unit(a: V2) -> V2 {
    let l = len(a).max(1e-6);
    [a[0] / l, a[1] / l]
}
