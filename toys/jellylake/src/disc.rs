//! The glass disc, painted the way Muybridge's zoopraxiscope discs were (SOURCES.md): a sequence of
//! photographs of one animal through one cycle of its motion, each traced onto the glass "elongated ... to
//! compensate the distortion of the projection", as an outline (Faber's discs of 1892–94), then coloured by
//! hand in transparent paint, the figures round the disc in rings, heads to the rim.
//!
//! The "photographs" here are of a model medusa (`photo`): a golden jellyfish's bell contracting and
//! relaxing over its oral arms, or a moon jelly's flatter one, as a grid of labels (bell, the cavity seen
//! through it, the oral disc, the arms). The tracer follows each label's edge (`trace::contours`) and draws
//! it on the disc, stretched along the disc's turn by `STRETCH`, with an unsteady pen; then a colourist lays
//! a wash in each region, a little off the line.
//!
//! Every ring has twelve places (one turn of the disc, twelve flashes of the shutter), so a ring's cycle
//! is twelve drawings, or six drawn twice, or four drawn three times: the medium's own way to make small
//! jellies pulse twice or three times as fast as big ones (in the lake a 4 cm bell pulses about twice as
//! fast as a 12 cm one: Dawson & Hamner 2003, table 3).

use crate::trace::{self, fbm, hash, noise2, Glass};

/// The disc's side in texels (a 16-inch disc).
pub const SIZE: usize = 2048;
/// Places round each ring: drawings a turn.
pub const SLOTS: usize = 12;
/// How much wider along the turn each figure is drawn than it is (the shutter's squash undoes it).
pub const STRETCH: f32 = 1.4;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Golden,
    Moon,
}

/// One ring of figures on the disc.
#[derive(Clone, Copy, Debug)]
pub struct Ring {
    pub kind: Kind,
    /// drawings in one cycle (12, 6, 4): the ring holds `SLOTS / phases` cycles
    pub phases: usize,
    /// the figures' feet, texels from the centre
    pub r_in: f32,
    /// texels a unit of the figure (a relaxed bell's radius)
    pub unit: f32,
    /// the figure's box in its own units: x from -half to half, y from y0 to y1 (up)
    pub half: f32,
    pub y0: f32,
    pub y1: f32,
}

pub const GOLDEN_BOX: (f32, f32, f32) = (1.25, -1.5, 0.95);
pub const MOON_BOX: (f32, f32, f32) = (1.3, -0.8, 0.7);

/// The disc's four rings, outermost first: big golden jellies (a cycle a turn), small ones (two), moon
/// jellies (one) and the smallest golden ones (three).
pub const RINGS: [Ring; 4] = [
    golden(12, 700.0, 114.0),
    golden(6, 470.0, 77.0),
    Ring {
        kind: Kind::Moon,
        phases: 12,
        r_in: 330.0,
        unit: 50.0,
        half: MOON_BOX.0,
        y0: MOON_BOX.1,
        y1: MOON_BOX.2,
    },
    golden(4, 200.0, 28.0),
];

const fn golden(phases: usize, r_in: f32, unit: f32) -> Ring {
    Ring {
        kind: Kind::Golden,
        phases,
        r_in,
        unit,
        half: GOLDEN_BOX.0,
        y0: GOLDEN_BOX.1,
        y1: GOLDEN_BOX.2,
    }
}

/// The photograph's labels.
pub const WATER: u8 = 0;
pub const BELL: u8 = 1;
pub const CAVITY: u8 = 2;
pub const ARM: u8 = 3;
pub const DISC: u8 = 4;
pub const GONAD: u8 = 5;

/// How far into its contraction a bell is at `p` (0..1 of a pulse): quick to close, slow to open.
pub fn contraction(p: f32) -> f32 {
    let p = p.rem_euclid(1.0);
    if p < 0.3 {
        let u = p / 0.3;
        u * u * (3.0 - 2.0 * u)
    } else {
        let u = (p - 0.3) / 0.7;
        1.0 - u * u * (3.0 - 2.0 * u)
    }
}

/// What a photograph of a golden jellyfish at phase `p` shows at (x, y) (units of its bell's radius, y up,
/// the bell's margin at y = 0): a deep dome of a bell, and under it the mass of its eight frilled oral arms.
pub fn golden_at(p: f32, x: f32, y: f32) -> u8 {
    let c = contraction(p);
    let (a, h) = (1.0 - 0.38 * c, 0.68 + 0.36 * c);
    let outer = (x / a).abs().powf(2.3) + (y / h).abs().powf(2.0);
    // the margin's lappets hang a little below the rim, curling in as the bell closes
    let scallop = 0.035 * (x * 31.0).sin().abs();
    let rim = (0.07 + 0.06 * c) - scallop;
    let lip =
        y < 0.0 && y > -rim && x.abs() > a * (0.8 - 0.1 * c) && x.abs() < a * (1.0 - 0.06 * c);
    if (y >= 0.0 && outer <= 1.0) || lip {
        let (ia, ih) = (a - 0.12, h - 0.26);
        if y >= 0.0 && (x / ia).abs().powf(2.3) + (y / ih).powi(2) <= 1.0 {
            return CAVITY;
        }
        return BELL;
    }
    // the oral disc the arms hang from
    if (x / 0.3).powi(2) + ((y + 0.04) / 0.09).powi(2) <= 1.0 {
        return DISC;
    }
    golden_arms(p, c, x, y)
}

/// The oral arms seen from the side: six of the eight, each a chain of frilled lobes (the three-winged
/// arms' crinkled edges), swinging a beat behind the bell; the lobes alternate labels so the tracer draws
/// their edges where they overlap.
fn golden_arms(p: f32, c: f32, x: f32, y: f32) -> u8 {
    if y > 0.0 || y < -1.45 || x.abs() > 0.9 {
        return WATER;
    }
    let sway = 0.08 * (std::f32::consts::TAU * (p - 0.25)).sin();
    let mut hit = WATER;
    for i in 0..6 {
        let fi = i as f32;
        let root = [-0.3 + 0.12 * fi, -0.1];
        let spread = (fi - 2.5) * 0.085 * (1.0 + 0.7 * (1.0 - c)) + sway * (0.6 + 0.2 * fi);
        let len = (0.92 + 0.12 * (fi * 2.1).sin()) * (1.0 - 0.12 * c);
        let dir = [spread.sin(), -spread.cos()];
        // far from this arm's line: none of its lobes
        let q = [x - root[0], y - root[1]];
        let along = (q[0] * dir[0] + q[1] * dir[1]).clamp(0.0, len);
        let off = [q[0] - dir[0] * along, q[1] - dir[1] * along];
        if off[0] * off[0] + off[1] * off[1] > 0.04 {
            continue;
        }
        for k in 0..11 {
            let s = k as f32 / 10.0;
            let wig = 0.035 * (fi * 1.9 + s * 9.0).sin();
            let cx = root[0] + dir[0] * len * s - dir[1] * wig;
            let cy = root[1] + dir[1] * len * s + dir[0] * wig;
            let r = 0.115 * (1.0 - 0.6 * s) + 0.02 * hash(i as u32 + 3, k);
            let (dx, dy) = (x - cx, y - cy);
            let d2 = dx * dx + dy * dy;
            if d2 > (r * 1.15).powi(2) {
                continue;
            }
            let frill = 1.0 + 0.15 * (5.0 * dy.atan2(dx) + fi * 1.3 + k as f32).sin();
            if d2 <= (r * frill).powi(2) {
                hit = if i % 2 == 0 { ARM } else { DISC };
            }
        }
    }
    hit
}

/// A moon jelly (Aurelia) at phase `p`: a shallow dome with a fringe of fine tentacles, its four
/// horseshoe gonads seen through it, four frilled mouth arms trailing under it.
pub fn moon_at(p: f32, x: f32, y: f32) -> u8 {
    let c = contraction(p) * 0.8;
    let (a, h) = (1.05 - 0.18 * c, 0.6 + 0.16 * c);
    let outer = (x / a).abs().powf(2.2) + (y / h).powi(2);
    if y >= -0.03 && outer <= 1.0 {
        // (the four horseshoe gonads are left off: side-on, any marks there read as a face)
        return BELL;
    }
    // the fringe of fine tentacles round the rim: too fine to draw one by one, a short curtain with a
    // ragged hem, swept back as the bell closes
    let hem = 0.03 + 0.03 * (1.0 - c) + 0.02 * (x * 37.0).sin().abs();
    if y < 0.0 && y > -hem && x.abs() < a * 0.98 {
        return ARM;
    }
    // the four short mouth arms, hanging together from the middle in one frilled bundle
    let sway = 0.05 * (std::f32::consts::TAU * (p - 0.2)).sin() * -y;
    for side in [-1.0f32, 1.0] {
        let cx = sway + side * (0.07 - 0.1 * y);
        let w = 0.07 * (1.0 + y * 1.2) + 0.03 * (y * 28.0 + side).sin().abs();
        if y < 0.0 && y > -0.6 && (x - cx).abs() < w.max(0.0) {
            return ARM;
        }
    }
    WATER
}

/// The photograph of ring `ring`'s figure at phase `p`: labels on a grid `unit` texels a unit, top row
/// first, and its size.
pub fn photo(ring: &Ring, p: f32) -> (Vec<u8>, usize, usize) {
    let (gw, gh) = photo_size(ring);
    let mut l = vec![WATER; gw * gh];
    photo_rows(ring, p, &mut l, 0..gh);
    (l, gw, gh)
}

/// The photograph's grid: its width and height.
fn photo_size(ring: &Ring) -> (usize, usize) {
    let gw = (ring.half * 2.0 * ring.unit).ceil() as usize;
    let gh = ((ring.y1 - ring.y0) * ring.unit).ceil() as usize;
    (gw, gh)
}

/// Rows `rows` of the photograph into `l` (`photo`'s grid).
fn photo_rows(ring: &Ring, p: f32, l: &mut [u8], rows: std::ops::Range<usize>) {
    let (gw, _) = photo_size(ring);
    for gy in rows {
        let y = ring.y1 - (gy as f32 + 0.5) / ring.unit;
        for gx in 0..gw {
            let x = -ring.half + (gx as f32 + 0.5) / ring.unit;
            l[gy * gw + gx] = match ring.kind {
                Kind::Golden => golden_at(p, x, y),
                Kind::Moon => moon_at(p, x, y),
            };
        }
    }
}

/// Where a slot's figure lies on the disc: its angle (texture coordinates, y down), the direction out to
/// the rim and along the turn.
pub fn slot_frame(slot: usize) -> ([f32; 2], [f32; 2]) {
    let a = -std::f32::consts::FRAC_PI_2 + std::f32::consts::TAU * slot as f32 / SLOTS as f32;
    let out = [a.cos(), a.sin()];
    (out, [-out[1], out[0]])
}

/// A point of a figure (its own units) on the disc (texels).
fn to_disc(ring: &Ring, slot: usize, x: f32, y: f32) -> [f32; 2] {
    let (out, along) = slot_frame(slot);
    let c = SIZE as f32 * 0.5;
    let rho = ring.r_in + (y - ring.y0) * ring.unit;
    let t = x * STRETCH * ring.unit;
    [
        c + out[0] * rho + along[0] * t,
        c + out[1] * rho + along[1] * t,
    ]
}

/// The colourist's palette: the transparent colour a region takes, and how strongly.
fn wash(kind: Kind, label: u8) -> Option<([f32; 3], f32)> {
    match (kind, label) {
        (Kind::Golden, BELL) => Some(([1.0, 0.78, 0.3], 0.66)),
        (Kind::Golden, CAVITY) => Some(([1.0, 0.84, 0.42], 0.35)),
        (Kind::Golden, DISC) => Some(([0.9, 0.58, 0.2], 0.7)),
        (Kind::Golden, ARM) => Some(([0.94, 0.66, 0.26], 0.72)),
        (Kind::Moon, BELL) => Some(([0.82, 0.88, 0.97], 0.4)),
        (Kind::Moon, GONAD) => Some(([0.84, 0.7, 0.88], 0.4)),
        (Kind::Moon, ARM) => Some(([0.84, 0.86, 0.95], 0.5)),
        _ => None,
    }
}

const INK: [f32; 3] = [0.16, 0.1, 0.07];

/// Paints one slot's figure onto the disc: the wash first, a little off register, then the traced line.
pub fn paint_slot(glass: &mut Glass, ring_i: usize, slot: usize) {
    let ring = &RINGS[ring_i];
    let p = (slot % ring.phases) as f32 / ring.phases as f32;
    let (labels, gw, gh) = photo(ring, p);
    let seed = slot_seed(ring_i, slot);
    colour(glass, ring, slot, &labels, gw, gh, seed, (0, 1));
    for part in 0..OUTLINE_PARTS {
        outline(glass, ring, slot, &labels, gw, gh, seed, part);
    }
}

/// A slot's seed for its hand's unevenness.
fn slot_seed(ring_i: usize, slot: usize) -> u32 {
    (ring_i as u32 * 97 + slot as u32 + 1).wrapping_mul(2_654_435_761)
}

/// The hand colouring: each region's wash, laid slightly off the photograph's edges (the colourist's
/// register), uneven where the brush was loaded, pooled darker at its edges, a brush stroke's streak. Band
/// `band.0` of `band.1` of the figure's rows, so it can be laid in slices.
#[allow(clippy::too_many_arguments)] // the figure's photograph and where it goes, and the band
fn colour(
    glass: &mut Glass,
    ring: &Ring,
    slot: usize,
    labels: &[u8],
    gw: usize,
    gh: usize,
    seed: u32,
    band: (usize, usize),
) {
    let (out, along) = slot_frame(slot);
    let c = SIZE as f32 * 0.5;
    let off = [
        (hash(seed, 1) - 0.5) * 2.4 / ring.unit,
        (hash(seed, 2) - 0.5) * 2.4 / ring.unit,
    ];
    let corners = [
        to_disc(ring, slot, -ring.half, ring.y0),
        to_disc(ring, slot, ring.half, ring.y0),
        to_disc(ring, slot, -ring.half, ring.y1),
        to_disc(ring, slot, ring.half, ring.y1),
    ];
    let (x0, x1, y0, y1) = bounds(&corners);
    let label_at = |x: f32, y: f32| -> u8 {
        let gx = ((x + ring.half) * ring.unit) as isize;
        let gy = ((ring.y1 - y) * ring.unit) as isize;
        if gx < 0 || gy < 0 || gx >= gw as isize || gy >= gh as isize {
            WATER
        } else {
            labels[gy as usize * gw + gx as usize]
        }
    };
    let edge = 2.2 / ring.unit;
    let rows = y0 + (y1 - y0) * band.0 / band.1..y0 + (y1 - y0) * (band.0 + 1) / band.1;
    for py in rows {
        for px in x0..x1 {
            let d = [px as f32 + 0.5 - c, py as f32 + 0.5 - c];
            let rho = d[0] * out[0] + d[1] * out[1];
            let t = d[0] * along[0] + d[1] * along[1];
            let x = t / (STRETCH * ring.unit) + off[0];
            let y = (rho - ring.r_in) / ring.unit + ring.y0 + off[1];
            let l = label_at(x, y);
            let Some((col, a)) = wash(ring.kind, l) else {
                continue;
            };
            // pooled at the region's edge: a neighbour a little way off is another region
            let pooled = [(edge, 0.0), (-edge, 0.0), (0.0, edge), (0.0, -edge)]
                .iter()
                .any(|o| label_at(x + o.0, y + o.1) != l);
            let load = 0.82 + 0.3 * fbm(seed, x * 3.0, y * 3.0);
            let streak = 0.94 + 0.1 * noise2(seed ^ 0x33, x * 2.0, y * 22.0);
            let a = a * load * streak * if pooled { 1.18 } else { 1.0 };
            glass.lay(px, py, col, a);
        }
    }
}

/// The tracer: every edge between regions in the photograph, drawn on the disc stretched along the turn,
/// with a pen that wavers a little (each drawing traced anew, so the line shimmers as the disc turns). Part
/// `part` of `OUTLINE_PARTS`, so it can be drawn in slices: the edges of each of three regions, then the canals.
#[allow(clippy::too_many_arguments)] // the figure's photograph and where it goes, as `colour` takes them, and the part
fn outline(
    glass: &mut Glass,
    ring: &Ring,
    slot: usize,
    labels: &[u8],
    gw: usize,
    gh: usize,
    seed: u32,
    part: usize,
) {
    let width = (ring.unit / 48.0).clamp(1.0, 2.4);
    let regions: [&dyn Fn(u8) -> bool; 3] = [&|v| v != WATER, &|v| v == CAVITY, &|v| v == DISC];
    if let Some(inside) = regions.get(part) {
        let k = part;
        for (j, line) in trace::contours(labels, gw, gh, inside).iter().enumerate() {
            if line.len() < 6 {
                continue;
            }
            let line = trace::ease(&trace::simplify(line, 0.6));
            let s = seed ^ ((k as u32) << 8 | j as u32);
            let drawn: Vec<[f32; 2]> = line
                .iter()
                .enumerate()
                .map(|(i, g)| {
                    let x = -ring.half + g[0] / ring.unit;
                    let y = ring.y1 - g[1] / ring.unit;
                    let wob = 0.7 / ring.unit;
                    let u = i as f32 * 0.15;
                    to_disc(
                        ring,
                        slot,
                        x + wob * trace::smooth_noise(s, u),
                        y + wob * trace::smooth_noise(s ^ 0x77, u),
                    )
                })
                .collect();
            let w = if k == 0 { width } else { width * 0.7 };
            glass.pen(&drawn, w, INK, s);
        }
    } else if ring.kind == Kind::Golden {
        canals(glass, ring, slot, seed, width);
    }
}

/// The bell's radial canals, a few fine strokes from the top to the rim.
fn canals(glass: &mut Glass, ring: &Ring, slot: usize, seed: u32, width: f32) {
    let p = (slot % ring.phases) as f32 / ring.phases as f32;
    let c = contraction(p);
    let (a, h) = (1.0 - 0.22 * c, 0.62 + 0.2 * c);
    for k in -2..=2 {
        let phi = k as f32 * 0.42 + 0.1 * hash(seed, k + 9);
        let pts: Vec<[f32; 2]> = (0..=10)
            .map(|i| {
                let u = i as f32 / 10.0 * std::f32::consts::FRAC_PI_2;
                to_disc(
                    ring,
                    slot,
                    a * 0.9 * phi.sin() * u.sin(),
                    (h - 0.04) * u.cos(),
                )
            })
            .collect();
        for w in pts.windows(2) {
            glass.segment(w[0], w[1], width * 0.5, INK, 0.3);
        }
    }
}

fn bounds(p: &[[f32; 2]]) -> (usize, usize, usize, usize) {
    let mut b = [f32::MAX, f32::MIN, f32::MAX, f32::MIN];
    for q in p {
        b[0] = b[0].min(q[0]);
        b[1] = b[1].max(q[0]);
        b[2] = b[2].min(q[1]);
        b[3] = b[3].max(q[1]);
    }
    let clampu = |v: f32| v.clamp(0.0, SIZE as f32) as usize;
    (
        clampu(b[0] - 3.0),
        clampu(b[1] + 3.0),
        clampu(b[2] - 3.0),
        clampu(b[3] + 3.0),
    )
}

/// The disc's own furniture, for whoever holds it: the ochre centre with its number, the paper binding at
/// the rim, a few motes of dust in the varnish. None of it is in the gate when it projects.
pub fn furnish(glass: &mut Glass, rows: std::ops::Range<usize>) {
    let c = SIZE as f32 * 0.5;
    for y in rows {
        for x in 0..SIZE {
            let r = ((x as f32 + 0.5 - c).powi(2) + (y as f32 + 0.5 - c).powi(2)).sqrt();
            if r < 175.0 {
                let n = fbm(5, x as f32 / 40.0, y as f32 / 40.0);
                glass.lay(x, y, [0.78, 0.52, 0.22], 0.75 + 0.2 * n);
            } else if r > 1000.0 {
                glass.lay(x, y, [0.12, 0.08, 0.06], 0.95);
            }
        }
    }
}

/// The disc's painting as RGBA8 (transmittance; alpha unused).
pub fn rgba(glass: &Glass) -> Vec<u8> {
    let mut v = Vec::with_capacity(glass.t.len() * 4);
    rgba_rows(glass, 0..glass.h, &mut v);
    v
}

/// Rows `rows` of a glass as RGBA8 onto the end of `v` (`rgba` a band at a time, for the warm slices).
pub fn rgba_rows(glass: &Glass, rows: std::ops::Range<usize>, v: &mut Vec<u8>) {
    for t in &glass.t[rows.start * glass.w..rows.end * glass.w] {
        v.extend_from_slice(&[
            (t[0].clamp(0.0, 1.0) * 255.0) as u8,
            (t[1].clamp(0.0, 1.0) * 255.0) as u8,
            (t[2].clamp(0.0, 1.0) * 255.0) as u8,
            255,
        ]);
    }
}

/// The painting, a slot at a time (the toy's warm slices): true when every figure is on the glass, the
/// furniture laid and the glass read out as RGBA8 (`rgba`), each of the last two in bands so no slice is long.
pub struct Painting {
    pub glass: Glass,
    /// The finished glass as RGBA8, filled band by band once the painting is done.
    pub rgba: Vec<u8>,
    next: usize,
    /// The slot being painted's photograph (its labels, width, height), kept between its slices.
    photo: Option<(Vec<u8>, usize, usize)>,
}

impl Default for Painting {
    fn default() -> Self {
        Painting {
            glass: Glass::clear(SIZE, SIZE),
            rgba: Vec::new(),
            next: 0,
            photo: None,
        }
    }
}

/// Slices a slot's figure is painted in (`Painting::step`): its photograph in bands, its colour in bands,
/// its outline in parts.
const PHOTO_BANDS: usize = 32;
const COLOUR_BANDS: usize = 8;
const OUTLINE_PARTS: usize = 4;
const PARTS: usize = PHOTO_BANDS + COLOUR_BANDS + OUTLINE_PARTS;

/// Bands the furniture and the read-out are each done in.
const BANDS: usize = 128;

impl Painting {
    /// Total slices: every slot of every ring in `PARTS` (ring 0's photograph and colouring in one slice were
    /// 11 ms here, the photograph alone 9; in halves, its colour and outline were still up to 8.5 ms, long
    /// enough to hold Terra's frames past their budget while it warmed), then the furniture's bands, then the
    /// read-out's.
    pub const SLICES: usize = PARTS * RINGS.len() * SLOTS + 2 * BANDS;

    pub fn step(&mut self) -> bool {
        let slots = PARTS * RINGS.len() * SLOTS;
        let band = |i: usize| i * SIZE / BANDS..(i + 1) * SIZE / BANDS;
        if self.next < slots {
            let k = self.next / PARTS;
            let (ring_i, slot) = (k / SLOTS, k % SLOTS);
            let ring = &RINGS[ring_i];
            let seed = slot_seed(ring_i, slot);
            let p = (slot % ring.phases) as f32 / ring.phases as f32;
            let part = self.next % PARTS;
            if part == 0 {
                let (gw, gh) = photo_size(ring);
                self.photo = Some((vec![WATER; gw * gh], gw, gh));
            }
            if let Some((labels, gw, gh)) = self.photo.as_mut() {
                let (gw, gh) = (*gw, *gh);
                if part < PHOTO_BANDS {
                    let rows = gh * part / PHOTO_BANDS..gh * (part + 1) / PHOTO_BANDS;
                    photo_rows(ring, p, labels, rows);
                } else if part < PHOTO_BANDS + COLOUR_BANDS {
                    let band = (part - PHOTO_BANDS, COLOUR_BANDS);
                    colour(&mut self.glass, ring, slot, labels, gw, gh, seed, band);
                } else {
                    let o = part - PHOTO_BANDS - COLOUR_BANDS;
                    outline(&mut self.glass, ring, slot, labels, gw, gh, seed, o);
                }
            }
            if part == PARTS - 1 {
                self.photo = None;
            }
        } else if self.next < slots + BANDS {
            furnish(&mut self.glass, band(self.next - slots));
        } else if self.next < Self::SLICES {
            if self.rgba.capacity() == 0 {
                self.rgba.reserve_exact(SIZE * SIZE * 4);
            }
            rgba_rows(&self.glass, band(self.next - slots - BANDS), &mut self.rgba);
        }
        self.next += 1;
        self.next >= Self::SLICES
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rings_fit_their_turn_and_each_other() {
        for (i, r) in RINGS.iter().enumerate() {
            let outer = r.r_in + (r.y1 - r.y0) * r.unit;
            assert!(outer < 1000.0, "ring {i} past the rim");
            if i > 0 {
                assert!(outer < RINGS[i - 1].r_in, "ring {i} overlaps");
            }
            let mid = (r.r_in + outer) * 0.5;
            let arc = std::f32::consts::TAU * mid / SLOTS as f32;
            assert!(
                r.half * 2.0 * STRETCH * r.unit < arc,
                "ring {i} figures touch"
            );
            assert_eq!(SLOTS % r.phases, 0);
        }
    }

    /// The disc painted in its warm slices is the disc painted a figure at a time, whole: slicing moves
    /// where the work falls, never the picture.
    #[test]
    fn the_disc_in_slices_is_the_disc_painted_whole() {
        let mut sliced = Painting::default();
        while !sliced.step() {}
        let mut whole = Glass::clear(SIZE, SIZE);
        for ring_i in 0..RINGS.len() {
            for slot in 0..SLOTS {
                paint_slot(&mut whole, ring_i, slot);
            }
        }
        furnish(&mut whole, 0..SIZE);
        assert_eq!(sliced.rgba, rgba(&whole));
    }

    #[test]
    fn a_bell_closes_and_opens() {
        assert!(contraction(0.0) < 0.01 && contraction(0.3) > 0.99 && contraction(0.99) < 0.01);
        assert_eq!(golden_at(0.0, 0.0, 0.3), CAVITY);
        assert_ne!(golden_at(0.0, 0.0, -0.5), WATER);
    }
}
