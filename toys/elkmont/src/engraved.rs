//! Elkmont engraved on black film, frame by frame, as Norman McLaren made *Blinkity Blank* (National Film
//! Board of Canada, Montreal, 1955): images "engraved directly onto black film leader" with a blade, each
//! frame cut on its own, some frames left blank, so that they "blink in and out of existence" (what he
//! called "sprinkling on the empty band of time"); the cuts coloured afterwards with dyes brushed into
//! them by hand. He made it "to investigate the possibilities of intermittent animation" (SOURCES.md).
//!
//! So here nothing is drawn and then filtered. Each film frame is black leader, and on it the engraver
//! cuts what that frame carries, by hand, as marks: a trunk is two strokes of the blade down its edges,
//! a fern's fronds hooked cuts with nicks for leaflets, a clump of rhododendron a few short curls, a
//! firefly a prick of the needle on the frames it flashes (and only those: the fireflies are as
//! intermittent as the film). A cut is never the same twice, since each frame is cut anew: it wobbles,
//! its width follows the hand's pressure, the blade skips. Then the dye: a brushful laid over each mark
//! a little off register, so part of a cut is coloured and part is left clear. The woods are cut on some
//! runs of four frames and not others (on all while a burst lights them); between, the frame is blank
//! but for the fireflies. Twenty-four frames a second.

use crate::forest::Forest;
use crate::swarm::Swarm;
use crate::View;
use toy_kit::paint::Painter;

/// Frames a second: the film's.
pub const FRAMES_HZ: f64 = 24.0;

/// The projector's light through the clear base, where the dye missed.
const CLEAR: [f32; 3] = [1.0, 0.97, 0.88];
/// The dyes (drawn; McLaren's own are not recorded, but they were film dyes, warm and see-through, not a
/// screen's): an amber for the trunks, a muddy green for the ferns, a rose for the rhododendron, the
/// fireflies' warm yellow, and a pale blue for the finger, the one cold thing.
const DYE_TRUNK: [f32; 3] = [1.0, 0.66, 0.26];
const DYE_FERN: [f32; 3] = [0.58, 0.74, 0.22];
const DYE_LEAF: [f32; 3] = [1.0, 0.40, 0.52];
const DYE_FLY: [f32; 3] = [1.0, 0.88, 0.36];
const DYE_LAMP: [f32; 3] = [0.62, 0.84, 1.0];

/// A small hash of a mark and a frame to 0..1.
fn h(x: u32) -> f32 {
    let mut v = x.wrapping_mul(0x9E37_79B9) ^ 0x85EB_CA6B;
    v ^= v >> 15;
    v = v.wrapping_mul(0x2C1B_3C6D);
    v ^= v >> 12;
    (v & 0xFF_FFFF) as f32 / 16_777_216.0
}

/// One frame's engraving: the painter its marks go into, the frame's number (each frame is cut anew),
/// and the pixels a point.
pub struct Frame<'a> {
    pub p: &'a mut Painter,
    pub d: u32,
    pub ppp: f32,
    /// how much of the dye's brushful lands on a mark (0..1), and how far off register (px)
    pub dye: f32,
    pub off: f32,
    /// how much light the cuts let through (the trunks are cut shallower, so the fireflies lead)
    pub depth: f32,
}

impl Frame<'_> {
    /// Whether this frame carries the woods: runs of four frames (so never more than six blinks a
    /// second), most of them in the last light and fewer as night comes, all while a burst lights them.
    pub fn woods(d: u32, dusk: f32, burst: f32, steady: bool) -> bool {
        steady || burst > 0.35 || h((d / 4).wrapping_mul(7919)) < 0.5 + 0.3 * dusk
    }

    /// A cut along `pts` (px): the blade's line, wobbling, tapering in and out where the blade went in
    /// and came up, its width the hand's pressure, with skips and burrs where the blade caught. Then the
    /// dye: a loose brushful laid on separately, a little off register, so where it lands the cut is
    /// coloured, where it misses the cut is the clear base, and beside the cut it leaves a faint stain in
    /// the scraped emulsion.
    pub fn cut(&mut self, pts: &[[f32; 2]], width: f32, dye: [f32; 3], mark: u32) {
        if pts.len() < 2 {
            return;
        }
        let s = mark.wrapping_mul(2_654_435_761) ^ self.d.wrapping_mul(40_503);
        let n = pts.len() - 1;
        // the brushful: one smear along a stretch of the mark, off register, this frame's own; flat and
        // see-through with the hard-ish edge dye dries to, a little wider than the cut
        let span = self.dye * (0.5 + 0.4 * h(s ^ 2));
        let d0 = h(s ^ 1) * (1.0 - span);
        let d1 = d0 + span;
        let brushed = h(s ^ 6) < 0.85;
        if brushed {
            let at = |u: f32| pts[((u * n as f32).round() as usize).min(n)];
            let ang = h(s ^ 4) * std::f32::consts::TAU;
            let o = self.off * (0.4 + 0.8 * h(s ^ 5));
            let (ox, oy) = (ang.cos() * o, ang.sin() * o);
            // the brush is loaded unevenly: two passes, of different widths, not quite on each other
            let (a, b) = (at(d0), at(d1));
            for k in 0..2u32 {
                let wk = (0.8 + 1.4 * h(s ^ (50 + k))) * width + 1.2 * self.ppp;
                let sh = (h(s ^ (60 + k)) - 0.5) * wk;
                let (ax, ay) = (ox + sh, oy - sh * 0.5);
                let lift = 0.15 * h(s ^ (70 + k));
                let a2 = [a[0] + (b[0] - a[0]) * lift, a[1] + (b[1] - a[1]) * lift];
                self.p.line(
                    [a2[0] + ax, a2[1] + ay],
                    [b[0] + ax, b[1] + ay],
                    wk,
                    1.0 * self.ppp,
                    [dye[0], dye[1], dye[2], 0.09 + 0.06 * h(s ^ (80 + k))],
                );
            }
        }
        let reach = 2.2 * self.ppp + 1.2 * width;
        let jog = [
            (h(s ^ 40) - 0.5) * 2.0 * reach,
            (h(s ^ 41) - 0.5) * 2.0 * reach,
        ];
        let mut prev: Option<[f32; 2]> = None;
        for (i, q) in pts.iter().enumerate() {
            let u = i as f32 / n as f32;
            // the hand's wobble across the line, slow, and a tremor
            let wob = ((u * 5.0 + h(s ^ 3) * 6.0).sin() * 1.4
                + (h(s ^ (i as u32 + 9)) - 0.5) * 1.4)
                * width;
            let (tx, ty) = tangent(pts, i);
            // and the whole cut lands a little elsewhere on each frame: it was cut again, not copied
            let p = [q[0] - ty * wob + jog[0], q[1] + tx * wob + jog[1]];
            if let Some(a) = prev {
                let si = s ^ (i as u32).wrapping_mul(131);
                // the blade skips now and then
                if h(si) > 0.08 {
                    let um = (i as f32 - 0.5) / n as f32;
                    let taper = (um.min(1.0 - um) * 5.0).clamp(0.18, 1.0);
                    let press = width * taper * (0.35 + 1.1 * h(s ^ (i as u32 + 77)));
                    let mid = [(a[0] + p[0]) * 0.5, (a[1] + p[1]) * 0.5];
                    let k = if brushed {
                        smooth((um - d0) / 0.08) * (1.0 - smooth((um - d1) / 0.08))
                    } else {
                        0.0
                    };
                    let c = mix3(CLEAR, dye, k);
                    self.p.line(
                        a,
                        p,
                        press.max(0.3 * self.ppp),
                        0.3 * self.ppp,
                        [c[0] * self.depth, c[1] * self.depth, c[2] * self.depth, 1.0],
                    );
                    // a burr: the blade caught and tore a sliver of emulsion off to one side
                    if h(si ^ 0xB0) > 0.86 {
                        let side = if h(si ^ 0xB1) < 0.5 { -1.0 } else { 1.0 };
                        let l = width * (1.5 + 2.5 * h(si ^ 0xB2));
                        let e = [
                            mid[0] - ty * side * l + tx * l * 0.6,
                            mid[1] + tx * side * l + ty * l * 0.6,
                        ];
                        self.p.line(
                            mid,
                            e,
                            press * 0.45,
                            0.3 * self.ppp,
                            [c[0] * self.depth, c[1] * self.depth, c[2] * self.depth, 1.0],
                        );
                    }
                }
            }
            prev = Some(p);
        }
    }

    /// A prick of the needle: a tiny hard hole, almost white, its edge torn into a few points where the
    /// needle split the emulsion, and a fleck of dye off beside it where the brush caught the hole.
    pub fn prick(&mut self, c: [f32; 2], r: f32, dye: [f32; 3], mark: u32) {
        let s = mark.wrapping_mul(2_246_822_519) ^ self.d.wrapping_mul(3_266_489_917);
        let hole = mix3(CLEAR, dye, 0.25 * h(s ^ 9));
        let c4 = [hole[0], hole[1], hole[2], 1.0];
        self.p.disc(c, r * 0.6, 0.2 * self.ppp, c4);
        for i in 0..(3 + (h(s) * 3.0) as u32) {
            let a = h(s ^ (i * 17 + 1)) * std::f32::consts::TAU;
            let l = r * (0.5 + 0.45 * h(s ^ (i * 17 + 2)));
            let b = [c[0] + a.cos() * l, c[1] + a.sin() * l];
            self.p.line(c, b, 0.32 * self.ppp, 0.2 * self.ppp, c4);
        }
        if h(s ^ 11) < 0.7 {
            let a = h(s ^ 12) * std::f32::consts::TAU;
            let o = r + self.off * 0.5;
            let q = [c[0] + a.cos() * o, c[1] + a.sin() * o];
            self.p
                .disc(q, r * 0.6, 0.6 * self.ppp, [dye[0], dye[1], dye[2], 0.35]);
        }
    }
}

/// 0 below 0, 1 above 1, smooth between.
fn smooth(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

fn mix3(a: [f32; 3], b: [f32; 3], k: f32) -> [f32; 3] {
    [
        a[0] + (b[0] - a[0]) * k,
        a[1] + (b[1] - a[1]) * k,
        a[2] + (b[2] - a[2]) * k,
    ]
}

/// The unit tangent along `pts` at `i`.
fn tangent(pts: &[[f32; 2]], i: usize) -> (f32, f32) {
    let a = pts[i.saturating_sub(1)];
    let b = pts[(i + 1).min(pts.len() - 1)];
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let l = (dx * dx + dy * dy).sqrt().max(1e-3);
    (dx / l, dy / l)
}

/// The trunks: two strokes of the blade down each one's edges where it is near, one down its middle where
/// it is far, and a nick or two of bark.
pub fn trunks(fr: &mut Frame, v: &View, forest: &Forest) {
    let depth = fr.depth;
    fr.depth = depth * 0.5;
    for (i, tr) in forest.trunks.iter().enumerate() {
        if tr.z > 60.0 {
            continue;
        }
        let at = |y: f32, dx: f32| {
            v.project([tr.x + tr.lean * y + dx, y, tr.z])
                .map(|(q, _)| q)
        };
        let w = (v.f * tr.r / tr.z).max(0.5 * fr.ppp);
        let width = (1.4 * fr.ppp * (8.0 / tr.z).clamp(0.4, 1.6)).max(0.6 * fr.ppp);
        let mark = i as u32 * 7 + 1;
        let edges: &[f32] = if w > 3.0 * fr.ppp {
            &[-1.0, 1.0]
        } else {
            &[0.0]
        };
        for (e, side) in edges.iter().enumerate() {
            // the blade goes down a trunk in a few strokes, each starting a little off where the last
            // ended, so the edge steps and overlaps
            let mut y0 = 0.0;
            let mut k = 0u32;
            while y0 < 35.0 {
                let sk = mark ^ (e as u32 * 31 + k * 7) ^ fr.d.wrapping_mul(613);
                let l = 6.0 + 8.0 * h(sk);
                let dx = side * tr.r * 0.92 + (h(sk ^ 3) - 0.5) * tr.r * 0.5;
                let pts: Vec<[f32; 2]> = (0..=5)
                    .filter_map(|j| at(y0 + l * j as f32 / 5.0, dx))
                    .collect();
                fr.cut(&pts, width, DYE_TRUNK, mark + e as u32 + 100 * k);
                y0 += l * (0.85 + 0.3 * h(sk ^ 5));
                k += 1;
            }
        }
        // the bark: a few short nicks across the near trunks, never in the same place twice
        if w > 6.0 * fr.ppp {
            for b in 0..3u32 {
                let y = 0.4 + 6.0 * h(mark ^ b ^ fr.d.wrapping_mul(97));
                if let (Some(a), Some(c)) = (at(y, -tr.r * 0.6), at(y - 0.25, tr.r * 0.4)) {
                    fr.cut(&[a, c], width * 0.7, DYE_TRUNK, mark + 10 + b);
                }
            }
        }
    }
    fr.depth = depth;
}

/// The ferns: each frond one hooked cut from the crown, a nick each side for its leaflets.
pub fn ferns(fr: &mut Frame, v: &View, forest: &Forest) {
    for (i, fern) in forest.ferns.iter().enumerate() {
        if fern.z > 12.0 || h(i as u32 ^ 0x5151) < 0.55 {
            continue;
        }
        let width = (0.8 * fr.ppp * (5.0 / fern.z).clamp(0.4, 1.3)).max(0.45 * fr.ppp);
        for k in 0..6u32 {
            let a = fern.turn + k as f32 * 1.05;
            let (dx, dz) = (a.cos(), a.sin() * 0.5);
            let pts: Vec<[f32; 2]> = (0..=8)
                .filter_map(|j| {
                    let u = j as f32 / 8.0;
                    let r = fern.size * u;
                    let y = 0.03 + fern.size * (0.9 * u - 0.75 * u * u);
                    v.project([fern.x + dx * r, y, fern.z + dz * r])
                        .map(|(q, _)| q)
                })
                .collect();
            let mark = 5000 + i as u32 * 31 + k;
            fr.cut(&pts, width, DYE_FERN, mark);
            for (j, q) in pts.iter().enumerate().skip(1).step_by(2) {
                let leaf = v.f * fern.size * 0.16 * (1.0 - j as f32 / 10.0) / fern.z;
                for sgn in [-1.0f32, 1.0] {
                    let b = [q[0] + sgn * leaf, q[1] - leaf * 0.35];
                    fr.cut(
                        &[*q, b],
                        width * 0.7,
                        DYE_FERN,
                        mark * 13 + j as u32 * 2 + (sgn > 0.0) as u32,
                    );
                }
            }
        }
    }
}

/// The rhododendron: each clump a few short curls of the blade round its top.
pub fn leaves(fr: &mut Frame, v: &View, forest: &Forest) {
    for (i, l) in forest.leaves.iter().enumerate() {
        if l.at[2] > 30.0 {
            continue;
        }
        let Some((c, z)) = v.project(l.at) else {
            continue;
        };
        let r = v.f * l.size / z;
        let width = (0.9 * fr.ppp * (6.0 / z).clamp(0.4, 1.4)).max(0.5 * fr.ppp);
        for k in 0..3u32 {
            let mark = 9000 + i as u32 * 11 + k;
            let a0 = std::f32::consts::PI * (1.05 + 0.9 * h(mark ^ 3));
            let rr = r * (0.5 + 0.6 * h(mark ^ 5));
            let pts: Vec<[f32; 2]> = (0..=5)
                .map(|j| {
                    let a = a0 + j as f32 * 0.32;
                    [c[0] + a.cos() * rr * 1.2, c[1] + a.sin() * rr * 0.6]
                })
                .collect();
            fr.cut(&pts, width, DYE_LEAF, mark);
        }
    }
}

/// The fireflies: a prick on each frame a fly is lit, bigger as it is brighter and nearer.
pub fn flies(fr: &mut Frame, v: &View, sw: &Swarm) {
    let prick = |fr: &mut Frame, pos: [f32; 3], g: f32, small: f32, mark: u32| {
        if g < 0.08 {
            return;
        }
        let Some((c, z)) = v.project(pos) else {
            return;
        };
        let r = (2.6 * fr.ppp * small * (0.8 + 0.4 * g)).min(4.6 * fr.ppp)
            + (v.f * 0.004 / z).min(fr.ppp);
        fr.prick(c, r, DYE_FLY, mark);
    };
    for (i, m) in sw.males[..sw.out].iter().enumerate() {
        prick(fr, m.pos, sw.male_glow(i), 1.0, i as u32);
    }
    for (i, f) in sw.females.iter().enumerate() {
        prick(fr, f.pos, sw.female_glow(i), 1.4, 100_000 + i as u32);
    }
}

/// The finger's light, while it flashes: a star of short cuts.
pub fn lamp(fr: &mut Frame, v: &View, at: [f32; 3], g: f32) {
    if g < 0.05 {
        return;
    }
    let Some((c, _)) = v.project(at) else {
        return;
    };
    let r = (6.0 + 10.0 * g) * fr.ppp;
    for k in 0..7u32 {
        let a = k as f32 / 7.0 * std::f32::consts::TAU + h(fr.d ^ k) * 0.5;
        let b = [c[0] + a.cos() * r, c[1] + a.sin() * r];
        fr.cut(&[c, b], 1.3 * fr.ppp, DYE_LAMP, 200_000 + k);
    }
}
