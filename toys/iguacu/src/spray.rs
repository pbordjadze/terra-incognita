//! The spray and the river under the falls, on the cels. The spray is white tissue paper torn by hand
//! and glued to the cel, piece over piece, as an effects artist on a collage film might have laid it:
//! each piece its own shape, torn ragged, rising from where the water lands, growing and thinning as it
//! climbs until it is gone. Lit from behind by the low sun, each glows warm along its top and greys
//! toward its foot. The river below the throat runs off toward the walkway with the falls' light broken
//! on it, foam drifting in its currents.

use crate::board::View;
use crate::cels::pot;
use crate::falls::{col_of, near, Falls, GAP};
use crate::stand::{bar, hash, Kind, Look, Stand};
use std::f32::consts::TAU;

/// How a piece of spray comes and goes over its rise (0..1): in softly, thinning away to nothing.
fn env(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    let a = (t / 0.2).min(1.0);
    a * a * (3.0 - 2.0 * a) * (1.0 - t).powf(1.3)
}

/// A piece of tissue torn by hand: never round, ragged at two scales, stretched and turned its own way,
/// warm along its top (`warm` 0..1 how much of the sun it catches), greying toward its foot.
pub fn tissue(st: &mut Stand, c: [f32; 2], r: f32, alpha: f32, seed: f32, warm: f32) {
    if alpha < 0.01 || r.is_nan() || r <= 0.5 {
        return;
    }
    let n = 28;
    let sx = 1.0 + 0.9 * hash(seed, 1.0);
    let sy = 0.36 + 0.32 * hash(seed, 2.0);
    let turn = (hash(seed, 3.0) - 0.5) * 0.7;
    let ph = [
        hash(seed, 4.0) * TAU,
        hash(seed, 5.0) * TAU,
        hash(seed, 6.0) * TAU,
    ];
    let (s, co) = turn.sin_cos();
    let o: Vec<[f32; 2]> = (0..n)
        .map(|k| {
            let a = TAU * k as f32 / n as f32;
            let low = 1.0
                + 0.22 * (2.0 * a + ph[0]).sin()
                + 0.16 * (3.0 * a + ph[1]).sin()
                + 0.1 * (5.0 * a + ph[2]).sin();
            // a bite where the tissue tore short, and the fibres' fine rag
            let bite = if hash(seed, k as f32 + 20.0) < 0.15 {
                0.7
            } else {
                1.0
            };
            let fine = 1.0 + 0.1 * (hash(seed, k as f32 + 60.0) - 0.5);
            let rr = r * low.max(0.35) * bite * fine;
            let (x, y) = (a.cos() * rr * sx, a.sin() * rr * sy);
            [c[0] + x * co - y * s, c[1] + x * s + y * co]
        })
        .collect();
    let w = warm.clamp(0.0, 1.0);
    // white vapour: cream-white, its top warmed by the sun behind, its foot a cool sunlit white
    let white = pot(7);
    let gold = pot(12);
    let mut top = [0.0; 4];
    for k in 0..3 {
        top[k] = white[k] + (gold[k] - white[k]) * 0.4 * w;
    }
    top[3] = alpha;
    let g = 0.93 + 0.05 * w;
    let foot = [g, g, g * 0.98, alpha * 0.8];
    let from = st.verts.len();
    st.fill_sheet(&o, c, turn, Look::of(Kind::Tissue, top, seed, [0.0, 0.0]));
    let ry = r * sy * 1.2;
    st.blend_down(from, c[1] - ry, top, c[1] + ry, foot);
}

/// The spray of drawing `d`: the mist filling the throat, the spray rising where each stretch of water
/// lands (higher and wider in a flood), and where a held finger pours, a column climbing past the brink.
pub fn spray(st: &mut Stand, v: &View, f: &Falls, d: i64) {
    let pool = crate::board::pool_top(v, f);
    throat(st, v, f, d, pool);
    feet(st, v, f, d);
    plumes(st, v, f, d);
}

/// Where in its rise (0..1) a piece is at drawing `d`, rising over `cycle` drawings from `off`, and
/// which rise this is (a new piece of tissue each time round).
fn rise(d: i64, cycle: i64, off: f32) -> (f32, f32) {
    let u = d as f32 / cycle as f32 + off;
    (u - u.floor(), u.floor())
}

/// The throat's mist: big, thin pieces rising slowly out of it from the river.
fn throat(st: &mut Stand, v: &View, f: &Falls, d: i64, pool: f32) {
    for b in 0..18 {
        let fb = b as f32;
        let (t, round) = rise(d, 66, hash(fb, 9.0));
        let x = 0.12 + 0.76 * (fb + 0.5 * hash(fb, 8.0)) / 18.0;
        // up out of the throat to the far water's foot, low enough that the plunge shows above it
        let top = f.base_at(0.5) * v.w + 0.08 * v.s;
        let c = [
            x * v.w + (t - 0.3) * 0.08 * v.w * (hash(fb, 6.0) - 0.4),
            pool - (pool - top) * t,
        ];
        let r = v.s * (0.05 + 0.06 * hash(fb + round, 7.0)) * (0.7 + 0.6 * t);
        let seed = 200.0 + fb * 7.0 + round * 31.0;
        tissue(st, c, r, 0.42 * env(t).sqrt(), seed, 0.2 + 0.7 * t);
    }
}

/// Where each stretch of water lands: pieces torn off its foot, rising and spreading.
fn feet(st: &mut Stand, v: &View, f: &Falls, d: i64) {
    for b in 0..28 {
        let fb = b as f32;
        let x = (fb + 0.5) / 28.0;
        let q = f.water(x);
        if q < GAP {
            continue;
        }
        let n = near(x);
        let base = f.base_at(x) * v.w;
        let flood = (q - 1.3).max(0.0);
        // the bank of mist the water sinks into, so no strand ends in a point
        let (t, round) = rise(d, 48, hash(fb, 12.0));
        let seed = 900.0 + fb * 3.0 + round * 19.0;
        let r = v.s * (0.035 + 0.035 * n) * (0.8 + 0.4 * t);
        let c = [x * v.w, base + 0.015 * v.s - 0.03 * v.s * t];
        tissue(st, c, r, 0.85 * env(t).sqrt(), seed, 0.5);
        for layer in 0..3 {
            let fl = layer as f32;
            let (t, round) = rise(d, 20 + layer * 3, fl / 3.0 + hash(fb, 1.0));
            let seed = fb * 3.0 + fl + round * 17.0;
            let r = v.s * (0.03 + 0.02 * q.min(2.0)) * (0.6 + 0.8 * t) * (0.5 + 0.6 * n);
            let r = r * (0.6 + 0.8 * hash(seed, 9.0));
            let up = v.s * (0.06 + 0.03 * q.min(1.4) + 0.4 * flood) * n.sqrt();
            let drift = (hash(seed, 10.0) - 0.5) * 0.06 * v.w * (0.3 + t);
            let c = [x * v.w + drift, base + 0.01 * v.s - t * up];
            tissue(st, c, r, 0.75 * env(t), seed, 0.35 + 0.6 * t);
        }
    }
}

/// Where a held finger floods the falls: the spray climbs in a column up the water and past the brink
/// into the sun.
fn plumes(st: &mut Stand, v: &View, f: &Falls, d: i64) {
    for b in 0..24 {
        let fb = b as f32;
        let x = (fb + 0.5) / 24.0;
        let swell = f.swell[col_of(x)];
        if swell < 0.12 {
            continue;
        }
        let (lip, base) = (f.lip_at(x) * v.w, f.base_at(x) * v.w);
        let k = (swell / 1.1).min(1.0);
        for layer in 0..8 {
            let fl = layer as f32;
            let (t, round) = rise(d, 36, fl / 8.0 + hash(fb, 11.0));
            let seed = 400.0 + fb * 5.0 + fl + round * 13.0;
            let climb = (base - lip + 0.15 * v.s) * k;
            let c = [
                x * v.w + (hash(seed, 3.0) - 0.5) * 0.05 * v.w * (0.5 + t),
                base - t * climb,
            ];
            let r = v.s * (0.035 + 0.045 * k) * (0.7 + 0.7 * t);
            // past the brink it is in the sun
            let warm = if c[1] < lip { 1.0 } else { 0.3 + 0.5 * t };
            tissue(st, c, r, 0.7 * k * env(t).sqrt(), seed, warm);
        }
    }
}

/// The river running off from the throat toward the walkway, in drawing `d`: the falls' light broken
/// on it in wavering strokes, dark ripples, and foam drifting out along its currents, spreading and
/// breaking up as it comes.
pub fn river(st: &mut Stand, v: &View, f: &Falls, d: i64) {
    let top = crate::board::pool_top(v, f);
    let deep = v.h - top;
    if deep < 4.0 {
        return;
    }
    let wob = |k: f32| (d as f32 * 0.9 + k * 2.1).sin();
    // the falls' light, broken: cream strokes under the throat, shorter and fewer further off
    for row in 0..6 {
        let fr = row as f32;
        let u = (fr + 0.5) / 6.0;
        let y = top + deep * u * u * 0.95 + 0.004 * v.s * wob(fr);
        let n = 5 - row / 2;
        for j in 0..n {
            let fj = j as f32;
            let cx = v.w * (0.2 + 0.6 * (fj + hash(fr, fj)) / n as f32) + 0.02 * v.w * wob(fr + fj);
            let y = y + (hash(fj, fr + 5.0) - 0.5) * 0.04 * deep;
            let len = v.s * (0.06 + 0.14 * hash(fj, fr + 3.0)) * (1.0 - 0.4 * u);
            let thick = v.s * 0.0035 * (1.0 + 0.8 * u);
            let mut c = if (j + row) % 3 == 0 { pot(12) } else { pot(4) };
            c[3] = 0.55 * (1.0 - 0.6 * u);
            streak(
                st,
                [cx - 0.5 * len, y],
                [cx + 0.5 * len, y],
                thick,
                c,
                fj + 7.0 * fr,
            );
        }
    }
    // dark ripples between
    for k in 0..7 {
        let fk = k as f32;
        let u = (fk + 0.7) / 7.0;
        let y = top + deep * u * u + 0.005 * v.s * wob(fk + 9.0);
        let cx = v.w * (0.1 + 0.8 * hash(fk, 21.0)) + 0.015 * v.w * wob(fk + 4.0);
        let len = v.s * (0.12 + 0.1 * hash(fk, 22.0));
        let o = bar(
            [cx - 0.5 * len, y],
            [cx + 0.5 * len, y + 0.004 * v.s],
            0.004 * v.s,
            0.002 * v.s,
        );
        st.fill(&o, Look::paint([0.13, 0.1, 0.07, 0.6]));
    }
    // foam: flecks born at the throat's foot, carried out and down along curving currents
    for k in 0..16 {
        let fk = k as f32;
        let (t, round) = rise(d, 54 + (k % 4) * 6, hash(fk, 30.0));
        let seed = 600.0 + fk * 3.0 + round * 11.0;
        let side = if hash(seed, 1.0) < 0.5 { -1.0 } else { 1.0 };
        let x0 = 0.5 + side * 0.25 * hash(seed, 2.0);
        let x = x0 + side * 0.35 * t * t * (0.5 + hash(seed, 3.0));
        let y = top + deep * (0.03 + 0.9 * t);
        let len = v.s * (0.05 + 0.1 * hash(seed, 4.0)) * (0.6 + 0.8 * t);
        let ang = side * (0.1 + 0.35 * t);
        let (sn, cs) = ang.sin_cos();
        let a = [x * v.w - 0.5 * len * cs, y - 0.5 * len * sn];
        let b = [x * v.w + 0.5 * len * cs, y + 0.5 * len * sn];
        let mut c = pot(8);
        c[3] = 0.85 * env(t);
        let w0 = v.s * (0.004 + 0.003 * hash(seed, 5.0)) * (0.7 + 0.6 * t);
        streak(st, a, b, w0, c, seed);
    }
}

/// A streak of light or foam on the river, broken: two or three pointed dashes along the line from `a`
/// to `b`, of uneven length, with gaps between.
fn streak(st: &mut Stand, a: [f32; 2], b: [f32; 2], thick: f32, c: [f32; 4], seed: f32) {
    let n = 2 + (hash(seed, 41.0) * 2.0) as usize;
    let mut u = 0.0;
    for k in 0..n {
        let fk = k as f32;
        let len = (0.6 + 0.6 * hash(seed, 42.0 + fk)) / n as f32 * 0.85;
        let (u0, u1) = (u, (u + len).min(1.0));
        u = u1 + (0.04 + 0.12 * hash(seed, 50.0 + fk)) / n as f32;
        if u0 >= 1.0 {
            break;
        }
        let at = |t: f32| [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
        // fattest a little before its middle, pointed at both ends
        let m = u0 + (u1 - u0) * (0.35 + 0.2 * hash(seed, 60.0 + fk));
        let w = thick * (0.5 + 0.4 * hash(seed, 70.0 + fk));
        st.fill(&bar(at(u0), at(m), 0.0, w), Look::paint(c));
        st.fill(&bar(at(m), at(u1), w, 0.0), Look::paint(c));
    }
}
