//! The machine's main roll, between the two birds: each player's half carries the calls his bird sang,
//! sewn on as they are sung (their two graphs) and carried under his tone arm. While the other bird copies
//! his song, his half winds back to the call being copied now, which is lit in the copier's colour under
//! the arm ("you are here"): the calls already copied lie face up behind it, the ones still to come face
//! down ahead (face up too while the song is short enough to learn it from). A wrong copy tears the roll
//! across both halves.

use crate::bird::Xf;
use crate::calls::{self, Mode};
use crate::paper::{hash, Sheet, Table};
use crate::scene::{disc_at, graphs, mix, rect, Lay, BAND, CARD, HOLE, LOG, PIECE, ROLL, THREAD};

/// A piece of a call sewn on the roll: which, in which mode, whether it was a wrong copy (torn), and
/// its place in the roll's run (pieces sewn before it).
#[derive(Clone, Copy, Debug)]
pub struct Sewn {
    pub k: u8,
    pub mode: Mode,
    pub wrong: bool,
    pub seq: u32,
}

/// The other bird copying this half's song: where the song begins on the roll (a piece's `seq`), how far
/// he has copied, whether the calls still to come show, and his colour (the lit piece is his).
#[derive(Clone, Copy, Debug)]
pub struct Read {
    pub from: u32,
    pub pos: usize,
    pub len: usize,
    pub show: bool,
    pub color: [f32; 4],
}

/// One half of the roll: its pieces and where it is, its player's colour, the reading on it (if the
/// other bird is copying it), and a jolt (points along and across it: a tear's tug).
pub struct Lane<'a> {
    pub pieces: &'a [Sewn],
    pub at: f32,
    pub color: [f32; 4],
    pub read: Option<Read>,
    pub jolt: [f32; 2],
}

/// The paper's back, where a call lies face down: the card's buff, darkened a little toward the roll.
fn back(t: &mut Table, xf: &Xf, x: f32, y: f32, seed: f32) {
    let r = rect(xf, x + 1.0, y + 2.0, PIECE - 5.0, BAND - 16.0);
    t.piece(&r, Sheet::Paper, mix(CARD, ROLL, 0.45), seed, 0.6, 0.3);
}

/// The lit piece: a solid ring of the copier's thread round the piece under the arm, on a patch of it.
fn lit(t: &mut Table, xf: &Xf, x: f32, y: f32, color: [f32; 4], seed: f32) {
    let (x0, y0, x1, y1) = (x - 3.0, y - 2.0, x + PIECE, y + BAND - 10.0);
    let patch = rect(xf, x0, y0, x1 - x0, y1 - y0);
    t.piece(&patch, Sheet::Paper, mix(ROLL, color, 0.55), seed, 0.4, 0.2);
    let ring = [[x0, y0], [x1, y0], [x1, y1], [x0, y1], [x0, y0]];
    let path: [[f32; 2]; 5] = std::array::from_fn(|i| xf.px(ring[i]));
    t.strip(&path, 3.4, 3.4, Sheet::Paper, color, seed + 1.0, 0.6);
}

/// This half of the roll, its pieces, and the tone arm reading the one under it. His half is tinted toward
/// his colour and edged on his side with a selvage of it.
pub fn roll(t: &mut Table, xf: &Xf, lay: &Lay, lane: &Lane, o: &mut Vec<[f32; 2]>) {
    let [jx, jy] = lane.jolt;
    let y0 = lay.deep - BAND - jy;
    let color = lane.color;
    let band = rect(xf, -20.0, y0, lay.across + 40.0, BAND + 2.0);
    t.piece(&band, Sheet::Kraft, mix(ROLL, color, 0.16), 90.0, 1.4, 0.3);
    let edge = rect(xf, -20.0, y0 - 1.0, lay.across + 40.0, 7.0);
    t.piece(&edge, Sheet::Paper, color, 92.0, 0.8, 0.4);
    t.stitch(
        xf.px([0.0, y0 + 2.5]),
        xf.px([lay.across, y0 + 2.5]),
        1.0,
        THREAD,
        91.0,
    );
    let ax = lay.arm_x() + jx;
    // read: the song's calls lie ahead of the arm too; else only the one coming under it shows
    let ahead = if lane.read.is_some() { 5.0 } else { 1.0 };
    let mut arm_y = y0 + 14.0;
    for p in lane.pieces {
        let off = p.seq as f32 - lane.at;
        let x = ax + off * PIECE;
        if x > ax + ahead * PIECE || x + PIECE < -10.0 {
            continue;
        }
        // where it is in the song being copied: behind (copied), now, ahead, or not in it
        let place = lane.read.and_then(|r| {
            let i = p.seq.wrapping_sub(r.from) as usize;
            (i < r.len).then(|| (i.cmp(&r.pos), r))
        });
        let face_down =
            matches!(place, Some((ord, r)) if ord != std::cmp::Ordering::Less && !r.show);
        if let Some((std::cmp::Ordering::Equal, r)) = place {
            lit(t, xf, x, y0 + 7.0, r.color, 110.0 + p.seq as f32);
        }
        if face_down {
            back(t, xf, x, y0 + 7.0, 100.0 + p.seq as f32);
        } else {
            let tone = if p.wrong { 0.55 } else { 1.0 };
            graphs(
                t,
                xf,
                p.mode,
                p.k as usize,
                [x, y0 + 7.0, PIECE - 3.0],
                [10.0, BAND - 26.0],
                tone,
                100.0 + p.seq as f32,
                o,
            );
        }
        if (0.0..1.0).contains(&-off) {
            let u = -off;
            let (pp, _) = calls::graph(p.mode, p.k as usize, u);
            arm_y = y0 + 7.0 + 6.0 + 3.0 + pp * (BAND - 26.0);
        }
    }
    // the tone arm: a strip from its pivot, a blue-and-white disc riding the edge
    let pivot = [ax + 46.0, lay.deep - 4.0 - jy];
    let disc = [ax, arm_y + 4.0];
    t.strip(
        &[xf.px(pivot), xf.px(disc)],
        3.0,
        2.2,
        Sheet::Paper,
        LOG,
        95.0,
        1.2,
    );
    disc_at(t, xf, disc, 6.5, 96.0, o);
}

/// A tear across the whole roll, both halves, at the arms (in the tearer's frame): a ragged gap down to
/// the dark below, opening as it rips (`open` 0 to 1), the torn fibres pale along both its lips, and a
/// corner of the paper folded back on each side.
pub fn tear(t: &mut Table, xf: &Xf, lay: &Lay, open: f32, seed: f32, o: &mut Vec<[f32; 2]>) {
    const N: usize = 15;
    let mut left = [[0.0f32; 2]; N];
    let mut right = [[0.0f32; 2]; N];
    let mid = lay.arm_x();
    // from his edge of the roll, across his half and the other's, to the other's edge
    let (ya, yb) = (lay.deep - BAND - 8.0, lay.deep + BAND + 8.0);
    // it rips from the middle outward
    let reach = open.clamp(0.0, 1.0);
    for i in 0..N {
        let u = i as f32 / (N - 1) as f32;
        let y = ya + (yb - ya) * (0.5 + (u - 0.5) * reach);
        let j = (hash(seed, i as f32) - 0.5) * 26.0;
        let gape = (5.0 + 9.0 * (std::f32::consts::PI * u).sin()) * reach;
        left[i] = [mid + j - gape - 3.0 * hash(seed + 1.0, i as f32), y];
        right[i] = [mid + j + gape + 3.0 * hash(seed + 2.0, i as f32), y];
    }
    o.clear();
    o.extend(left.iter().map(|&p| xf.px(p)));
    o.extend(right.iter().rev().map(|&p| xf.px(p)));
    t.piece(o, Sheet::Paper, HOLE, seed, 0.0, 0.0);
    let fibre = [0.97, 0.95, 0.89, 0.95];
    for (k, lip) in [left, right].iter().enumerate() {
        let path: [[f32; 2]; N] = std::array::from_fn(|i| xf.px(lip[i]));
        t.strip(
            &path,
            3.0,
            2.0,
            Sheet::Tissue,
            fibre,
            seed + 3.0 + k as f32,
            0.0,
        );
    }
    if reach < 0.6 {
        return;
    }
    // a corner of each side folded back on itself: the paper's pale back showing
    let paler = [0.88, 0.82, 0.70, 1.0];
    for (k, (c, d)) in [(right[N - 4], 1.0), (left[3], -1.0)]
        .into_iter()
        .enumerate()
    {
        let flap = [
            xf.px(c),
            xf.px([c[0] + 18.0 * d, c[1] + 6.0 * d]),
            xf.px([c[0] + 6.0 * d, c[1] + 18.0 * d]),
        ];
        t.piece(&flap, Sheet::Paper, paler, seed + 6.0 + k as f32, 1.6, 0.3);
    }
}
