//! What moves, drawn anew for every drawing: the caves the gas melts, the towers a layer at a time, the
//! steam and the pieces of a fallen tower. Each is two passes as Stenhouse's figures were: a black matte
//! that holds out the background where the figure stands, then the figure's own light. Then a last pass
//! of the brightest things again through diffusion, which is where the film's glow comes from.

use crate::brush::{mix, scale, Brush};
use crate::rng::hash;
use crate::scenery::SUN;
use crate::sim::{surface, Vent, World, LAYER};

const ICE_LIT: [f64; 3] = [1.15, 0.86, 0.62];
const ICE: [f64; 3] = [0.55, 0.72, 0.95];
const ICE_SHADE: [f64; 3] = [0.16, 0.24, 0.48];
const STEAM_LIT: [f64; 3] = [1.0, 0.82, 0.6];
const STEAM_SHADE: [f64; 3] = [0.5, 0.55, 0.72];

/// The caves: a hollow held out of the ice just under the snow, its roof lit blue where the ice is thin,
/// frost hanging from it, the vent's warm mouth on the floor, the gas going up the throat to the tower.
pub fn caves(b: &mut Brush, w: &World, t: f64) {
    for v in &w.vents {
        let (c, h) = v.cave_at();
        let ext = (h[0] - h[1]).max(0.0);
        // where the throat leaves the cave for the tower
        let roof = c[1] + h[1];
        b.matte([v.x, roof - 0.3], [v.x, roof + 0.1], 0.5, 0.08);
        // a flat floor and a domed roof, its ice melted out in lobes where the warm air eddied
        let floor = v.floor + 0.25;
        b.matte(
            [c[0] - h[0] + 0.25, floor],
            [c[0] + h[0] - 0.25, floor],
            0.25,
            0.05,
        );
        for k in 0..9 {
            let u = (k as f64 / 8.0) * 2.0 - 1.0;
            let x = c[0] + u * (h[0] - 0.35) + (hash(v.seed, k) - 0.5) * 0.25;
            let dome = 2.0 * h[1] * (1.0 - u * u * 0.85).max(0.0).sqrt();
            let r = dome * (0.45 + 0.12 * hash(v.seed, k + 9)) + 0.1;
            b.matte([x, v.floor + r], [x, v.floor + dome - r], r, 0.06);
        }
        cave_light(b, v, c, h, ext, t);
    }
}

fn cave_light(b: &mut Brush, v: &Vent, c: [f64; 2], h: [f64; 2], ext: f64, t: f64) {
    let roof = surface(v.x) - (c[1] + h[1]);
    // the blue through the thin roof, strongest at the top
    let thin = (1.0 / roof.max(0.6)).min(1.4);
    let top = c[1] + h[1] * 0.55;
    b.light(
        [c[0] - ext, top],
        [c[0] + ext, top],
        h[1] * 0.35,
        h[1] * 0.45,
        scale(ICE, 0.8 * thin),
    );
    b.wash(
        [c[0] - h[0] * 0.8, c[1]],
        [c[0] + h[0] * 0.8, c[1]],
        h[1] * 1.1,
        scale(ICE, 0.22),
    );
    b.light(
        [c[0] - ext * 0.8, c[1]],
        [c[0] + ext * 0.8, c[1]],
        h[1] * 0.6,
        h[1] * 0.4,
        scale(ICE_SHADE, 0.3),
    );
    // hoarfrost hanging from the roof: it grows where the moist air meets the cold ice
    let n = (10.0 + 10.0 * h[0]) as u32;
    for k in 0..n {
        let u = hash(v.seed, 100 + k) * 2.0 - 1.0;
        let x = c[0] + u * (ext + h[1] * 0.6);
        let arch = (1.0 - (u * 0.95).powi(2)).max(0.0).sqrt();
        let y = c[1] + h[1] * (0.25 + 0.65 * arch);
        let len = 0.06 + 0.2 * hash(v.seed, 200 + k);
        let tip = [x + (hash(v.seed, 300 + k) - 0.5) * 0.06, y - len];
        b.light(
            [x, y],
            tip,
            0.012,
            0.016,
            scale([0.85, 0.97, 1.2], 0.4 * thin.min(1.0)),
        );
    }
    // the throat up to the tower: the ice there thin and wet, lit from the cave
    let s = surface(v.x);
    let roof_y = c[1] + h[1];
    b.wash(
        [v.x, roof_y],
        [v.x, s - 0.1],
        0.32 + 0.08 * v.flux,
        scale(ICE, 0.3),
    );
    // the warm ground of the floor and the vent's mouth
    let floor = v.floor + 0.05;
    b.paint(
        [c[0] - ext * 0.9, floor],
        [c[0] + ext * 0.9, floor],
        0.08,
        [0.3, 0.2, 0.14],
    );
    b.dab(
        [v.x, floor + 0.1],
        0.18,
        0.2,
        scale([1.0, 0.62, 0.32], 0.35 * v.flux),
    );
    // the gas going up, wisp after wisp
    for k in 0..5 {
        let f = (t * (0.4 + 0.25 * v.flux) + k as f64 / 5.0 + hash(v.seed, 7)).fract();
        let y = floor + f * (s - floor);
        let r = 0.1 + 0.25 * f * (1.0 - f) * 2.0;
        let x = v.x + (t * 1.3 + k as f64 * 1.7).sin() * 0.25 * (1.0 - f) * h[0];
        let a = 0.25 * v.flux * (1.0 - f * 0.7) * (f * 6.0).min(1.0);
        b.dab([x, y], r, r, scale([0.85, 0.87, 0.95], a));
    }
}

/// The towers: each layer held out, then lit as knobs of rime (warm on the sun's side, blue in its
/// shade), each its own shade so the layers show, rime sparkling, and the crest's opening dark.
pub fn towers(b: &mut Brush, w: &World) {
    for v in &w.vents {
        let n = v.tower.layers.len();
        let s = surface(v.x) - 0.05;
        for l in &v.tower.layers {
            let y = l.y + LAYER * 0.5 + s;
            let x = v.x + l.cx;
            let rr = LAYER * 0.95;
            let half = (l.r - rr).max(0.05);
            b.matte([x - half, y], [x + half, y], rr, 0.04);
        }
        for (k, l) in v.tower.layers.iter().enumerate() {
            tower_layer(b, v, k, n, l);
        }
        crest(b, v);
    }
}

fn tower_layer(b: &mut Brush, v: &Vent, k: usize, n: usize, l: &crate::sim::Layer) {
    let y = l.y + LAYER * 0.5 + surface(v.x) - 0.05;
    let x = v.x + l.cx;
    let shade = 0.75 + 0.45 * hash(l.seed, 1);
    // newly frozen rime is whiter
    let fresh = if k + 3 >= n { 0.35 } else { 0.0 };
    // the layer's body: lit on the sun's side, pale in the middle, blue in its own shade
    let body = LAYER * 0.75;
    let lit = mix(ICE, ICE_LIT, 0.6);
    b.light(
        [x - l.r + 0.3, y],
        [x - l.r * 0.25, y],
        body,
        body * 0.7,
        scale(lit, 0.3 * shade),
    );
    b.light(
        [x - l.r * 0.3, y],
        [x + l.r * 0.3, y],
        body,
        body * 0.7,
        scale(ICE, 0.24 * shade),
    );
    b.light(
        [x + l.r * 0.25, y],
        [x + l.r - 0.3, y],
        body,
        body * 0.7,
        scale(ICE_SHADE, 0.3 * shade),
    );
    // knobs of rime across the layer, lit by where they face
    let knobs = 2 + (l.r * 1.6) as u32;
    for j in 0..knobs {
        let u = (j as f64 + 0.5) / knobs as f64 * 2.0 - 1.0 + (hash(l.seed, 40 + j) - 0.5) * 0.3;
        let p = [
            x + u * (l.r - 0.12),
            y + (hash(l.seed, 50 + j) - 0.5) * LAYER * 0.6,
        ];
        let face = (-u * 0.5 + 0.5).clamp(0.0, 1.0);
        let c = mix(ICE_SHADE, mix(ICE, ICE_LIT, face * face), face.sqrt());
        let c = mix(c, [1.0, 1.0, 1.05], fresh);
        let r = LAYER * (0.75 + 0.5 * hash(l.seed, 60 + j));
        b.dab(p, r * 0.6, r * 0.5, scale(c, 0.2 * shade));
    }
    // the sun's side: a warm rim
    b.dab(
        [x - l.r + 0.12, y],
        LAYER * 0.45,
        LAYER * 0.4,
        scale(ICE_LIT, 0.6 * shade),
    );
    // rime catching the light
    for j in 0..3 {
        if hash(l.seed, 10 + j) > 0.6 {
            let u = hash(l.seed, 20 + j) * 2.0 - 1.0;
            let p = [
                x + u * (l.r - 0.1),
                y + (hash(l.seed, 30 + j) - 0.5) * LAYER,
            ];
            let side = (0.5 - u * 0.5).clamp(0.15, 1.0);
            b.dab(p, 0.03, 0.03, scale([1.3, 1.15, 1.0], 0.9 * side));
        }
    }
}

fn crest(b: &mut Brush, v: &Vent) {
    let Some(top) = v.tower.layers.last() else {
        // no tower yet: the steam breaks through the snow
        let s = surface(v.x);
        b.light(
            [v.x - 0.35, s],
            [v.x + 0.35, s],
            0.06,
            0.1,
            scale(STEAM_LIT, 0.5 * v.flux),
        );
        return;
    };
    let [cx, cy] = v.tower.crest(v.x);
    let cy = cy + surface(v.x) - 0.1;
    let open = (top.r * 0.4).clamp(0.22, 0.55);
    b.matte([cx - open * 0.5, cy], [cx + open * 0.5, cy], 0.08, 0.05);
    b.light(
        [cx - open - 0.05, cy + 0.02],
        [cx - open * 0.3, cy + 0.06],
        0.04,
        0.04,
        scale(ICE_LIT, 0.8),
    );
    // the warm breath inside the opening
    b.dab(
        [cx, cy - 0.02],
        0.12,
        0.1,
        scale([1.0, 0.92, 0.85], 0.35 * v.flux),
    );
}

/// The steam over the towers: lit gold where the sun is behind it (most toward the sun's side), blue-grey
/// in the shade, thinning as it mixes.
pub fn steam(b: &mut Brush, w: &World) {
    for p in &w.puffs {
        let u = p.age / p.life;
        let a = (1.0 - u).powf(1.6) * (p.age * 3.0).min(1.0) * (0.45 / p.r.max(0.3)).min(1.0);
        let toward = (-(p.p[0] - SUN[0]).abs() / 7.0).exp();
        let c = mix(STEAM_SHADE, STEAM_LIT, 0.25 + 0.75 * toward);
        let wob = (hash(p.seed, 1) - 0.5) * p.r * 0.4;
        b.dab(
            [p.p[0] + wob, p.p[1]],
            p.r * 0.45,
            p.r * 0.35,
            scale(c, 0.3 * a),
        );
        b.dab(
            [p.p[0] - wob, p.p[1] + p.r * 0.2],
            p.r * 0.22,
            p.r * 0.2,
            scale(c, 0.12 * a),
        );
    }
}

/// The pieces of a fallen tower, tumbling, then lying in the snow until the drift buries them.
pub fn pieces(b: &mut Brush, w: &World) {
    for p in &w.pieces {
        let fade = (1.0 - (p.age - 6.0) / 3.0).clamp(0.0, 1.0);
        let r = p.size * 0.42 * fade;
        if r < 0.02 {
            continue;
        }
        // a lump of rime: held out, then lit as the tower was, turning as it falls
        b.matte(p.p, p.p, r * 0.9, 0.04);
        let shade = 0.75 + 0.45 * hash(p.seed, 3);
        for j in 0..3 {
            let a = p.turn + j as f64 * 2.1;
            let q = [p.p[0] + a.cos() * r * 0.35, p.p[1] + a.sin() * r * 0.35];
            let face = (0.5 - a.cos() * 0.5).clamp(0.0, 1.0);
            let c = mix(ICE_SHADE, mix(ICE, ICE_LIT, face), face.sqrt());
            b.dab(q, r * 0.55, r * 0.4, scale(c, 0.4 * shade));
        }
        b.dab(
            [p.p[0] - r * 0.6, p.p[1]],
            r * 0.25,
            r * 0.25,
            scale(ICE_LIT, 0.5 * shade),
        );
    }
}

/// The glow: the brightest artwork shot again through a diffusion filter, a little light spread wide.
pub fn diffusion(b: &mut Brush, w: &World) {
    b.dab(SUN, 3.0, 3.0, [0.35, 0.22, 0.1]);
    let p = &w.plume;
    b.dab(
        crate::plume::CRATER,
        1.6,
        1.6,
        scale([1.0, 0.35, 0.08], 0.08 * p.glow + 0.3 * p.flash),
    );
    for m in &p.bombs {
        b.dab(m.p, 0.35, 0.3, scale([1.0, 0.4, 0.1], 0.25 * m.heat));
    }
    for q in w.puffs.iter().step_by(3) {
        let u = q.age / q.life;
        let toward = (-(q.p[0] - SUN[0]).abs() / 7.0).exp();
        let a = (1.0 - u).powi(2) * (q.age * 3.0).min(1.0);
        b.dab(
            q.p,
            q.r * 1.3,
            q.r * 1.1,
            scale(STEAM_LIT, 0.012 * a * (0.3 + toward)),
        );
    }
    for v in &w.vents {
        let s = surface(v.x);
        let h = v.tower.height();
        if h > 0.0 {
            let x = v.x + v.tower.layers[0].cx - 1.2;
            b.light([x, s + 0.3], [x, s + h], 0.25, 0.5, scale(ICE_LIT, 0.06));
        }
        let (c, hh) = v.cave_at();
        b.dab([c[0], c[1] + hh[1] * 0.4], hh[0], hh[0], scale(ICE, 0.05));
    }
}
