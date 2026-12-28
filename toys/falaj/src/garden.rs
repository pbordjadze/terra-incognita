//! The gardens below the village: walled plots of date palms in their basins, each with its branch off
//! the spine channel, its gate (a stone slab lifted or dropped in its slot) and its owner's stones, one for
//! each athar of his share, turned dark as they are spent.

use crate::brush::{ink, mix, oval, rect, Brush};
use crate::level::Rng;
use crate::page::{banks, water, SPINE_TOP, SPINE_X};
use crate::sim::{Garden, Phase, Water, DRY};

const TOP: f64 = SPINE_TOP + 18.0;
const BOTTOM: f64 = 792.0;

/// A garden's plot: x0, y0, x1, y1 (folio units), for `n` gardens.
pub fn plot(n: usize, g: &Garden) -> [f64; 4] {
    let rows = n.div_ceil(2).max(1);
    let h = ((BOTTOM - TOP) / rows as f64).min(240.0);
    let y0 = TOP + g.row as f64 * h + 6.0;
    let y1 = y0 + h - 14.0;
    if g.side < 0.0 {
        [24.0, y0, SPINE_X - 22.0, y1]
    } else {
        [SPINE_X + 22.0, y0, 366.0, y1]
    }
}

/// Where its branch leaves the spine and meets the garden's wall.
pub fn branch(n: usize, g: &Garden) -> ([f64; 2], [f64; 2]) {
    let p = plot(n, g);
    let y = p[1] + (p[3] - p[1]) * 0.3;
    let inner = if g.side < 0.0 { p[2] } else { p[0] };
    ([SPINE_X + g.side * 4.5, y], [inner, y])
}

/// The gate's slab, where it stands on the branch.
pub fn gate(n: usize, g: &Garden) -> [f64; 2] {
    let (a, _) = branch(n, g);
    [a[0] + g.side * 7.0, a[1]]
}

/// Which garden a point (folio units) is on: its plot, its branch or its gate.
pub fn at(w: &Water, p: [f64; 2]) -> Option<usize> {
    let n = w.gardens.len();
    let mut best: Option<(f64, usize)> = None;
    for (i, g) in w.gardens.iter().enumerate() {
        let r = plot(n, g);
        // the plot, and the strip from the spine to it
        let x0 = if g.side < 0.0 {
            r[0] - 6.0
        } else {
            SPINE_X - 2.0
        };
        let x1 = if g.side < 0.0 {
            SPINE_X + 2.0
        } else {
            r[2] + 6.0
        };
        let (y0, y1) = (r[1] - 6.0, r[3] + 6.0);
        if p[0] >= x0 && p[0] <= x1 && p[1] >= y0 && p[1] <= y1 {
            let c = [(r[0] + r[2]) * 0.5, (r[1] + r[3]) * 0.5];
            let d = (p[0] - c[0]).hypot(p[1] - c[1]);
            if best.is_none_or(|(bd, _)| d < bd) {
                best = Some((d, i));
            }
        }
    }
    best.map(|(_, i)| i)
}

/// The palms' place in a plot: their feet.
fn palms(r: [f64; 4], k: usize) -> Vec<[f64; 2]> {
    let h = r[3] - r[1];
    let count = if h > 120.0 { 3 } else { 2 };
    let mut rng = Rng::new(k as u64 * 977 + 5);
    (0..count)
        .map(|j| {
            let u = (j as f64 + 0.5) / count as f64;
            [
                r[0] + 16.0 + (r[2] - r[0] - 32.0) * u + rng.range(-4.0, 4.0),
                r[3] - 12.0 - rng.range(0.0, 8.0),
            ]
        })
        .collect()
}

/// A garden: its wall, its soil, its palms, its branch and gate and stones.
pub fn draw(b: &mut Brush, w: &Water, i: usize, drawing: i64) {
    let n = w.gardens.len();
    let g = &w.gardens[i];
    let r = plot(n, g);
    let lost = matches!(w.phase, Phase::Lost(j, _) if j == i);
    // the soil: pale and cracked when dry, dark when watered
    let wet = if lost { 0.0 } else { g.wet };
    let soil = mix(ink::SOIL, ink::WET, ((wet - 0.1) / 0.8).clamp(0.0, 1.0));
    b.fill(&rect(r[0], r[1], r[2], r[3]), soil, 1.0);
    // the ground stippled with the pen, as the painters dotted bare earth
    let mut st = Rng::new(i as u64 * 17 + 2);
    for _ in 0..70 {
        let p = [
            st.range(r[0] + 3.0, r[2] - 3.0),
            st.range(r[1] + 3.0, r[3] - 3.0),
        ];
        b.dab(p, st.range(0.5, 0.9), mix(soil, ink::UMBER, 0.55), 0.8);
    }
    if wet < DRY + 0.08 {
        cracks(b, r, i, ((DRY + 0.08 - wet) / (DRY + 0.08)).clamp(0.0, 1.0));
    }
    // the ditch along the plot from the inlet, and a basin round each palm
    let (a, c) = branch(n, g);
    let feet = palms(r, i);
    let running = g.flow > 0.0;
    // the ditch runs down inside the wall from the inlet, then along the palms' feet
    let foot_y = feet.iter().map(|f| f[1]).fold(f64::MIN, f64::max) - 1.0;
    let corner = [c[0] - g.side * 6.0, foot_y];
    let far = if g.side < 0.0 { r[0] + 8.0 } else { r[2] - 8.0 };
    let ditch = [c, [corner[0], c[1]], corner, [far, foot_y]];
    b.pen(&ditch, 1.6, mix(soil, ink::UMBER, 0.4), 0.9);
    for f in &feet {
        b.pen(
            &[[f[0], foot_y], [f[0], f[1] - 4.0]],
            1.2,
            mix(soil, ink::UMBER, 0.4),
            0.9,
        );
        let basin = oval([f[0], f[1]], [13.0, 5.0], 0.0, std::f64::consts::TAU, 14);
        if running || g.wet > 0.86 {
            b.fill(&basin, mix(ink::LAPIS, ink::VERDIGRIS, 0.35), 1.0);
            let s = drawing.rem_euclid(3) as f64;
            b.pen(
                &[
                    [f[0] - 7.0 + s * 2.0, f[1]],
                    [f[0] - 4.0 + s * 2.0, f[1] - 1.2],
                    [f[0] - 1.0 + s * 2.0, f[1]],
                ],
                0.5,
                ink::WHITE,
                0.8,
            );
        }
        b.pen(&basin, 0.6, ink::UMBER, 0.8);
    }
    if running {
        water(b, c, [corner[0], c[1]], 3.0, 1.0, drawing);
        water(b, [corner[0], c[1]], corner, 3.0, 1.0, drawing);
        water(b, corner, [far, foot_y], 3.0, 1.0, drawing);
    }
    // the low crop under the palms: lucerne in tufts
    // a thirsty garden's green goes pale before its palms are hurt: the warning comes early
    let look = if lost {
        0.0
    } else {
        g.palms
            .min(0.55 + ((g.wet - DRY) / 0.12).clamp(0.0, 1.0) * 0.45)
    };
    crop(b, r, look, i);
    for (k, f) in feet.iter().enumerate() {
        palm(b, *f, r[3] - r[1], look, i * 7 + k, drawing);
    }
    // the wall round it, mud brick
    b.outline(&rect(r[0], r[1], r[2], r[3]), 1.3);
    b.pen(
        &[[r[0] + 1.6, r[1] + 1.6], [r[2] - 1.6, r[1] + 1.6]],
        0.6,
        ink::OCHRE,
        0.9,
    );
    // the water spilling over full basins runs along the wall's foot
    if g.spill > 0.05 {
        let y = r[3] - 3.0;
        water(b, [r[0] + 3.0, y], [r[2] - 3.0, y], 3.0, g.spill, drawing);
    }
    // the branch from the spine, filling as the water runs along it
    banks(b, a, c, 5.0);
    if g.front > 0.0 {
        let end = [a[0] + (c[0] - a[0]) * g.front.min(1.0), a[1]];
        water(b, a, end, 5.0, 1.0, drawing);
    }
    slab(b, w, i, drawing);
    stones(b, w, i, r);
    if lost {
        if let Phase::Lost(_, at) = w.phase {
            dust(b, r, w.t - at, i);
        }
    }
    if let Phase::Won(at) = w.phase {
        sparks(b, &feet, r, w.t - at, i);
    }
}

/// The won go: gold sparks over a garden's palms, coming and going.
fn sparks(b: &mut Brush, feet: &[[f64; 2]], r: [f64; 4], k: f64, i: usize) {
    let mut rng = Rng::new(i as u64 * 41 + 6);
    for f in feet.iter() {
        for _ in 0..4 {
            let c = [
                f[0] + rng.range(-18.0, 18.0),
                f[1] - (r[3] - r[1]) * rng.range(0.5, 0.75),
            ];
            let ph = rng.range(0.0, std::f64::consts::TAU);
            let pulse = ((k * 4.0 + ph).sin()).max(0.0);
            if pulse > 0.05 {
                spark(b, c, 2.5 + 2.5 * pulse, pulse as f32);
            }
        }
    }
}

fn cracks(b: &mut Brush, r: [f64; 4], k: usize, how: f64) {
    let mut rng = Rng::new(k as u64 * 31 + 9);
    let count = (4.0 + 10.0 * how) as usize;
    for _ in 0..count {
        let mut p = [
            rng.range(r[0] + 6.0, r[2] - 6.0),
            rng.range(r[1] + 10.0, r[3] - 6.0),
        ];
        let mut pts = vec![p];
        for _ in 0..3 {
            p = [p[0] + rng.range(-7.0, 7.0), p[1] + rng.range(-4.0, 4.0)];
            pts.push(p);
        }
        b.pen(&pts, 0.5, ink::UMBER, (0.4 + 0.5 * how) as f32);
    }
}

/// The colour of a palm's fronds as it fares: green, then yellow, then brown.
fn frond_colour(health: f64) -> [f32; 3] {
    if health > 0.6 {
        mix(ink::LEAF, ink::VERDIGRIS, (health - 0.6) / 0.4)
    } else if health > 0.3 {
        mix(ink::ORPIMENT, ink::LEAF, (health - 0.3) / 0.3)
    } else {
        mix(ink::UMBER, ink::ORPIMENT, health / 0.3)
    }
}

fn crop(b: &mut Brush, r: [f64; 4], health: f64, k: usize) {
    let mut rng = Rng::new(k as u64 * 53 + 1);
    let c = frond_colour(health * 0.9 + 0.1);
    // in rows, as lucerne is sown between the palms
    let rows = ((r[3] - r[1] - 50.0) / 18.0).max(1.0) as usize;
    for row in 0..rows {
        let y = r[1] + 40.0 + row as f64 * 18.0;
        let mut x = r[0] + 8.0 + rng.range(0.0, 6.0);
        while x < r[2] - 8.0 {
            let p = [x, y + rng.range(-1.5, 1.5)];
            for j in 0..3 {
                let dx = (j as f64 - 1.0) * 2.4;
                let tip = [p[0] + dx, p[1] - 5.5 * (0.4 + 0.6 * health)];
                b.pen(&[p, tip], 0.9, c, 0.9);
            }
            x += rng.range(11.0, 17.0);
        }
    }
}

/// A date palm: its trunk scaled in a lattice of old frond bases, its crown of fronds on pins that
/// droop as it dries, and dates in season.
fn palm(b: &mut Brush, foot: [f64; 2], plot_h: f64, health: f64, k: usize, drawing: i64) {
    let mut rng = Rng::new(k as u64 * 131 + 3);
    let h = (plot_h * 0.62).min(124.0) * rng.range(0.85, 1.05);
    let lean = rng.range(-5.0, 5.0);
    let top = [foot[0] + lean, foot[1] - h];
    let trunk = [
        [foot[0] - 3.2, foot[1]],
        [foot[0] + 3.2, foot[1]],
        [top[0] + 2.2, top[1]],
        [top[0] - 2.2, top[1]],
    ];
    b.fill(&trunk, mix(ink::OCHRE, ink::UMBER, 0.5), 1.0);
    b.outline(&trunk, 0.7);
    let steps = (h / 6.0) as usize;
    for s in 1..steps {
        let u = s as f64 / steps as f64;
        let c = [foot[0] + lean * u, foot[1] - h * u];
        let half = 3.2 - u;
        b.pen(
            &[[c[0] - half, c[1] + 1.5], [c[0] + half, c[1] - 1.5]],
            0.45,
            ink::INK,
            0.7,
        );
        b.pen(
            &[[c[0] - half, c[1] - 1.5], [c[0] + half, c[1] + 1.5]],
            0.45,
            ink::INK,
            0.5,
        );
    }
    crown(b, top, health, &mut rng, k, drawing);
    if health > 0.55 {
        for d in 0..2 {
            let c = [top[0] + (d as f64 - 0.5) * 6.0, top[1] + 5.0];
            b.oval(c, [2.6, 3.4], mix(ink::VERMILION, ink::ORPIMENT, 0.45), 0.4);
        }
    }
}

/// A palm's crown: each frond on its own pin, drooping toward the ground as the palm dries.
fn crown(b: &mut Brush, top: [f64; 2], health: f64, rng: &mut Rng, k: usize, drawing: i64) {
    let col = frond_colour(health);
    let droop = (1.0 - health) * 1.1;
    // a breath of wind every few drawings: the crown nods a step
    let nod = if (drawing + k as i64).rem_euclid(9) < 3 {
        0.05
    } else {
        0.0
    };
    let fronds = 9;
    for f in 0..fronds {
        let u = f as f64 / (fronds - 1) as f64;
        let base = -std::f64::consts::PI * (0.08 + 0.84 * u);
        // a frond reaching out sideways droops more than one pointing up
        let side = (u - 0.5) * 2.0;
        let ang = base - side * droop + nod;
        let len = rng.range(30.0, 40.0) * (0.75 + 0.25 * health);
        let mid = [
            top[0] + ang.cos() * len * 0.55,
            top[1] + ang.sin() * len * 0.55 - 2.0 * health,
        ];
        let tipa = ang - side * 0.45 - droop * side.signum() * 0.4;
        let tip = [
            mid[0] + tipa.cos() * len * 0.5,
            mid[1] + tipa.sin() * len * 0.5 + 3.0,
        ];
        b.pen(&[top, mid, tip], 1.9, col, 1.0);
        // the leaflets, short ticks along it
        for q in 1..7 {
            let t = q as f64 / 7.0;
            let p = if t < 0.55 {
                let v = t / 0.55;
                [
                    top[0] + (mid[0] - top[0]) * v,
                    top[1] + (mid[1] - top[1]) * v,
                ]
            } else {
                let v = (t - 0.55) / 0.45;
                [
                    mid[0] + (tip[0] - mid[0]) * v,
                    mid[1] + (tip[1] - mid[1]) * v,
                ]
            };
            let l = 6.0 * (1.0 - 0.5 * t);
            b.pen(
                &[
                    p,
                    [
                        p[0] + (ang + 0.9).cos() * l,
                        p[1] + (ang + 0.9).sin() * l + 1.5,
                    ],
                ],
                0.6,
                col,
                0.9,
            );
            b.pen(
                &[
                    p,
                    [
                        p[0] + (ang - 0.9).cos() * l,
                        p[1] + (ang - 0.9).sin() * l + 1.5,
                    ],
                ],
                0.6,
                col,
                0.9,
            );
        }
        b.pen(&[top, mid, tip], 0.35, ink::INK, 0.6);
    }
}

/// The gate: a stone slab in a slot across the branch, lifted out while the water goes in. On its owner's
/// last stone it shakes in its slot.
fn slab(b: &mut Brush, w: &Water, i: usize, drawing: i64) {
    let n = w.gardens.len();
    let g = &w.gardens[i];
    let c = gate(n, g);
    let wobble = if w.nearly(i) && drawing.rem_euclid(2) == 0 {
        0.8
    } else {
        0.0
    };
    let lift = if g.open { 10.0 } else { 0.0 };
    let s = rect(
        c[0] - 2.4 + wobble,
        c[1] - 6.0 - lift,
        c[0] + 2.4 + wobble,
        c[1] + 5.0 - lift,
    );
    b.fill(&s, mix(ink::STONE, ink::WHITE, 0.3), 1.0);
    b.outline(&s, 0.9);
    // the slot's two posts
    for dx in [-3.6, 3.6] {
        b.pen(
            &[[c[0] + dx, c[1] - 7.0], [c[0] + dx, c[1] + 5.0]],
            0.9,
            ink::INK,
            0.9,
        );
    }
}

/// The owner's stones on the wall's top by the inlet, one an athar of his share: white, then dark as the
/// water's time is spent; then any gold of the falaj's rented share he has drawn.
fn stones(b: &mut Brush, w: &Water, i: usize, r: [f64; 4]) {
    let g = &w.gardens[i];
    let n = g.share.round() as usize;
    let dir = -g.side;
    let x0 = if g.side < 0.0 { r[2] - 8.0 } else { r[0] + 8.0 };
    let y = r[1] + 8.0;
    for k in 0..n {
        let c = [x0 + dir * k as f64 * 12.5, y];
        let used = (g.spent - k as f64).clamp(0.0, 1.0);
        b.oval(c, [5.2, 4.4], ink::WHITE, 0.7);
        // the stone being spent now is ringed in red while the gate is open
        if g.open && used < 1.0 && (k == 0 || g.spent >= k as f64) {
            b.ring(c, 7.6, 1.1, ink::VERMILION, 0.95);
        }
        if used > 0.0 {
            // spent from the edge in, as the half hour runs
            let a = std::f64::consts::TAU * used;
            let mut pie = vec![c];
            pie.extend(oval(
                c,
                [5.2, 4.4],
                -std::f64::consts::FRAC_PI_2,
                -std::f64::consts::FRAC_PI_2 + a,
                12,
            ));
            b.fill(&pie, ink::INK, 0.88);
        }
    }
    let rented = g.rented.ceil() as usize;
    for k in 0..rented {
        let c = [x0 + dir * (n + k) as f64 * 12.5, y];
        b.oval(c, [5.2, 4.4], ink::GOLD, 0.7);
    }
}

/// The falaj's own share at the head: gold stones by the tunnel's mouth, rented to whoever needs it.
pub fn gold(b: &mut Brush, w: &Water) {
    if w.plan.gold <= 0.0 {
        return;
    }
    let total = w.plan.gold.ceil() as usize;
    for k in 0..total {
        let c = [SPINE_X + 16.0 + k as f64 * 12.5, 178.0];
        let left = (w.gold - k as f64).clamp(0.0, 1.0);
        b.oval(
            c,
            [5.2, 4.4],
            if left > 0.0 { ink::GOLD } else { ink::STONE },
            0.7,
        );
        if left > 0.0 {
            b.glint(c, 7.0, 0.35 * left as f32);
        }
    }
}

/// A gold spark: four rays and a bead.
fn spark(b: &mut Brush, c: [f64; 2], r: f64, a: f32) {
    b.pen(&[[c[0] - r, c[1]], [c[0] + r, c[1]]], 0.8, ink::GOLD, a);
    b.pen(&[[c[0], c[1] - r], [c[0], c[1] + r]], 0.8, ink::GOLD, a);
    b.dab(c, r * 0.3, ink::ORPIMENT, a);
    b.glint(c, r * 1.6, 0.3 * a);
}

/// Gold dust blowing off a garden that has gone dry.
fn dust(b: &mut Brush, r: [f64; 4], since: f64, k: usize) {
    let mut rng = Rng::new(k as u64 * 7 + 1001);
    for j in 0..46 {
        let start = [rng.range(r[0], r[2]), rng.range(r[1] + 10.0, r[3])];
        let delay = rng.range(0.0, 1.8);
        let t = since - delay;
        if t <= 0.0 {
            continue;
        }
        let speed = rng.range(14.0, 34.0);
        let p = [
            start[0] + t * speed,
            start[1] - t * rng.range(3.0, 11.0) + (t * 2.0 + j as f64).sin() * 3.0,
        ];
        let fade = (1.0 - t / 3.5).max(0.0) as f32;
        if fade > 0.0 {
            b.dab(p, rng.range(0.8, 1.9), ink::GOLD, fade);
            if j % 4 == 0 {
                b.glint(p, 4.0, 0.4 * fade);
            }
        }
    }
}
