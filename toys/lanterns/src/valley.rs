//! The background slide, on a furo set on its stand: the valley of the Keelung River at Shifen, Pingxi, on the
//! night of the first full moon. Steep wooded hills close in on both sides; between them, far off, the
//! valley's end; at the bottom the old street, its shophouses facing each other across the Pingxi Line's one
//! track, windows lit and red lanterns at the eaves; and the crowd along the track, heads up.
//!
//! Painted as a background pane was: the scene's shapes in dye on clear glass, everything else blacked out.

use crate::glass::*;
use crate::rng::{fbm, Rng};
use crate::slides::VALLEY;

/// The crowd's heads stand at this share of the pane's height (the troupe holds lanterns just above it).
pub const CROWD_V: f32 = 0.905;

/// A crest from `a` to `b` (u, v: shares of the pane), roughened by `rough`, in px of a pane `[w, h]`.
fn ridge(a: [f32; 2], b: [f32; 2], seed: u32, rough: f32, [w, h]: [f32; 2]) -> Vec<[f32; 2]> {
    let ([u0, v0], [u1, v1]) = (a, b);
    (0..=96)
        .map(|i| {
            let s = i as f32 / 96.0;
            let u = u0 + (u1 - u0) * s;
            // a hill's profile: concave toward the valley, broken by spurs and the trees on its crest
            let base = v0 + (v1 - v0) * s.powf(0.75);
            let spur = (fbm(s * 5.0, 0.3, seed, 4) - 0.5) * 0.08 * rough;
            let trees = (fbm(s * 70.0, 1.7, seed ^ 0x7EE, 2) - 0.5) * 0.012;
            [u * w, (base + spur + trees) * h]
        })
        .collect()
}

/// A hill: its crest from (u0, v0) to (u1, v1) and everything below it to `bottom`.
fn hill(
    g: &mut Glass,
    crest: &[[f32; 2]],
    bottom: f32,
    dye: Dye,
    density: f32,
    seed: u32,
    moonlit: bool,
) {
    let mut pts = crest.to_vec();
    let (first, last) = (crest[0], crest[crest.len() - 1]);
    pts.push([last[0], bottom]);
    pts.push([first[0], bottom]);
    let p2 = pts.clone();
    let top = crest.iter().map(|p| p[1]).fold(f32::MAX, f32::min);
    // the trees: the wash broken into dabs, denser toward the foot
    g.fill(
        &pts,
        &move |p| poly_sdf(p, &p2),
        dye,
        Wash::new(density)
            .streak(0.15, 0.6)
            .blotch(0.5)
            .pool(0.4, 8.0),
        &move |p| {
            let dab = fbm(p[0] * 0.09, p[1] * 0.11, seed, 3);
            (0.75 + 0.6 * ((p[1] - top) / 400.0).clamp(0.0, 1.0)) * (0.7 + 0.7 * dab)
        },
    );
    if moonlit {
        // the moon catches the crest: a thinner, paler line of dye along it
        g.scrape(crest, &|u| 1.5 + 2.0 * (u * 13.0).sin().abs(), AI, 0.9);
    }
    g.stroke(crest, &|_| 1.4, SUMI, 0.7, 0.3);
}

/// The old street: shophouses both sides of the track, lit windows and eave lanterns.
fn street(g: &mut Glass, w: f32, h: f32) {
    let mut r = Rng::new(0x5F1E);
    let horizon = 0.80 * h;
    // the street itself, lit warm by the shops: the track bed and the paving either side
    let ground = vec![
        [0.0, horizon + 40.0],
        [0.42 * w, horizon],
        [0.58 * w, horizon],
        [w, horizon + 40.0],
        [w, h],
        [0.0, h],
    ];
    let g2 = ground.clone();
    g.fill(
        &ground,
        &move |p| poly_sdf(p, &g2),
        TAN,
        Wash::new(3.6).blotch(0.5).streak(0.3, 0.0),
        &move |p| 1.3 - 0.4 * ((p[1] - horizon) / (h - horizon)).clamp(0.0, 1.0),
    );
    for side in [-1.0f32, 1.0] {
        let mut x = if side < 0.0 { 0.0 } else { w };
        let mut k = 0;
        while (side < 0.0 && x < 0.44 * w) || (side > 0.0 && x > 0.56 * w) {
            // houses get smaller toward the vanishing point in the middle
            let near = (x - 0.5 * w).abs() / (0.5 * w);
            let bw = (20.0 + 70.0 * near) * r.range(0.8, 1.2);
            let bh = (24.0 + 110.0 * near) * r.range(0.85, 1.15);
            let x1 = x - side * bw;
            let (l, rr) = if side < 0.0 { (x, x1) } else { (x1, x) };
            let roof = horizon + 18.0 * near - bh;
            let base = horizon + 50.0 * near + 10.0;
            house(g, &mut r, [l, rr, roof, base], bh, bw, near);
            g.stroke(&[[l, roof], [rr, roof]], &|_| 2.5, SUMI, 2.0, 0.2);
            x = x1 - side * r.range(1.0, 5.0);
            k += 1;
            if k > 30 {
                break;
            }
        }
    }
    // between the rails and past them, the sleepers, dark against the lit bed, so it reads as a track
    for k in 0..22 {
        let s = (k as f32 / 22.0).powf(1.7);
        let y = h - (h - horizon) * s;
        let half = (0.21 - 0.19 * s) * w;
        g.stroke(
            &[[0.5 * w - half, y], [0.5 * w + half, y]],
            &|_| 7.0 * (1.0 - s) + 1.0,
            SUMI,
            0.9,
            0.3,
        );
    }
    // the track: two rails shining in the shop light, converging to the valley
    for (a, b) in [(0.33, 0.488), (0.67, 0.512)] {
        g.scrape(
            &[[a * w, h], [b * w, horizon + 2.0]],
            &|u| 5.0 * (1.0 - u) + 0.8,
            KIHADA,
            0.5,
        );
    }
}

/// The crowd along the track, seen from behind: the backs of heads and shoulders, dark, their tops caught warm
/// by the lanterns held up over them.
fn crowd(g: &mut Glass, w: f32, h: f32) {
    let mut r = Rng::new(0xC20D);
    for row in 0..3 {
        let y = h * (CROWD_V + 0.032 * row as f32);
        let size = 21.0 + 10.0 * row as f32;
        let mut x = -10.0 + r.range(0.0, 20.0);
        while x < w + 20.0 {
            let head_r = size * r.range(0.40, 0.50);
            let hy = y + r.range(-5.0, 5.0);
            let lean = r.range(-0.2, 0.2) * size;
            let body: Vec<[f32; 2]> = vec![
                [x - size * 1.05, h + 4.0],
                [x - size * 0.95, hy + head_r * 2.0],
                [x - size * 0.55, hy + head_r * 1.25],
                [x - size * 0.15, hy + head_r * 1.0],
                [x + size * 0.15, hy + head_r * 1.0],
                [x + size * 0.55, hy + head_r * 1.25],
                [x + size * 0.95, hy + head_r * 2.0],
                [x + size * 1.05, h + 4.0],
            ];
            let b2 = body.clone();
            let coat = [AI, TAN, BENI, AI, SUMI][r.u() as usize % 5];
            g.fill(
                &body,
                &move |p| poly_sdf(p, &b2),
                coat,
                Wash::new(3.3).blotch(0.3),
                &|_| 1.0,
            );
            let head: Vec<[f32; 2]> = (0..18)
                .map(|i| {
                    let a = i as f32 / 18.0 * std::f32::consts::TAU;
                    [
                        x + lean * 0.2 + a.cos() * head_r,
                        hy + a.sin() * head_r * 1.12,
                    ]
                })
                .collect();
            let hd = head.clone();
            g.fill(
                &head,
                &move |p| poly_sdf(p, &hd),
                SUMI,
                Wash::new(1.9).streak(0.5, std::f32::consts::FRAC_PI_2),
                &|_| 1.0,
            );
            // the rim: the crown of the head and the shoulders' tops, lamplit
            let rim: Vec<[f32; 2]> = (0..=10)
                .map(|i| {
                    let a = std::f32::consts::PI * (1.15 + 0.7 * i as f32 / 10.0);
                    [
                        x + lean * 0.2 + a.cos() * head_r * 0.96,
                        hy + a.sin() * head_r * 1.08,
                    ]
                })
                .collect();
            g.scrape(
                &rim,
                &|u| 2.6 * (u * std::f32::consts::PI).sin() + 0.3,
                TAIDAI,
                0.8,
            );
            let shoulders = [body[1], body[2], body[3]];
            g.scrape(&shoulders, &|u| 2.2 * u + 0.3, TAIDAI, 1.2);
            let shoulders = [body[4], body[5], body[6]];
            g.scrape(&shoulders, &|u| 2.2 * (1.0 - u) + 0.3, TAIDAI, 1.2);
            x += size * r.range(1.15, 1.7);
        }
    }
}

/// The whole background pane.
pub fn valley() -> Glass {
    let (w, h) = (VALLEY[0] as f32, VALLEY[1] as f32);
    let mut g = Glass::new(VALLEY[0], VALLEY[1], 0xFA11);
    // the far end of the valley, palest and bluest
    let far = ridge([0.15, 0.64], [0.85, 0.66], 0xFA2, 0.7, [w, h]);
    hill(&mut g, &far, 0.82 * h, NIGHT, 0.95, 0xFA3, true);
    // the near hills, closing in on both sides
    let left = ridge([-0.02, 0.33], [0.52, 0.76], 0x1EF, 1.3, [w, h]);
    hill(&mut g, &left, 0.86 * h, NIGHT, 1.45, 0x1EE, true);
    // the near hill deepened with indigo, nearer and darker than the far one
    let shadow: Vec<[f32; 2]> = left
        .iter()
        .copied()
        .chain([[0.52 * w, h], [-0.02 * w, h]])
        .collect();
    let s2 = shadow.clone();
    g.glaze(
        &shadow,
        &move |p| poly_sdf(p, &s2),
        AI,
        Wash::new(0.3),
        &|_| 1.0,
    );
    let right = ridge([1.02, 0.40], [0.50, 0.77], 0x216, 1.2, [w, h]);
    hill(&mut g, &right, 0.86 * h, NIGHT, 1.6, 0x217, true);
    street(&mut g, w, h);
    crowd(&mut g, w, h);
    g.scratches(14);
    g
}

/// One house front on the street: its wall, its lit windows, its eave lanterns.
fn house(g: &mut Glass, r: &mut Rng, [l, rr, roof, base]: [f32; 4], bh: f32, bw: f32, near: f32) {
    let wall = vec![[l, roof], [rr, roof], [rr, base], [l, base]];
    let w2 = wall.clone();
    g.fill(
        &wall,
        &move |p| poly_sdf(p, &w2),
        TAN,
        Wash::new(4.2).blotch(0.4),
        &|_| 1.0,
    );
    // windows: lamplight through paper and glass
    let rows = if bh > 70.0 { 2 } else { 1 };
    for row in 0..rows {
        let wy = roof + bh * (0.22 + 0.4 * row as f32);
        let cols = ((bw / 22.0) as usize).max(1);
        for c in 0..cols {
            if r.f() < 0.25 {
                continue;
            }
            let wx = l + (c as f32 + 0.25) * (rr - l) / cols as f32;
            let ww = (rr - l) / cols as f32 * 0.5;
            let wh = bh * 0.2;
            let win = vec![[wx, wy], [wx + ww, wy], [wx + ww, wy + wh], [wx, wy + wh]];
            let wi = win.clone();
            let dye = if r.f() < 0.3 { TAIDAI } else { KIHADA };
            g.fill(
                &win,
                &move |p| poly_sdf(p, &wi),
                dye,
                Wash::new(0.6).pool(0.5, 2.0),
                &|_| 1.0,
            );
        }
    }
    // eave lanterns, red, in a row
    let n = ((bw / 16.0) as usize).max(1);
    for c in 0..n {
        let ex = l + (c as f32 + 0.5) * (rr - l) / n as f32;
        let ey = roof + 6.0 + 4.0 * near;
        let rad = 2.0 + 4.0 * near;
        let lamp: Vec<[f32; 2]> = (0..12)
            .map(|i| {
                let a = i as f32 / 12.0 * std::f32::consts::TAU;
                [ex + a.cos() * rad, ey + a.sin() * rad * 1.25]
            })
            .collect();
        let lp = lamp.clone();
        g.fill(
            &lamp,
            &move |p| poly_sdf(p, &lp),
            BENI,
            Wash::new(0.6).pool(1.0, 2.0),
            &|_| 1.0,
        );
    }
}
