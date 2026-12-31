//! The ground, painted once and held, as the film's backgrounds were painted once and composited under the
//! animation. Two paintings: the valley of the Ram River far below (`valley`, opaque), and the bench of
//! grey limestone high on Ram Mountain with the mountain's flanks falling away from it and its broken ends
//! (`bench`, on clear paper), laid over the valley and whatever passes between (clouds, the eagle).
//!
//! Painted as *Wild Life*'s large areas are: flat, opaque washes of gouache with clean edges and only the
//! brush's fine marks inside, a shape at a time, the modelling a gentle change of colour across a shape and
//! not a texture; a few printed lines (cracks, strata, the bench's edge) left showing where the paint
//! didn't quite cover them. The light is the low November sun from the west (−x): the bench and the west
//! flank lit, the east flank in shade, and the valley east of the mountain in the mountain's long shadow.

use crate::brush::{hex, inset, mix, scale, Hand, Rng};
use crate::ledge::BRINK;
use crate::view::View;

/// The rams' lane across the bench (m): west of its middle, so their shadows fall on the rock.
pub const LANE: f64 = -0.42;

/// The bench's east and west edges at `s` (m); the same at both ends, so neither player has the better
/// ground.
pub fn east(s: f64) -> f64 {
    1.0 + 0.13 * (1.6 * s).cos() + 0.07 * (3.9 * s).cos() + 0.04 * (8.7 * s).cos()
}
pub fn west(s: f64) -> f64 {
    -1.0 - 0.12 * (2.1 * s).cos() - 0.06 * (5.2 * s).cos() - 0.04 * (10.3 * s).cos()
}
/// The bench's end on the +s side at `x` (its brink is near `BRINK` on the lane).
fn end(x: f64) -> f64 {
    BRINK + 0.2 + 0.1 * (4.0 * x).cos() + 0.06 * (9.0 * x + 1.0).cos() + 0.04 * x
}
/// How far out from the bench's edge the mountain's flank reaches before the drop to the valley (m).
fn flank(s: f64, side: f64) -> f64 {
    let k = if side < 0.0 { 0.0 } else { 1.7 };
    0.42 + 0.12 * (1.3 * s + k).cos()
        + 0.06 * (3.1 * s + 2.0 * k).cos()
        + 0.05 * (s * 2.0).cos().abs()
}

/// The bench's outline in the world (m): east edge up, the far end, west edge down, the near end.
pub fn outline() -> Vec<[f64; 2]> {
    let mut pts = Vec::new();
    let n = 40;
    let lo = -end(LANE);
    let hi = end(LANE);
    for k in 0..=n {
        let s = lo + (hi - lo) * k as f64 / n as f64;
        pts.push([s, east(s)]);
    }
    for k in 1..12 {
        let x = east(hi) + (west(hi) - east(hi)) * k as f64 / 12.0;
        pts.push([end(x), x]);
    }
    for k in 0..=n {
        let s = hi - (hi - lo) * k as f64 / n as f64;
        pts.push([s, west(s)]);
    }
    for k in 1..12 {
        let x = west(lo) + (east(lo) - west(lo)) * k as f64 / 12.0;
        pts.push([-end(x), x]);
    }
    pts
}

/// Whether a ground point is under the bench or its flanks (what the held bench painting covers).
pub fn covered(s: f64, x: f64) -> bool {
    let e = end(x.clamp(west(BRINK), east(BRINK))) + 0.35;
    s.abs() < e && x > west(s) - flank(s, -1.0) && x < east(s) + flank(s, 1.0)
}

fn px_all(v: &View, pts: &[[f64; 2]]) -> Vec<[f64; 2]> {
    pts.iter().map(|p| v.px(p[0], p[1])).collect()
}

/// The screen's half-extent in the world (m), with a margin.
fn reach(v: &View) -> (f64, f64) {
    (crate::view::LONG * 0.5 + 0.6, v.wide() * 0.5 + 0.6)
}

/// The sunlit valley floor (west) and the floor in the mountain's shadow (east).
pub const FLOOR_LIT: u32 = 0xa39c72;
pub const FLOOR_SHADE: u32 = 0x5f6858;

/// Where the mountain's shadow ends on the valley floor (x, m) at `s`.
fn shadow_edge(s: f64) -> f64 {
    0.15 + 0.25 * (0.4 * s + 0.6).sin()
}

/// The valley floor's colour at a ground point, as its washes are painted.
pub fn floor(s: f64, x: f64) -> [f32; 3] {
    if x < shadow_edge(s) {
        let k = ((-x - 1.2) / 1.3).clamp(0.0, 1.0);
        mix(hex(FLOOR_LIT), hex(0xd6c79a), k * 0.7)
    } else {
        // the meadow in the mountain's shadow: the same grass, darker and cooler, lifting a little
        // toward the east where more of the sky lights it
        let k = ((x - 1.2) / 1.3).clamp(0.0, 1.0);
        mix(hex(FLOOR_SHADE), hex(0x7d8573), k * 0.6)
    }
}

/// The valley far below: its floor in two great washes, sun and the mountain's shadow; the river; the
/// spruce in dark stands; a little first snow.
pub fn valley(h: &mut Hand, v: &View) {
    let (long, wide) = reach(v);
    h.wash = 1.0;
    h.grain = 0.05;
    h.mixing = 0.012;
    h.rag = 0.15;
    let w = v.len(0.16);
    // the floor: lit khaki toward the west's haze; the shadow's edge wanders along the mountain's foot
    let mut lit = vec![[-long, -wide - 0.5]];
    let mut shade = vec![[long, wide + 0.5]];
    let n = 90;
    for k in 0..=n {
        let s = -long + 2.0 * long * k as f64 / n as f64;
        lit.push([s, shadow_edge(s)]);
        shade.push([
            long - 2.0 * long * k as f64 / n as f64,
            shadow_edge(long - 2.0 * long * k as f64 / n as f64),
        ]);
    }
    lit.push([long, -wide - 0.5]);
    shade.push([-long, wide + 0.5]);
    let vv = *v;
    h.shape(
        &px_all(v, &lit),
        v.along,
        w,
        |r, p| {
            // paler and warmer with the haze toward the screen's west edge
            let g = vv.ground(p);
            scale(
                floor(g[0], g[1].min(shadow_edge(g[0]) - 0.01)),
                1.0 + 0.02 * r.signed(),
            )
        },
        1.0,
    );
    h.shape(
        &px_all(v, &shade),
        v.along,
        w,
        |r, p| {
            let g = vv.ground(p);
            scale(
                floor(g[0], g[1].max(shadow_edge(g[0]) + 0.01)),
                1.0 + 0.02 * r.signed(),
            )
        },
        1.0,
    );
    shade_rock(h, v, long, wide);
    stands(h, v, long, wide);
    forest(h, v, long, wide);
    river(h, v, long);
}

/// In the mountain's shadow: talus fans at its foot and outcrops of grey limestone, cool and unlit, each
/// a flat wash with its top a shade paler and a printed crack or two.
fn shade_rock(h: &mut Hand, v: &View, long: f64, wide: f64) {
    let mut r = Rng::new(57);
    let n = (long * 2.0 * 1.3) as usize;
    for _ in 0..n {
        let s = r.range(-long, long);
        let x = r.range(1.6, wide + 0.1);
        let rr = r.range(0.1, 0.24);
        let c = [s, x];
        let pts = blob(&mut r, c, [rr * 1.5, rr], 24);
        let vv = *v;
        let (top, side) = (hex(0x86827b), hex(0x63615f));
        h.shape(
            &px_all(v, &pts),
            v.along,
            v.len(0.03),
            |q, p| {
                let g = vv.ground(p);
                let k = ((g[1] - c[1]) / rr * 0.5 + 0.5).clamp(0.0, 1.0);
                mix(top, side, k + 0.04 * q.signed())
            },
            1.0,
        );
        h.wash = 0.0;
        h.rag = 0.1;
        let a = v.px(s - rr * 0.8, x + r.signed() * rr * 0.3);
        let b = v.px(s + rr * 0.6, x + r.signed() * rr * 0.3);
        h.stroke(a, b, v.ppp * 0.45, hex(0x46443f), 0.6);
        h.wash = 1.0;
        h.rag = 0.15;
    }
    // the talus at the mountain's foot: paler fans of broken stone spread out of the gullies
    for k in 0..5 {
        let s = -long + (k as f64 + 0.5) * 2.0 * long / 5.0 + r.signed() * 0.4;
        let c = [s, 1.75 + 0.08 * r.signed()];
        let fan = blob(&mut r, c, [0.28, 0.2], 26);
        let vv = *v;
        h.shape(
            &px_all(v, &fan),
            v.across,
            v.len(0.03),
            |q, p| {
                let g = vv.ground(p);
                let out = ((g[1] - c[1]) / 0.2 * 0.5 + 0.5).clamp(0.0, 1.0);
                mix(hex(0x77746e), hex(0x66675f), out + 0.08 * q.signed())
            },
            1.0,
        );
    }
}

/// The spruce forest on the shaded side: many crowns, each a small dark star seen from above (a
/// spruce's whorls of branches), the sky's light on its east tips, close-set in woods and thinning out.
fn forest(h: &mut Hand, v: &View, long: f64, wide: f64) {
    let mut r = Rng::new(83);
    let woods = (long * 2.0 * 0.9) as usize;
    let (dark, tip) = (hex(0x2d3a33), hex(0x4a5a4c));
    h.rag = 0.12;
    for _ in 0..woods {
        let c = [r.range(-long, long), r.range(1.9, wide + 0.3)];
        let n = r.range(8.0, 18.0) as usize;
        let spread = r.range(0.25, 0.5);
        for _ in 0..n {
            let p = [c[0] + r.signed() * spread, c[1] + r.signed() * spread * 0.6];
            let rr = r.range(0.05, 0.09);
            let star: Vec<[f64; 2]> = (0..14)
                .map(|k| {
                    let a = k as f64 / 14.0 * std::f64::consts::TAU;
                    let m = if k % 2 == 0 { 1.0 } else { 0.55 };
                    v.px(p[0] + a.cos() * rr * m, p[1] + a.sin() * rr * m)
                })
                .collect();
            h.shape(&star, v.along, v.len(0.012), |_, _| dark, 1.0);
            h.dab(
                v.px(p[0], p[1] + rr * 0.35),
                v.len(rr * 0.4),
                v.along,
                tip,
                0.8,
            );
        }
    }
}

/// The river: a winding pale ribbon down the valley's west side, gravel bars cream beside it.
fn river(h: &mut Hand, v: &View, long: f64) {
    let mid = |s: f64| -1.78 + 0.2 * (0.55 * s).sin() + 0.07 * (1.3 * s + 0.4).sin();
    let half = |s: f64| 0.07 + 0.02 * (0.9 * s).sin();
    let ribbon = |off: f64, wd: &dyn Fn(f64) -> f64| {
        let n = 40;
        let mut pts = Vec::with_capacity(2 * n + 2);
        for k in 0..=n {
            let s = -long + 2.0 * long * k as f64 / n as f64;
            pts.push([s, mid(s) + off - wd(s)]);
        }
        for k in (0..=n).rev() {
            let s = -long + 2.0 * long * k as f64 / n as f64;
            pts.push([s, mid(s) + off + wd(s)]);
        }
        pts
    };
    // the gravel first, a wider band, then the water down its middle
    let bars = ribbon(0.03, &|s| half(s) + 0.07 + 0.04 * (1.7 * s).sin().abs());
    h.shape(
        &px_all(v, &bars),
        v.along,
        v.len(0.04),
        |_, _| hex(0xd9cca6),
        1.0,
    );
    let water = ribbon(0.0, &half);
    h.shape(
        &px_all(v, &water),
        v.along,
        v.len(0.035),
        |r, _| mix(hex(0x9fb9c0), hex(0xc6d6d6), 0.5 + 0.2 * r.signed()),
        1.0,
    );
}

/// Stands of spruce: dark flat shapes, lit on their west sides; on the east in the mountain's shadow.
fn stands(h: &mut Hand, v: &View, long: f64, wide: f64) {
    let mut r = Rng::new(31);
    let n = (long * 2.0 * 1.6) as usize;
    for k in 0..n * 2 {
        let side = if k % 2 == 0 { -1.0 } else { 1.0 };
        let s = r.range(-long, long);
        let x = side * r.range(1.75, wide + 0.2);
        if side < 0.0 && (x + 1.78).abs() < 0.3 {
            continue;
        }
        let rad = r.range(0.12, 0.26);
        let (dark, lit) = if side < 0.0 {
            (hex(0x5d6644), hex(0x7d8557))
        } else {
            (hex(0x34413a), hex(0x46534a))
        };
        // a stand: a few crowns of spruce run together
        for j in 0..3 {
            let c = [s + (j as f64 - 1.0) * rad * 1.1, x + r.signed() * rad * 0.4];
            let rr = rad * r.range(0.6, 1.0);
            let pts = blob(&mut r, c, [rr * 1.2, rr], 28);
            let vv = *v;
            h.shape(
                &px_all(v, &pts),
                v.along,
                v.len(0.03),
                |_, p| {
                    let g = vv.ground(p);
                    mix(lit, dark, ((g[1] - c[1]) / rr * 0.6 + 0.5).clamp(0.0, 1.0))
                },
                1.0,
            );
        }
        // first snow, in the shade on the east
        if side > 0.0 && r.unit() < 0.4 {
            let q = blob(
                &mut r,
                [s + rad * 2.2, x + 0.1],
                [rad * 0.6, rad * 0.35],
                24,
            );
            h.shape(
                &px_all(v, &q),
                v.along,
                v.len(0.025),
                |_, _| hex(0xc3c8cf),
                1.0,
            );
        }
    }
}

/// A rounded, uneven outline about `c` (m), half-axes `r` (along, across).
pub fn blob(rng: &mut Rng, c: [f64; 2], r: [f64; 2], n: usize) -> Vec<[f64; 2]> {
    let ph = [rng.unit() * 6.3, rng.unit() * 6.3];
    let amp = [rng.range(0.06, 0.16), rng.range(0.03, 0.08)];
    (0..n)
        .map(|k| {
            let a = k as f64 / n as f64 * std::f64::consts::TAU;
            let m = 1.0 + amp[0] * (2.0 * a + ph[0]).cos() + amp[1] * (3.0 * a + ph[1]).cos();
            [c[0] + a.cos() * r[0] * m, c[1] + a.sin() * r[1] * m]
        })
        .collect()
}

/// The bench, the mountain's flanks under its edges, its broken ends and their scree, the printed lines.
pub fn bench(h: &mut Hand, v: &View) {
    h.wash = 1.0;
    h.grain = 0.06;
    h.mixing = 0.012;
    h.rag = 0.15;
    flanks(h, v);
    ends(h, v);
    top(h, v);
    marks(h, v);
}

/// The flank beyond each long edge, seen from above as it falls away: lit rose ochre on the west, cool
/// violet in shade on the east, its strata printed along it and its gullies a darker wash.
fn flanks(h: &mut Hand, v: &View) {
    let lo = -end(LANE) - 0.25;
    let hi = end(LANE) + 0.25;
    for side in [-1.0, 1.0] {
        let n = 50;
        let edge = |s: f64| {
            if side < 0.0 {
                west(s) + 0.06
            } else {
                east(s) - 0.06
            }
        };
        let mut pts = Vec::with_capacity(2 * n + 2);
        for k in 0..=n {
            let s = lo + (hi - lo) * k as f64 / n as f64;
            pts.push([s, edge(s)]);
        }
        for k in (0..=n).rev() {
            let s = lo + (hi - lo) * k as f64 / n as f64;
            pts.push([s, edge(s) + side * flank(s, side)]);
        }
        let vv = *v;
        let (near, far) = if side < 0.0 {
            (hex(0xcaa784), hex(0xa48a72))
        } else {
            (hex(0x7a7272), hex(0x625d60))
        };
        h.shape(
            &px_all(v, &pts),
            v.along,
            v.len(0.05),
            |r, p| {
                let g = vv.ground(p);
                let out = ((g[1] - edge(g[0])) * side / flank(g[0], side)).clamp(0.0, 1.0);
                mix(near, far, out + 0.03 * r.signed())
            },
            1.0,
        );
        // the strata: printed lines along the face
        h.wash = 0.0;
        h.rag = 0.1;
        h.dry = 0.0;
        for k in 1..3 {
            let f = k as f64 / 3.0;
            let mut line = Vec::new();
            let mut s = lo + 0.2;
            while s < hi - 0.2 {
                line.push(v.px(s, edge(s) + side * flank(s, side) * f));
                s += 0.08;
            }
            let c = if side < 0.0 {
                hex(0x86684f)
            } else {
                hex(0x47444a)
            };
            h.line(&line, v.ppp * 0.45, c, 0.55);
        }
        h.wash = 1.0;
        h.rag = 0.15;
    }
}

/// The broken ends: a shaded drop under each lip, then the scree fanning out below in stones.
fn ends(h: &mut Hand, v: &View) {
    for side in [-1.0, 1.0] {
        let (xw, xe) = (west(BRINK) - 0.3, east(BRINK) + 0.3);
        let n = 14;
        let mut drop = Vec::new();
        for k in 0..=n {
            let x = xw + (xe - xw) * k as f64 / n as f64;
            drop.push([side * (end(x.clamp(xw + 0.3, xe - 0.3)) - 0.05), x]);
        }
        for k in (0..=n).rev() {
            let x = xw + (xe - xw) * k as f64 / n as f64;
            drop.push([
                side * (end(x.clamp(xw + 0.3, xe - 0.3)) + 0.75 + 0.15 * (x * 3.0).cos()),
                x,
            ]);
        }
        let vv = *v;
        h.shape(
            &px_all(v, &drop),
            v.across,
            v.len(0.05),
            |_, p| {
                let g = vv.ground(p);
                let k = ((g[0].abs() - BRINK - 0.2) / 0.8).clamp(0.0, 1.0);
                mix(hex(0x57514e), hex(0x8f8577), k)
            },
            1.0,
        );
        let mut r = Rng::new(if side > 0.0 { 5 } else { 6 });
        for k in 0..36 {
            let u = k as f64 / 36.0;
            let x = r.range(xw + 0.15, xe - 0.15);
            let s = side * (end(x.clamp(xw + 0.3, xe - 0.3)) + 0.1 + u * 0.8 + r.unit() * 0.15);
            let size = 0.1 * (1.0 - 0.6 * u) * r.range(0.7, 1.2);
            stone(h, v, s, x, size, &mut r);
        }
    }
}

/// A stone seen from above: its lit west half, its shaded east, its shadow laid east.
fn stone(h: &mut Hand, v: &View, s: f64, x: f64, size: f64, r: &mut Rng) {
    let shadow = blob(r, [s, x + size * 0.5], [size, size * 0.8], 20);
    h.shape(
        &px_all(v, &shadow),
        v.along,
        v.len(size * 0.3),
        |_, _| hex(0x6a625f),
        1.0,
    );
    let body = blob(r, [s, x], [size, size * 0.8], 20);
    let vv = *v;
    let base = mix(hex(0xc8b796), hex(0xa99a83), r.unit());
    h.shape(
        &px_all(v, &body),
        v.along,
        v.len(size * 0.3),
        |_, p| {
            let g = vv.ground(p);
            mix(
                scale(base, 1.08),
                scale(base, 0.72),
                ((g[1] - x) / size * 0.8 + 0.5).clamp(0.0, 1.0),
            )
        },
        1.0,
    );
}

/// The bench's top: one wash of limestone along its length, warmer toward the lit west, cooler toward
/// the east, the rams' lane worn paler; then a few slabs between the cracks a shade off the rest.
fn top(h: &mut Hand, v: &View) {
    let outline = px_all(v, &outline());
    let vv = *v;
    let stone = hex(0xc9b791);
    h.shape(
        &outline,
        v.along,
        v.len(0.1),
        |r, p| {
            let g = vv.ground(p);
            let lane = (-(g[1] - LANE).powi(2) / 0.35).exp();
            let west_k = ((-g[1] - 0.2) / 0.8).clamp(0.0, 1.0);
            let east_k = ((g[1] - 0.2) / 0.8).clamp(0.0, 1.0);
            let c = mix(stone, hex(0xe0cfa8), lane * 0.5 + 0.02 * r.signed());
            let c = mix(c, hex(0xd9b07a), west_k * 0.35);
            mix(c, hex(0xa49a8e), east_k * 0.45)
        },
        1.0,
    );
    // slabs: a few broad planes across the bench, each a shade off, edged by its cracks
    let mut r = Rng::new(12);
    let cuts = [-2.9, -1.6, -0.3, 1.1, 2.4, 3.5];
    for k in 0..cuts.len() - 1 {
        if k % 2 == 1 {
            continue;
        }
        let (a, b) = (cuts[k] + 0.08, cuts[k + 1] - 0.08);
        let x0 = r.range(0.0, 0.25);
        let pts = [
            [a, east(a) - 0.12],
            [b, east(b) - 0.15],
            [b + 0.05, LANE + 0.45 + x0],
            [a + 0.08, LANE + 0.5],
        ];
        let tone = if k % 4 == 0 { 0.94 } else { 1.04 };
        h.shape(
            &px_all(v, &pts),
            v.along,
            v.len(0.07),
            |_, p| {
                let g = vv.ground(p);
                let east_k = ((g[1] - 0.2) / 0.8).clamp(0.0, 1.0);
                scale(mix(stone, hex(0xa49a8e), east_k * 0.45), tone)
            },
            1.0,
        );
    }
    // the printed edge of the bench, left showing where the paint didn't quite reach it
    h.wash = 0.0;
    h.rag = 0.08;
    h.dry = 0.0;
    let edge = inset(&outline, v.ppp * 0.6);
    let print = hex(0x4a3a2e);
    for (k, p) in edge.windows(2).enumerate() {
        if (k * 7 + 3) % 11 < 3 {
            continue;
        }
        h.stroke(p[0], p[1], v.ppp * 0.5, print, 0.6);
    }
    h.wash = 1.0;
    h.rag = 0.15;
}

/// What lies on the bench: printed cracks, a little lichen, dry grass at the edges, a few stones.
fn marks(h: &mut Hand, v: &View) {
    let mut r = Rng::new(12);
    h.wash = 0.0;
    h.rag = 0.15;
    h.dry = 0.0;
    for s0 in [-2.9, -1.6, -0.3, 1.1, 2.4, 3.5] {
        let x0 = west(s0) + 0.1;
        let x1 = east(s0) - r.range(0.1, 0.6);
        let mut pts = Vec::new();
        let mut ss: f64 = s0;
        let n = 8;
        for k in 0..=n {
            let x = x0 + (x1 - x0) * k as f64 / n as f64;
            ss += r.signed() * 0.04;
            pts.push(v.px(ss, x));
        }
        h.line(&pts, v.ppp * 0.55, hex(0x5a4b3e), 0.7);
    }
    h.wash = 1.0;
    // lichen: orange crusts, a few
    for _ in 0..40 {
        let s = r.range(-BRINK, BRINK);
        let x = r.range(west(s) + 0.1, east(s) - 0.1);
        if (x - LANE).abs() < 0.45 {
            continue;
        }
        let c = if r.unit() < 0.6 {
            hex(0xd08a3a)
        } else {
            hex(0xb7b98a)
        };
        h.dab(v.px(s, x), v.len(r.range(0.02, 0.04)), v.along, c, 1.0);
    }
    // dry grass along the edges, in tufts
    h.wash = 0.6;
    for side in [0, 1] {
        for _ in 0..34 {
            let s = r.range(-BRINK - 0.1, BRINK + 0.1);
            let x = if side == 0 {
                west(s) + r.range(0.06, 0.25)
            } else {
                east(s) - r.range(0.06, 0.3)
            };
            let base = v.px(s, x);
            for _ in 0..5 {
                let tip = v.px(s + r.signed() * 0.1, x + r.signed() * 0.1);
                let c = mix(hex(0xc29d55), hex(0xe2cc8c), r.unit());
                h.stroke(base, tip, v.len(0.01), c, 1.0);
            }
        }
    }
    h.wash = 1.0;
    for _ in 0..14 {
        let s = r.range(-BRINK, BRINK);
        let x = r.range(west(s) + 0.2, east(s) - 0.3);
        if (x - LANE).abs() < 0.55 {
            continue;
        }
        let size = r.range(0.04, 0.08);
        stone(h, v, s, x, size, &mut r);
    }
}

/// What has gone of each end (m, seat 0's then seat 1's) in a round that ran too long: a broken lip of
/// darker rock where the bench was, its new edge ragged with the stones about to go.
pub fn crumbled(h: &mut Hand, v: &View, lost: [f64; 2]) {
    let mut r = Rng::new(71);
    for (i, &gone) in lost.iter().enumerate() {
        if gone <= 0.01 {
            continue;
        }
        let side = if i == 0 { -1.0 } else { 1.0 };
        let (xw, xe) = (west(BRINK) - 0.05, east(BRINK) + 0.05);
        let n = 12;
        let edge = |x: f64, k: usize| end(x) - gone + 0.04 * ((k * 7 % 5) as f64 - 2.0);
        let mut pts = Vec::with_capacity(2 * n + 2);
        for k in 0..=n {
            let x = xw + (xe - xw) * k as f64 / n as f64;
            pts.push(v.px(side * edge(x, k), x));
        }
        for k in (0..=n).rev() {
            let x = xw + (xe - xw) * k as f64 / n as f64;
            pts.push(v.px(side * (BRINK + 0.9), x));
        }
        h.wash = 1.0;
        h.rag = 0.2;
        h.shape(
            &pts,
            v.across,
            v.len(0.04),
            |q, _| mix(hex(0x4e4846), hex(0x5f5853), 0.5 + 0.4 * q.signed()),
            1.0,
        );
        for k in 0..10 {
            let x = xw + (xe - xw) * (k as f64 + 0.5) / 10.0;
            let s = side * (edge(x, k) + 0.05 + 0.1 * r.unit());
            stone(h, v, s, x, 0.05 + 0.04 * r.unit(), &mut r);
        }
    }
}
