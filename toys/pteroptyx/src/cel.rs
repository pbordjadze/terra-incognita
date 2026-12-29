//! One drawing on its cel, made as Payut Ngaokrachang made his short of 1955 (Bangkok): every drawing
//! new, 24 to the second, on a sheet of discarded hospital X-ray film cleaned of its picture. Here the
//! cel is inked with the berembang trees, their reflections and the boat's bow, and painted with every
//! firefly lit at that instant: a dab of yellow-green and a thin, soft-edged ring of the same paint round
//! it, as a painter shows a light on a cel. As on any cel, the outline is inked on the front and the paint
//! laid on the back: so every leaf mass is a traced ink line of its own weight with the paint inside it,
//! put on separately, never quite meeting the line and never quite even. Each drawing is traced and
//! painted again, so its lines boil a little and its paint shifts. (The far bank and the fronds are
//! `scenery.rs`, the players' fireflies `players.rs`; the film base's own tint and scuffs, different on
//! every sheet, the board's: `board.wgsl`.)

use crate::bank::Bank;
use crate::net::Friend;
use crate::players::{Flier, COME_S, GO_S};
use crate::river::{River, Rng, FLASH_S, WATER};
use toy_kit::paint::Painter;

/// The world (the river's width 1, its trees' band down to the waterline at `WATER`) on the glass.
#[derive(Clone, Copy, Debug)]
pub struct View {
    pub w: f32,
    pub h: f32,
    pub ppp: f32,
    /// Pixels a world unit, and the pixel row of world y = 0.
    pub s: f32,
    pub top: f32,
    /// How far the boat has carried the near trees across (world units: `River::pan`).
    pub pan: f32,
}

impl View {
    pub fn new(w: f32, h: f32, ppp: f32) -> View {
        // the river's width across the glass (narrower on a wide screen), its waterline a little below the
        // middle
        let s = w.min(h * 0.62);
        let water = h * 0.6;
        View {
            w,
            h,
            ppp,
            s,
            top: water - WATER * s,
            pan: 0.0,
        }
    }
    fn left(&self) -> f32 {
        (self.w - self.s) * 0.5 + self.pan * self.s
    }
    pub fn px(&self, p: [f32; 2]) -> [f32; 2] {
        [self.left() + p[0] * self.s, self.top + p[1] * self.s]
    }
    pub fn world(&self, px: [f32; 2]) -> [f32; 2] {
        [(px[0] - self.left()) / self.s, (px[1] - self.top) / self.s]
    }
    /// A point on the far bank (its world x across the glass, unmoved by the near trees' pan).
    pub fn far_px(&self, p: [f32; 2]) -> [f32; 2] {
        [
            (self.w - self.s) * 0.5 + p[0] * self.s,
            self.top + p[1] * self.s,
        ]
    }
    pub fn water(&self) -> f32 {
        self.top + WATER * self.s
    }
    /// Where the boat's bow is (world), whence your firefly first flies.
    pub fn bow(&self) -> [f32; 2] {
        self.world([self.w * 0.5, self.h * 0.93])
    }
    /// A point's reflection in the water (squashed a little: the eye is low over the river).
    pub fn mirror(&self, p: [f32; 2]) -> [f32; 2] {
        let w = self.water();
        [p[0], w + (w - p[1]) * 0.8]
    }
}

/// The player's own firefly.
#[derive(Clone, Copy, Debug, Default)]
pub struct Me {
    pub p: [f32; 2],
    pub from: [f32; 2],
    pub lit: f32,
    pub flew: f32,
    /// Whether it has flown at all yet.
    pub out: bool,
}

const INK: [f32; 4] = [0.012, 0.022, 0.03, 1.0];
/// The leaves' paint by night and by day (the dark of a cel painted for night, and its daylight green).
const LEAF: [f32; 3] = [0.034, 0.064, 0.06];
const LEAF_DAY: [f32; 3] = [0.12, 0.2, 0.12];
pub const GLOW: [f32; 3] = [0.78, 0.98, 0.42];
const CORE: [f32; 3] = [0.95, 1.0, 0.7];

fn hash(a: u64, b: u64) -> f32 {
    Rng(a.wrapping_mul(0x9e37_79b9) ^ b.wrapping_mul(0x85eb_ca6b)).f() - 0.5
}

pub struct Drawing<'a> {
    pub river: &'a River,
    pub bank: &'a Bank,
    pub view: View,
    /// The drawing's number (each is traced afresh), and whether lines may boil (Reduce Motion: they hold).
    pub d: i64,
    pub boil: bool,
    pub me: &'a Me,
    pub my_seat: u8,
    pub friends: &'a [Friend],
    /// How much of the river is flashing now (0..1), and how much of a won river's light the water and the
    /// far bank catch (0 until the river is one).
    pub flashing: f32,
    pub sheen: f32,
}

impl Drawing<'_> {
    /// The tracing's wobble for line `k`, in pixels.
    pub(crate) fn j(&self, k: u64) -> [f32; 2] {
        if !self.boil {
            return [0.0, 0.0];
        }
        let d = self.d as u64;
        let a = 0.55 * self.view.ppp;
        [hash(d, k) * a, hash(d, k ^ 0xabcd) * a]
    }

    fn at(&self, p: [f32; 2], k: u64) -> [f32; 2] {
        let q = self.view.px(p);
        let j = self.j(k);
        [q[0] + j[0], q[1] + j[1]]
    }

    pub fn paint(&self, pt: &mut Painter) {
        let fliers = self.fliers();
        self.far_bank(pt);
        for (i, _) in self.river.trees.iter().enumerate() {
            self.tree(pt, i, true);
        }
        for (i, _) in self.river.trees.iter().enumerate() {
            self.tree(pt, i, false);
        }
        self.bow(pt);
        self.fronds(pt);
        self.stars(pt);
        for f in fliers.iter().flatten() {
            self.haze(pt, f);
        }
        self.flies(pt);
        for f in fliers.iter().flatten() {
            self.flier(pt, f);
        }
    }

    /// A tree inked: trunk, limbs, drooping twigs, leaf masses and the breathing roots in the mud; with
    /// `reflected`, its reflection, fainter, below the waterline.
    fn tree(&self, pt: &mut Painter, i: usize, reflected: bool) {
        let t = &self.river.trees[i];
        let k = self.view.ppp;
        let s = self.view.s;
        let base = (i as u64 + 1) * 10_000;
        let mut rng = Rng(t.seed);
        let place = |p: [f32; 2], n: u64| {
            let q = self.at(p, base + n);
            if reflected {
                let m = self.view.mirror(q);
                // the water breaks a reflection into ripples
                [m[0] + (m[1] * 0.07).sin() * 1.6 * k, m[1]]
            } else {
                q
            }
        };
        let fade = if reflected { 0.55 } else { 1.0 };
        let ink = [INK[0], INK[1], INK[2], fade];
        let fork = [t.foot[0], t.crown[1] + t.reach[1] * 0.45];
        pt.line(place(t.foot, 1), place(fork, 2), 0.009 * s, 1.0, ink);
        for (b, blob) in t.blobs.iter().enumerate() {
            let n = b as u64 * 100;
            pt.line(place(fork, 2), place(blob.c, n + 3), 0.004 * s, 1.0, ink);
            // twigs hang from the outer leaf masses toward the water
            let out = (blob.c[0] - t.crown[0]) / t.reach[0];
            for tw in 0..3 {
                let x = blob.c[0] + rng.s() * blob.r[0] * 0.8;
                let y0 = blob.c[1] + blob.r[1] * 0.4;
                let len = (0.02 + 0.05 * rng.f()) * (0.4 + out.abs());
                let end = [x + out * 0.006, (y0 + len).min(WATER - 0.004)];
                pt.line(
                    place([x, y0], n + 10 + tw),
                    place(end, n + 20 + tw),
                    0.0012 * s,
                    1.0,
                    ink,
                );
            }
        }
        // the leaf masses: first every outline traced in ink, its weight as the pen gave it, then the paint
        // inside, laid on separately, its tone uneven and never quite on the line
        let dawn = self.river.dawn();
        for paint in [false, true] {
            for (b, blob) in t.blobs.iter().enumerate() {
                let n = b as u64 * 100;
                let mut lr = Rng(t.seed ^ (b as u64 + 1).wrapping_mul(0x9e37_79b9_7f4a_7c15));
                for m in 0..14u64 {
                    let c = [
                        blob.c[0] + lr.s() * blob.r[0] * 0.72,
                        blob.c[1] + lr.s() * blob.r[1] * 0.66,
                    ];
                    let r = blob.r[1] * (0.36 + 0.24 * lr.f()) * s;
                    let weight = (0.7 + 1.1 * lr.f()) * k;
                    let tone = 0.8 + 0.4 * lr.f();
                    let q = place(c, n + 40 + m);
                    if !paint {
                        pt.disc(q, r + weight, 0.7 * k, ink);
                        continue;
                    }
                    let pj = self.j(base + n + 7_000 + m);
                    let q = [q[0] + pj[0] * 1.6, q[1] + pj[1] * 1.6];
                    let wet = tone + hash(self.d as u64, base + n + m) * 0.08;
                    let c = [
                        (LEAF[0] + (LEAF_DAY[0] - LEAF[0]) * dawn * dawn) * wet,
                        (LEAF[1] + (LEAF_DAY[1] - LEAF[1]) * dawn * dawn) * wet,
                        (LEAF[2] + (LEAF_DAY[2] - LEAF[2]) * dawn * dawn) * wet,
                        0.5 * fade + 0.45,
                    ];
                    pt.disc(q, (r - 0.4 * k).max(k), 1.1 * k, c);
                }
            }
        }
        if !reflected {
            for r in 0..16 {
                let x = t.foot[0] + rng.s() * t.reach[0] * 1.1;
                let h = 0.006 + 0.012 * rng.f();
                pt.line(
                    place([x, WATER + 0.004], 900 + r),
                    place([x + rng.s() * 0.002, WATER + 0.004 - h], 950 + r),
                    0.0011 * s,
                    0.8,
                    ink,
                );
            }
        }
    }

    /// The bow of the boat you watch from, low across the foot of the frame.
    fn bow(&self, pt: &mut Painter) {
        let v = self.view;
        let k = v.ppp;
        let y = v.h - 0.055 * v.h;
        let j = self.j(77);
        let a = [v.w * 0.18 + j[0], v.h + 0.02 * v.h];
        let b = [v.w * 0.5 + j[0], y + j[1]];
        let c = [v.w * 0.82 + j[0], v.h + 0.02 * v.h];
        pt.line(a, b, 0.05 * v.h, 1.5 * k, INK);
        pt.line(b, c, 0.05 * v.h, 1.5 * k, INK);
        pt.disc([v.w * 0.5, v.h + 0.02 * v.h], 0.07 * v.h, 1.5 * k, INK);
        // a thin pale line of light along the gunwale
        pt.line(
            [a[0], a[1] - 0.05 * v.h],
            [b[0], b[1] - 0.048 * v.h],
            0.7 * k,
            0.8 * k,
            [0.16, 0.2, 0.26, 0.5],
        );
        pt.line(
            [b[0], b[1] - 0.048 * v.h],
            [c[0], c[1] - 0.05 * v.h],
            0.7 * k,
            0.8 * k,
            [0.16, 0.2, 0.26, 0.5],
        );
    }

    /// A star in the sky for each night won: a firefly's light, risen from the river.
    fn stars(&self, pt: &mut Painter) {
        let v = self.view;
        let k = v.ppp;
        let fade = 1.0 - self.river.dawn() * 0.7;
        let mut rng = Rng(42);
        for n in 0..self.river.stars.min(40) {
            let p = [
                v.w * (0.12 + 0.76 * rng.f()),
                v.top * (0.3 + 0.55 * rng.f()) + v.h * 0.04,
            ];
            let j = self.j(5000 + n as u64);
            let mut q = [p[0] + j[0] * 0.5, p[1] + j[1] * 0.5];
            // the night's own star: a firefly rises from the river to it
            let rising = match self.river.won_for() {
                Some(w) if n + 1 == self.river.stars => w / 3.0,
                _ => 1.0,
            };
            if rising < 1.0 {
                let from = v.px([0.5, crate::river::WATER - 0.2]);
                let e = rising.max(0.0) * rising.max(0.0) * (3.0 - 2.0 * rising.max(0.0));
                q = [
                    from[0] + (q[0] - from[0]) * e + (e * 9.0).sin() * 6.0 * k * (1.0 - e),
                    from[1] + (q[1] - from[1]) * e,
                ];
                let b = 0.6 + 0.4 * (self.d as f32 * 1.7).sin().abs();
                self.light(pt, q, b, 1.4, false);
                continue;
            }
            pt.disc(
                q,
                4.5 * k,
                3.0 * k,
                [GLOW[0], GLOW[1], GLOW[2], 0.16 * fade],
            );
            pt.disc(
                q,
                1.3 * k,
                0.7 * k,
                [CORE[0], CORE[1], CORE[2], 0.95 * fade],
            );
        }
    }

    pub(crate) fn light(&self, pt: &mut Painter, q: [f32; 2], b: f32, big: f32, reflect: bool) {
        let k = self.view.ppp;
        pt.disc(
            q,
            2.8 * k * big,
            1.8 * k * big,
            [GLOW[0], GLOW[1], GLOW[2], 0.14 * b],
        );
        pt.disc(q, 0.9 * k * big, 0.6 * k, [CORE[0], CORE[1], CORE[2], b]);
        if !reflect {
            return;
        }
        // and its reflection, drawn down into the water in a short broken stroke: a long one once the
        // whole river flashes together and the water shines with it
        let m = self.view.mirror(q);
        let wob = (m[1] * 0.09 + self.d as f32 * 0.7).sin() * 1.2 * k;
        pt.line(
            [m[0] + wob, m[1] - 2.0 * k],
            [m[0] + wob, m[1] + (2.5 + 7.0 * self.sheen) * k * big],
            0.75 * k * big,
            0.8 * k,
            [GLOW[0], GLOW[1], GLOW[2], 0.3 * b],
        );
    }

    fn flies(&self, pt: &mut Painter) {
        let light = self.river.light();
        if light <= 0.01 {
            return;
        }
        let every = if self.sheen > 0.3 { 2 } else { 3 };
        for (i, f) in self.river.flies.iter().enumerate() {
            if f.lit < FLASH_S {
                let b = light * (1.0 - f.lit / FLASH_S * 0.5);
                let j = self.j(20_000 + i as u64);
                let q = self.view.px(f.p);
                self.light(
                    pt,
                    [q[0] + j[0] * 0.6, q[1] + j[1] * 0.6],
                    b,
                    1.0,
                    i % every == 0,
                );
            }
        }
    }

    /// Every player's firefly as drawn now: the friends' (coming, here, going) and yours.
    fn fliers(&self) -> [Option<Flier>; 8] {
        let mut out: [Option<Flier>; 8] = Default::default();
        for (slot, f) in out.iter_mut().zip(self.friends.iter().take(7)) {
            *slot = Some(match f.gone {
                Some(g) => Flier::going(f.p, g.min(GO_S), f.seat),
                None if f.here < COME_S && f.flew >= f.here => {
                    Flier::coming(f.from, f.p, f.here, f.seat)
                }
                // just arrived, not yet flashed: it flashes once, to say it is here
                None if f.flew >= f.here => Flier::tapped(f.p, f.p, 9.0, f.here - COME_S, f.seat),
                None => Flier::tapped(f.from, f.p, f.flew, f.lit, f.seat),
            });
        }
        if self.me.out {
            let m = self.me;
            out[7] = Some(Flier::tapped(m.from, m.p, m.flew, m.lit, self.my_seat));
        }
        out
    }
}
