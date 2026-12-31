//! What each stamp's carver set out to cut: its face as outlines (the wood left standing, which prints) and
//! holes (cleared, white in the print), and the knife's lines cut into the face (white lines). Drawn after
//! the stamps in the New Bedford Whaling Museum's box of seven and the logs' impressions (SOURCES.md): a
//! whale taken in profile with the cut-out where the mate wrote the barrels, the flukes of one seen, a
//! three-masted bark for a ship spoken, a schooner for the pilot boat, a small cetacean, a sunfish; and, for
//! this toy, the post barrel and Floreana's profile, which no log's box held.
//!
//! Coordinates: x across 0..1, y up 0..`aspect`; `carve.rs` lays them on the block's texels.

/// What the block is cut from: it decides the grain the ink takes and how the block looks in its box.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stuff {
    Wood,
    Bone,
    Ivory,
}

/// A stamp's design.
pub struct Design {
    /// height over width
    pub aspect: f32,
    /// its face's width on the page, in points
    pub width_pt: f32,
    pub stuff: Stuff,
    /// closed outlines of what stands (unioned)
    pub fill: Vec<Vec<[f32; 2]>>,
    /// closed outlines cleared out of the face
    pub holes: Vec<Vec<[f32; 2]>>,
    /// knife lines cut into the face: a path and its half-width (in the design's units)
    pub cuts: Vec<(Vec<[f32; 2]>, f32)>,
}

/// The stamps, in the order of the box.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Whale = 0,
    Flukes = 1,
    Bark = 2,
    Schooner = 3,
    Porpoise = 4,
    Sunfish = 5,
    Barrel = 6,
    Island = 7,
    Bay = 8,
    Hand = 9,
}

pub const KINDS: [Kind; 10] = [
    Kind::Whale,
    Kind::Flukes,
    Kind::Bark,
    Kind::Schooner,
    Kind::Porpoise,
    Kind::Sunfish,
    Kind::Barrel,
    Kind::Island,
    Kind::Bay,
    Kind::Hand,
];

/// The stamps a reader may press (the box holds them; the island, the bay and the hand are the log's own).
pub const IN_BOX: usize = 7;

impl Kind {
    pub fn from_index(i: u8) -> Option<Kind> {
        KINDS.get(i as usize).copied()
    }
    pub fn name(self) -> &'static str {
        match self {
            Kind::Whale => "whale",
            Kind::Flukes => "flukes",
            Kind::Bark => "bark",
            Kind::Schooner => "schooner",
            Kind::Porpoise => "porpoise",
            Kind::Sunfish => "sunfish",
            Kind::Barrel => "barrel",
            Kind::Island => "island",
            Kind::Bay => "bay",
            Kind::Hand => "hand",
        }
    }
}

/// A closed smooth curve through `pts` (Catmull-Rom), `n` points a span.
pub fn smooth(pts: &[[f32; 2]], n: usize) -> Vec<[f32; 2]> {
    let k = pts.len();
    let mut out = Vec::with_capacity(k * n);
    for i in 0..k {
        let p0 = pts[(i + k - 1) % k];
        let p1 = pts[i];
        let p2 = pts[(i + 1) % k];
        let p3 = pts[(i + 2) % k];
        for j in 0..n {
            let t = j as f32 / n as f32;
            out.push(catmull(p0, p1, p2, p3, t));
        }
    }
    out
}

/// An open smooth path through `pts`.
pub fn path(pts: &[[f32; 2]], n: usize) -> Vec<[f32; 2]> {
    let k = pts.len();
    if k < 3 {
        return pts.to_vec();
    }
    let mut out = Vec::with_capacity(k * n);
    for i in 0..k - 1 {
        let p0 = pts[i.saturating_sub(1)];
        let p1 = pts[i];
        let p2 = pts[i + 1];
        let p3 = pts[(i + 2).min(k - 1)];
        for j in 0..n {
            out.push(catmull(p0, p1, p2, p3, j as f32 / n as f32));
        }
    }
    out.push(pts[k - 1]);
    out
}

fn catmull(p0: [f32; 2], p1: [f32; 2], p2: [f32; 2], p3: [f32; 2], t: f32) -> [f32; 2] {
    let (t2, t3) = (t * t, t * t * t);
    let f = |a: f32, b: f32, c: f32, d: f32| {
        0.5 * (2.0 * b
            + (-a + c) * t
            + (2.0 * a - 5.0 * b + 4.0 * c - d) * t2
            + (-a + 3.0 * b - 3.0 * c + d) * t3)
    };
    [f(p0[0], p1[0], p2[0], p3[0]), f(p0[1], p1[1], p2[1], p3[1])]
}

fn rect(x0: f32, y0: f32, x1: f32, y1: f32) -> Vec<[f32; 2]> {
    vec![[x0, y0], [x1, y0], [x1, y1], [x0, y1]]
}

pub(crate) fn ellipse(c: [f32; 2], r: [f32; 2], n: usize) -> Vec<[f32; 2]> {
    (0..n)
        .map(|i| {
            let a = i as f32 / n as f32 * std::f32::consts::TAU;
            [c[0] + r[0] * a.cos(), c[1] + r[1] * a.sin()]
        })
        .collect()
}

/// The sea a ship or a tail stands in: a band with a wavering top, from `x0` to `x1`.
fn sea(x0: f32, x1: f32, y: f32, depth: f32, waves: f32, seed: f32) -> Vec<[f32; 2]> {
    let n = 24;
    let mut out = Vec::with_capacity(n + 3);
    for i in 0..=n {
        let x = x0 + (x1 - x0) * i as f32 / n as f32;
        let w = (x * waves + seed).sin() * 0.012 + (x * waves * 2.3 + seed * 1.7).sin() * 0.006;
        out.push([x, y + w]);
    }
    out.push([x1, y - depth]);
    out.push([x0, y - depth]);
    out
}

/// Little crests cut into a sea band.
fn ripples(x0: f32, x1: f32, y: f32, n: usize, seed: u32) -> Vec<(Vec<[f32; 2]>, f32)> {
    let mut r = crate::noise::Rng::new(seed as u64);
    (0..n)
        .map(|i| {
            let x = x0 + (x1 - x0) * (i as f32 + 0.5 + 0.3 * r.signed()) / n as f32;
            let yy = y + 0.01 * r.signed();
            let l = 0.04 + 0.03 * r.unit();
            (
                path(
                    &[
                        [x - l, yy],
                        [x - l * 0.3, yy + 0.008],
                        [x + l * 0.4, yy + 0.004],
                    ],
                    4,
                ),
                0.006,
            )
        })
        .collect()
}

pub fn design(k: Kind) -> Design {
    match k {
        Kind::Whale => whale(),
        Kind::Flukes => flukes(),
        Kind::Bark => bark(),
        Kind::Schooner => schooner(),
        Kind::Porpoise => porpoise(),
        Kind::Sunfish => sunfish(),
        Kind::Barrel => barrel(),
        Kind::Island => island(),
        Kind::Bay => crate::bay::bay(),
        Kind::Hand => crate::hand::hand(),
    }
}

/// A sperm whale in profile, head to the left, as the logs' "taken" stamps have it: the square head, the
/// narrow jaw under it, the hump and knuckles, the flukes; and the cut-out in its side.
fn whale() -> Design {
    let body = smooth(
        &[
            [0.03, 0.27],
            [0.09, 0.315],
            [0.30, 0.315],
            [0.42, 0.285],
            [0.54, 0.275],
            [0.60, 0.25],
            [0.67, 0.238],
            [0.72, 0.222],
            [0.78, 0.195],
            [0.84, 0.178],
            [0.90, 0.225],
            [0.96, 0.30],
            [0.995, 0.315],
            [0.965, 0.245],
            [0.925, 0.178],
            [0.965, 0.11],
            [0.995, 0.045],
            [0.945, 0.06],
            [0.885, 0.125],
            [0.835, 0.148],
            [0.74, 0.122],
            [0.60, 0.083],
            [0.45, 0.052],
            [0.32, 0.055],
            [0.20, 0.072],
            [0.09, 0.07],
            [0.035, 0.105],
            [0.018, 0.18],
        ],
        6,
    );
    let mut cuts = vec![
        // the mouth, the jaw's line
        (
            path(&[[0.05, 0.112], [0.15, 0.098], [0.27, 0.083]], 6),
            0.007,
        ),
        // the flipper
        (
            path(
                &[[0.30, 0.10], [0.335, 0.062], [0.375, 0.052], [0.37, 0.085]],
                5,
            ),
            0.006,
        ),
        // where the flukes meet
        (path(&[[0.86, 0.165], [0.93, 0.18]], 3), 0.005),
    ];
    // the wrinkles of the back
    for i in 0..6 {
        let x = 0.60 + i as f32 * 0.035;
        let y = 0.235 - i as f32 * 0.011;
        cuts.push((
            path(&[[x, y - 0.03], [x + 0.008, y - 0.015], [x + 0.004, y]], 3),
            0.004,
        ));
    }
    Design {
        aspect: 0.34,
        width_pt: 74.0,
        stuff: Stuff::Wood,
        fill: vec![body],
        holes: vec![
            ellipse([0.255, 0.145], [0.011, 0.011], 10),
            // the cut-out where the mate wrote the barrels of oil
            smooth(&rect(0.47, 0.135, 0.555, 0.195), 3),
        ],
        cuts,
    }
}

/// A whale's tail flukes raised from the sea: a whale seen.
fn flukes() -> Design {
    let tail = smooth(
        &[
            [0.445, 0.14],
            [0.462, 0.30],
            [0.44, 0.43],
            [0.30, 0.52],
            [0.13, 0.62],
            [0.035, 0.705],
            [0.17, 0.70],
            [0.34, 0.645],
            [0.465, 0.585],
            [0.50, 0.555],
            [0.535, 0.585],
            [0.66, 0.645],
            [0.83, 0.70],
            [0.965, 0.705],
            [0.87, 0.62],
            [0.70, 0.52],
            [0.56, 0.43],
            [0.538, 0.30],
            [0.555, 0.14],
        ],
        6,
    );
    let mut cuts = vec![
        (path(&[[0.47, 0.56], [0.36, 0.60], [0.16, 0.675]], 5), 0.006),
        (path(&[[0.53, 0.56], [0.64, 0.60], [0.84, 0.675]], 5), 0.006),
        (path(&[[0.50, 0.52], [0.50, 0.30]], 3), 0.005),
    ];
    cuts.extend(ripples(0.06, 0.94, 0.10, 6, 3));
    let mut fill = vec![tail, sea(0.02, 0.98, 0.15, 0.13, 16.0, 0.4)];
    // drops falling from the flukes
    for (c, r) in [
        ([0.12, 0.42], 0.018),
        ([0.86, 0.38], 0.016),
        ([0.20, 0.30], 0.012),
        ([0.80, 0.25], 0.013),
    ] {
        fill.push(ellipse(c, [r, r * 1.2], 10));
    }
    Design {
        aspect: 0.75,
        width_pt: 42.0,
        stuff: Stuff::Bone,
        fill,
        holes: vec![],
        cuts,
    }
}

/// A bark under sail, bow to the right: square sails on the fore and main, a spanker on the mizzen, a jib,
/// a whaleboat on her davits. A ship spoken.
fn bark() -> Design {
    let hull = smooth(
        &[
            [0.06, 0.26],
            [0.14, 0.255],
            [0.50, 0.245],
            [0.84, 0.25],
            [0.95, 0.29],
            [0.90, 0.22],
            [0.80, 0.14],
            [0.50, 0.125],
            [0.20, 0.13],
            [0.10, 0.17],
        ],
        5,
    );
    let mut fill = vec![hull, sea(0.0, 1.0, 0.15, 0.12, 22.0, 1.3)];
    // masts and the bowsprit
    for (x, top) in [(0.30_f32, 0.78_f32), (0.52, 0.85), (0.73, 0.80)] {
        fill.push(rect(x - 0.009, 0.24, x + 0.009, top));
    }
    fill.push(vec![
        [0.86, 0.27],
        [0.99, 0.34],
        [0.985, 0.355],
        [0.85, 0.29],
    ]);
    // square sails, each a little bellied: course, topsail, topgallant on the fore (0.73) and main (0.52)
    for x in [0.52_f32, 0.73] {
        let w = if x < 0.6 { 0.17 } else { 0.15 };
        for (y0, y1, k) in [
            (0.32_f32, 0.46_f32, 1.0_f32),
            (0.49, 0.62, 0.85),
            (0.65, 0.75, 0.68),
        ] {
            let hw = w * k;
            fill.push(smooth(
                &[
                    [x - hw, y1],
                    [x, y1 + 0.006],
                    [x + hw, y1],
                    [x + hw * 1.06, (y0 + y1) * 0.5],
                    [x + hw * 0.96, y0],
                    [x, y0 - 0.012],
                    [x - hw * 0.96, y0],
                    [x - hw * 1.06, (y0 + y1) * 0.5],
                ],
                3,
            ));
        }
    }
    // the spanker, fore and aft on the mizzen (0.30), and a jib to the bowsprit
    fill.push(vec![[0.31, 0.30], [0.31, 0.66], [0.15, 0.58], [0.12, 0.31]]);
    fill.push(vec![[0.75, 0.70], [0.965, 0.35], [0.80, 0.33]]);
    let mut cuts = vec![
        // the wale along her side and her painted ports
        (
            path(&[[0.10, 0.205], [0.50, 0.19], [0.88, 0.205]], 6),
            0.006,
        ),
        (path(&[[0.12, 0.45], [0.30, 0.47]], 2), 0.004),
    ];
    for i in 0..7 {
        let x = 0.20 + i as f32 * 0.09;
        cuts.push((vec![[x, 0.165], [x + 0.03, 0.165]], 0.006));
    }
    cuts.extend(ripples(0.03, 0.97, 0.08, 7, 7));
    // a whaleboat hung at her quarter
    fill.push(smooth(&rect(0.15, 0.27, 0.27, 0.30), 2));
    Design {
        aspect: 0.88,
        width_pt: 44.0,
        stuff: Stuff::Wood,
        fill,
        holes: vec![],
        cuts,
    }
}

/// A pilot schooner, two raked masts with gaff sails and a jib: the boat that brings a ship in.
fn schooner() -> Design {
    let hull = smooth(
        &[
            [0.10, 0.24],
            [0.50, 0.23],
            [0.88, 0.245],
            [0.97, 0.28],
            [0.90, 0.19],
            [0.70, 0.13],
            [0.30, 0.13],
            [0.14, 0.17],
        ],
        5,
    );
    let mut fill = vec![hull, sea(0.0, 1.0, 0.15, 0.12, 19.0, 2.1)];
    for (x, top) in [(0.40_f32, 0.88_f32), (0.64, 0.84)] {
        let r = 0.04;
        fill.push(vec![
            [x - 0.008, 0.23],
            [x + 0.008, 0.23],
            [x - r + 0.008, top],
            [x - r - 0.008, top],
        ]);
    }
    // the mainsail (gaff and boom) and the foresail
    fill.push(vec![
        [0.385, 0.30],
        [0.36, 0.84],
        [0.12, 0.66],
        [0.07, 0.30],
    ]);
    fill.push(vec![
        [0.625, 0.31],
        [0.605, 0.80],
        [0.45, 0.68],
        [0.44, 0.31],
    ]);
    fill.push(vec![[0.66, 0.78], [0.96, 0.31], [0.68, 0.30]]);
    let mut cuts = vec![(path(&[[0.14, 0.20], [0.55, 0.19], [0.90, 0.215]], 5), 0.006)];
    // the sails' seams
    for i in 1..5 {
        let k = i as f32 / 5.0;
        cuts.push((
            vec![[0.08 + 0.29 * k, 0.31], [0.13 + 0.235 * k, 0.66 + 0.17 * k]],
            0.004,
        ));
    }
    cuts.extend(ripples(0.03, 0.97, 0.08, 6, 11));
    Design {
        aspect: 0.86,
        width_pt: 38.0,
        stuff: Stuff::Ivory,
        fill,
        holes: vec![],
        cuts,
    }
}

/// A small cetacean leaping, as the box's "unidentified" one: other life seen.
fn porpoise() -> Design {
    let body = smooth(
        &[
            [0.03, 0.30],
            [0.10, 0.36],
            [0.25, 0.44],
            [0.40, 0.47],
            [0.46, 0.57],
            [0.52, 0.475],
            [0.64, 0.44],
            [0.78, 0.36],
            [0.87, 0.27],
            [0.96, 0.30],
            [0.925, 0.20],
            [0.95, 0.10],
            [0.865, 0.19],
            [0.74, 0.30],
            [0.56, 0.355],
            [0.38, 0.345],
            [0.24, 0.31],
            [0.11, 0.285],
        ],
        6,
    );
    let mut cuts = vec![
        (path(&[[0.05, 0.30], [0.12, 0.315]], 2), 0.005),
        (path(&[[0.30, 0.36], [0.35, 0.30], [0.40, 0.34]], 4), 0.005),
    ];
    cuts.extend(ripples(0.05, 0.95, 0.06, 5, 5));
    Design {
        aspect: 0.6,
        width_pt: 44.0,
        stuff: Stuff::Bone,
        fill: vec![body, sea(0.0, 1.0, 0.09, 0.085, 14.0, 0.2)],
        holes: vec![ellipse([0.155, 0.33], [0.012, 0.012], 8)],
        cuts,
    }
}

/// An ocean sunfish, the tall fins above and below, the clipped tail.
fn sunfish() -> Design {
    let body = smooth(
        &[
            [0.10, 0.48],
            [0.18, 0.66],
            [0.36, 0.74],
            [0.47, 0.98],
            [0.56, 0.99],
            [0.58, 0.72],
            [0.74, 0.66],
            [0.86, 0.60],
            [0.93, 0.48],
            [0.86, 0.36],
            [0.74, 0.30],
            [0.58, 0.24],
            [0.56, 0.0],
            [0.47, 0.01],
            [0.36, 0.22],
            [0.18, 0.30],
        ],
        6,
    );
    let mut cuts = vec![
        // the clavus, its rays
        (path(&[[0.80, 0.33], [0.87, 0.48], [0.80, 0.63]], 6), 0.006),
        (path(&[[0.24, 0.42], [0.28, 0.48], [0.24, 0.54]], 4), 0.005),
    ];
    for i in 0..4 {
        let y = 0.40 + i as f32 * 0.055;
        cuts.push((vec![[0.84, y], [0.91, y + 0.01]], 0.004));
    }
    Design {
        aspect: 1.0,
        width_pt: 30.0,
        stuff: Stuff::Wood,
        fill: vec![body],
        holes: vec![
            ellipse([0.19, 0.53], [0.022, 0.022], 10),
            ellipse([0.11, 0.47], [0.012, 0.010], 8),
        ],
        cuts,
    }
}

/// The post barrel on its post, its staves and hoops.
fn barrel() -> Design {
    let cask = smooth(
        &[
            [0.14, 0.97],
            [0.50, 0.99],
            [0.86, 0.97],
            [0.96, 0.70],
            [0.86, 0.40],
            [0.50, 0.38],
            [0.14, 0.40],
            [0.04, 0.70],
        ],
        6,
    );
    let mut cuts = Vec::new();
    // two hoops at each end
    for y in [0.47_f32, 0.53, 0.86, 0.92] {
        let bulge = 0.04 * (1.0 - ((y - 0.69) / 0.3).powi(2)).max(0.0);
        cuts.push((
            path(
                &[
                    [0.07 + 0.03 - bulge, y],
                    [0.50, y - 0.012],
                    [0.93 - 0.03 + bulge, y],
                ],
                5,
            ),
            0.011,
        ));
    }
    // the staves between
    for x in [0.27_f32, 0.42, 0.58, 0.73] {
        let b = (x - 0.5) * 1.12 + 0.5;
        cuts.push((path(&[[x, 0.84], [b, 0.70], [x, 0.56]], 4), 0.0055));
    }
    Design {
        aspect: 1.05,
        width_pt: 30.0,
        stuff: Stuff::Wood,
        fill: vec![
            cask,
            // the stand it sits on, and the shingle
            rect(0.36, 0.08, 0.64, 0.40),
            smooth(
                &[
                    [0.02, 0.08],
                    [0.50, 0.13],
                    [0.98, 0.08],
                    [0.92, 0.01],
                    [0.08, 0.01],
                ],
                4,
            ),
        ],
        holes: vec![],
        cuts,
    }
}

/// Floreana from the sea at Post Office Bay: its cones, Cerro Pajas the highest, and the bay's shore.
fn island() -> Design {
    let mut top = vec![[0.0, 0.05]];
    // a skyline of cones, as the island's profile from the north shows them (drawn, not surveyed)
    let peaks: [(f32, f32, f32); 9] = [
        (0.08, 0.030, 0.09),
        (0.20, 0.050, 0.10),
        (0.31, 0.068, 0.08),
        (0.42, 0.082, 0.11),
        (0.53, 0.105, 0.09),
        (0.60, 0.090, 0.06),
        (0.70, 0.072, 0.10),
        (0.82, 0.050, 0.08),
        (0.93, 0.032, 0.07),
    ];
    let n = 160;
    for i in 0..=n {
        let x = i as f32 / n as f32;
        let mut h: f32 = 0.018 + 0.012 * (1.0 - (2.0 * x - 1.0).powi(2));
        for (px, ph, w) in peaks {
            let d = (x - px) / w;
            // a cone's flanks, rounded at the top
            h = h.max(ph / (1.0 + d * d * 2.2));
        }
        top.push([x, h + 0.02]);
    }
    top.push([1.0, 0.0]);
    top.push([0.0, 0.0]);
    let mut cuts = Vec::new();
    // the body cut in level lines, as a woodcut shades a mass, the skyline left whole above them; the
    // lines lie closer toward the shore, where the island is in shadow
    let ridge = |x: f32| {
        let mut h: f32 = 0.018 + 0.012 * (1.0 - (2.0 * x - 1.0).powi(2));
        for (px, ph, w) in peaks {
            let d = (x - px) / w;
            h = h.max(ph / (1.0 + d * d * 2.2));
        }
        h + 0.02
    };
    let mut y = 0.012;
    let mut k = 0;
    while y < 0.13 {
        let mut run: Vec<[f32; 2]> = Vec::new();
        for i in 0..=200 {
            let x = i as f32 / 200.0;
            if ridge(x) - y > 0.009 {
                run.push([x, y + 0.0006 * ((x * 90.0 + k as f32).sin())]);
            } else if run.len() > 1 {
                cuts.push((std::mem::take(&mut run), 0.0019));
            } else {
                run.clear();
            }
        }
        if run.len() > 1 {
            cuts.push((run, 0.0019));
        }
        y += 0.0062 + y * 0.03;
        k += 1;
    }
    // the beach at the bay, a line along the shore
    cuts.push((
        path(&[[0.50, 0.024], [0.60, 0.022], [0.70, 0.025]], 5),
        0.0022,
    ));
    Design {
        aspect: 0.14,
        width_pt: 300.0,
        stuff: Stuff::Wood,
        fill: vec![top],
        holes: vec![],
        cuts,
    }
}
