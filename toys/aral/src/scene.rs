//! One drawing's pieces on the stand, cut from coloured paper as Alimov's designs for *Story of a Crime* were
//! (flat, sharp, few): the fields and the canals that feed them, the two rivers, the dike, the towns as a few
//! buildings hung in the air, Moynaq's ships, Aralsk's boats, the fish, and the dust storms off the seabed.
//! Sizes are in points, so the pieces are the same size on any screen; places are the map's.

use crate::cut::{bar, ellipse, Ink, Look, Stand};
use crate::life::Life;
use crate::map::{Map, View};
use crate::sea::Sea;
use crate::works::Works;

const INK: [f32; 3] = [0.10, 0.09, 0.08];
const WATER: [f32; 3] = [0.20, 0.45, 0.58];
const DRY: [f32; 3] = [0.66, 0.50, 0.30];
const COTTON: [f32; 3] = [0.40, 0.53, 0.24];
const RICE: [f32; 3] = [0.33, 0.57, 0.35];
const EARTH: [f32; 3] = [0.56, 0.40, 0.24];
const CONCRETE: [f32; 3] = [0.74, 0.73, 0.68];
const HULL: [f32; 3] = [0.17, 0.15, 0.14];
const RUST: [f32; 3] = [0.56, 0.27, 0.13];
const WHITE: [f32; 3] = [0.92, 0.90, 0.84];
const RED: [f32; 3] = [0.76, 0.19, 0.12];
const DUST: [f32; 3] = [0.62, 0.45, 0.27];
const DUST_LIGHT: [f32; 3] = [0.78, 0.62, 0.40];

pub struct Shot<'a> {
    pub map: &'a Map,
    pub sea: &'a Sea,
    pub life: &'a Life,
    pub works: &'a Works,
    pub view: View,
    pub drawing: i64,
    /// Each river's flow along its course (km3 a year), from `Works::flows`.
    pub flows: &'a [Vec<f32>; 2],
}

/// Points (x along, y down) of a shape, turned by `a` and placed at `o` (px), `k` px a point.
fn place(pts: &[[f32; 2]], o: [f32; 2], a: f32, k: f32) -> Vec<[f32; 2]> {
    let (s, c) = a.sin_cos();
    pts.iter()
        .map(|p| {
            [
                o[0] + (p[0] * c - p[1] * s) * k,
                o[1] + (p[0] * s + p[1] * c) * k,
            ]
        })
        .collect()
}

impl Shot<'_> {
    pub fn lay(&self, stand: &mut Stand) {
        stand.clear();
        self.sun(stand);
        self.towns(stand);
        for r in 0..2 {
            self.fields(stand, r);
        }
        for r in 0..2 {
            self.river(stand, r);
        }
        for r in 0..2 {
            self.pulses(stand, r);
        }
        for r in 0..2 {
            self.canals(stand, r);
        }
        self.gauge(stand);
        self.spill(stand);
        self.dike(stand);
        self.ships(stand);
        self.boats(stand);
        self.fish(stand);
        self.storms(stand);
    }

    fn px(&self, c: [f32; 2]) -> [f32; 2] {
        self.view.px(c)
    }

    fn k(&self) -> f32 {
        self.view.ppp
    }

    /// A river: a strip of water as wide as what it carries (narrowing at each open canal's head), cut off
    /// where it meets the sea; where it carries almost nothing, only its dry bed.
    fn river(&self, stand: &mut Stand, r: usize) {
        let course = &self.map.rivers[r];
        let flow = &self.flows[r];
        let k = self.k();
        let mut left = Vec::with_capacity(course.len());
        let mut right = Vec::with_capacity(course.len());
        let mut bed_l = Vec::with_capacity(course.len());
        let mut bed_r = Vec::with_capacity(course.len());
        for i in 0..course.len() {
            let p = self.px(course[i]);
            let a = self.px(course[i.saturating_sub(1)]);
            let b = self.px(course[(i + 1).min(course.len() - 1)]);
            let t = [b[0] - a[0], b[1] - a[1]];
            let l = t[0].hypot(t[1]).max(1e-3);
            let n = [-t[1] / l, t[0] / l];
            let q = flow.get(i).copied().unwrap_or(0.0);
            let w = (0.8 + 1.15 * q.max(0.0).sqrt()) * k;
            let bw = 5.0 * k;
            left.push([p[0] + n[0] * w * 0.5, p[1] + n[1] * w * 0.5]);
            right.push([p[0] - n[0] * w * 0.5, p[1] - n[1] * w * 0.5]);
            bed_l.push([p[0] + n[0] * bw * 0.5, p[1] + n[1] * bw * 0.5]);
            bed_r.push([p[0] - n[0] * bw * 0.5, p[1] - n[1] * bw * 0.5]);
            if self.map.depth(course[i], &self.sea.level) > 0.3 {
                break;
            }
        }
        let seed = 40.0 + r as f32 * 11.0;
        stand.ribbon(
            &bed_l,
            &bed_r,
            0.0,
            Look::inked(DRY, Ink::Hatch, 0.25, seed),
        );
        let carried = flow.last().copied().unwrap_or(0.0);
        let shift = (self.drawing as f32 * 0.9 * carried.sqrt().max(0.4)) % 1000.0;
        stand.ribbon(
            &left,
            &right,
            shift,
            Look::inked(WATER, Ink::Streaks, 0.8, seed + 1.0),
        );
    }

    fn canals(&self, stand: &mut Stand, r: usize) {
        let k = self.k();
        for (c, canal) in self.works.canals[r].iter().enumerate() {
            let flows = self.sea.canal_flows(r, c);
            let (a, b) = (self.px(canal.head), self.px(canal.end));
            let seed = 60.0 + (r * 7 + c) as f32;
            stand.piece(&bar(a, b, 5.5 * k), a, 0.0, Look::plain(DRY, seed));
            if flows {
                stand.flat(
                    &bar(a, b, 3.4 * k),
                    a,
                    0.0,
                    Look::inked(WATER, Ink::Streaks, 0.6, seed),
                    1.0,
                );
            }
            self.gate(stand, r, c, a, seed);
        }
    }

    /// A canal's gate: a red board on a pin at the canal's head, a white handle at its free end, big enough
    /// for a thumb. Shut, it lies across the canal; open, it is swung back beside it. Worked, it swings over
    /// a quarter of a second, overshooting a little as a board flung on a pin does.
    fn gate(&self, stand: &mut Stand, r: usize, c: usize, head: [f32; 2], seed: f32) {
        let k = self.k();
        let canal = &self.works.canals[r][c];
        let (ax, out) = (canal.across, canal.out);
        let open = self.sea.gates[r].get(c).copied().unwrap_or(true);
        let t = self.life.swung[r].get(c).copied().unwrap_or(9.0);
        let f = (t / 0.25).clamp(0.0, 1.0);
        let ease = 1.0 - (1.0 - f).powi(3) + 0.12 * (f * std::f32::consts::PI).sin();
        // the board's angle from lying across the canal (0) to swung back along it (1)
        let swing = if open { ease } else { 1.0 - ease };
        let th = swing * 1.35;
        let len = 15.0 * k;
        let pin = [
            head[0] + out[0] * 5.0 * k - ax[0] * len * 0.5,
            head[1] + out[1] * 5.0 * k - ax[1] * len * 0.5,
        ];
        let dir = [
            ax[0] * th.cos() + out[0] * th.sin(),
            ax[1] * th.cos() + out[1] * th.sin(),
        ];
        let end = [pin[0] + dir[0] * len, pin[1] + dir[1] * len];
        stand.piece(
            &bar(pin, end, 4.6 * k),
            pin,
            0.0,
            Look::plain(RED, seed + 0.5),
        );
        stand.piece(
            &ellipse(end, [4.4 * k, 4.4 * k], 9, 0.0),
            end,
            0.0,
            Look::plain(WHITE, seed + 0.7),
        );
        stand.piece(
            &ellipse(pin, [1.6 * k, 1.6 * k], 6, 0.0),
            pin,
            0.0,
            Look::plain(INK, seed + 0.9),
        );
    }

    /// Each canal's fields: four plots at its end, green and in boll (or in water, the rice) while the canal
    /// runs, cracked and bare when it doesn't.
    fn fields(&self, stand: &mut Stand, r: usize) {
        let k = self.k();
        for (c, canal) in self.works.canals[r].iter().enumerate() {
            let flows = self.sea.canal_flows(r, c);
            let (o, a) = (canal.out, canal.across);
            let base = self.px(canal.end);
            for j in 0..4 {
                let (u, v) = ((j / 2) as f32, (j % 2) as f32 - 0.5);
                // plot j: along the canal u, across it v (points)
                let at = [
                    base[0] + (o[0] * (2.0 + u * 10.0) + a[0] * v * 11.0) * k,
                    base[1] + (o[1] * (2.0 + u * 10.0) + a[1] * v * 11.0) * k,
                ];
                let (hu, hv) = (4.5 * k, 5.0 * k);
                let quad = [
                    [at[0] - a[0] * hv, at[1] - a[1] * hv],
                    [
                        at[0] - a[0] * hv + o[0] * 2.0 * hu,
                        at[1] - a[1] * hv + o[1] * 2.0 * hu,
                    ],
                    [
                        at[0] + a[0] * hv + o[0] * 2.0 * hu,
                        at[1] + a[1] * hv + o[1] * 2.0 * hu,
                    ],
                    [at[0] + a[0] * hv, at[1] + a[1] * hv],
                ];
                let seed = 80.0 + (r * 20 + c * 4 + j) as f32;
                let look = match (flows, r) {
                    (true, 0) => Look::inked(COTTON, Ink::Stipple, 0.9, seed),
                    (true, _) => Look::inked(RICE, Ink::Streaks, 0.5, seed),
                    _ => Look::inked([0.74, 0.60, 0.40], Ink::Hatch, 0.22, seed),
                };
                stand.piece(&quad, at, 0.0, look);
            }
        }
    }

    /// The Small Aral running south over its pass, down the channel it cut before the dike: a strip of water
    /// from the strait toward the Large Aral, as wide as what runs.
    fn spill(&self, stand: &mut Stand) {
        let q = self.sea.spill as f32;
        if q < 0.05 {
            return;
        }
        let (c, along, _) = self.works.dike;
        let k = self.k();
        let down = [along[1], -along[0]];
        // which way is south-east of the pass: toward the Large Aral
        let s = if down[1] > 0.0 { 1.0 } else { -1.0 };
        let w = (0.8 + 1.4 * q.sqrt()).min(7.0) * k;
        let mut left = Vec::with_capacity(9);
        let mut right = Vec::with_capacity(9);
        for i in 0..9 {
            let t = i as f32 * 3.0;
            let wig = (i as f32 * 1.3).sin() * 1.5;
            let p = [
                c[0] + down[0] * s * t + along[0] * wig,
                c[1] + down[1] * s * t + along[1] * wig,
            ];
            if i > 1 && self.map.depth(p, &self.sea.level) > 0.3 {
                break;
            }
            let p = self.px(p);
            left.push([p[0] + along[0] * w * 0.5, p[1] + along[1] * w * 0.5]);
            right.push([p[0] - along[0] * w * 0.5, p[1] - along[1] * w * 0.5]);
        }
        let shift = (self.drawing as f32 * 1.5) % 1000.0;
        stand.ribbon(
            &left,
            &right,
            shift,
            Look::inked(WATER, Ink::Streaks, 0.8, 55.0),
        );
    }

    /// The dike goes on piece by piece: earth in eight lengths, then the concrete gates in the middle.
    fn dike(&self, stand: &mut Stand) {
        let (c, along, len) = self.works.dike;
        let k = self.k();
        let laid = (self.sea.dike * 8.0).floor() as usize;
        let half = len * 0.5;
        let w = 7.5 * k;
        if laid == 0 {
            // stakes where it will go: the surveyor's marks
            for i in 0..5 {
                let s = -half + len * i as f32 / 4.0;
                let p = self.px([c[0] + along[0] * s, c[1] + along[1] * s]);
                stand.piece(
                    &ellipse(p, [1.8 * k, 1.8 * k], 6, 0.0),
                    p,
                    0.0,
                    Look::plain(INK, 7.0 + i as f32),
                );
            }
            // a surveyor's red pennant on the middle stake
            let p = self.px(c);
            let flag = place(&[[0.0, -10.0], [8.0, -7.5], [0.0, -5.0]], p, 0.0, k);
            stand.piece(
                &bar(p, [p[0], p[1] - 10.0 * k], 0.9 * k),
                p,
                0.0,
                Look::plain(INK, 8.5),
            );
            stand.piece(&flag, p, 0.0, Look::plain(RED, 8.7));
            return;
        }
        for i in 0..laid.min(8) {
            let (s0, s1) = (
                -half + len * i as f32 / 8.0,
                -half + len * (i + 1) as f32 / 8.0,
            );
            let a = self.px([c[0] + along[0] * s0, c[1] + along[1] * s0]);
            let b = self.px([c[0] + along[0] * s1, c[1] + along[1] * s1]);
            stand.piece(
                &bar(a, b, w),
                a,
                0.3,
                Look::inked(EARTH, Ink::Hatch, 0.35, 90.0 + i as f32),
            );
        }
        if self.sea.dike_holds() {
            let m = self.px(c);
            let g = [m[0] - along[0] * 4.0 * k, m[1] - along[1] * 4.0 * k];
            let e = [m[0] + along[0] * 4.0 * k, m[1] + along[1] * 4.0 * k];
            stand.piece(
                &bar(g, e, w * 1.5),
                m,
                0.0,
                Look::inked(CONCRETE, Ink::Hatch, 0.5, 99.0),
            );
        }
    }

    /// The sun over the desert, a disc of red paper with its rays cut round it, turned a little each
    /// drawing; with the sun's rule off, a cloud is laid over it.
    fn sun(&self, stand: &mut Stand) {
        let k = self.k();
        let at = self.view.px([92.0, 205.0]);
        let r = 15.0 * k;
        let turn = self.drawing as f32 * 0.012;
        let rays = 14;
        let mut star = Vec::with_capacity(rays * 2);
        for i in 0..rays * 2 {
            let a = turn + std::f32::consts::PI * i as f32 / rays as f32;
            let rr = if i % 2 == 0 { r * 1.75 } else { r * 1.12 };
            star.push([at[0] + a.cos() * rr, at[1] + a.sin() * rr]);
        }
        stand.piece(&star, at, turn, Look::plain([0.90, 0.56, 0.20], 5.0));
        // a cloud drifting across the top of the sky, slid a little each drawing and round again
        let span = self.view.size[0] + 120.0 * k;
        let x = (self.drawing as f32 * 0.35 * k + 0.45 * span) % span - 60.0 * k;
        let y = self.view.px([0.0, 132.0])[1];
        for (j, (dx, dy, cw)) in [(-14.0, 3.0, 16.0), (4.0, 0.0, 22.0), (20.0, 4.0, 13.0)]
            .iter()
            .enumerate()
        {
            let c = [x + dx * k, y + dy * k];
            stand.piece(
                &ellipse(c, [cw * k, cw * 0.5 * k], 14, 0.0),
                c,
                0.0,
                Look::plain([0.93, 0.91, 0.86], 24.0 + j as f32),
            );
        }
        stand.piece(
            &ellipse(at, [r, r], 28, 0.0),
            at,
            0.0,
            Look::plain(RED, 6.0),
        );
        if !self.sea.on[0] {
            for (j, (dx, dy, w)) in [(-10.0, 4.0, 15.0), (6.0, 2.0, 19.0), (0.0, -6.0, 13.0)]
                .iter()
                .enumerate()
            {
                let c = [at[0] + dx * k, at[1] + dy * k];
                stand.piece(
                    &ellipse(c, [w * k, w * 0.55 * k], 16, 0.0),
                    c,
                    0.0,
                    Look::plain([0.86, 0.85, 0.82], 20.0 + j as f32),
                );
            }
        }
    }

    /// A town: a few buildings hung in the air over their shadows, as Alimov drew the city.
    fn town(&self, stand: &mut Stand, at: [f32; 2], seed: f32, crane: bool) {
        let k = self.k();
        let o = self.px(at);
        let blocks: [(f32, f32, f32); 5] = [
            (-11.0, 5.0, 8.0),
            (-5.0, 6.5, 12.0),
            (2.0, 4.5, 6.5),
            (7.0, 5.5, 10.0),
            (13.0, 4.0, 5.0),
        ];
        for (i, (x, w, h)) in blocks.iter().enumerate() {
            let lift = 1.5 + (i % 2) as f32 * 1.2;
            let x0 = o[0] + x * k;
            let y1 = o[1] - lift * k;
            let r = [
                [x0, y1 - h * k],
                [x0 + w * k, y1 - h * k - 0.6 * k],
                [x0 + w * k, y1],
                [x0, y1],
            ];
            let col = if i % 2 == 0 {
                WHITE
            } else {
                [0.78, 0.74, 0.66]
            };
            stand.piece(
                &r,
                [x0, y1],
                0.0,
                Look::inked(col, Ink::Hatch, 0.45, seed + i as f32),
            );
        }
        if crane {
            let b = [o[0] + 18.0 * k, o[1] - 2.0 * k];
            let top = [o[0] + 18.0 * k, o[1] - 20.0 * k];
            stand.piece(&bar(b, top, 1.2 * k), b, 0.0, Look::plain(RED, seed + 9.0));
            let jib = [o[0] + 7.0 * k, o[1] - 19.0 * k];
            stand.piece(
                &bar(top, jib, 1.0 * k),
                top,
                0.0,
                Look::plain(RED, seed + 10.0),
            );
        }
    }

    fn towns(&self, stand: &mut Stand) {
        self.town(stand, self.map.moynaq, 120.0, false);
        self.town(stand, self.map.aralsk, 130.0, true);
    }

    /// Moynaq's ships: hull, house and funnel, afloat and bobbing, or on the sand, heeled over and rusting.
    fn ships(&self, stand: &mut Stand) {
        let k = self.k();
        let t = self.drawing as f32 / 12.0;
        for s in &self.life.ships {
            let o = self.px(s.at);
            let down = 1.0 - s.afloat;
            let bob = s.afloat * (t * 1.7 + s.seed).sin() * 0.5 + s.rock * (t * 9.0).sin() * 1.2;
            let heel = down * (0.16 + 0.05 * s.seed.sin()) + s.rock * (t * 9.0).sin() * 0.06;
            let a = heel;
            let o = [o[0], o[1] + (bob + down * 1.5) * k];
            let hull = [[-13.0, -2.5], [12.0, -3.5], [9.0, 2.5], [-10.0, 2.5]];
            let house = [[-4.0, -8.0], [4.0, -8.0], [4.0, -2.5], [-4.0, -2.5]];
            let funnel = [[-9.0, -9.5], [-6.5, -9.5], [-6.5, -2.5], [-9.0, -2.5]];
            let mast = [[6.0, -14.0], [6.8, -14.0], [6.8, -3.0], [6.0, -3.0]];
            let col = [
                HULL[0] + (RUST[0] - HULL[0]) * down,
                HULL[1] + (RUST[1] - HULL[1]) * down,
                HULL[2] + (RUST[2] - HULL[2]) * down,
            ];
            stand.piece(&place(&mast, o, a, k), o, a, Look::plain(INK, s.seed + 3.0));
            stand.piece(
                &place(&funnel, o, a, k),
                o,
                a,
                Look::plain(RED, s.seed + 2.0),
            );
            stand.piece(
                &place(&house, o, a, k),
                o,
                a,
                Look::inked(WHITE, Ink::Hatch, 0.3 + 0.4 * down, s.seed + 1.0),
            );
            let look = if down > 0.5 {
                Look::inked(col, Ink::Rust, down, s.seed)
            } else {
                Look::inked(col, Ink::Plates, 0.4, s.seed)
            };
            stand.piece(&place(&hull, o, a, k), o, a, look);
        }
    }

    fn boats(&self, stand: &mut Stand) {
        let k = self.k();
        let t = self.drawing as f32 / 12.0;
        for (i, b) in self.life.boats.iter().enumerate() {
            let o = self.px(b.at);
            let face = if b.heading.cos() < 0.0 { -1.0 } else { 1.0 };
            let bob = if b.out {
                (t * 2.3 + i as f32).sin() * 0.4
            } else {
                0.8
            };
            let a = if b.out { 0.0 } else { 0.18 * face };
            let o = [o[0], o[1] + bob * k];
            let hull: Vec<[f32; 2]> = [[-6.0, -1.5], [6.5, -2.0], [5.0, 1.5], [-5.0, 1.5]]
                .iter()
                .map(|p| [p[0] * face, p[1]])
                .collect();
            let cab: Vec<[f32; 2]> = [[-3.5, -5.0], [0.5, -5.0], [0.5, -1.5], [-3.5, -1.5]]
                .iter()
                .map(|p| [p[0] * face, p[1]])
                .collect();
            let seed = 150.0 + i as f32 * 3.0;
            stand.piece(&place(&cab, o, a, k), o, a, Look::plain(WHITE, seed + 1.0));
            let col = if b.out { RED } else { RUST };
            stand.piece(&place(&hull, o, a, k), o, a, Look::plain(col, seed));
        }
    }

    fn fish(&self, stand: &mut Stand) {
        let k = self.k();
        let t = self.drawing as f32 / 12.0;
        for (i, f) in self.life.fish.iter().enumerate() {
            let o = self.px(f.at);
            let flip = if f.dying { -1.0 } else { 1.0 };
            let wag = if f.dying {
                0.0
            } else {
                (t * 6.0 + f.phase).sin() * 0.25
            };
            let a = f.dir;
            let body = ellipse([0.0, 0.0], [3.6, 1.4 * flip], 10, 0.0);
            let tail = [
                [-3.0, 0.0],
                [-6.0 + wag, -2.0 * flip],
                [-6.0 - wag, 2.0 * flip],
            ];
            let col = if f.dying { WHITE } else { [0.74, 0.77, 0.74] };
            let alpha = f.life.clamp(0.0, 1.0);
            let seed = 170.0 + i as f32;
            stand.flat(&place(&tail, o, a, k), o, a, Look::plain(col, seed), alpha);
            stand.flat(
                &place(&body, o, a, k),
                o,
                a,
                Look::inked(col, Ink::Hatch, 0.15, seed + 0.5),
                alpha,
            );
            let eye = place(&[[2.2, -0.4 * flip]], o, a, k)[0];
            stand.flat(
                &ellipse(eye, [0.45 * k, 0.45 * k], 5, 0.0),
                eye,
                0.0,
                Look::plain(INK, seed),
                alpha,
            );
        }
    }

    /// A dust storm: tongues of ochre and brown paper, the dust and salt lifted together, torn along the wind off the dry bed, swelling, sliding
    /// downwind and thinning out.
    fn storms(&self, stand: &mut Stand) {
        let k = self.k();
        let wind = (0.78f32).atan2(-0.62);
        let (wc, ws) = (wind.cos(), wind.sin());
        for s in &self.life.storms {
            let f = (s.age / s.life).clamp(0.0, 1.0);
            let alpha = (f * std::f32::consts::PI).sin().powf(0.35);
            let grow = 0.7 + 1.1 * f;
            let o = self.px(s.at);
            let ride = f * 70.0 * k;
            for j in 0..5 {
                let back = j as f32 * 16.0 * grow - 12.0;
                let off = ((j as f32 * 1.7 + s.seed).sin()) * 4.0 * grow;
                let c = [
                    o[0] + wc * (ride - back * k) - ws * off * k,
                    o[1] + ws * (ride - back * k) + wc * off * k,
                ];
                let r = [
                    (28.0 - j as f32 * 3.5) * grow * s.size,
                    (8.0 - j as f32 * 1.0) * grow * s.size,
                ];
                // a long sharp tongue: a lozenge, not a cloud
                let e = place(
                    &[
                        [-r[0], 0.0],
                        [-0.2 * r[0], -r[1]],
                        [r[0], -0.2 * r[1]],
                        [0.3 * r[0], r[1]],
                    ],
                    c,
                    wind,
                    k,
                );
                let look = if j % 2 == 0 {
                    Look::plain(DUST, s.seed + j as f32)
                } else {
                    Look::inked(DUST_LIGHT, Ink::Streaks, 0.45, s.seed + j as f32)
                };
                let a = alpha * (1.0 - 0.15 * j as f32);
                // lifted off the bed, it throws its shadow there, which is what shows it over salt
                let under: Vec<[f32; 2]> =
                    e.iter().map(|p| [p[0] + 3.0 * k, p[1] + 4.5 * k]).collect();
                stand.flat(
                    &under,
                    c,
                    wind,
                    Look::plain([0.30, 0.25, 0.20], s.seed),
                    a * 0.32,
                );
                stand.flat(&e, c, wind, look, a);
            }
        }
    }

    /// Water let down a river by a gate shut: a pale tongue that runs down from the gate to the sea in about
    /// a second, thinning as it goes.
    fn pulses(&self, stand: &mut Stand, r: usize) {
        let k = self.k();
        let course = &self.map.rivers[r];
        let n = course.len();
        for &(river, from, age) in &self.life.pulses {
            if river != r || n < 2 {
                continue;
            }
            let fade = 1.0 - (age / crate::life::PULSE_LIFE).clamp(0.0, 1.0);
            let at = from as f32 + age * 70.0;
            let i = (at as usize).min(n - 2);
            if self.map.depth(course[i], &self.sea.level) > 0.3 && age > 0.3 {
                continue;
            }
            let fr = at - at.floor();
            let c = [
                course[i][0] + (course[i + 1][0] - course[i][0]) * fr,
                course[i][1] + (course[i + 1][1] - course[i][1]) * fr,
            ];
            let o = self.px(c);
            let (p0, p1) = (self.px(course[i]), self.px(course[i + 1]));
            let a = (p1[1] - p0[1]).atan2(p1[0] - p0[0]);
            let e = place(&ellipse([0.0, 0.0], [9.0, 2.6], 10, 0.0), o, a, k);
            stand.flat(
                &e,
                o,
                a,
                Look::plain([0.80, 0.92, 0.95], 300.0 + r as f32),
                0.9 * fade,
            );
        }
    }

    /// A tide staff by Aralsk: a strip of white card ruled every two metres from 30 m to 54 m, with a red
    /// mark at the 1960 sea and a black one at the dike's 42 m, its blue band the Small Aral's level.
    fn gauge(&self, stand: &mut Stand) {
        let k = self.k();
        let base = self.px([self.map.aralsk[0] + 34.0, self.map.aralsk[1] + 6.0]);
        let (w, h) = (9.0 * k, 78.0 * k);
        let (lo, hi) = (30.0f32, 54.0f32);
        let y = |m: f32| base[1] - (m - lo) / (hi - lo) * h;
        let rect = |y0: f32, y1: f32, x0: f32, x1: f32| {
            vec![
                [base[0] + x0, y0],
                [base[0] + x1, y0],
                [base[0] + x1, y1],
                [base[0] + x0, y1],
            ]
        };
        stand.piece(
            &rect(y(hi), base[1], -w * 0.5, w * 0.5),
            base,
            0.0,
            Look::plain(WHITE, 310.0),
        );
        let level = (self.sea.level[crate::sea::NORTH] as f32).clamp(lo, hi);
        stand.flat(
            &rect(y(level), base[1], -w * 0.5, w * 0.5),
            base,
            0.0,
            Look::inked(WATER, Ink::Streaks, 0.4, 311.0),
            1.0,
        );
        for m in (30..=54).step_by(2) {
            let yy = y(m as f32);
            let long = if m % 10 == 0 { 0.9 } else { 0.45 };
            stand.flat(
                &rect(yy - 0.35 * k, yy + 0.35 * k, -w * 0.5, -w * 0.5 + w * long),
                base,
                0.0,
                Look::plain(INK, 312.0),
                0.8,
            );
        }
        for (m, col) in [(53.4, RED), (42.0, INK)] {
            let yy = y(m);
            stand.piece(
                &rect(
                    yy - 0.9 * k,
                    yy + 0.9 * k,
                    -w * 0.5 - 3.0 * k,
                    w * 0.5 + 3.0 * k,
                ),
                base,
                0.0,
                Look::plain(col, 313.0 + m),
            );
        }
    }
}
