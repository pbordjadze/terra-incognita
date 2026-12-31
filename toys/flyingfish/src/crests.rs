//! The wind sea's white crests, painted so a newcomer sees what to time the tail to: the top of each wave,
//! where a tail dropped in flies on faster, is a bright shoulder of lit water streaked with foam, and on its
//! peak a whitecap breaks forward, cut from white paper with an ink line round it, the spindrift blown off
//! it downwind. The trades raise whitecaps from about twenty kilometres an hour; off Barbados they blow most
//! days.

use crate::cel::Sheet;
use crate::game::CREST;
use crate::paint::{hash, Picture};
use crate::palette::*;

/// The lit shoulders under the surface `surf` (the sea's line in pixels), each as deep as `band` twice.
pub fn shoulders(s: &mut Sheet, p: &Picture, surf: &[[f32; 2]], band: f32) {
    let v = &p.view;
    let lit = |q: &[f32; 2]| p.sea.crest(v.world_x(q[0]), p.t) > CREST;
    let mut i = 0;
    while i < surf.len() {
        if !lit(&surf[i]) {
            i += 1;
            continue;
        }
        let j = (i..surf.len())
            .find(|&j| !lit(&surf[j]))
            .unwrap_or(surf.len());
        // a run of lit samples: take one more each side so the shoulder meets the dark water cleanly
        let (a, b) = (i.saturating_sub(1), (j + 1).min(surf.len()));
        let run = &surf[a..b];
        let mut low = [[0.0f32; 2]; 80];
        let n = run.len().min(low.len());
        for (k, q) in run[..n].iter().enumerate() {
            // deepest under the peak, shallow at its ends: a lens of light in the wave's top
            let u = k as f32 / (n.max(2) - 1) as f32;
            let d = band * (0.9 + 1.5 * (std::f32::consts::PI * u).sin());
            low[k] = [q[0], q[1] + d];
        }
        s.band(&run[..n], &low[..n], CREST_LIT);
        i = j;
    }
}

/// The foam streaks in each lit shoulder and the whitecap on each crest's peak, in front of the sea.
pub fn caps(s: &mut Sheet, p: &Picture, crests: &[f64], buf: &mut Vec<[f32; 2]>) {
    let v = &p.view;
    let size = p.sea.size as f32;
    let h = |x: f64| p.sea.height(x, p.t);
    for (n, &xc) in crests.iter().enumerate() {
        let id = (xc / 15.0).round() as i64 as u64;
        // streaks of foam lying in the lit water, carried with the wave
        for k in 0..7u64 {
            let u = -2.6 + 5.2 * hash(id * 13 + k) as f64;
            let d = 0.12 + 0.55 * hash(id * 7 + k + 3) as f64;
            let len = 0.35 + 0.5 * hash(id * 5 + k + 1) as f64;
            let a = v.px(xc + u, h(xc + u) - d);
            let b = v.px(xc + u + len, h(xc + u + len) - d);
            s.ink(&[a, b], false, FOAM, &|_| v.ppp * 1.1);
        }
        // the whitecap: up the back of the wave and over, its lip curling forward the way the sea runs
        let tall = 0.34 * size;
        buf.clear();
        for i in 0..=10 {
            let u = -1.5 + 1.85 * i as f64 / 10.0;
            let rise = tall * (i as f32 / 10.0).powf(1.6);
            let q = v.px(xc + u, h(xc + u));
            buf.push([q[0], q[1] - rise * v.s]);
        }
        let lip = |u: f64, up: f32| {
            let q = v.px(xc + u, h(xc + u));
            [q[0], q[1] - up * tall * v.s]
        };
        let wob = 0.08 * (p.drawing as f32 * 1.7 + n as f32).sin();
        buf.push(lip(0.7, 1.02 + wob));
        buf.push(lip(1.05, 0.72));
        buf.push(lip(1.1, 0.38));
        buf.push(lip(0.88, 0.22));
        buf.push(lip(0.95, 0.0));
        for i in 0..=6 {
            let u = 0.7 - 2.2 * i as f64 / 6.0;
            let q = v.px(xc + u, h(xc + u));
            buf.push([q[0], q[1] + 0.06 * v.s]);
        }
        let off = v.off;
        let mut paint = [[0.0f32; 2]; 24];
        for (d, q) in paint.iter_mut().zip(buf.iter()) {
            *d = [q[0] + off[0], q[1] + off[1]];
        }
        s.fill(&paint[..buf.len().min(24)], FOAM, 1.0);
        let top = buf.len() - 7;
        s.ink(&buf[..top], false, INK, &|i| {
            v.ppp * (0.6 + 1.1 * (i as f32 / 14.0).min(1.0))
        });
        // spindrift blown off the lip, downwind
        for k in 0..4 {
            let ph = (p.t as f32 * 1.6 + hash(id + k) * 3.0).fract();
            let q = lip(1.05 + 0.9 * ph as f64, 1.1 + 0.6 * ph - 1.2 * ph * ph);
            let r = v.ppp * (2.2 - 1.4 * ph) + 0.03 * v.s;
            s.disc(q, r, FOAM, 1.0 - ph);
        }
    }
}
