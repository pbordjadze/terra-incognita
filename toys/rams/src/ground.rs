//! The ground: one painting, made once and held under every sheet of the rams (as the film's backgrounds
//! were painted once and composited under the animation). A bench of grey limestone high on Ram Mountain,
//! running between the two players, its ends broken off into scree; below it on both sides, far down, the
//! valley of the Ram River in October: spruce, aspens gone gold, the river's gravel bars, all a little
//! blued by the air between. The light is the low afternoon sun from the west (−x): the west cliff lit, the
//! east cliff in shade.

use crate::brush::{hex, mix, scale, Hand, Rng};
use crate::ledge::BRINK;
use crate::view::View;

/// The rams' lane across the bench (m): west of its middle, so their shadows fall on the rock.
pub const LANE: f64 = -0.4;

/// The bench's east and west edges at `s` (m); the same at both ends, so neither player has the better
/// ground.
pub fn east(s: f64) -> f64 {
    1.55 + 0.16 * (1.6 * s).cos() + 0.08 * (3.9 * s).cos() + 0.04 * (8.7 * s).cos()
}
pub fn west(s: f64) -> f64 {
    -1.4 - 0.14 * (2.1 * s).cos() - 0.07 * (5.2 * s).cos() - 0.04 * (10.3 * s).cos()
}
/// The bench's end on the +s side at `x` (its brink is near `BRINK` on the lane).
fn end(x: f64) -> f64 {
    BRINK + 0.2 + 0.1 * (4.0 * x).cos() + 0.06 * (9.0 * x + 1.0).cos() + 0.04 * x
}

/// The bench's outline in the world (m): east edge up, the far end, west edge down, the near end.
pub fn outline() -> Vec<[f64; 2]> {
    let mut pts = Vec::new();
    let n = 40;
    let x_e = |s: f64| east(s);
    let x_w = |s: f64| west(s);
    let lo = -end(LANE);
    let hi = end(LANE);
    for k in 0..=n {
        let s = lo + (hi - lo) * k as f64 / n as f64;
        pts.push([s, x_e(s)]);
    }
    for k in 1..12 {
        let x = x_e(hi) + (x_w(hi) - x_e(hi)) * k as f64 / 12.0;
        pts.push([end(x), x]);
    }
    for k in 0..=n {
        let s = hi - (hi - lo) * k as f64 / n as f64;
        pts.push([s, x_w(s)]);
    }
    for k in 1..12 {
        let x = x_w(lo) + (x_e(lo) - x_w(lo)) * k as f64 / 12.0;
        pts.push([-end(x), x]);
    }
    pts
}

fn px_all(v: &View, pts: &[[f64; 2]]) -> Vec<[f64; 2]> {
    pts.iter().map(|p| v.px(p[0], p[1])).collect()
}

/// The valley far below (everything not bench), then the cliffs, then the bench.
pub fn paint(h: &mut Hand, v: &View) {
    let wide = v.wide() * 0.5 + 0.6;
    let long = crate::view::LONG * 0.5 + 0.6;
    valley(h, v, long, wide);
    cliffs(h, v);
    bench(h, v);
    marks(h, v);
}

/// Green-dark under, then the forest's crowns, the gold aspens, the meadows and the river, small with
/// distance.
fn valley(h: &mut Hand, v: &View, long: f64, wide: f64) {
    let all = px_all(
        v,
        &[[-long, -wide], [long, -wide], [long, wide], [-long, wide]],
    );
    let base = hex(0x4a6352);
    h.rag = 0.6;
    h.dry = 0.1;
    h.row = 0.6;
    h.fill(
        &all,
        v.along,
        v.len(0.28),
        |r, _| scale(base, 0.85 + 0.3 * r.unit()),
        1.0,
    );
    // the river: a winding band of pale water down the valley's west side, gravel bars beside it
    let river = |s: f64| -2.15 + 0.3 * (0.55 * s).sin() + 0.1 * (1.3 * s + 0.4).sin();
    let mut s = -long;
    while s < long {
        let x = river(s);
        let p = v.px(s, x - 0.32);
        let q = v.px(s + 0.4, river(s + 0.4) - 0.3);
        h.stroke(p, q, v.len(0.16), hex(0xcfc4a6), 0.9);
        let p = v.px(s, x);
        let q = v.px(s + 0.35, river(s + 0.35));
        let c = mix(hex(0x86a9ae), hex(0xb9d0cc), h.rng.unit());
        h.stroke(p, q, v.len(0.11), c, 1.0);
        s += 0.3;
    }
    // meadows, dry and gold-grey, and stands of aspen gone yellow, among the spruce
    let mut r = Rng::new(77);
    for _ in 0..(long * wide * 2.2) as usize {
        let s = r.range(-long, long);
        let x = r.range(-wide, wide);
        if x > west(s) - 0.2 && x < east(s) + 0.2 && s.abs() < BRINK + 0.5 {
            continue;
        }
        let kind = r.unit();
        let rad = r.range(0.25, 0.6);
        // November: the aspens bare and grey-mauve, the meadows dry gold, the first snow lying in them
        let c = if kind < 0.3 {
            hex(0x9d8f92)
        } else if kind < 0.48 {
            hex(0xbca468)
        } else if kind < 0.62 {
            hex(0xe4e8e6)
        } else {
            hex(0x5a7552)
        };
        for _ in 0..7 {
            let p = v.px(s + r.signed() * rad, x + r.signed() * rad * 0.7);
            h.dab(p, v.len(0.14), v.along, c, 0.9);
        }
    }
    // the spruce: a crown is a dark dab with a lit west side, thousands of them
    let mut r = Rng::new(31);
    let dark = hex(0x223b2f);
    let lit = hex(0x56744d);
    let n = (long * wide * 26.0) as usize;
    for _ in 0..n {
        let s = r.range(-long, long);
        let x = r.range(-wide, wide);
        if x > west(s) - 0.3 && x < east(s) + 0.3 && s.abs() < BRINK + 0.6 {
            continue;
        }
        if (x - river(s)).abs() < 0.45 {
            continue;
        }
        let c = v.px(s, x);
        let rr = v.len(r.range(0.07, 0.13));
        h.dab(c, rr, v.across, mix(dark, hex(0x2c4a3a), r.unit()), 0.95);
        let l = v.px(s, x - 0.04);
        h.dab(l, rr * 0.55, v.along, lit, 0.8);
    }
    // the air between: a thin cool haze over the valley, a broad wash
    h.rag = 0.8;
    h.dry = 0.7;
    h.row = 1.0;
    h.fill(&all, v.along, v.len(0.5), |_, _| hex(0xa7b8b8), 0.22);
}

/// The cliffs under the bench's edges, seen from above: the west face lit and warm, the east in shade,
/// a band each, streaked down the rock.
fn cliffs(h: &mut Hand, v: &View) {
    h.rag = 0.7;
    h.dry = 0.45;
    let steps = 90;
    let lo = -end(LANE) - 0.2;
    let hi = end(LANE) + 0.2;
    for k in 0..steps {
        let s = lo + (hi - lo) * k as f64 / steps as f64;
        let ds = (hi - lo) / steps as f64;
        // the east: shade, cool and deep, a broad shadow down onto the forest beyond it
        let e = east(s);
        let a = v.px(s, e - 0.05);
        let b = v.px(s + ds * 0.4, e + 0.75 + 0.15 * (s * 2.3).sin());
        let c = mix(hex(0x3e4058), hex(0x52516b), h.rng.unit());
        h.stroke(a, b, v.len(0.09), c, 1.0);
        let b2 = v.px(s, e + 1.4);
        h.stroke(b, b2, v.len(0.12), hex(0x2c3a40), 0.5);
        // the west: lit, rose and ochre rock
        let w = west(s);
        let a = v.px(s, w + 0.05);
        let b = v.px(s - ds * 0.3, w - 0.55 - 0.12 * (s * 1.9).cos());
        let c = if h.rng.unit() < 0.3 {
            hex(0xa98068)
        } else {
            hex(0xc6a183)
        };
        h.stroke(a, b, v.len(0.08), c, 1.0);
    }
    // the ends' drop, in shade under their lips
    for side in [-1.0, 1.0] {
        let n = 24;
        for k in 0..n {
            let x = west(BRINK) + (east(BRINK) - west(BRINK)) * k as f64 / n as f64;
            let s0 = side * (end(x) - 0.05);
            let a = v.px(s0, x);
            let b = v.px(s0 + side * 0.45, x + 0.1);
            let c = mix(hex(0x403f55), hex(0x55536a), h.rng.unit());
            h.stroke(a, b, v.len(0.08), c, 1.0);
        }
    }
    // the broken ends: blocks of rock stepping down into the scree, the scree fanning out below
    for side in [-1.0, 1.0] {
        let mut r = Rng::new(if side > 0.0 { 5 } else { 6 });
        for k in 0..70 {
            let u = k as f64 / 70.0;
            let x = r.range(west(BRINK) + 0.1, east(BRINK) - 0.1);
            let s = side * (end(x) + 0.05 + u * u * 2.0 + r.unit() * 0.25);
            let size = 0.16 * (1.0 - 0.7 * u);
            let p = v.px(s, x);
            let c = mix(hex(0x9c917f), hex(0x6f6a62), u + 0.3 * r.unit());
            h.dab(p, v.len(size), v.across, c, 1.0);
            // its shadow east
            let q = v.px(s, x + size * 0.9);
            h.dab(q, v.len(size * 0.7), v.across, hex(0x3b3c52), 0.7);
        }
    }
}

/// The bench's top: limestone, worn paler along the rams' lane, cracked across, lichen and dry grass.
fn bench(h: &mut Hand, v: &View) {
    let outline = px_all(v, &outline());
    let stone = hex(0xbfae8d);
    let pale = hex(0xdbc9a4);
    let warm = hex(0xd0a66c);
    h.rag = 0.55;
    h.dry = 0.35;
    h.row = 0.7;
    let vv = *v;
    // an underpainting first, broad and wet, so no gap in the strokes shows the board
    h.row = 0.5;
    h.dry = 0.0;
    h.rag = 0.3;
    h.fill(&outline, v.along, v.len(0.09), |_, _| stone, 1.0);
    h.rag = 0.55;
    h.row = 0.6;
    h.dry = 0.25;
    let tilt = [
        v.along[0] * 0.9 + v.across[0] * 0.44,
        v.along[1] * 0.9 + v.across[1] * 0.44,
    ];
    h.fill(
        &outline,
        tilt,
        v.len(0.1),
        |r, p| {
            let g = vv.ground(p);
            // the lane worn pale; warmer toward the lit west; darker nearer the shaded east
            let lane = (-(g[1] - LANE).powi(2) / 0.5).exp();
            let east_k = ((g[1] - 0.6) / 1.6).clamp(0.0, 1.0);
            let c = mix(stone, pale, lane * 0.55 + 0.2 * r.unit());
            let c = mix(c, warm, (0.25 - g[1] * 0.12).clamp(0.0, 0.4) * r.unit());
            scale(c, 1.0 - 0.18 * east_k)
        },
        1.0,
    );
    // slabs: here and there a long, thin glaze of a slightly different stone, along the bench
    let mut r = Rng::new(11);
    h.rag = 0.7;
    h.dry = 0.6;
    for _ in 0..26 {
        let s = r.range(-BRINK, BRINK);
        let x = r.range(west(s) + 0.2, east(s) - 0.2);
        let a = v.px(s, x);
        let b = v.px(
            s + r.range(0.5, 1.2) * r.signed().signum(),
            x + r.signed() * 0.25,
        );
        let c = mix(hex(0xb0a084), hex(0xd2c19f), r.unit());
        h.stroke(a, b, v.len(r.range(0.05, 0.09)), c, 0.6);
    }
}

/// What lies on the bench: cracks, lichen, grass and stones.
fn marks(h: &mut Hand, v: &View) {
    let mut r = Rng::new(12);
    let pale = hex(0xdbc9a4);
    // cracks across the bench, a dark line with its lit lip
    h.rag = 0.35;
    h.dry = 0.0;
    for _ in 0..4 {
        let s = r.range(-BRINK + 0.3, BRINK - 0.3);
        let x0 = west(s) + 0.05 + r.unit() * 0.8;
        let x1 = x0 + r.range(0.3, 1.4);
        let mut pts = Vec::new();
        let mut ss = s;
        let n = 6;
        for k in 0..=n {
            let x = x0 + (x1 - x0) * k as f64 / n as f64;
            ss += r.signed() * 0.07;
            pts.push(v.px(ss, x));
        }
        h.line(&pts, v.len(0.014), hex(0x6a5e50), 0.75);
    }
    // lichen: orange and grey-green crusts; and tufts of dry grass along the edges
    h.rag = 0.6;
    h.dry = 0.2;
    for _ in 0..140 {
        let s = r.range(-BRINK, BRINK);
        let x = r.range(west(s) + 0.05, east(s) - 0.05);
        if (x - LANE).abs() < 0.45 {
            continue;
        }
        let c = if r.unit() < 0.55 {
            hex(0xd4882c)
        } else {
            hex(0xbdbf86)
        };
        h.dab(v.px(s, x), v.len(r.range(0.03, 0.07)), v.along, c, 0.9);
    }
    for side in [0, 1] {
        for _ in 0..70 {
            let s = r.range(-BRINK - 0.1, BRINK + 0.1);
            let x = if side == 0 {
                west(s) + r.range(0.05, 0.4)
            } else {
                east(s) - r.range(0.05, 0.5)
            };
            let base = v.px(s, x);
            for _ in 0..4 {
                let tip = v.px(s + r.signed() * 0.12, x + r.signed() * 0.12);
                let c = mix(hex(0xc9a55a), hex(0xe0c98a), r.unit());
                h.stroke(base, tip, v.len(0.012), c, 0.95);
            }
        }
    }
    // stones on the bench, each with its shadow laid east
    h.rag = 0.5;
    for _ in 0..40 {
        let s = r.range(-BRINK, BRINK);
        let x = r.range(west(s) + 0.2, east(s) - 0.3);
        if (x - LANE).abs() < 0.5 {
            continue;
        }
        let size = r.range(0.04, 0.11);
        h.dab(
            v.px(s, x + size * 1.2),
            v.len(size * 1.1),
            v.across,
            hex(0x5c5d78),
            0.75,
        );
        h.dab(
            v.px(s, x),
            v.len(size),
            v.along,
            mix(hex(0x9b8f7c), pale, r.unit()),
            1.0,
        );
    }
}
