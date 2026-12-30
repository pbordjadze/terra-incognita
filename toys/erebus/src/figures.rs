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
const HOLLOW: [f64; 3] = [0.035, 0.05, 0.105];
const STEAM_LIT: [f64; 3] = [1.0, 0.82, 0.6];
const STEAM_SHADE: [f64; 3] = [0.5, 0.55, 0.72];

/// The caves: one hollow melted out of the one mass of ice, wherever any vent's heat has reached, so
/// caves that meet run into one hall and share their walls; each roof funnels up into the hole its tower
/// stands over. Dark inside but not black (the far wall is ice too), the light coming through only where
/// the roof is thin, frost along it, the floor warm by each vent's mouth.
pub fn caves(b: &mut Brush, w: &World, t: f64) {
    let Some((x0, x1)) = reach(w) else {
        return;
    };
    let step = 0.07;
    let e = 0.045;
    let mut x = x0;
    while x < x1 {
        let xn = x + step;
        if let (Some((lo, hi)), Some((lo2, hi2))) = (hollow(w, x), hollow(w, xn)) {
            // the hollow's column, cut card shaded down its height: a band at a time, each covering the
            // one below it, so the shading stays inside the cut
            let band = 0.07;
            let mut y = lo + e;
            while y < hi - e {
                let yn = (y + band).min(hi - e);
                b.card([x, y], [x, yn], step * 0.62, inside(w, x, y, hi));
                y = yn;
            }
            let (cl, ch) = (inside(w, x, lo, hi), inside(w, x, hi, hi));
            // the cut edges, run along the roof and the floor so they are smooth, not stepped
            b.card([x, hi - e], [xn, hi2 - e], e, ch);
            b.card([x, lo + e], [xn, lo2 + e], e, cl);
        }
        x = xn;
    }
    cave_light(b, w, x0, x1);
    for v in &w.vents {
        vent_light(b, v, t);
    }
}

/// From where to where (m) the caves reach.
fn reach(w: &World) -> Option<(f64, f64)> {
    let l = w
        .vents
        .iter()
        .map(|v| v.x - v.cave[0] * 1.3)
        .reduce(f64::min)?;
    let r = w
        .vents
        .iter()
        .map(|v| v.x + v.cave[0] * 1.3)
        .reduce(f64::max)?;
    Some((l, r))
}

/// How wide the hole is where a vent's cave opens up through the snow (m, half): the inside of its
/// tower's foot.
fn throat(v: &Vent) -> f64 {
    v.tower
        .layers
        .first()
        .map_or(0.22, |l| (l.r * 0.55).clamp(0.22, 0.95))
}

/// One vent's hollow at `x`: its floor and its roof, if it reaches there. A floor melted into a shallow
/// bowl, a roof domed in lobes where the warm air eddied, and over the vent the roof drawn up into the
/// throat, straight up into the tower's foot.
fn one_hollow(v: &Vent, x: f64) -> Option<(f64, f64)> {
    let [hw, hh] = v.cave;
    let hw = hw * 1.3;
    let u = (x - v.x) / hw;
    if u.abs() >= 1.0 {
        return None;
    }
    let s = surface(x);
    let lobes = 0.1
        * hh
        * ((u * 7.0 + hash(v.seed, 1) * 6.0).sin()
            + 0.6 * (u * 13.0 + hash(v.seed, 2) * 6.0).sin());
    // a broad, flattened vault, its crown under the snow by little more than the roof's least thickness,
    // and a floor that rises to meet it at the ends, so each end is rounded, not drawn out to a point
    let crown = s - 0.35 - (1.0 - hh / 0.8).clamp(0.0, 1.0) * 1.2;
    let height = crown - v.floor;
    let round = (1.0 - u * u).max(0.0).sqrt();
    let floor =
        v.floor + height * 0.3 * (1.0 - round) + 0.04 * (u * 11.0 + hash(v.seed, 3) * 6.0).sin();
    let arch = round.powf(0.22) * (1.0 - 0.12 * u * u);
    let dome = v.floor + height * arch + lobes * (1.0 - u * u);
    let funnel = (s - ((x - v.x).abs() - throat(v)).max(0.0) * 1.7).min(s);
    // the roof runs up into the throat in one curve, not a corner
    let k = 0.2;
    let roof = (k * ((dome / k).exp() + (funnel / k).exp()).ln()).max(floor);
    (roof > floor + 0.02).then_some((floor, roof))
}

/// The hollow at `x`, all the vents' together.
fn hollow(w: &World, x: f64) -> Option<(f64, f64)> {
    w.vents
        .iter()
        .filter_map(|v| one_hollow(v, x))
        .reduce(|a, b| (a.0.min(b.0), a.1.max(b.1)))
}

/// The hollow's own light at `(x, y)`, its roof at `hi`: the dark of the far wall of ice seen through
/// it, the blue of the ice glowing down from the roof where it is thin, and the vents' warm light thrown
/// on the floor and up the walls near each one, fading into the hall.
fn inside(w: &World, x: f64, y: f64, hi: f64) -> [f64; 3] {
    let thin = (0.7 / (surface(x) - hi).max(0.35)).min(1.6) / 1.6;
    let roof = (-(hi - y).max(0.0) / 0.5).exp() * (0.6 + 0.4 * thin);
    let warm: f64 = w
        .vents
        .iter()
        .map(|v| {
            let dx = (x - v.x) / (0.6 + v.cave[0] * 0.85);
            let dy = (y - v.floor - 0.1) / 0.95;
            v.flux * (-(dx * dx + dy * dy)).exp()
        })
        .sum();
    let c = mix(HOLLOW, scale(ICE, 0.36), roof * 0.8);
    mix(c, [0.42, 0.2, 0.09], (warm * 0.5).min(0.75))
}

/// The roof's cut edge, pale where the light comes through thin ice (opaque card, so it runs on without
/// beads), and a fringe of frost on it.
fn cave_light(b: &mut Brush, w: &World, x0: f64, x1: f64) {
    let step = 0.1;
    let mut x = x0;
    while x < x1 {
        let xn = x + step;
        if let (Some((_, hi)), Some((_, hi2))) = (hollow(w, x), hollow(w, xn)) {
            let s = surface(x);
            let thin = (0.7 / (s - hi).max(0.35)).min(1.6);
            // the roof's cut edge, pale where it is thin: opaque card, so it runs on without beads
            b.card(
                [x, hi - 0.03],
                [xn, hi2 - 0.03],
                0.013,
                mix(
                    inside(w, x, hi, hi),
                    scale(ICE, 0.5),
                    0.35 + 0.3 * (thin / 1.6),
                ),
            );
            // a fringe of hoarfrost where the moist air meets the cold roof: short, fine
            let k = (x * 40.0) as i64 as u32;
            if hi < s - 0.3 && hash(k, 5) > 0.6 {
                let len = 0.03 + 0.06 * hash(k, 6);
                b.rim(
                    [x, hi - 0.05],
                    [x + 0.01, hi - 0.05 - len],
                    0.007,
                    scale([0.85, 0.97, 1.2], 0.2),
                );
            }
        }
        x = xn;
    }
}

/// A vent's own light: the throat's walls lit from the hole above, the mouth glowing on the floor, and
/// the gas going up the dark.
fn vent_light(b: &mut Brush, v: &Vent, t: f64) {
    let s = surface(v.x);
    let o = throat(v);
    for side in [-1.0, 1.0] {
        let top = [v.x + side * (o - 0.02), s - 0.04];
        let low = [v.x + side * (o + 0.1), s - 0.3];
        b.rim(low, top, 0.012, scale(ICE, 0.4));
    }
    let floor = v.floor + 0.04;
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
    for k in 0..4 {
        let f = (t * (0.4 + 0.25 * v.flux) + k as f64 / 4.0 + hash(v.seed, 7)).fract();
        let y = floor + f * (s - floor);
        let x = v.x + (t * 1.3 + k as f64 * 1.7).sin() * 0.2 * (1.0 - f) * v.cave[0];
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

/// The towers, each one piece of ice: its layers cut as one card, its sides run smooth from layer to
/// layer, lit along the rim toward the sun and through its thin wall, the newest rime paler toward the
/// crest, and the crest open.
pub fn towers(b: &mut Brush, w: &World) {
    for v in &w.vents {
        let s = surface(v.x) - 0.05;
        let x = v.x;
        let place = |lx: f64, ly: f64| [x + lx, s + ly];
        column(b, &v.tower.layers, v.seed, true, 0.0, &place);
        crest(b, v);
    }
    for f in &w.falls {
        let place = |lx: f64, ly: f64| f.at(lx, ly);
        column(
            b,
            &f.layers,
            f.layers.first().map_or(0, |l| l.seed),
            false,
            f.dir * f.angle,
            &place,
        );
        snap(b, f);
    }
}

/// A column of layers as one piece of card, placed by `at` (the column's own frame: across from the
/// tower's axis, up from its foot). `growing`: its top layers are fresh rime. `tilt` turns which side is
/// lit.
fn column(
    b: &mut Brush,
    layers: &[Layer],
    seed: u32,
    growing: bool,
    tilt: f64,
    at: &impl Fn(f64, f64) -> [f64; 2],
) {
    let n = layers.len();
    if n == 0 {
        return;
    }
    let rr = LAYER * 0.62;
    let mid = |l: &Layer| l.y + LAYER * 0.5;
    // one shade for the whole tower, a little lighter toward the top and paler where the rime is new
    let own = 0.92 + 0.16 * hash(seed, 1);
    let colour = |k: usize| {
        let up = k as f64 / n.max(8) as f64;
        let fresh = if growing {
            ((k as f64 + 9.0 - n as f64) / 9.0).clamp(0.0, 1.0)
        } else {
            0.0
        };
        scale(
            mix(TOWER, FRESH, fresh * fresh * 0.55),
            own * (0.95 + 0.12 * up),
        )
    };
    for (k, l) in layers.iter().enumerate() {
        let half = (l.r - rr).max(0.05);
        let c = colour(k);
        b.card(at(l.cx - half, mid(l)), at(l.cx + half, mid(l)), rr, c);
        // the sides run on to the next layer's, so the outline is one cut, not a stack of round ends
        if let Some(m) = layers.get(k + 1) {
            let hm = (m.r - rr).max(0.05);
            for side in [-1.0, 1.0] {
                b.card(
                    at(l.cx + side * half, mid(l)),
                    at(m.cx + side * hm, mid(m)),
                    rr,
                    c,
                );
            }
        }
    }
    column_light(b, layers, seed, tilt, at);
}

/// A column's light, run along it from layer to layer: the sun's rim on its lit side, the glow through
/// its thin wall just inside it, the sky's cold rim on the other side, the long flutes the melt runs
/// down, and a fleck of rime now and then.
fn column_light(
    b: &mut Brush,
    layers: &[Layer],
    seed: u32,
    tilt: f64,
    at: &impl Fn(f64, f64) -> [f64; 2],
) {
    let warm = (1.0 - tilt.abs() * 0.5).max(0.3);
    let mid = |l: &Layer| l.y + LAYER * 0.5;
    // a slow change along the height, never a step from one layer to the next
    let glow = |l: &Layer| 0.8 + 0.25 * (l.y * 0.9 + hash(seed, 3) * 6.0).sin();
    let first = layers[0];
    let last = layers[layers.len() - 1];
    let ends = [(first, first.y + 0.02), (last, last.y + LAYER - 0.02)];
    let joints: Vec<Layer> = layers
        .iter()
        .step_by(2)
        .chain(std::iter::once(&last))
        .copied()
        .collect();
    for pair in joints.windows(2) {
        let (l, m) = (pair[0], pair[1]);
        if m.y <= l.y {
            continue;
        }
        let g = glow(&l);
        let edge = |q: &Layer, d: f64| at(q.cx - q.r + d, mid(q));
        b.rim(
            edge(&l, 0.03),
            edge(&m, 0.03),
            0.022,
            scale(ICE_LIT, 0.85 * g * warm),
        );
        b.rim(
            edge(&l, 0.14),
            edge(&m, 0.14),
            0.05,
            scale(ICE_LIT, 0.1 * g * warm),
        );
        let cold = |q: &Layer| at(q.cx + q.r - 0.03, mid(q));
        b.rim(cold(&l), cold(&m), 0.014, scale(ICE, 0.25 * g));
        // the flutes: faint lines down the face, each running a stretch of the height
        for f in 0..2u32 {
            let along = 0.3 + 0.3 * f as f64;
            let span = (l.y * 0.35 + hash(seed, 30 + f) * 9.0).sin();
            if span > 0.2 {
                let p = |q: &Layer| at(q.cx - q.r + 2.0 * q.r * along, mid(q));
                b.rim(p(&l), p(&m), 0.01, scale(ICE_LIT, 0.07 * span * warm));
            }
        }
        if hash(l.seed, 10) > 0.88 {
            let u = hash(l.seed, 20) * 2.0 - 1.0;
            let p = at(l.cx + u * (l.r - 0.15), mid(&l));
            b.dab(
                p,
                0.016,
                0.01,
                scale([1.3, 1.15, 1.0], 0.8 * (0.6 - u * 0.4)),
            );
        }
    }
    // the sunward rim runs on down to the foot and up to the crest
    for (q, y) in ends {
        b.rim(
            at(q.cx - q.r + 0.03, mid(&q)),
            at(q.cx - q.r + 0.06, y),
            0.022,
            scale(ICE_LIT, 0.85 * glow(&q) * warm),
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
/// buries them: each a broken block of the tower's ice, its corners sharp, cut in facets that take the
/// light differently (the one turned up toward the sun pale), its broken face raw.
pub fn pieces(b: &mut Brush, w: &World) {
    for p in &w.pieces {
        let fade = (1.0 - (p.age - 6.0) / 3.0).clamp(0.0, 1.0);
        let size = p.size * 0.55 * fade;
        if size < 0.04 {
            continue;
        }
        shard(b, p.p, p.turn, size, p.seed);
    }
}

/// A block of broken ice at `c`, turned by `turn`, about `size` m across: five corners at their own
/// distances, filled facet by facet from its middle with fine strokes, so the edges are straight cuts and
/// the corners points, not a pill's round ends.
fn shard(b: &mut Brush, c: [f64; 2], turn: f64, size: f64, seed: u32) {
    let n = 5;
    let (st, ct) = turn.sin_cos();
    let corner = |k: usize| {
        let a = (k as f64 + 0.35 * hash(seed, 40 + k as u32)) * std::f64::consts::TAU / n as f64;
        let r = size * (0.65 + 0.45 * hash(seed, 50 + k as u32));
        // longer along the tower's axis than across it: a block of a column
        let (u, v) = (r * a.cos() * 1.3, r * a.sin() * 0.75);
        [c[0] + u * ct - v * st, c[1] + u * st + v * ct]
    };
    let fine = (size * 0.06).max(0.012);
    for k in 0..n {
        let (p, q) = (corner(k), corner((k + 1) % n));
        // the facet's face toward the sun (up and to the left) takes the light
        let mid = [(p[0] + q[0]) * 0.5 - c[0], (p[1] + q[1]) * 0.5 - c[1]];
        let len = (mid[0] * mid[0] + mid[1] * mid[1]).sqrt().max(1e-6);
        let lit = ((-mid[0] * 0.6 + mid[1] * 0.8) / len).clamp(-1.0, 1.0);
        let shade = mix(
            TOWER,
            ICE,
            0.18 + 0.22 * (lit * 0.5 + 0.5) + 0.1 * hash(seed, 60 + k as u32),
        );
        let steps = ((size / fine) as usize).clamp(3, 14);
        for j in 0..=steps {
            let u = j as f64 / steps as f64;
            let e = [p[0] + (q[0] - p[0]) * u, p[1] + (q[1] - p[1]) * u];
            b.card(c, e, fine, shade);
        }
        if lit > 0.3 {
            b.rim(p, q, 0.012, scale(ICE_LIT, 0.45 * lit));
        }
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
        // the light through the sunward wall, spread a little: along the wall as it leans and pinches
        for pair in v.tower.layers.chunks(4).collect::<Vec<_>>().windows(2) {
            let (l, m) = (pair[0][0], pair[1][0]);
            let a = [v.x + l.cx - l.r + 0.1, s + l.y];
            let e = [v.x + m.cx - m.r + 0.1, s + m.y];
            b.light(a, e, 0.12, 0.2, scale(ICE_LIT, 0.05));
        }
        b.dab(
            [v.x, v.floor + 0.2],
            0.6,
            0.6,
            scale([1.0, 0.5, 0.2], 0.06 * v.flux),
        );
    }
}
