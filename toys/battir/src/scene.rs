//! Where everything in the view is: the village on the upper slope round the spring house and its pool,
//! the terraces stepping down the valley below it with the channel down their middle, the dry terraces of
//! olives below and to the sides with a stone watchtower, and the railway along the valley floor. All of
//! it in the slide's fractions (u across, v down), so the picture and the fingers agree at any size;
//! `wgsl` writes the same numbers into the slide's shader.

use crate::valley::{PLOTS, TERRACES};

/// The terraces' risers from the top (under the pool) to the valley floor.
pub const RISERS: usize = 8;
pub const V0: f32 = 0.345;
/// Where the last riser falls (v): the terraces spread out toward the viewer, nearer ones taller.
pub const V_END: f32 = 0.89;
/// The valley's bowl: the terraces' contours rise toward the sides.
pub const BOW: f32 = 0.11;
/// A riser's face (the dry-stone wall), its height in v at the top of the slope (nearer ones taller).
pub const WALL: f32 = 0.016;
/// The channel down the middle, and the irrigated plots' inner and outer edges.
pub const SPINE: f32 = 0.47;
pub const PLOT_IN: f32 = 0.035;
pub const PLOT_OUT: f32 = 0.37;
/// The pool (u0, v0, u1, v1), the spring house beside it and the measuring stick in it.
pub const POOL: [f32; 4] = [0.36, 0.262, 0.60, 0.334];
pub const SPRING_HOUSE: [f32; 2] = [0.29, 0.29];
pub const STICK: f32 = 0.575;
/// The watchtower on the dry terraces (u, riser it stands on).
pub const TOWER: (f32, usize) = (0.82, 5);
/// The railway along the valley floor, and the far hills' ridge.
pub const RAIL: f32 = 0.94;
pub const HILLS: f32 = 0.17;

/// A riser's top edge at u (v): the contour of terrace `i`, the bowl a little off centre as the valley
/// turns away to the right.
pub fn riser(i: f32, u: f32) -> f32 {
    let x = u - 0.47;
    let f = i / RISERS as f32;
    V0 + (V_END - V0) * f * (0.62 + 0.38 * f) - BOW * x * x * 4.0 * (1.0 - 0.05 * i) - 0.012 * x
}

/// Riser i's wall face, its height (v).
pub fn wall(i: f32) -> f32 {
    WALL * (0.75 + 0.55 * i / RISERS as f32)
}

/// The watchtower's foot (v).
pub fn tower_base() -> f32 {
    let i = TOWER.1 as f32;
    let (a, b) = (riser(i, TOWER.0) + wall(i), riser(i + 1.0, TOWER.0));
    a + 0.6 * (b - a)
}

/// How near a point at v is: objects' sizes scale by it (1 at the irrigated terraces' middle).
pub fn near(v: f32) -> f32 {
    (0.62 + 0.95 * (v - 0.3) / 0.6).clamp(0.5, 1.7)
}

/// Plot p's terrace and side (0 left, 1 right).
pub fn plot_of(p: usize) -> (usize, usize) {
    (p / 2, p % 2)
}

/// Plot p's span across (u0, u1).
pub fn plot_span(p: usize) -> (f32, f32) {
    let (_, side) = plot_of(p);
    if side == 0 {
        (SPINE - PLOT_OUT, SPINE - PLOT_IN)
    } else {
        (SPINE + PLOT_IN, SPINE + PLOT_OUT)
    }
}

/// Plot p's ground at u: its top (just under the wall's foot) and bottom (the next riser) in v.
pub fn plot_rows(p: usize, u: f32) -> (f32, f32) {
    let (j, _) = plot_of(p);
    (
        riser(j as f32, u) + wall(j as f32),
        riser(j as f32 + 1.0, u),
    )
}

/// The branch channel along the back of plot p's terrace, at u.
pub fn branch_v(p: usize, u: f32) -> f32 {
    plot_rows(p, u).0 + 0.006
}

/// A house: its walls (u0, v0, u1, v1), and whether it has a dome.
#[derive(Clone, Copy)]
pub struct House {
    pub r: [f32; 4],
    pub dome: bool,
}

/// The village on the slope above the pool, denser to the sides of it, the old houses' flat roofs and a
/// few domes. Fixed: a lantern slide is one photograph.
pub fn houses() -> Vec<House> {
    let mut out = Vec::new();
    let mut s: u32 = 0x8a77_1c0d;
    let mut rnd = || {
        s ^= s << 13;
        s ^= s >> 17;
        s ^= s << 5;
        (s >> 8) as f32 / 16_777_216.0
    };
    // rows up the slope; each row's houses stand a little behind the row in front
    let rows: [(f32, f32, usize); 4] = [
        (0.282, 0.050, 9),
        (0.258, 0.044, 10),
        (0.232, 0.038, 11),
        (0.21, 0.030, 9),
    ];
    for (r, &(base, tall, n)) in rows.iter().enumerate() {
        let mut u = 0.03 + 0.05 * rnd();
        for _ in 0..n {
            let w = 0.055 + 0.05 * rnd() - 0.008 * r as f32;
            let gap = 0.01 + 0.03 * rnd();
            // the pool's opening: the front row leaves the middle clear
            if r == 0 && u + w > POOL[0] - 0.08 && u < POOL[2] + 0.02 {
                u = POOL[2] + 0.025;
            }
            if u + w > 0.98 {
                break;
            }
            let h = tall * (0.75 + 0.5 * rnd());
            let lift = 0.012 * (u - 0.5).abs() * 4.0;
            out.push(House {
                r: [u, base - h - lift, u + w, base - lift],
                dome: rnd() < 0.22,
            });
            u += w + gap;
        }
    }
    // back to front, so the painter of the shader draws nearer houses over farther
    out.reverse();
    out
}

/// An olive tree: where its trunk meets the ground (u, v) and its size (1 a full grown tree).
#[derive(Clone, Copy)]
pub struct Olive {
    pub at: [f32; 2],
    pub size: f32,
    pub seed: u32,
}

/// The olives: on the dry terraces below the irrigated ones, and at the sides beyond the plots.
pub fn olives() -> Vec<Olive> {
    let mut out = Vec::new();
    let mut s: u32 = 0x01ee_7a5e;
    let mut rnd = || {
        s ^= s << 13;
        s ^= s >> 17;
        s ^= s << 5;
        (s >> 8) as f32 / 16_777_216.0
    };
    for i in 0..RISERS - 1 {
        let irrigated = i < TERRACES;
        let mut u = 0.02 + 0.06 * rnd();
        while u < 0.98 {
            let in_plots = (u - SPINE).abs() < PLOT_OUT + 0.035;
            let tower = i == TOWER.1 && (u - TOWER.0).abs() < 0.07;
            if !(irrigated && in_plots) && !tower {
                let top = riser(i as f32, u) + wall(i as f32);
                let bottom = riser(i as f32 + 1.0, u);
                let v = top + (bottom - top) * (0.55 + 0.2 * rnd());
                out.push(Olive {
                    at: [u, v],
                    size: 0.75 + 0.4 * rnd(),
                    seed: (rnd() * 1.0e6) as u32,
                });
            }
            u += 0.085 + 0.06 * rnd();
        }
    }
    // far to near
    out.sort_by(|a, b| a.at[1].total_cmp(&b.at[1]));
    out
}

/// The plots' plants: aubergines in rows, each (u, v) and the plot it grows in.
pub fn plants() -> Vec<(usize, [f32; 2])> {
    let mut out = Vec::new();
    for p in 0..PLOTS {
        let (u0, u1) = plot_span(p);
        let cols = 9;
        for r in 0..2 {
            for c in 0..cols {
                let u = u0 + (u1 - u0) * (c as f32 + 0.5 + 0.25 * r as f32) / cols as f32;
                let (top, bottom) = plot_rows(p, u);
                let v = top + (bottom - top) * (0.38 + 0.34 * r as f32);
                out.push((p, [u.min(u1 - 0.01), v]));
            }
        }
    }
    out.sort_by(|a, b| a.1[1].total_cmp(&b.1[1]));
    out
}

/// The slide's constants for its shader: the terraces' numbers and the village.
pub fn wgsl() -> String {
    let hs = houses();
    let mut s = format!(
        "const RISERS: i32 = {RISERS};\nconst TERR: i32 = {TERRACES};\nconst V0: f32 = {V0};\nconst V_END: f32 = {V_END};\n\
         const BOW: f32 = {BOW};\nconst WALL: f32 = {WALL};\nconst SPINE: f32 = {SPINE};\nconst PLOT_IN: f32 = {PLOT_IN};\n\
         const PLOT_OUT: f32 = {PLOT_OUT};\nconst POOL: vec4<f32> = vec4<f32>({}, {}, {}, {});\n\
         const SPRING_HOUSE: vec2<f32> = vec2<f32>({}, {});\nconst STICK: f32 = {STICK};\nconst TOWER_U: f32 = {};\n\
         const TOWER_I: f32 = {}.0;\nconst RAIL: f32 = {RAIL};\nconst HILLS: f32 = {HILLS};\nconst NH: i32 = {};\n",
        POOL[0], POOL[1], POOL[2], POOL[3], SPRING_HOUSE[0], SPRING_HOUSE[1], TOWER.0, TOWER.1, hs.len()
    );
    s.push_str(&format!(
        "var<private> HOUSES: array<vec4<f32>, {}> = array<vec4<f32>, {}>(\n",
        hs.len(),
        hs.len()
    ));
    for (i, h) in hs.iter().enumerate() {
        let sep = if i + 1 == hs.len() { "" } else { "," };
        s.push_str(&format!(
            "  vec4<f32>({:.4}, {:.4}, {:.4}, {:.4}){sep}\n",
            h.r[0], h.r[1], h.r[2], h.r[3]
        ));
    }
    s.push_str(");\n");
    s.push_str(&format!(
        "var<private> DOMES: array<f32, {}> = array<f32, {}>(",
        hs.len(),
        hs.len()
    ));
    let domes: Vec<String> = hs
        .iter()
        .map(|h| if h.dome { "1.0".into() } else { "0.0".into() })
        .collect();
    s.push_str(&domes.join(", "));
    s.push_str(");\n");
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plots_lie_on_their_terraces_and_the_village_clears_the_pool() {
        for p in 0..PLOTS {
            let (u0, u1) = plot_span(p);
            assert!(u0 < u1 && u0 > 0.0 && u1 < 1.0);
            let (a, b) = plot_rows(p, (u0 + u1) * 0.5);
            assert!(b - a > 0.03, "plot {p}: {a} {b}");
        }
        for h in houses() {
            assert!(h.r[3] <= POOL[1] + 0.001 || h.r[2] < POOL[0] - 0.05 || h.r[0] > POOL[2]);
        }
        assert!(!olives().is_empty() && plants().len() == PLOTS * 18);
        assert!(wgsl().contains("HOUSES"));
    }
}
