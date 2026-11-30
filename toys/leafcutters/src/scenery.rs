//! The set, cut from paper: the far forest pasted on the rear sheet (a buttressed trunk, a stilt-root
//! palm, heliconia's red bracts, ferns), the fallen branches and the sapling's stem the trail runs on,
//! the nest's mound of dug soil and the litter cleared to the trail's sides, the fungus garden in its
//! chamber, and in front, pasted on the glass above everything, a leaf and a frond that throw the
//! deepest shadows. The set is cut for a phone and laid out for the screen it is on (a branch is
//! stretched along its length to fit, as a cutter would have cut it longer).

use crate::cut::{crescent, disc, smooth, Atlas, Rng};
use crate::pattern::{ellipse, strip, Pattern};
use crate::world::World;
use crate::xf::{Piece, Xf};

/// Layers, back to front (how high above the rear sheet each lies, points: the shadow's offset).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Layer {
    Far = 0,
    Set = 1,
    Front = 3,
    Glass = 5,
}

impl Layer {
    pub fn lift(self) -> f32 {
        match self {
            Layer::Far => 0.6,
            Layer::Set => 1.8,
            Layer::Front => 2.4,
            Layer::Glass => 11.0,
        }
    }
}

/// What a prop is, for laying it out.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Place {
    /// At a fraction of the screen (x of width, y of height), turned, at its cut size.
    Frac { x: f32, y: f32, turn: f32 },
    /// On the floor at a fraction of the width, `dy` points below the floor.
    Floor { x: f32, dy: f32, turn: f32 },
    /// Branch `0` or `1` (its lower end to its upper), hanging below the trail.
    Branch(usize),
    /// The sapling's stem.
    Stem,
    /// The fungus garden's chamber.
    Garden,
    /// The nest's mouth.
    Mound,
}

#[derive(Clone, Copy, Debug)]
pub struct Prop {
    pub piece: Piece,
    /// Its cut scale (a prop is cut coarser than a figure) and the length it was cut for (branches).
    pub scale: f32,
    pub cut_len: f32,
    pub place: Place,
    pub layer: Layer,
    pub color: [f32; 4],
    /// Mirrored (the paper turned over).
    pub flip: bool,
}

impl Prop {
    /// Its placement on this screen.
    pub fn xf(&self, w: &World) -> Xf {
        let base = |o: [f32; 2], turn: f32| {
            let (s, c) = turn.sin_cos();
            let fx = if self.flip { -1.0 } else { 1.0 };
            Xf::new(o, [c * fx, s * fx], [-s, c])
        };
        let k = 1.0 / self.scale;
        match self.place {
            Place::Frac { x, y, turn } => base([x * w.w, y * w.h], turn).scaled(k),
            Place::Floor { x, dy, turn } => base([x * w.w, w.floor + dy], turn).scaled(k),
            Place::Branch(i) => along(w.branches[i], self.cut_len, k, 0.0),
            Place::Stem => along(w.stem, self.cut_len, k, 0.0),
            Place::Garden => base(w.garden.0, 0.0).scaled(k * (w.garden.1[0] / 64.0).max(0.5)),
            Place::Mound => base([w.mouth[0], w.floor + 1.0], 0.0).scaled(k),
        }
    }
}

/// A strip cut `cut_len` long laid from `ends[0]` to `ends[1]`, stretched to fit, its top edge on the line.
fn along(ends: [[f32; 2]; 2], cut_len: f32, k: f32, _drop: f32) -> Xf {
    let d = [ends[1][0] - ends[0][0], ends[1][1] - ends[0][1]];
    let l = d[0].hypot(d[1]).max(1.0);
    let t = [d[0] / l, d[1] / l];
    let mut down = [-t[1], t[0]];
    if down[1] < 0.0 || (down[1].abs() < 0.05 && down[0] > 0.0) {
        down = [-down[0], -down[1]];
    }
    let stretch = l / cut_len.max(1.0);
    Xf {
        o: ends[0],
        x: [t[0] * k * stretch, t[1] * k * stretch],
        y: [down[0] * k, down[1] * k],
    }
}

/// The set's papers.
pub mod paper {
    pub const FAR_TRUNK: [f32; 4] = [0.45, 0.55, 0.50, 1.0];
    pub const FAR_PALM: [f32; 4] = [0.48, 0.60, 0.50, 1.0];
    pub const FAR_FERN: [f32; 4] = [0.40, 0.60, 0.44, 1.0];
    pub const BRACT: [f32; 4] = [0.84, 0.25, 0.15, 1.0];
    pub const BRACT_TIP: [f32; 4] = [0.95, 0.78, 0.26, 1.0];
    pub const HELI_LEAF: [f32; 4] = [0.26, 0.48, 0.30, 1.0];
    pub const BARK: [f32; 4] = [0.55, 0.37, 0.23, 1.0];
    pub const BARK_DARK: [f32; 4] = [0.45, 0.29, 0.19, 1.0];
    pub const STEM: [f32; 4] = [0.40, 0.52, 0.24, 1.0];
    pub const MOUND: [f32; 4] = [0.71, 0.52, 0.30, 1.0];
    pub const LITTER: [[f32; 4]; 3] = [
        [0.62, 0.42, 0.22, 1.0],
        [0.52, 0.34, 0.20, 1.0],
        [0.72, 0.56, 0.30, 1.0],
    ];
    pub const GARDEN: [f32; 4] = [0.88, 0.84, 0.72, 1.0];
    pub const GLASS: [f32; 4] = [0.14, 0.29, 0.20, 1.0];
    pub const LIANA: [f32; 4] = [0.44, 0.52, 0.40, 1.0];
    pub const FAR_LEAF: [f32; 4] = [0.36, 0.55, 0.42, 1.0];
}

/// The canonical stage the set is cut for (a phone, points).
const CW: f32 = 393.0;
const CH: f32 = 852.0;

/// A prop cut from a pattern with no choices of its own: its cut scale, place, layer, paper and side.
struct Step {
    cut: fn() -> Pattern,
    scale: f32,
    place: Place,
    layer: Layer,
    color: [f32; 4],
    flip: bool,
}

/// Steps 0–8, then 30–35 (`Cutter::one`).
const STEPS: [Step; 15] = [
    // step 0
    Step {
        cut: trunk,
        scale: 0.32,
        place: Place::Floor {
            x: 0.07,
            dy: 0.0,
            turn: 0.0,
        },
        layer: Layer::Far,
        color: paper::FAR_TRUNK,
        flip: false,
    },
    // step 1
    Step {
        cut: stilt_palm,
        scale: 0.32,
        place: Place::Floor {
            x: 0.70,
            dy: 0.0,
            turn: 0.0,
        },
        layer: Layer::Far,
        color: paper::FAR_PALM,
        flip: false,
    },
    // step 2
    Step {
        cut: || fern(46.0),
        scale: 0.6,
        place: Place::Floor {
            x: 0.95,
            dy: 2.0,
            turn: -0.3,
        },
        layer: Layer::Far,
        color: paper::FAR_FERN,
        flip: true,
    },
    // step 3
    Step {
        cut: || fern(38.0),
        scale: 0.6,
        place: Place::Floor {
            x: 0.42,
            dy: 2.0,
            turn: 0.2,
        },
        layer: Layer::Far,
        color: paper::FAR_FERN,
        flip: false,
    },
    // step 4
    Step {
        cut: heli_leaf,
        scale: 0.6,
        place: Place::Floor {
            x: 0.36,
            dy: 0.0,
            turn: -0.15,
        },
        layer: Layer::Far,
        color: paper::HELI_LEAF,
        flip: false,
    },
    // step 5
    Step {
        cut: heliconia,
        scale: 0.7,
        place: Place::Floor {
            x: 0.36,
            dy: -26.0,
            turn: 0.0,
        },
        layer: Layer::Far,
        color: paper::BRACT,
        flip: false,
    },
    // step 6
    Step {
        cut: heli_tips,
        scale: 0.7,
        place: Place::Floor {
            x: 0.36,
            dy: -26.0,
            turn: 0.0,
        },
        layer: Layer::Far,
        color: paper::BRACT_TIP,
        flip: false,
    },
    // step 7
    Step {
        cut: garden,
        scale: 0.8,
        place: Place::Garden,
        layer: Layer::Set,
        color: paper::GARDEN,
        flip: false,
    },
    // step 8
    Step {
        cut: mound,
        scale: 0.7,
        place: Place::Mound,
        layer: Layer::Set,
        color: paper::MOUND,
        flip: false,
    },
    // step 30
    Step {
        cut: glass_leaf,
        scale: 0.4,
        place: Place::Frac {
            x: -0.04,
            y: 0.985,
            turn: -0.55,
        },
        layer: Layer::Glass,
        color: paper::GLASS,
        flip: false,
    },
    // step 31
    Step {
        cut: || fern(70.0),
        scale: 0.45,
        place: Place::Frac {
            x: 1.02,
            y: 0.02,
            turn: 2.3,
        },
        layer: Layer::Glass,
        color: paper::GLASS,
        flip: true,
    },
    // step 32
    Step {
        cut: || liana(520.0, 3),
        scale: 0.4,
        place: Place::Frac {
            x: 0.33,
            y: -0.01,
            turn: 0.0,
        },
        layer: Layer::Far,
        color: paper::LIANA,
        flip: false,
    },
    // step 33
    Step {
        cut: || liana(380.0, 7),
        scale: 0.4,
        place: Place::Frac {
            x: 0.60,
            y: -0.01,
            turn: 0.0,
        },
        layer: Layer::Far,
        color: paper::LIANA,
        flip: true,
    },
    // step 34
    Step {
        cut: bromeliad,
        scale: 0.6,
        place: Place::Frac {
            x: 0.075,
            y: 0.40,
            turn: 0.0,
        },
        layer: Layer::Far,
        color: paper::FAR_FERN,
        flip: false,
    },
    // step 35
    Step {
        cut: bract,
        scale: 0.6,
        place: Place::Frac {
            x: 0.075,
            y: 0.40,
            turn: 0.0,
        },
        layer: Layer::Far,
        color: paper::BRACT,
        flip: false,
    },
];

/// Cuts the whole set (a few dozen pieces; slow-ish: run in `warm`'s slices, a few at a time).
pub struct Cutter {
    pub props: Vec<Prop>,
    next: usize,
    rng: Rng,
}

impl Cutter {
    pub fn new(seed: u32) -> Cutter {
        Cutter {
            props: Vec::new(),
            next: 0,
            rng: Rng(0x5ce_0e5 ^ seed as u64),
        }
    }

    /// Cuts the next few pieces; true when the set is done.
    pub fn slice(&mut self, atlas: &mut Atlas, n: usize) -> bool {
        for _ in 0..n {
            if !self.one(atlas) {
                return true;
            }
        }
        false
    }

    #[allow(clippy::too_many_arguments)] // a prop is its pattern, cut scale, place, layer, paper and side
    fn push(
        &mut self,
        atlas: &mut Atlas,
        p: &Pattern,
        scale: f32,
        place: Place,
        layer: Layer,
        color: [f32; 4],
        flip: bool,
    ) {
        let grain = self.rng.bits();
        let piece = p.cut(atlas, scale, grain);
        self.props.push(Prop {
            piece,
            scale,
            cut_len: 0.0,
            place,
            layer,
            color,
            flip,
        });
    }

    /// Cuts step `next`; false when there are none left.
    fn one(&mut self, atlas: &mut Atlas) -> bool {
        let k = self.next;
        self.next += 1;
        match k {
            0..=8 | 30..=35 => {
                let st = &STEPS[if k <= 8 { k } else { k - 21 }];
                self.push(
                    atlas,
                    &(st.cut)(),
                    st.scale,
                    st.place,
                    st.layer,
                    st.color,
                    st.flip,
                );
            }
            9 | 10 => {
                let i = k - 9;
                let (len, wid) = branch_len(i);
                let grain = self.rng.bits();
                let piece = branch(len, wid, grain).cut(atlas, 0.7, grain);
                self.props.push(Prop {
                    piece,
                    scale: 0.7,
                    cut_len: len,
                    place: Place::Branch(i),
                    layer: Layer::Set,
                    color: if i == 0 {
                        paper::BARK
                    } else {
                        paper::BARK_DARK
                    },
                    flip: false,
                });
            }
            11 => {
                let len = CH * (0.345 - 0.13);
                let grain = self.rng.bits();
                let piece = Pattern::new(1.2, 0.1)
                    .paper(strip([0.0, 1.2], [len + 6.0, 0.4], 4.6, 3.0))
                    .cut(atlas, 0.8, grain);
                self.props.push(Prop {
                    piece,
                    scale: 0.8,
                    cut_len: len,
                    place: Place::Stem,
                    layer: Layer::Set,
                    color: paper::STEM,
                    flip: false,
                });
            }
            12..=29 => {
                // litter: dead leaves cleared to the trail's sides and lying off it
                let i = k - 12;
                let x = litter_x(i, &mut self.rng);
                let turn = self.rng.range(-0.5, 0.5);
                let layer = if i.is_multiple_of(3) {
                    Layer::Front
                } else {
                    Layer::Set
                };
                let color = paper::LITTER[i % 3];
                let len = self.rng.range(12.0, 22.0);
                let dy = self.rng.range(-1.0, 3.0);
                self.push(
                    atlas,
                    &dead_leaf(len),
                    0.8,
                    Place::Floor { x, dy, turn },
                    layer,
                    color,
                    i.is_multiple_of(2),
                );
            }
            36..=39 => {
                // a philodendron climbing the far trunk, its heart-shaped leaves
                let i = (k - 36) as f32;
                let side = if k.is_multiple_of(2) { 1.0 } else { -1.0 };
                let place = Place::Frac {
                    x: 0.075 + side * 0.03,
                    y: 0.50 + i * 0.07,
                    turn: if side > 0.0 { 0.5 } else { 2.6 },
                };
                self.push(
                    atlas,
                    &heart_leaf(26.0 - i * 2.0),
                    0.6,
                    place,
                    Layer::Far,
                    paper::FAR_LEAF,
                    false,
                );
            }
            _ => return false,
        }
        true
    }
}

/// The two branches' cut lengths and widths (for the phone they're cut for).
fn branch_len(i: usize) -> (f32, f32) {
    let w = World::new(CW, CH);
    let b = w.branches[i];
    let l = (b[1][0] - b[0][0]).hypot(b[1][1] - b[0][1]);
    (l, if i == 0 { 15.0 } else { 10.0 })
}

/// Litter's places along the floor (fractions of the width): heaped along the trail's two sides.
fn litter_x(i: usize, rng: &mut Rng) -> f32 {
    let lane = i as f32 / 18.0;
    let x = 0.02 + lane * 0.96 + rng.range(-0.02, 0.02);
    x.clamp(0.0, 1.0)
}

fn trunk() -> Pattern {
    // a great trunk rising out of sight, its plank buttresses fanning to the floor; pin at its foot
    let pts = vec![
        [-14.0, -620.0],
        [16.0, -620.0],
        [18.0, -160.0],
        [26.0, -70.0],
        [64.0, -10.0],
        [80.0, 0.0],
        [30.0, 0.0],
        [14.0, -30.0],
        [6.0, 0.0],
        [-10.0, 0.0],
        [-16.0, -40.0],
        [-52.0, 0.0],
        [-70.0, 0.0],
        [-24.0, -80.0],
        [-16.0, -170.0],
    ];
    let mut p = Pattern::new(5.0, 0.6).paper(pts);
    for k in 0..6 {
        let y = -200.0 - k as f32 * 70.0;
        p = p.moon(crescent([0.0, y], 4.5, 2.6, 1.2 + k as f32 * 0.6));
    }
    p
}

fn stilt_palm() -> Pattern {
    // Socratea's trunk standing on a cone of stilt roots, a crown of fronds high up
    let mut p = Pattern::new(4.0, 0.4).paper(strip([0.0, -40.0], [4.0, -560.0], 11.0, 9.0));
    for k in 0..7 {
        let x = (k as f32 - 3.0) * 11.0;
        p = p.paper(strip(
            [x * 0.3, -46.0 - (k % 3) as f32 * 6.0],
            [x, 0.0],
            3.2,
            2.6,
        ));
    }
    for k in 0..5u32 {
        let a = -2.6 + k as f32 * 0.55;
        let (s, c) = a.sin_cos();
        let tip = [4.0 + c * 120.0, -540.0 + s * 90.0];
        p = p.paper(smooth(
            &[
                [4.0, -556.0],
                [tip[0] * 0.6 + 2.0, tip[1] - 12.0],
                tip,
                [tip[0] * 0.6 + 2.0, tip[1] + 6.0],
            ],
            3,
        ));
    }
    p
}

fn fern(len: f32) -> Pattern {
    // a frond: a curved rachis and pinnae cut as a sawtooth down each side
    let mut p = Pattern::new(1.2, 0.15).paper(strip([0.0, 0.0], [len * 0.3, -len], 1.6, 0.8));
    for k in 1..12 {
        let u = k as f32 / 12.0;
        let c = [len * 0.3 * u * u, -len * u];
        let pl = len * 0.28 * (1.0 - u * 0.8);
        p = p.paper(ellipse(
            [c[0] - pl * 0.5, c[1] + 1.0],
            [pl * 0.5, 1.8],
            0.35,
            8,
        ));
        p = p.paper(ellipse(
            [c[0] + pl * 0.5, c[1] + 1.0],
            [pl * 0.5, 1.8],
            -0.35,
            8,
        ));
    }
    p
}

fn heli_leaf() -> Pattern {
    // a banana-like heliconia leaf on its long stalk, torn along its side as they are
    let mut p = Pattern::new(2.5, 0.25).paper(strip([0.0, 0.0], [6.0, -90.0], 3.0, 2.2));
    let blade = smooth(
        &[
            [6.0, -88.0],
            [40.0, -120.0],
            [76.0, -150.0],
            [42.0, -138.0],
            [10.0, -106.0],
        ],
        4,
    );
    p = p.paper(blade);
    for k in 0..4 {
        let u = 0.25 + k as f32 * 0.17;
        let a = [6.0 + 70.0 * u, -88.0 - 62.0 * u];
        p = p.hole(strip(a, [a[0] - 3.0, a[1] + 11.0], 0.9, 0.5));
    }
    p
}

fn heliconia() -> Pattern {
    // the hanging inflorescence: bracts like boat-shaped beaks zigzagging up a stalk
    let mut p = Pattern::new(1.0, 0.08).paper(strip([0.0, 26.0], [0.0, -64.0], 1.8, 1.4));
    for k in 0..5u32 {
        let y = -8.0 - k as f32 * 12.0;
        let side = if k.is_multiple_of(2) { 1.0 } else { -1.0 };
        let sz = 1.0 - k as f32 * 0.12;
        let pts = vec![
            [0.0, y + 3.0],
            [side * 15.0 * sz, y - 6.0 * sz],
            [side * 17.0 * sz, y - 9.0 * sz],
            [side * 4.0, y - 4.0],
        ];
        p = p.paper(pts);
    }
    p
}

fn heli_tips() -> Pattern {
    let mut p = Pattern::new(0.0, 0.0);
    for k in 0..5u32 {
        let y = -8.0 - k as f32 * 12.0;
        let side = if k.is_multiple_of(2) { 1.0 } else { -1.0 };
        let sz = 1.0 - k as f32 * 0.12;
        p = p.paper(disc([side * 15.5 * sz, y - 7.5 * sz], 1.6, 8));
    }
    p
}

fn garden() -> Pattern {
    // the fungus garden: a sponge of leaf pulp and fungus, cut through with holes like a window flower
    let body = ellipse([0.0, 0.0], [58.0, 21.0], 0.0, 30);
    let mut p = Pattern::new(1.6, 0.2).paper(body);
    let mut rng = Rng(0x6a2d);
    for _ in 0..34 {
        let a = rng.range(0.0, std::f32::consts::TAU);
        let r = rng.f().sqrt();
        let c = [a.cos() * r * 50.0, a.sin() * r * 16.0];
        if rng.f() < 0.5 {
            p = p.hole(disc(c, rng.range(1.2, 2.8), 10));
        } else {
            p = p.moon(crescent(c, rng.range(2.0, 3.4), 1.2, rng.range(0.0, 6.0)));
        }
    }
    p
}

fn mound() -> Pattern {
    // the dug soil heaped round the mouth, a low crater with the hole in it
    let mut pts = Vec::new();
    for i in 0..=16 {
        let u = i as f32 / 16.0;
        let x = -70.0 + 140.0 * u;
        let y = -14.0 * (u * std::f32::consts::PI).sin() - 2.0 * (u * 31.0).sin();
        pts.push([x, y]);
    }
    pts.push([70.0, 3.0]);
    pts.push([-70.0, 3.0]);
    Pattern::new(2.0, 0.3)
        .paper(pts)
        .hole(ellipse([0.0, -2.0], [7.0, 4.5], 0.0, 12))
}

fn branch(len: f32, wid: f32, grain: u32) -> Pattern {
    // a fallen branch: its top edge the trail's line, bark ridged underneath, a knot or two, a stub
    let mut rng = Rng(0xb7a7 ^ grain as u64);
    let mut pts = vec![[0.0, 0.0]];
    let n = (len / 8.0) as usize;
    for i in 1..n {
        pts.push([len * i as f32 / n as f32, rng.range(-0.4, 0.4)]);
    }
    pts.push([len + 4.0, 0.5]);
    for i in (0..=n).rev() {
        let u = i as f32 / n as f32;
        let w = wid * (1.0 - 0.25 * u) + rng.range(-1.0, 1.0);
        pts.push([len * u, w]);
    }
    let mut p = Pattern::new(2.0, 0.25).paper(pts);
    // a broken stub of a twig hanging under
    p = p.paper(strip(
        [len * 0.62, wid * 0.7],
        [len * 0.62 + 10.0, wid + 14.0],
        3.2,
        2.0,
    ));
    for k in 0..(len / 40.0) as usize {
        let x = 20.0 + k as f32 * 40.0 + rng.range(-8.0, 8.0);
        p = p.moon(crescent([x, wid * 0.55], 2.4, 1.3, rng.range(0.0, 6.0)));
        p = p.hole(strip(
            [x + 9.0, wid * 0.35],
            [x + 20.0, wid * 0.42],
            0.6,
            0.4,
        ));
    }
    p
}

fn dead_leaf(len: f32) -> Pattern {
    let blade = smooth(
        &[
            [0.0, 0.0],
            [len * 0.5, -len * 0.22],
            [len, 0.0],
            [len * 0.5, len * 0.2],
        ],
        3,
    );
    Pattern::new(1.0, 0.12)
        .paper(blade)
        .hole(strip([len * 0.12, 0.0], [len * 0.85, 0.0], 0.5, 0.3))
}

fn glass_leaf() -> Pattern {
    // a big philodendron leaf in front of everything, cut with its fenestrations
    let blade = smooth(
        &[
            [0.0, 0.0],
            [60.0, -50.0],
            [140.0, -40.0],
            [190.0, 0.0],
            [140.0, 42.0],
            [60.0, 50.0],
        ],
        5,
    );
    let mut p = Pattern::new(3.0, 0.4).paper(blade);
    for k in 0..5u32 {
        let x = 40.0 + k as f32 * 28.0;
        p = p.hole(ellipse([x, -22.0], [7.0, 3.0], -0.5, 10));
        p = p.hole(ellipse([x, 22.0], [7.0, 3.0], 0.5, 10));
    }
    p.hole(strip([10.0, 0.0], [175.0, 0.0], 1.6, 0.8))
}

fn liana(len: f32, seed: u32) -> Pattern {
    // a woody vine hanging from the canopy, swinging gently out of true, with a loop near its foot
    let mut rng = Rng(0x11a ^ seed as u64);
    let mut p = Pattern::new(2.0, 0.2);
    let mut a = [0.0, 0.0];
    let n = 14;
    for i in 1..=n {
        let u = i as f32 / n as f32;
        let b = [
            12.0 * (u * 5.0 + seed as f32).sin() + rng.range(-2.0, 2.0),
            len * u,
        ];
        p = p.paper(strip(a, b, 3.4 - u, 3.2 - u));
        a = b;
    }
    let c = [a[0] + 10.0, a[1] - 14.0];
    p.paper(ellipse(c, [12.0, 16.0], 0.3, 18))
        .hole(ellipse(c, [9.4, 13.4], 0.3, 18))
}

fn bromeliad() -> Pattern {
    // an epiphyte's rosette of strap leaves, sitting in a fork of the trunk
    let mut p = Pattern::new(1.0, 0.1);
    for k in 0..9 {
        let a = -std::f32::consts::PI * (0.08 + 0.84 * k as f32 / 8.0);
        let l = 26.0 - (k as f32 - 4.0).abs() * 2.5;
        let (s, c) = a.sin_cos();
        p = p.paper(strip([c * 2.0, 0.0], [c * l, s * l * 0.8], 4.0, 1.0));
    }
    p
}

fn bract() -> Pattern {
    // its red heart (a Guzmania's bracts)
    let mut p = Pattern::new(0.6, 0.05);
    for k in 0..5u32 {
        let a = -std::f32::consts::PI * (0.3 + 0.4 * k as f32 / 4.0);
        let (s, c) = a.sin_cos();
        p = p.paper(strip([0.0, -1.0], [c * 9.0, s * 11.0], 3.0, 0.8));
    }
    p
}

fn heart_leaf(l: f32) -> Pattern {
    let blade = smooth(
        &[
            [0.0, 0.0],
            [l * 0.3, -l * 0.45],
            [l * 0.8, -l * 0.3],
            [l, 0.0],
            [l * 0.8, l * 0.3],
            [l * 0.3, l * 0.45],
        ],
        4,
    );
    Pattern::new(1.2, 0.1)
        .paper(blade)
        .moon(crescent([l * 0.45, 0.0], l * 0.12, l * 0.07, 0.0))
}
