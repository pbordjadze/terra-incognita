//! What moves, drawn anew for every drawing: the caves the gas melts, the towers a layer at a time, a
//! tower going over, the steam and the chunks of a fallen tower. Each figure is cut card with a clean
//! edge, backlit: its light shows at its rims and through its thin walls. Then a last pass of the
//! brightest things again through diffusion, which is where the film's glow comes from.

use crate::brush::{mix, scale, Brush};
use crate::rng::hash;
use crate::scenery::{strands, SUN};
use crate::sim::{surface, Fall, Layer, Vent, World, LAYER};

const ICE_LIT: [f64; 3] = [1.15, 0.86, 0.62];
const ICE: [f64; 3] = [0.55, 0.72, 0.95];
/// the towers' card: blue ice seen against the light, a shade for each layer
const TOWER: [f64; 3] = [0.1, 0.15, 0.3];
const FRESH: [f64; 3] = [0.3, 0.34, 0.48];
const HOLLOW: [f64; 3] = [0.012, 0.016, 0.04];
const STEAM_LIT: [f64; 3] = [1.0, 0.82, 0.6];
const STEAM_SHADE: [f64; 3] = [0.5, 0.55, 0.72];

/// The caves: hollows cut out of the one mass of ice, dark inside, the light coming through only where
/// the roof is thin, frost hanging from it, and the vent's warm mouth on the floor.
pub fn caves(b: &mut Brush, w: &World, t: f64) {
    for v in &w.vents {
        let (c, h) = v.cave_at();
        // the throat up to the snow
        let s = surface(v.x);
        let tw = 0.12 + 0.06 * v.flux;
        b.card([v.x, c[1]], [v.x, s - tw], tw, HOLLOW);
        // a flat floor and a domed roof, melted out in lobes where the warm air eddied
        for k in 0..9 {
            let (x, top) = dome(v, c, h, k);
            let r = ((top - v.floor) * 0.5).min(h[0] * 0.45).max(0.12);
            b.card([x, v.floor + r], [x, top - r], r, HOLLOW);
        }
        cave_light(b, v, c, h, t);
    }
}

/// The roof's height over one of a cave's lobes (k of 0..9).
fn dome(v: &Vent, c: [f64; 2], h: [f64; 2], k: u32) -> (f64, f64) {
    let u = (k as f64 / 8.0) * 2.0 - 1.0;
    let x = c[0] + u * (h[0] - 0.3) + (hash(v.seed, k) - 0.5) * 0.2;
    let top = v.floor + 2.0 * h[1] * (1.0 - u * u * 0.8).max(0.05).sqrt();
    (x, top)
}

fn cave_light(b: &mut Brush, v: &Vent, c: [f64; 2], h: [f64; 2], t: f64) {
    let s = surface(v.x);
    // the ice's light through the roof: a thin line just inside it, brightest where the roof is thin
    let mut last: Option<[f64; 2]> = None;
    for k in 0..9 {
        let (x, top) = dome(v, c, h, k);
        let p = [x, top - 0.05];
        if let Some(a) = last {
            let thin = (1.0 / (s - top).max(0.5)).min(1.6);
            b.rim(a, p, 0.018, scale(ICE, 0.5 * thin));
        }
        last = Some(p);
    }
    // the throat's walls, the light coming down them from the hole in the snow
    let tw = 0.12 + 0.06 * v.flux;
    for side in [-1.0, 1.0] {
        let x = v.x + side * (tw - 0.02);
        b.rim([x, c[1] + h[1]], [x, s - 0.05], 0.012, scale(ICE, 0.35));
    }
    // hoarfrost hanging from the roof: it grows where the moist air meets the cold ice
    let n = (8.0 + 8.0 * h[0]) as u32;
    for k in 0..n {
        let u = hash(v.seed, 100 + k) * 2.0 - 1.0;
        let x = c[0] + u * (h[0] - 0.45);
        let y = v.floor + 2.0 * h[1] * (1.0 - u * u * 0.8).max(0.05).sqrt() - 0.08;
        let len = 0.06 + 0.18 * hash(v.seed, 200 + k);
        let tip = [x + (hash(v.seed, 300 + k) - 0.5) * 0.05, y - len];
        b.rim([x, y], tip, 0.01, scale([0.85, 0.97, 1.2], 0.35));
    }
    // the warm ground of the floor and the vent's mouth glowing on it
    let floor = v.floor + 0.04;
    b.rim(
        [c[0] - h[0] * 0.8, floor],
        [c[0] + h[0] * 0.8, floor],
        0.02,
        scale([1.0, 0.5, 0.25], 0.18 + 0.2 * v.flux),
    );
    b.rim(
        [v.x - 0.18, floor + 0.02],
        [v.x + 0.18, floor + 0.02],
        0.035,
        scale([1.0, 0.55, 0.2], 0.9 * v.flux),
    );
    b.dab(
        [v.x, floor + 0.2],
        0.35,
        0.35,
        scale([1.0, 0.5, 0.2], 0.18 * v.flux),
    );
    // the gas going up the dark, a faint strand at a time
    for k in 0..4 {
        let f = (t * (0.4 + 0.25 * v.flux) + k as f64 / 4.0 + hash(v.seed, 7)).fract();
        let y = floor + f * (s - floor);
        let x = v.x + (t * 1.3 + k as f64 * 1.7).sin() * 0.2 * (1.0 - f) * h[0];
        let a = 0.12 * v.flux * (1.0 - f * 0.7) * (f * 6.0).min(1.0);
        let seed = v.seed ^ k;
        strands(
            b,
            [x, y],
            [0.0, 1.0],
            0.25,
            seed,
            scale([0.9, 0.85, 0.85], a),
        );
    }
}

/// The towers, each layer a piece of card a shade apart, lit at the rim toward the sun and through its
/// thin walls, the newest rime pale, and the crest open.
pub fn towers(b: &mut Brush, w: &World) {
    for v in &w.vents {
        let n = v.tower.layers.len();
        let s = surface(v.x) - 0.05;
        let x = v.x;
        let place = |lx: f64, ly: f64| [x + lx, s + ly];
        for (k, l) in v.tower.layers.iter().enumerate() {
            layer_card(b, l, k + 3 >= n, &place);
        }
        for (k, l) in v.tower.layers.iter().enumerate() {
            layer_light(b, l, k + 1 == n, 0.0, &place);
        }
        crest(b, v);
    }
    for f in &w.falls {
        let place = |lx: f64, ly: f64| f.at(lx, ly);
        for l in &f.layers {
            layer_card(b, l, false, &place);
        }
        for l in &f.layers {
            layer_light(b, l, false, f.dir * f.angle, &place);
        }
        snap(b, f);
    }
}

/// One layer's card, placed by `at` (the layer's own frame: across from the tower's axis, up from its
/// foot): a body with round ends, so the outline is lumpy with rime.
fn layer_card(b: &mut Brush, l: &Layer, fresh: bool, at: &impl Fn(f64, f64) -> [f64; 2]) {
    let rr = LAYER * 0.62;
    let half = (l.r - rr).max(0.05);
    let y = l.y + LAYER * 0.5;
    // a layer a shade apart from the next, never so far that the tower reads as a stack of plates
    let shade = 0.9 + 0.2 * hash(l.seed, 1);
    let c = if fresh { FRESH } else { TOWER };
    let bump = (hash(l.seed, 2) - 0.5) * 0.08;
    b.card(
        at(l.cx - half, y + bump),
        at(l.cx + half, y - bump),
        rr,
        scale(c, shade),
    );
}

/// One layer's light: the sun's rim on its lit side, the glow through its thin wall just inside it, the
/// sky's cold rim on the other side, and a fleck of rime now and then. `tilt` turns which side is lit.
fn layer_light(b: &mut Brush, l: &Layer, top: bool, tilt: f64, at: &impl Fn(f64, f64) -> [f64; 2]) {
    let rr = LAYER * 0.62;
    let edge = l.r - 0.03;
    let y = l.y + LAYER * 0.5;
    let shade = 0.75 + 0.5 * hash(l.seed, 3);
    let warm = (1.0 - tilt.abs() * 0.5).max(0.3);
    let (y0, y1) = (y - rr * 0.8, y + rr * 0.8);
    b.rim(
        at(l.cx - edge, y0),
        at(l.cx - edge, y1),
        0.022,
        scale(ICE_LIT, 0.85 * shade * warm),
    );
    b.rim(
        at(l.cx - edge + 0.12, y0),
        at(l.cx - edge + 0.12, y1),
        0.05,
        scale(ICE_LIT, 0.1 * shade * warm),
    );
    b.rim(
        at(l.cx + edge, y0),
        at(l.cx + edge, y1),
        0.014,
        scale(ICE, 0.25 * shade),
    );
    // the ledge each layer leaves where it froze on: a fine pale line
    let ledge = l.y + LAYER * 0.1;
    b.rim(
        at(l.cx - l.r + 0.1, ledge),
        at(l.cx - l.r * 0.2, ledge),
        0.008,
        scale(ICE_LIT, 0.22 * shade),
    );
    if hash(l.seed, 10) > 0.7 && !top {
        let u = hash(l.seed, 20) * 2.0 - 1.0;
        let p = at(l.cx + u * (l.r - 0.15), y);
        b.dab(
            p,
            0.018,
            0.01,
            scale([1.3, 1.15, 1.0], 0.9 * (0.6 - u * 0.4)),
        );
    }
}

fn crest(b: &mut Brush, v: &Vent) {
    let Some(top) = v.tower.layers.last() else {
        // no tower yet: the steam breaks through the snow, its first rime pale round the hole
        let s = surface(v.x);
        b.card([v.x - 0.3, s + 0.02], [v.x + 0.3, s + 0.02], 0.05, FRESH);
        b.rim(
            [v.x - 0.32, s + 0.06],
            [v.x + 0.32, s + 0.06],
            0.015,
            scale(STEAM_LIT, 0.4 + 0.4 * v.flux),
        );
        return;
    };
    let [cx, cy] = v.tower.crest(v.x);
    let cy = cy + surface(v.x) - 0.1;
    let open = (top.r * 0.4).clamp(0.22, 0.55);
    b.card(
        [cx - open * 0.5, cy - 0.02],
        [cx + open * 0.5, cy - 0.02],
        0.07,
        HOLLOW,
    );
    // the lip, where the steam freezes: a fringe of new rime standing up into it, catching the light
    let n = 9;
    for j in 0..n {
        let u = j as f64 / (n - 1) as f64 * 2.0 - 1.0;
        let x = cx + u * (top.r - 0.12);
        let len = (0.05 + 0.1 * hash(top.seed, 80 + j)) * (0.4 + 0.6 * v.flux);
        let lean = (hash(top.seed, 90 + j) - 0.5) * 0.06;
        let lit = (0.6 - u * 0.4).clamp(0.2, 1.0);
        b.rim(
            [x, cy + 0.04],
            [x + lean, cy + 0.04 + len],
            0.012,
            scale([1.2, 1.1, 1.0], 0.55 * lit),
        );
    }
    // the warm breath inside the opening
    b.rim(
        [cx - open * 0.4, cy - 0.02],
        [cx + open * 0.4, cy - 0.02],
        0.03,
        scale([1.0, 0.9, 0.8], 0.25 * v.flux),
    );
}

/// Where a falling column broke: the raw ice of the snapped face, bright.
fn snap(b: &mut Brush, f: &Fall) {
    if let Some(l) = f.layers.first() {
        b.rim(
            f.at(l.cx - l.r * 0.8, 0.02),
            f.at(l.cx + l.r * 0.8, 0.02),
            0.025,
            scale([1.1, 1.05, 1.0], 0.6),
        );
    }
}

/// The steam over the towers: feathered strands drawn out as they rise, lit gold where the sun is
/// behind them (most toward the sun's side), blue-grey in the shade, thinning as they mix.
pub fn steam(b: &mut Brush, w: &World) {
    for p in &w.puffs {
        let u = p.age / p.life;
        let a = (1.0 - u).powf(1.6) * (p.age * 3.0).min(1.0) * (0.5 / p.r.max(0.3)).min(1.0);
        let toward = (-(p.p[0] - SUN[0]).abs() / 7.0).exp();
        let c = mix(STEAM_SHADE, STEAM_LIT, 0.25 + 0.75 * toward);
        strands(b, p.p, p.v, p.r, p.seed, scale(c, 0.22 * a));
    }
}

/// The chunks of a fallen tower, tumbling, skittering on the snow, then lying there until the drift
/// buries them: each a piece of the tower's card, lit on the edge toward the sun.
pub fn pieces(b: &mut Brush, w: &World) {
    for p in &w.pieces {
        let fade = (1.0 - (p.age - 6.0) / 3.0).clamp(0.0, 1.0);
        let len = p.size * 0.5 * fade;
        let r = LAYER * 0.8 * fade;
        if r < 0.02 {
            continue;
        }
        let d = [p.turn.cos(), p.turn.sin()];
        let a = [p.p[0] - d[0] * len, p.p[1] - d[1] * len];
        let e = [p.p[0] + d[0] * len, p.p[1] + d[1] * len];
        let shade = 0.8 + 0.4 * hash(p.seed, 3);
        b.card(a, e, r, scale(TOWER, shade));
        // the side facing up and toward the sun catches it
        let n = if d[0] >= 0.0 {
            [-d[1], d[0]]
        } else {
            [d[1], -d[0]]
        };
        let off = |q: [f64; 2]| [q[0] + n[0] * r * 0.75, q[1] + n[1] * r * 0.75];
        b.rim(off(a), off(e), 0.018, scale(ICE_LIT, 0.7 * shade));
        // the broken ends, raw and pale
        b.rim(a, a, 0.04, scale(ICE, 0.3));
    }
}

/// The glow: the brightest artwork shot again through a diffusion filter, a little light spread wide.
pub fn diffusion(b: &mut Brush, w: &World) {
    b.dab(SUN, 2.4, 2.4, [0.3, 0.18, 0.08]);
    let p = &w.plume;
    b.dab(
        crate::plume::CRATER,
        1.4,
        1.4,
        scale([1.0, 0.35, 0.08], 0.08 * p.glow + 0.3 * p.flash),
    );
    for m in &p.bombs {
        b.dab(m.p, 0.3, 0.3, scale([1.0, 0.4, 0.1], 0.2 * m.heat));
    }
    for v in &w.vents {
        let s = surface(v.x);
        let h = v.tower.height();
        if h > 0.0 {
            let l = &v.tower.layers[0];
            let x = v.x + l.cx - l.r;
            b.light([x, s + 0.3], [x, s + h], 0.12, 0.2, scale(ICE_LIT, 0.05));
        }
        b.dab(
            [v.x, v.floor + 0.2],
            0.6,
            0.6,
            scale([1.0, 0.5, 0.2], 0.06 * v.flux),
        );
    }
}
