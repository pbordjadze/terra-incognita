//! Glass 2's rock: the scarp seen from out over the valley, aslant, the face a broad wall of basalt going
//! away to the right, the lip its top edge, the plateau only a fringe of grass and karvi along the skyline
//! (SOURCES.md › The place). The Deccan's basalt lies in flows stacked one on another, so the wall is
//! banded: each flow's top a ledge catching the light from above, moss and ferns hanging under it, the
//! flow's body split by joints; water runs down it in threads, and other little falls come over its edge
//! further along and are blown back up as the big one is. All cut from card and painted cel.

use crate::air::{self, noise};
use crate::cuts::{outline, Cuts, Look, CARD, CEL, GOUACHE};
use crate::stand::{add, wobble, View};
use crate::water::Water;

/// A flow's thickness (m): air::face steps at the same height.
const FLOW: f32 = 4.5;
/// How far the wall goes down (m) and how far along to the right (m).
const DOWN: f32 = 15.0;
const ALONG: f32 = 70.0;

/// The eye's height (m, against the lip) and how far off the wall is seen aslant: lines along the wall meet
/// this far (m) to the right of its edge, at the eye's height.
const EYE: f32 = -14.0;
const VANISH: f32 = 16.0;

/// Where on the wall (m along from the lip, m up) a point is drawn: the wall goes away from the eye, so its
/// flows' lines run together toward a point at the eye's height off to the right.
pub fn wall(v: &View, along: f32, y: f32) -> [f32; 2] {
    let x0 = air::face(y);
    let q = VANISH / (VANISH + along.max(0.0));
    v.at(2, [x0 + VANISH * (1.0 - q), EYE + (y - EYE) * q])
}

pub fn scarp(c: &mut Cuts, v: &View, frame: u32, t: f32, gust: f32) {
    // the wall going away, in cards a little paler the further they are, in the wet air
    let cuts = [0.0, 3.0, 8.0, 16.0, 30.0, 70.0];
    // and, lower down, deeper in the valley's cloud: each card cut again across, paler the lower
    let rows = [0.0, -6.0, -9.0, -12.0, -DOWN];
    for i in 0..cuts.len() - 1 {
        let far = i as f32 / 4.0;
        let tone = [0.13 + 0.12 * far, 0.12 + 0.13 * far, 0.11 + 0.14 * far, 1.0];
        let (a0, a1) = (cuts[i], cuts[i + 1]);
        let col = |y: f32| -> Vec<[f32; 2]> {
            (0..=8)
                .map(|j| wall(v, a0 + (a1 - a0) * j as f32 / 8.0, y))
                .collect()
        };
        for r in 0..rows.len() - 1 {
            let look = Look::new(
                haze(tone, 0.5 * (rows[r] + rows[r + 1])),
                1.0 * v.k,
                CARD,
                5.0 + i as f32,
            );
            c.quads(
                &col(rows[r]),
                &col(rows[r + 1]),
                &look,
                wall(v, a0, rows[r]),
            );
        }
    }
    // its edge against the valley, the flows' steps
    let n = 80;
    let edge: Vec<[f32; 2]> = (0..=n)
        .map(|i| {
            let y = -DOWN + DOWN * i as f32 / n as f32;
            v.at(2, [air::face(y), y])
        })
        .collect();
    for part in 0..n / 10 {
        let (i0, i1) = (part * 10, (part * 10 + 10).min(n));
        let y = -DOWN + DOWN * (i0 + i1) as f32 * 0.5 / n as f32;
        let look = Look::new(haze([0.13, 0.12, 0.11, 1.0], y), 1.0 * v.k, CARD, 5.0);
        c.ribbon(&edge[i0..=i1], [1.2 * v.s, 0.0], &look, v.at(2, [0.0, 0.0]));
    }
    // the top edge, receding: the lip going on along the scarp
    let top: Vec<[f32; 2]> = (0..=30)
        .map(|i| {
            let a = ALONG * i as f32 / 30.0;
            add(
                wall(v, a, 0.0),
                [0.0, -(noise(a * 0.4, 1.0) - 0.5) * 0.4 * v.s],
            )
        })
        .collect();
    flows(c, v);
    threads(c, v, frame, t, gust);
    skyline(c, v, &top, t, gust);
}

/// Each flow: the ledge on its top, the moss hanging under it, joints down its body.
fn flows(c: &mut Cuts, v: &View) {
    let n = 24;
    for k in 1..=(DOWN / FLOW) as usize {
        let y = -FLOW * k as f32 + 0.02;
        let ledge = Look::new(haze([0.25, 0.24, 0.22, 1.0], y), 1.0 * v.k, CARD, 6.0);
        let moss = Look::new(haze([0.14, 0.21, 0.09, 1.0], y), 1.0 * v.k, CEL, 7.0);
        let fern = Look::new(haze([0.2, 0.3, 0.12, 1.0], y), 1.0 * v.k, CEL, 8.0);
        let joint = Look::new(haze([0.075, 0.07, 0.065, 1.0], y), 1.0 * v.k, CARD, 9.0);
        let kf = k as f32;
        // joints first, so the ledge and moss lie over their tops
        let mut a = 0.8 + 1.3 * noise(kf, 0.5);
        while a < ALONG {
            // not every column runs the flow's height: some stop short, some are only a crack
            let lean = (noise(kf * 2.0, a) - 0.5) * 0.5;
            let reach = 0.35 + 0.65 * noise(a * 2.3, kf * 0.7);
            let near = VANISH / (VANISH + a);
            if noise(a * 0.9, kf * 1.9) > 0.3 {
                let top = y - 0.4 - 0.8 * noise(a, kf * 3.0);
                let p = wall(v, a, top);
                let m = wall(v, a + lean * 0.4, top - (FLOW - 0.7) * reach * 0.5);
                let q = wall(v, a + lean, top - (FLOW - 0.7) * reach);
                let w = (0.03 + 0.03 * noise(a * 3.1, kf)) * v.s * near.sqrt();
                c.strip(&[p, m, q], &[w * 0.6, w, w * 0.4], &joint);
            }
            a += 1.4 + 2.6 * noise(a * 1.7, kf);
        }
        let along = |i: usize, m: usize| ALONG * (i as f32 / m as f32).powi(2);
        let sag = |a: f32| (noise(a * 0.35, kf * 1.3) - 0.5) * 0.9;
        let line: Vec<[f32; 2]> = (0..=n)
            .map(|i| {
                let a = along(i, n);
                wall(v, a, y + sag(a))
            })
            .collect();
        let w: Vec<f32> = (0..=n)
            .map(|i| (0.05 + 0.05 * noise(i as f32 * 0.7, kf)) * v.s)
            .collect();
        c.strip(&line, &w, &ledge);
        // the fringe of moss, ragged, longer where water runs
        let hang: Vec<[f32; 2]> = (0..=n * 2)
            .map(|i| {
                let a = along(i, n * 2);
                let h = 0.12 + 1.1 * noise(kf * 3.1 + a * 0.9, 2.0).powi(2);
                wall(v, a, y + sag(a) - 0.08 - h)
            })
            .collect();
        let upper: Vec<[f32; 2]> = (0..=n * 2)
            .map(|i| {
                let a = along(i, n * 2);
                wall(v, a, y + sag(a) - 0.06)
            })
            .collect();
        c.quads(&upper, &hang, &moss, wall(v, 0.0, y));
        // ferns: bright tufts here and there along it
        for j in 0..6 {
            if noise(kf * 1.7, j as f32 * 2.3) < 0.45 {
                continue;
            }
            let a = (j as f32 + noise(kf, j as f32)) * 4.0;
            let near = VANISH / (VANISH + a);
            let q = wall(v, a, y + sag(a) - 0.25 - 0.3 * noise(j as f32, kf * 2.0));
            let r = (0.12 + 0.16 * noise(j as f32 * 3.0, kf)) * v.s * near;
            let sx = 1.0 + 1.2 * noise(kf * 5.0, j as f32);
            c.blob(
                q,
                &outline(q, r, sx, 0.7, 0.9, (k * 7 + j) as f32, 14),
                &fern,
            );
        }
    }
}

/// Water running down the wall in threads, and little falls further along the lip, blown back up.
fn threads(c: &mut Cuts, v: &View, frame: u32, t: f32, gust: f32) {
    let wet = Look::new([0.5, 0.55, 0.55, 0.3], 0.8 * v.k, GOUACHE, 18.0);
    for j in 0..2 {
        let a = 2.2 + 5.4 * j as f32 + 1.5 * noise(j as f32, 7.0);
        let line: Vec<[f32; 2]> = (0..=16)
            .map(|i| {
                let y = -0.5 - DOWN * i as f32 / 16.0;
                let wig = 0.25 * (y * 0.37 + j as f32 * 2.0).sin() + 0.15 * (y * 1.3).sin();
                wall(v, a + wig, y)
            })
            .collect();
        c.strip(&line, &[0.04 * v.s], &wet);
    }
    // the little falls: a thread over the edge, and as the gust is strong, a puff of it thrown up
    let white = Look::new([0.86, 0.88, 0.87, 0.85], 0.9 * v.k, GOUACHE, 19.0);
    for (j, &a) in [7.5f32, 14.0, 23.0].iter().enumerate() {
        let lip = wall(v, a, 0.0);
        let fall = (1.0 - gust).clamp(0.0, 1.0) * 6.0 + 1.0;
        let down: Vec<[f32; 2]> = (0..=6)
            .map(|i| {
                let u = i as f32 / 6.0;
                add(
                    wall(v, a + 0.1 * u, -fall * u),
                    wobble(j as u32 * 9 + i, frame, 0.3 * v.k),
                )
            })
            .collect();
        c.strip(
            &down,
            &[
                0.09 * v.s,
                0.07 * v.s,
                0.05 * v.s,
                0.03 * v.s,
                0.02 * v.s,
                0.01 * v.s,
                0.005 * v.s,
            ],
            &white,
        );
        let up =
            (gust - 0.6).max(0.0) * 2.5 * v.s * (1.0 + 0.25 * (t * 2.3 + j as f32 * 1.7).sin());
        if up > 1.0 {
            for i in 0..2 {
                let u = (i as f32 + 1.0) / 2.0;
                let q = [lip[0] + u * up * 0.5, lip[1] - u * up];
                let r = (0.1 + 0.2 * u) * v.s * gust.min(1.5);
                c.blob(
                    q,
                    &outline(
                        q,
                        r,
                        1.2,
                        0.9,
                        0.7,
                        (j * 3 + i) as f32 + frame as f32 * 0.1,
                        10,
                    ),
                    &white,
                );
            }
        }
    }
}

/// The plateau's fringe on the skyline: grass, and clumps of karvi stems bent by the gust.
fn skyline(c: &mut Cuts, v: &View, top: &[[f32; 2]], t: f32, gust: f32) {
    let grass = Look::new([0.16, 0.23, 0.1, 1.0], 1.0 * v.k, CEL, 10.0);
    let gl: Vec<[f32; 2]> = top.iter().map(|p| [p[0], p[1] - 0.05 * v.s]).collect();
    c.strip(&gl, &[0.16 * v.s], &grass);
    let shrub = Look::new([0.09, 0.12, 0.07, 1.0], 1.0 * v.k, CEL, 11.0);
    for i in 0..10 {
        let a = 2.0 + 3.2 * i as f32 + 1.4 * noise(i as f32, 3.0);
        let tall = (0.8 + 0.8 * noise(i as f32, 5.0)) * v.s;
        let foot = wall(v, a, 0.0);
        for j in 0..5 {
            let lean = (j as f32 - 2.0) * 0.12 + 0.3 * gust - 0.15
                + 0.06 * gust * (t * 4.0 + i as f32).sin();
            let h = tall * (0.7 + 0.3 * noise(j as f32 * 2.0, i as f32));
            let line = [
                foot,
                [foot[0] + lean * h * 0.5, foot[1] - h * 0.5],
                [foot[0] + lean * h, foot[1] - h],
            ];
            c.strip(&line, &[0.05 * v.s, 0.04 * v.s, 0.02 * v.s], &shrub);
            let tip = line[2];
            c.blob(
                tip,
                &outline(tip, 0.2 * v.s, 1.0, 1.6, 0.8, (i * 5 + j) as f32, 10),
                &shrub,
            );
        }
    }
}

/// The stream as it goes over: a tongue of white gouache from the channel out over the lip, along where the
/// water just poured is now (its parcels' mean place by age), so it bends back up in a gust and falls in a lull,
/// thick when a tap pours more, its edges torn anew each drawing.
pub fn tongue(c: &mut Cuts, v: &View, water: &Water, gust: f32, frame: u32) {
    hook(c, v, gust, frame);
    const BINS: usize = 9;
    const SPAN: f32 = 1.35;
    let mut sum = [[0.0f32; 3]; BINS];
    for q in water.drops.iter() {
        if q.age < SPAN && q.d > 0.003 {
            let b = ((q.age / SPAN) * BINS as f32) as usize;
            let s = &mut sum[b.min(BINS - 1)];
            s[0] += q.p[0];
            s[1] += q.p[1];
            s[2] += 1.0;
        }
    }
    let mut line = vec![v.at(2, [0.5, 0.08]), v.at(2, [0.1, 0.06])];
    let mut w = vec![0.1 * v.s, 0.16 * v.s];
    for (i, s) in sum.iter().enumerate() {
        if s[2] < 4.0 {
            break;
        }
        let p = [s[0] / s[2], s[1] / s[2]];
        // where the stream has already torn apart, its parcels' mean place jumps about: stop the tongue there
        let last = v.world(*line.last().unwrap_or(&[0.0, 0.0]));
        if i > 0 && ((p[0] - last[0]).powi(2) + (p[1] - last[1]).powi(2)).sqrt() > 2.2 {
            break;
        }
        let u = i as f32 / BINS as f32;
        line.push(add(v.at(2, p), wobble(i as u32 * 5 + 2, frame, 0.6 * v.k)));
        let torn = 0.75 + 0.5 * noise(i as f32 * 1.7, frame as f32 * 0.5);
        w.push((0.07 * s[2].sqrt()).min(0.9) * (1.0 - 0.6 * u) * torn * v.s);
    }
    if line.len() < 3 {
        return;
    }
    let white = Look::new([0.9, 0.92, 0.91, 0.97], 0.8 * v.k, GOUACHE, 21.0);
    c.strip(&line, &w, &white);
    let thin: Vec<f32> = w.iter().map(|x| x * 0.45).collect();
    let core = Look::new([0.97, 0.98, 0.97, 1.0], 0.6 * v.k, CEL, 22.0);
    c.strip(&line, &thin, &core);
}

/// A colour on the wall `y` m below the lip, seen through the valley's cloud: the lower, the nearer the cloud's
/// grey, until near the bottom the rock is only a shade in it.
fn haze(c: [f32; 4], y: f32) -> [f32; 4] {
    const FOG: [f32; 3] = [0.38, 0.42, 0.42];
    let m = 0.97 * crate::stand::smooth(6.0, 15.0, -y);
    [
        c[0] + (FOG[0] - c[0]) * m,
        c[1] + (FOG[1] - c[1]) * m,
        c[2] + (FOG[2] - c[2]) * m,
        c[3],
    ]
}

/// The fall as one cut-out at the lip: the stream over the edge and a way down the face, pressed to the rock,
/// then curled out and back up by the wind, where the pieces tear from it. The parcels (`tongue`, `flecks`)
/// are where the water goes; this is the hand's single piece of white for the sheet of water they leave,
/// longer in a lull, gone when the gust is too weak to turn it.
fn hook(c: &mut Cuts, v: &View, gust: f32, frame: u32) {
    let show = crate::stand::smooth(0.4, 0.7, gust);
    if show <= 0.15 {
        return;
    }
    let drop = 3.0 + 3.0 * (1.3 - gust).clamp(0.0, 1.0);
    let r = 0.8;
    let mut line = vec![v.at(2, [0.45, 0.07]), v.at(2, [0.05, 0.05])];
    // down the face, a hand's width off it
    for i in 1..=6 {
        let y = -drop * i as f32 / 6.0;
        line.push(v.at(2, [air::face(y) + 0.12 - 0.06 * i as f32, y]));
    }
    // round the bottom of the curl, outward from the face, and a little way back up
    let b = v.world(*line.last().unwrap_or(&[0.0, 0.0]));
    let ctr = [b[0] - r, b[1]];
    for i in 1..=7 {
        let phi = -std::f32::consts::PI * 0.8 * i as f32 / 7.0;
        line.push(v.at(2, [ctr[0] + r * phi.cos(), ctr[1] + r * phi.sin()]));
    }
    // and from there it is torn: scraps of it thrown up toward the lip, where the parcels' pieces take over
    let end = v.world(*line.last().unwrap_or(&[0.0, 0.0]));
    let scrap = Look::new([0.9, 0.92, 0.91, 0.95 * show], 0.8 * v.k, GOUACHE, 25.0);
    for j in 0..7 {
        let u = (j as f32 + 0.5 * noise(j as f32, frame as f32 * 0.5)) / 7.0;
        let p = [
            end[0] - 0.3 * u + 0.5 * (noise(j as f32 * 3.1, frame as f32 * 0.5) - 0.5),
            end[1] + (drop + 1.5) * u,
        ];
        let q = add(v.at(2, p), wobble(j as u32 + 60, frame, 0.5 * v.k));
        let rr = (0.32 - 0.2 * u) * v.s * show;
        let seed = (j * 13) as f32 + (frame / 2) as f32 * 0.37;
        c.blob(q, &outline(q, rr, 1.3, 0.8, 0.75, seed, 11), &scrap);
    }
    let n = line.len();
    let line: Vec<[f32; 2]> = line
        .iter()
        .enumerate()
        .map(|(i, p)| add(*p, wobble(i as u32 * 3 + 40, frame, 0.5 * v.k)))
        .collect();
    let w: Vec<f32> = (0..n)
        .map(|i| {
            let u = i as f32 / (n - 1) as f32;
            let torn = 0.8 + 0.4 * noise(i as f32 * 2.3, frame as f32 * 0.5);
            (0.36 + 0.14 * u) * torn * show * v.s
        })
        .collect();
    let white = Look::new([0.9, 0.92, 0.91, 0.97], 0.8 * v.k, GOUACHE, 23.0);
    c.strip(&line, &w, &white);
    let thin: Vec<f32> = w.iter().map(|x| x * 0.55).collect();
    let core = Look::new([0.97, 0.98, 0.97, 1.0], 0.6 * v.k, CEL, 24.0);
    c.strip(&line, &thin, &core);
}
