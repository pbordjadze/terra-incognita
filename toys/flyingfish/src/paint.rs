//! One picture of the chase as it lies under the camera: the background card painted once and slid along
//! under the cels (a pan), the sea's cel, the animals' cels, the floats. Everything is laid out in metres
//! and turned to pixels by the `View`.

use crate::cel::Sheet;
use crate::figures::{self, FishPose, Frame, Hold};
use crate::game::{Splash, FLOAT_EVERY};
use crate::palette::*;
use crate::sea::Sea;

/// Where the camera is: the world's x at the anchor (a third of the way across), pixels a metre, the still
/// sea's line and the horizon's, in pixels.
#[derive(Clone, Copy, Debug)]
pub struct View {
    pub cam: f64,
    pub anchor: f32,
    pub s: f32,
    pub y0: f32,
    pub horizon: f32,
    /// where the deep water's darker paint begins, pixels
    pub deep: f32,
    pub w: f32,
    pub h: f32,
    pub ppp: f32,
    /// how far the colour sits off the ink, pixels
    pub off: [f32; 2],
}

impl View {
    pub fn px(&self, x: f64, y: f64) -> [f32; 2] {
        [
            self.anchor + ((x - self.cam) as f32) * self.s,
            self.y0 - (y as f32) * self.s,
        ]
    }
    pub fn world_x(&self, px: f32) -> f64 {
        self.cam + ((px - self.anchor) / self.s) as f64
    }
    fn frame(&self, x: f64, y: f64, pitch: f32, scale: f32) -> Frame {
        Frame {
            at: self.px(x, y),
            k: self.s * scale,
            pitch,
            off: self.off,
            ppp: self.ppp,
        }
    }
}

/// The animals as this drawing shows them (the cels are drawn twelve times a second: each is held for two
/// frames while the background slides under them on every one).
#[derive(Clone, Copy, Debug, Default)]
pub struct Cast {
    pub fish: [f64; 2],
    pub fish_pitch: f32,
    pub fish_pose: FishPose,
    pub fish_shown: bool,
    pub mahi: [f64; 2],
    pub mahi_pitch: f32,
    pub mahi_open: f32,
    pub mahi_beat: f32,
    pub bird: [f64; 2],
    pub bird_pitch: f32,
    pub bird_hold: Option<Hold>,
}

/// Everything one picture needs.
pub struct Picture<'a> {
    pub view: View,
    pub cast: Cast,
    pub sea: &'a Sea,
    pub t: f64,
    /// where the round began, how far the best went, how many floats this round has passed
    pub start: f64,
    pub best: f64,
    pub floats: u32,
    pub splashes: &'a [Splash],
    /// the taxi's wake: where the tail touched (x) and how long ago
    pub wake: &'a [(f64, f64)],
    /// the drawing's number, for the brush's little differences
    pub drawing: u64,
}

fn hash(n: u64) -> f32 {
    let mut x = n.wrapping_mul(0x9E37_79B9_7F4A_7C15);
    x ^= x >> 29;
    x = x.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x ^= x >> 32;
    (x >> 40) as f32 / (1u64 << 24) as f32
}

pub fn draw(s: &mut Sheet, p: &Picture, buf: &mut Vec<[f32; 2]>) {
    s.clear();
    sky(s, p, buf);
    coast(s, p, buf);
    far_sea(s, p);
    poles(s, p);
    if let Some(hold) = p.cast.bird_hold {
        let f = p
            .view
            .frame(p.cast.bird[0], p.cast.bird[1], p.cast.bird_pitch, 1.2);
        figures::bird(s, f, hold, buf);
    }
    let surf = surface(p);
    sea_body(s, p, &surf);
    weed(s, p, buf);
    school(s, p, buf);
    let c = &p.cast;
    let mf = p.view.frame(c.mahi[0], c.mahi[1], c.mahi_pitch, 1.3);
    figures::mahi(s, mf, c.mahi_open, c.mahi_beat, buf);
    if c.fish_shown {
        shadow(s, p);
        let ff = p.view.frame(c.fish[0], c.fish[1], c.fish_pitch, 1.7);
        figures::fish(s, ff, c.fish_pose, buf);
    }
    foam(s, p, &surf, buf);
    wake(s, p);
    floats(s, p);
}

/// The fish's shadow on the water under it, smaller and fainter the higher it flies: where it will come down
/// can be read from it.
fn shadow(s: &mut Sheet, p: &Picture) {
    let v = &p.view;
    let [x, y] = p.cast.fish;
    let h = (y - p.sea.height(x, p.t)) as f32;
    if !(0.15..7.0).contains(&h) {
        return;
    }
    let q = v.px(x, p.sea.height(x, p.t));
    let k = (1.0 - h / 8.0).max(0.2);
    let (rx, ry) = (0.95 * v.s * k, (0.16 * v.s * k).max(2.0 * v.ppp));
    let mut pts = [[0.0f32; 2]; 16];
    for (i, pt) in pts.iter_mut().enumerate() {
        let a = i as f32 / 16.0 * std::f32::consts::TAU;
        *pt = [q[0] + rx * a.cos(), q[1] + 0.3 * ry + ry * a.sin()];
    }
    s.fill(&pts, INK, 0.45 * (1.0 - h / 7.5));
}

fn sky(s: &mut Sheet, p: &Picture, buf: &mut Vec<[f32; 2]>) {
    let v = &p.view;
    // a warmer band low down, the card's one gradation, painted as a flat stripe
    let hz = v.horizon;
    s.fill(
        &[
            [0.0, hz - 0.12 * v.h],
            [v.w, hz - 0.12 * v.h],
            [v.w, hz],
            [0.0, hz],
        ],
        SKY_LOW,
        1.0,
    );
    // the afternoon sun over the sea to the west: a flat disc, its ink ring off it
    let c = [v.w * 0.74, hz - 0.2 * v.h];
    let r = 0.11 * v.w.min(v.h * 0.6);
    s.disc([c[0] + v.off[0], c[1] + v.off[1]], r, SUN, 1.0);
    buf.clear();
    for i in 0..=26 {
        let a = 0.3 + i as f32 / 26.0 * 4.6;
        buf.push([c[0] + r * a.cos(), c[1] + r * a.sin()]);
    }
    s.ink(buf, false, INK, &|i| {
        v.ppp * (0.5 + 0.9 * (i as f32 * 0.24).sin().abs())
    });
    // trade-wind clouds, slid along slowly (they are far)
    let shift = ((v.cam - p.start) as f32 * v.s * 0.06).rem_euclid(v.w * 2.2);
    for k in 0..4u64 {
        let x = (v.w * (0.2 + 0.62 * k as f32) - shift).rem_euclid(v.w * 2.2) - v.w * 0.3;
        let y = hz - v.h * (0.24 + 0.14 * hash(k * 7 + 1));
        let w = v.w * (0.16 + 0.1 * hash(k * 3 + 2));
        cloud(s, [x, y], w, v.ppp, buf);
    }
}

fn cloud(s: &mut Sheet, at: [f32; 2], w: f32, ppp: f32, buf: &mut Vec<[f32; 2]>) {
    // three puffs on a flat base, as a cumulus is cut from paper
    let base = at[1];
    for (dx, r) in [(-0.3f32, 0.32f32), (0.05, 0.45), (0.38, 0.3)] {
        s.disc(
            [at[0] + dx * w, base - r * w * 0.55],
            r * w * 0.6,
            CLOUD,
            1.0,
        );
    }
    s.fill(
        &[
            [at[0] - 0.6 * w, base - 0.25 * w],
            [at[0] + 0.62 * w, base - 0.25 * w],
            [at[0] + 0.62 * w, base],
            [at[0] - 0.6 * w, base],
        ],
        CLOUD,
        1.0,
    );
    buf.clear();
    buf.extend_from_slice(&[
        [at[0] - 0.55 * w, base + 2.0 * ppp],
        [at[0] + 0.5 * w, base + 2.0 * ppp],
    ]);
    s.ink(buf, false, INK, &|_| 0.7 * ppp);
}

/// The island's west coast behind, low hills and palms and a church tower over Speightstown: left behind
/// as the chase goes out.
fn coast(s: &mut Sheet, p: &Picture, buf: &mut Vec<[f32; 2]>) {
    let v = &p.view;
    let hz = v.horizon;
    let x0 = v.anchor - 0.5 * v.w - ((v.cam - p.start) as f32) * v.s * 0.05;
    let len = v.w * 1.3;
    if x0 + len < 0.0 {
        return;
    }
    let hill = |u: f32| -> f32 {
        0.035 * v.h * (0.5 + 0.5 * (u * 5.0).sin() * (u * 2.3 + 1.0).cos()) * (1.0 - u).max(0.0)
    };
    buf.clear();
    for i in 0..=24 {
        let u = i as f32 / 24.0;
        buf.push([x0 + u * len, hz - hill(u) - 0.01 * v.h]);
    }
    let base: Vec<[f32; 2]> = buf.iter().map(|q| [q[0], hz]).collect();
    let top = buf.clone();
    s.band(&top, &base, COAST_FAR);
    for q in buf.iter_mut() {
        q[1] = hz - 0.35 * (hz - q[1]);
    }
    let low = buf.clone();
    s.band(&low, &base, COAST);
    // the church tower and the palms
    let tx = x0 + 0.42 * len;
    let ty = hz - 0.006 * v.h;
    let tw = 0.012 * v.w;
    s.fill(
        &[
            [tx, ty - 0.04 * v.h],
            [tx + tw, ty - 0.04 * v.h],
            [tx + tw, ty],
            [tx, ty],
        ],
        CARD,
        1.0,
    );
    buf.clear();
    buf.extend_from_slice(&[[tx, ty], [tx, ty - 0.04 * v.h], [tx + tw, ty - 0.04 * v.h]]);
    s.ink(buf, false, INK, &|_| 0.6 * v.ppp);
    for k in 0..4 {
        let px = x0 + len * (0.1 + 0.2 * k as f32 + 0.05 * hash(k as u64));
        let ph = 0.034 * v.h * (0.8 + 0.4 * hash(k as u64 + 9));
        // a trunk leaning a little, curved
        let lean = 0.012 * v.w * if k % 2 == 0 { 1.0 } else { -0.7 };
        let trunk: Vec<[f32; 2]> = (0..5)
            .map(|i| {
                let u = i as f32 / 4.0;
                [px + lean * u * u, hz - ph * u]
            })
            .collect();
        s.ink(&trunk, false, INK, &|i| v.ppp * (1.1 - 0.15 * i as f32));
        let top = trunk[4];
        let r = 0.03 * v.w;
        // fronds: narrow leaves arching out and drooping, cut as flat shapes
        for a in 0..5 {
            let ang = -2.9 + a as f32 * 0.68;
            let tip = [
                top[0] + r * ang.cos() * 1.2,
                top[1] + r * (ang.sin() * 0.45 + 0.55),
            ];
            let mid = [
                top[0] + r * 0.6 * ang.cos(),
                top[1] - r * 0.25 + r * 0.25 * ang.sin(),
            ];
            let wdt = 0.14 * r;
            s.fill(
                &[top, [mid[0], mid[1] - wdt], tip, [mid[0], mid[1] + wdt]],
                COAST,
                1.0,
            );
            s.ink(&[top, mid, tip], false, INK, &|i| {
                v.ppp * if i == 0 { 0.6 } else { 0.3 }
            });
        }
    }
}

fn far_sea(s: &mut Sheet, p: &Picture) {
    let v = &p.view;
    s.fill(
        &[[0.0, v.horizon], [v.w, v.horizon], [v.w, v.h], [0.0, v.h]],
        FAR_SEA,
        1.0,
    );
    s.ink(&[[0.0, v.horizon], [v.w, v.horizon]], false, INK, &|_| {
        0.6 * v.ppp
    });
    // short light strokes on the far water, closer together toward the horizon, sliding slower the
    // further they lie
    let depth = (v.y0 - v.horizon).max(1.0);
    for row in 0..7 {
        let u = (row as f32 + 0.5) / 7.0;
        let y = v.horizon + depth * u * u;
        let par = 0.1 + 0.6 * u * u;
        let gap = v.w * (0.12 + 0.2 * u);
        let shift = ((v.cam - p.start) as f32 * v.s * par).rem_euclid(gap);
        let mut x = -shift + hash(row) * gap;
        let mut k = ((v.cam - p.start) as f32 * v.s * par / gap).floor() as i64;
        while x < v.w + gap {
            let hk = hash(k as u64 * 131 + row);
            k += 1;
            let len = gap * (0.12 + 0.4 * hk);
            let dx = gap * 0.3 * hash(k as u64 * 7 + row * 3);
            s.ink(
                &[[x + dx, y], [x + dx + len, y]],
                false,
                FAR_SEA_DASH,
                &|_| v.ppp * (0.5 + 1.2 * u),
            );
            x += gap;
        }
    }
}

/// The sea's line across the picture, sampled.
fn surface(p: &Picture) -> Vec<[f32; 2]> {
    let v = &p.view;
    let n = 72;
    (0..=n)
        .map(|i| {
            let px = -0.05 * v.w + i as f32 / n as f32 * 1.1 * v.w;
            let x = v.world_x(px);
            v.px(x, p.sea.height(x, p.t))
        })
        .collect()
}

fn sea_body(s: &mut Sheet, p: &Picture, surf: &[[f32; 2]]) {
    let v = &p.view;
    let band = 0.55 * v.s.max(6.0 * v.ppp);
    let low: Vec<[f32; 2]> = surf.iter().map(|q| [q[0], q[1] + band]).collect();
    let bottom: Vec<[f32; 2]> = surf.iter().map(|q| [q[0], v.h + 4.0]).collect();
    let deep_y = v.deep;
    let deep: Vec<[f32; 2]> = surf
        .iter()
        .map(|q| [q[0], deep_y.max(q[1] + band)])
        .collect();
    s.band(surf, &low, SEA_TOP);
    s.band(&low, &deep, SEA);
    if deep_y < v.h {
        s.band(&deep, &bottom, SEA_DEEP);
    }
    // the sun's light in the water: a few flat wedges, fixed in the sea
    let step = 11.0;
    let x0 = (v.world_x(-0.3 * v.w) / step).floor() as i64;
    let x1 = (v.world_x(1.3 * v.w) / step).ceil() as i64;
    for k in x0..=x1 {
        let x = k as f64 * step + 3.0 * hash(k as u64) as f64;
        let top = v.px(x, p.sea.height(x, p.t) - 0.6);
        let w = 0.7 * v.s;
        let lean = 0.9 * v.s;
        let lenp = (2.5 + 2.5 * hash(k as u64 + 3)) * v.s;
        s.fill(
            &[
                [top[0], top[1]],
                [top[0] + w, top[1]],
                [top[0] + w * 0.3 - lean, top[1] + lenp],
                [top[0] - w * 0.3 - lean, top[1] + lenp],
            ],
            SHAFT,
            0.55,
        );
    }
}

/// A shoal of small fish far down, darker for the depth, drifting the other way: something always under
/// the surface besides the hunter.
fn school(s: &mut Sheet, p: &Picture, buf: &mut Vec<[f32; 2]>) {
    let v = &p.view;
    if v.s < 4.0 * v.ppp {
        return;
    }
    // they lie deep, so slide at half the pan, and swim slowly back against it
    let span = 2.0 * v.w;
    let shift = ((v.cam - p.start) as f32 * v.s * 0.5 + p.t as f32 * 0.6 * v.s).rem_euclid(span);
    for i in 0..14u64 {
        let x = (v.w * 1.6 * hash(i * 13 + 5) - shift).rem_euclid(span) - 0.3 * v.w;
        let y = v.y0
            + v.s * (3.4 + 1.6 * hash(i * 17 + 2))
            + 0.25 * v.s * ((p.t as f32 * 0.9 + i as f32).sin());
        let k = 0.32 * v.s * (0.8 + 0.4 * hash(i * 3));
        buf.clear();
        buf.extend_from_slice(&[
            [x - k, y],
            [x - 0.2 * k, y - 0.28 * k],
            [x + 0.5 * k, y - 0.08 * k],
            [x + 0.85 * k, y - 0.3 * k],
            [x + 0.75 * k, y],
            [x + 0.85 * k, y + 0.3 * k],
            [x + 0.5 * k, y + 0.08 * k],
            [x - 0.2 * k, y + 0.28 * k],
        ]);
        s.fill(buf, FAR_SEA, 0.5);
    }
}

/// Sargassum, drifting in clumps on the surface (the fish lay their eggs on whatever floats).
fn weed(s: &mut Sheet, p: &Picture, buf: &mut Vec<[f32; 2]>) {
    let v = &p.view;
    let step = 17.0;
    let x0 = (v.world_x(-0.2 * v.w) / step).floor() as i64;
    let x1 = (v.world_x(1.2 * v.w) / step).ceil() as i64;
    for k in x0..=x1 {
        if hash(k as u64 ^ 0x5A) < 0.45 {
            continue;
        }
        let x = k as f64 * step + 5.0 * hash(k as u64) as f64;
        let q = v.px(x, p.sea.height(x, p.t) - 0.08);
        let r = 0.28 * v.s.max(10.0 * v.ppp);
        buf.clear();
        for i in 0..10 {
            let a = i as f32 / 10.0 * std::f32::consts::TAU;
            let rr = r * (0.75 + 0.35 * hash(k as u64 * 31 + i as u64));
            buf.push([q[0] + rr * a.cos() * 1.6, q[1] + rr * a.sin() * 0.45]);
        }
        s.fill(buf, WEED, 1.0);
        for i in 0..4 {
            let a = hash(k as u64 * 7 + i) * 6.0;
            s.disc(
                [q[0] + r * 1.2 * a.cos(), q[1] + r * 0.3 * a.sin()],
                0.18 * r,
                WEED,
                1.0,
            );
        }
    }
}

/// The surface's white line, and a curl of foam on each crest of the swell.
fn foam(s: &mut Sheet, p: &Picture, surf: &[[f32; 2]], buf: &mut Vec<[f32; 2]>) {
    let v = &p.view;
    s.ink(surf, false, FOAM, &|i| {
        v.ppp * (0.8 + 0.6 * (i as f32 * 0.7).sin().abs())
    });
    let mut crests = Vec::new();
    p.sea.crests(
        v.world_x(-0.1 * v.w),
        v.world_x(1.1 * v.w),
        p.t,
        &mut crests,
    );
    let r = (0.32 * v.s).max(5.0 * v.ppp);
    for x in crests {
        let q = v.px(x, p.sea.height(x, p.t));
        buf.clear();
        // a curl turning over the way the swell runs
        for i in 0..14 {
            let u = i as f32 / 13.0;
            let a = std::f32::consts::PI * (1.0 + 1.3 * u);
            let rr = r * (1.0 - 0.55 * u);
            buf.push([
                q[0] + r + rr * a.cos(),
                q[1] - r * 0.15 + rr * a.sin() * 0.9,
            ]);
        }
        s.ink(buf, false, FOAM, &|i| v.ppp * (2.4 - 0.13 * i as f32));
    }
}

fn wake(s: &mut Sheet, p: &Picture) {
    let v = &p.view;
    // the taxi's wake: the tail's sculling leaves a zigzag on the water
    for w in p.wake.windows(2) {
        let (a, b) = (w[0], w[1]);
        if (b.0 - a.0).abs() > 1.5 {
            continue;
        }
        let fade = (1.0 - a.1 / 1.2).max(0.0) as f32;
        if fade <= 0.0 {
            continue;
        }
        let pa = v.px(a.0, p.sea.height(a.0, p.t));
        let pb = v.px(b.0, p.sea.height(b.0, p.t));
        s.ink(&[pa, [pb[0], pb[1] - 0.06 * v.s]], false, FOAM, &|_| {
            v.ppp * 1.4 * fade
        });
    }
    for sp in p.splashes {
        let q = v.px(sp.x, p.sea.height(sp.x, p.t));
        let age = sp.age as f32;
        if sp.star && age < 0.3 {
            // the poster's starburst: spokes of spray thrown out from where the tail went in
            let r0 = (0.25 + 1.6 * age) * v.s;
            let r1 = r0 + (0.5 - 1.2 * age).max(0.1) * v.s;
            for i in 0..9 {
                let a = std::f32::consts::PI * (1.05 + i as f32 / 8.0 * 0.9);
                let (c, sn) = (a.cos(), a.sin());
                s.ink(
                    &[
                        [q[0] + r0 * c, q[1] + r0 * sn],
                        [q[0] + r1 * c, q[1] + r1 * sn],
                    ],
                    false,
                    FOAM,
                    &|j| v.ppp * if j == 0 { 2.2 } else { 0.8 },
                );
            }
        }
        let n = if sp.big { 9 } else { 5 };
        // drops thrown up and falling back
        for i in 0..n {
            let a = (0.15 + 0.7 * i as f32 / (n - 1) as f32) * std::f32::consts::PI;
            let sp0 = if sp.big { 4.5 } else { 2.6 } * (0.7 + 0.5 * hash(i as u64 + 1));
            let dx = sp0 * a.cos() * age;
            let dy = sp0 * a.sin() * age - 4.9 * age * age;
            if dy < -0.1 {
                continue;
            }
            let r = (0.09 * v.s).max(1.5 * v.ppp) * (1.0 - age / 2.5);
            s.disc([q[0] + dx * v.s, q[1] - dy * v.s], r, FOAM, 1.0);
        }
    }
}

/// A float every 25 m, a fisherman's cork with a pennant that goes up as the fish passes it; the best
/// round's float flies a tall chequered flag.
fn poles(s: &mut Sheet, p: &Picture) {
    let v = &p.view;
    let min = 5.0 * v.ppp;
    let each = |x: f64| -> ([f32; 2], f32) {
        let q = v.px(x, p.sea.height(x, p.t));
        (q, (0.22 * v.s).max(min))
    };
    for n in visible(p) {
        let x = p.start + n as f64 * FLOAT_EVERY;
        let (q, r) = each(x);
        let up = n as u32 <= p.floats;
        let tall = r * if up { 5.0 } else { 3.2 };
        s.ink(&[q, [q[0], q[1] - tall]], false, POLE, &|_| {
            (r * 0.12).max(v.ppp * 0.7)
        });
        let fl = if up {
            [
                [q[0], q[1] - tall],
                [q[0] + r * 2.4, q[1] - tall + r * 0.6],
                [q[0], q[1] - tall + r * 1.2],
            ]
        } else {
            [
                [q[0], q[1] - tall],
                [q[0] + r * 0.5, q[1] - tall + r * 1.4],
                [q[0], q[1] - tall + r * 1.2],
            ]
        };
        s.fill(&fl, if up { FLOAT_RED } else { FLAG_WHITE }, 1.0);
        s.ink(&fl, true, INK, &|_| v.ppp * 0.5);
    }
    if p.best > 1.0 {
        let (q, r) = each(p.start + p.best);
        let tall = r * 9.0;
        s.ink(&[q, [q[0], q[1] - tall]], false, INK, &|_| {
            (r * 0.14).max(v.ppp)
        });
        // a chequered flag, three by two
        let (fw, fh) = (r * 3.0, r * 2.0);
        for i in 0..3 {
            for j in 0..2 {
                let x = q[0] + i as f32 * fw / 3.0;
                let y = q[1] - tall + j as f32 * fh / 2.0;
                let c = if (i + j) % 2 == 0 { INK } else { FLAG_WHITE };
                s.fill(
                    &[
                        [x, y],
                        [x + fw / 3.0, y],
                        [x + fw / 3.0, y + fh / 2.0],
                        [x, y + fh / 2.0],
                    ],
                    c,
                    1.0,
                );
            }
        }
    }
}

fn floats(s: &mut Sheet, p: &Picture) {
    let v = &p.view;
    let min = 5.0 * v.ppp;
    for n in visible(p) {
        let x = p.start + n as f64 * FLOAT_EVERY;
        let q = v.px(x, p.sea.height(x, p.t));
        let r = (0.22 * v.s).max(min);
        s.disc([q[0] + v.off[0], q[1] + v.off[1]], r, FLOAT_RED, 1.0);
        s.ink(&[[q[0] - r, q[1]], [q[0] + r, q[1]]], false, FOAM, &|_| {
            v.ppp * 0.9
        });
    }
}

fn visible(p: &Picture) -> std::ops::RangeInclusive<i64> {
    let v = &p.view;
    let a = ((v.world_x(-0.1 * v.w) - p.start) / FLOAT_EVERY)
        .ceil()
        .max(1.0) as i64;
    let b = ((v.world_x(1.1 * v.w) - p.start) / FLOAT_EVERY).floor() as i64;
    a..=b.min(a + 200)
}
