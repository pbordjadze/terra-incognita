//! The printer of one picture: adinkra printed on cotton as it is at Ntonso. Every mark goes into the ink
//! layer as the kit's painter's shapes, its channels not colours but what the cloth takes: red the badie dye
//! laid down, green how wet it still is, blue a dry stamp's dent (no dye). The cloth's shader (cloth.wgsl)
//! turns that into dye soaked into thread.
//!
//! Two tools, as the printers use them:
//! - the comb (`comb`): tangs wrapped in cord, dipped in the dye and pulled freehand across the cloth, so
//!   each pull lays parallel lines (the 1817 cloth's grid is triple lines) that wander a little, start wet
//!   and run dry until the comb is dipped again;
//! - the calabash stamp (`Stamp`): a symbol carved in relief on a piece of gourd, its curved face rocked
//!   from one edge to the other, so one side of each print takes more dye than the other, and each print
//!   sits a little differently from the last.
//!
//! The picture is printed again from nothing a dozen times a second, so it is never quite the same twice.

use toy_kit::paint::Painter;

/// A small, fast, seeded random source (so a picture is the same print however often it's drawn).
#[derive(Clone)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }
    pub fn unit(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    /// −1..1
    pub fn signed(&mut self) -> f64 {
        self.unit() * 2.0 - 1.0
    }
}

/// A seed for one thing (a line, a stamp) that stays the same from print to print.
pub fn hash(a: u64, b: u64) -> u64 {
    let mut x = a.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ b.wrapping_add(0x632B_E59B_D9B4_E019);
    x ^= x >> 31;
    x = x.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x ^ (x >> 29)
}

/// Where the cloth's points (the board's frame: x across from the south player's left, y up from their edge,
/// in points) land on the screen, in pixels.
#[derive(Clone, Copy, Debug)]
pub struct Place {
    /// pixel = o + x * ex + y * ey
    pub o: [f64; 2],
    pub ex: [f64; 2],
    pub ey: [f64; 2],
}

impl Place {
    pub fn px(&self, q: [f64; 2]) -> [f32; 2] {
        [
            (self.o[0] + q[0] * self.ex[0] + q[1] * self.ey[0]) as f32,
            (self.o[1] + q[0] * self.ex[1] + q[1] * self.ey[1]) as f32,
        ]
    }
    /// Pixels a point.
    pub fn scale(&self) -> f64 {
        self.ex[0].hypot(self.ex[1])
    }
}

/// One shape of a carved stamp, in the stamp's own frame (x across, y up, the stamp's face about −1..1).
#[derive(Clone, Copy, Debug)]
pub enum Cut {
    /// A raised disc.
    Disc([f64; 2], f64),
    /// A raised ring: centre, radius, width.
    Ring([f64; 2], f64, f64),
    /// A raised bar: ends, half-width.
    Bar([f64; 2], [f64; 2], f64),
    /// Cut away: a disc of the face carved out after the rest (no dye).
    Hole([f64; 2], f64),
}

/// The printer: the painter its shapes go to, the picture's random hand, and where the cloth is.
pub struct Printer<'a> {
    pub painter: &'a mut Painter,
    pub rng: Rng,
    pub place: Place,
    /// how far a print strays from where it's aimed (points)
    pub stray: f64,
    /// 0: Reduce Motion: each print lies where the last did
    pub drawing: u64,
}

/// How a stamp is pressed.
#[derive(Clone, Copy, Debug)]
pub struct Press {
    /// Its centre on the cloth (points, board frame).
    pub at: [f64; 2],
    /// Points from its middle to its face's edge.
    pub size: f64,
    /// Its turn on the cloth (radians, counter-clockwise in the board frame).
    pub turn: f64,
    /// How much dye it was dipped in (1 a fresh dip).
    pub dye: f64,
    /// How wet the print still is (1 just pressed).
    pub wet: f64,
    /// Its own identity, so it rocks the same way from print to print (with a little change each).
    pub id: u64,
}

impl<'a> Printer<'a> {
    pub fn new(painter: &'a mut Painter, place: Place, drawing: u64) -> Printer<'a> {
        Printer {
            painter,
            rng: Rng::new(drawing ^ 0x0A0D),
            place,
            stray: 0.35,
            drawing,
        }
    }

    /// Pixels a point.
    fn k(&self) -> f64 {
        self.place.scale()
    }

    /// The stamp pressed: each raised part dyed, heavier on the edge the rock began from and lighter at
    /// the far one, and its carved holes left bare.
    pub fn stamp(&mut self, cuts: &[Cut], p: Press) {
        let mut r = Rng::new(hash(p.id, self.drawing));
        let rock = Rng::new(p.id).unit() * std::f64::consts::TAU + r.signed() * 0.25;
        let (rc, rs) = (rock.cos(), rock.sin());
        let off = [r.signed() * self.stray, r.signed() * self.stray];
        let turn = p.turn + r.signed() * 0.025;
        let (c, s) = (turn.cos(), turn.sin());
        let at = |q: [f64; 2]| {
            [
                p.at[0] + off[0] + (q[0] * c - q[1] * s) * p.size,
                p.at[1] + off[1] + (q[0] * s + q[1] * c) * p.size,
            ]
        };
        let k = self.k();
        let soft = (0.6 * k) as f32;
        let ink = |q: [f64; 2], r: &mut Rng| {
            // rocked across the face: the first edge pressed twice, the far edge kissed
            let along = q[0] * rc + q[1] * rs;
            let d = p.dye * (0.86 + 0.2 * along + 0.06 * r.signed());
            [d.clamp(0.06, 1.0) as f32, p.wet as f32, 0.0, 1.0]
        };
        for cut in cuts {
            match *cut {
                Cut::Disc(q, rad) => {
                    let col = ink(q, &mut r);
                    let px = self.place.px(at(q));
                    self.painter.disc(px, (rad * p.size * k) as f32, soft, col);
                }
                Cut::Ring(q, rad, w) => {
                    let col = ink(q, &mut r);
                    let px = self.place.px(at(q));
                    let (rp, wp) = ((rad * p.size * k) as f32, (w * p.size * k) as f32);
                    self.painter.ring(px, rp, wp, soft, col);
                }
                Cut::Bar(a, b, w) => {
                    let mid = [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5];
                    let col = ink(mid, &mut r);
                    let (pa, pb) = (self.place.px(at(a)), self.place.px(at(b)));
                    self.painter
                        .line(pa, pb, (w * p.size * k) as f32, soft, col);
                }
                Cut::Hole(..) => {}
            }
        }
        for cut in cuts {
            if let Cut::Hole(q, rad) = *cut {
                let px = self.place.px(at(q));
                self.painter
                    .disc(px, (rad * p.size * k) as f32, soft, [0.0, 0.0, 0.0, 1.0]);
            }
        }
    }

    /// A dry stamp: the stamp pressed without dye to find its place, leaving only a dent in the cloth.
    pub fn dry(&mut self, cuts: &[Cut], at: [f64; 2], size: f64, turn: f64, depth: f64) {
        let (c, s) = (turn.cos(), turn.sin());
        let to = |q: [f64; 2]| {
            [
                at[0] + (q[0] * c - q[1] * s) * size,
                at[1] + (q[0] * s + q[1] * c) * size,
            ]
        };
        let k = self.k();
        let col = [0.0, 0.0, 1.0, depth.clamp(0.0, 1.0) as f32];
        for cut in cuts {
            match *cut {
                Cut::Disc(q, rad) => {
                    let px = self.place.px(to(q));
                    self.painter
                        .glow(px, px, (rad * size * k) as f32, (0.8 * k) as f32, col);
                }
                Cut::Ring(q, rad, w) => {
                    let px = self.place.px(to(q));
                    self.painter.glow_ring(
                        px,
                        (rad * size * k) as f32,
                        (w * size * k) as f32,
                        (0.8 * k) as f32,
                        col,
                    );
                }
                Cut::Bar(a, b, w) => {
                    let (pa, pb) = (self.place.px(to(a)), self.place.px(to(b)));
                    self.painter
                        .glow(pa, pb, (w * size * k) as f32, (0.8 * k) as f32, col);
                }
                Cut::Hole(..) => {}
            }
        }
    }

    /// One pull of the comb from `a` to `b` (points): `tangs` lines `gap` apart, each a little off true,
    /// dyed full where the pull starts and running dry, dipped again every `dip` points. `id` keeps the
    /// pull's wander from print to print.
    #[allow(clippy::too_many_arguments)] // (a pull of the comb is all of these at once)
    pub fn comb(
        &mut self,
        a: [f64; 2],
        b: [f64; 2],
        tangs: usize,
        gap: f64,
        width: f64,
        dip: f64,
        dye: f64,
        id: u64,
    ) {
        let len = (b[0] - a[0]).hypot(b[1] - a[1]);
        if len < 1e-6 {
            return;
        }
        let dir = [(b[0] - a[0]) / len, (b[1] - a[1]) / len];
        let nrm = [-dir[1], dir[0]];
        let k = self.k();
        let mut keep = Rng::new(id);
        // the hand's sway along the pull (the same each print), and this print's slight difference
        let phase = [
            keep.unit() * std::f64::consts::TAU,
            keep.unit() * std::f64::consts::TAU,
        ];
        let lean = keep.signed() * 0.6;
        let now = Rng::new(hash(id, self.drawing)).signed() * 0.25;
        let step = 2.5;
        let n = (len / step).ceil().max(1.0) as usize;
        let start_dip = keep.unit() * dip * 0.6;
        for t in 0..tangs {
            let side = (t as f64 - (tangs as f64 - 1.0) * 0.5) * gap;
            let mut prev: Option<[f32; 2]> = None;
            for i in 0..=n {
                let s = (i as f64 * step).min(len);
                let u = s / len;
                let sway = 0.55 * (s / 37.0 + phase[0]).sin()
                    + 0.3 * (s / 11.0 + phase[1]).sin()
                    + lean * u
                    + now;
                let q = [
                    a[0] + dir[0] * s + nrm[0] * (side + sway),
                    a[1] + dir[1] * s + nrm[1] * (side + sway),
                ];
                let px = self.place.px(q);
                // the dye left on the cord since the last dip
                let since = (s + start_dip) % dip / dip;
                let mut load = dye * (1.0 - 0.62 * since);
                // where the cord has run dry the line breaks up into the cloth's threads
                let dry = hash(id ^ (t as u64) << 20, i as u64) % 100;
                if since > 0.55 && (dry as f64) < (since - 0.55) * 90.0 {
                    load *= 0.25;
                }
                if let Some(pp) = prev {
                    let col = [load as f32, 0.0, 0.0, 1.0];
                    self.painter
                        .line(pp, px, (width * k) as f32, (0.55 * k) as f32, col);
                }
                prev = Some(px);
            }
        }
    }
}
