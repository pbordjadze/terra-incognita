//! A guanaco crossing the plain, now and then stopping to crop the flowers: Cristiani's kind of figure,
//! a body cut from card with its neck, head and each leg's two pieces sewn on with thread, every joint
//! turned a little each drawing (guanacos live on the Atacama's coast, Llanos de Challe's herd among the
//! largest in Chile's parks).

use crate::bloom::{self, Desert, Stage, NX, SLOTS};
use crate::cut::Stand;
use crate::cut::{bar, ellipse, Look};
use crate::figures::{knot, INK};
use crate::scene::Layout;
use std::f32::consts::PI;

/// Where it walks (a row of the plain), its height at the shoulder (m).
pub const ROW: f32 = 11.5;
const SHOULDER: f32 = 1.1;

#[derive(Clone, Copy, Debug)]
pub struct Guanaco {
    /// Across the view (0..1, beyond while away), which way it walks, its stride's phase.
    pub u: f32,
    pub dir: f32,
    pub stride: f32,
    /// Seconds left grazing (0 walking), and how low its head is (0 up, 1 down).
    pub graze: f32,
    pub head: f32,
    /// Seconds until it comes again, while away.
    pub away: f32,
    /// Seconds before it will stop again.
    pub rest: f32,
}

impl Default for Guanaco {
    fn default() -> Self {
        Guanaco {
            u: 0.12,
            dir: 1.0,
            stride: 0.0,
            graze: 0.0,
            head: 0.0,
            away: 0.0,
            rest: 2.0,
        }
    }
}

impl Guanaco {
    pub fn step(&mut self, d: &mut Desert, dt: f32) {
        if self.away > 0.0 {
            self.away -= dt;
            if self.away <= 0.0 {
                self.dir = if (d.t * 0.37).fract() < 0.5 {
                    1.0
                } else {
                    -1.0
                };
                self.u = if self.dir > 0.0 { -0.15 } else { 1.15 };
            }
            return;
        }
        let down = if self.graze > 0.0 { 1.0 } else { 0.0 };
        self.head += (down - self.head) * (dt * 3.0).min(1.0);
        if self.graze > 0.0 {
            self.graze -= dt;
            return;
        }
        // a metre a second, as a guanaco walks; across the view at its distance
        let width = bloom::z_of(ROW) * 0.95;
        self.u += self.dir * dt / width;
        self.stride = (self.stride + dt * 1.1).fract();
        self.rest -= dt;
        if self.rest <= 0.0 && self.flowers_at(d) {
            // it crops the heads in reach as it stops, leaving a path of stubs behind it
            self.graze = 2.0;
            self.rest = 2.5;
            d.crop(self.u + self.dir * 0.03, ROW);
        }
        if !(-0.2..=1.2).contains(&self.u) {
            self.away = 14.0;
        }
    }

    fn flowers_at(&self, d: &Desert) -> bool {
        let i = ((self.u * NX as f32) as usize).min(NX - 1);
        let base = bloom::cell(i, ROW as usize) * SLOTS;
        self.u > 0.0
            && self.u < 1.0
            && (base..base + SLOTS).any(|s| d.slots[s].stage == Stage::Open)
    }

    /// The figure, on its row: legs first, then the body, the neck and head.
    pub fn lay(&self, st: &mut Stand, a: &Layout) {
        if self.away > 0.0 {
            return;
        }
        let m = a.px(1.0, ROW);
        let foot = a.ground(self.u, ROW);
        let f = self.dir;
        let body_c = [foot[0], foot[1] - SHOULDER * m * 0.82];
        let tone = 0.3;
        let seed = 77.0;
        // the legs: thigh and shin sewn at the knee, the far pair darker
        let legs = [
            (-0.32, 0.0, 0.22),
            (-0.28, 0.5, 0.3),
            (0.3, 0.5, 0.22),
            (0.34, 0.0, 0.3),
        ];
        for (k, (x, ph, t)) in legs.into_iter().enumerate() {
            let swing =
                ((self.stride + ph) * 2.0 * PI).sin() * if self.graze > 0.0 { 0.0 } else { 0.45 };
            let hip = [body_c[0] + f * x * m, body_c[1] + 0.12 * m];
            let len = 0.42 * m;
            let knee = [hip[0] + f * swing.sin() * len, hip[1] + swing.cos() * len];
            let bend = swing.max(0.0) * 0.8 * if k < 2 { 1.0 } else { -1.0 };
            let hoof = [
                knee[0] + f * (swing - bend).sin() * len,
                knee[1] + (swing - bend).cos() * len,
            ];
            for (p, q) in [(hip, knee), (knee, hoof)] {
                let b = bar(p, q, 0.09 * m);
                st.piece(&b, p, 0.0, Look::plain(t, seed + k as f32));
                let c = [(p[0] + q[0]) * 0.5, (p[1] + q[1]) * 0.5];
                crate::stencil::cut(&mut st.dye, c, &b, [1.0; 3]);
            }
            knot(st, knee, 0.03 * m, seed);
        }
        // the body: one piece, deep in the chest, its rump rounded
        let body = ellipse(body_c, [0.52 * m, 0.27 * m], 16, 0.0);
        st.piece(&body, body_c, 0.0, Look::plain(tone, seed));
        // its stencil left uncut: no dye on it from the flowers behind
        crate::stencil::cut(&mut st.dye, body_c, &body, [1.0; 3]);
        // the neck turns at its base: up while walking, down to the flowers grazing
        let base = [body_c[0] + f * 0.45 * m, body_c[1] - 0.08 * m];
        let (a_up, a_down) = (-PI / 2.0 + 0.25, PI / 2.0 - 0.6);
        let ang = a_up + (a_down - a_up) * self.head;
        let neck_len = 0.62 * m;
        let top = [
            base[0] + f * ang.cos() * neck_len,
            base[1] + ang.sin() * neck_len,
        ];
        st.piece(
            &bar(base, top, 0.14 * m),
            base,
            0.0,
            Look::plain(tone, seed + 5.0),
        );
        knot(st, base, 0.035 * m, seed);
        let head_c = [top[0] + f * 0.1 * m, top[1]];
        let head = ellipse(head_c, [0.17 * m, 0.08 * m], 10, 0.0);
        st.piece(&head, head_c, 0.0, Look::plain(tone + 0.05, seed + 6.0));
        crate::stencil::cut(&mut st.dye, head_c, &head, [1.0; 3]);
        let nb = bar(base, top, 0.14 * m);
        crate::stencil::cut(
            &mut st.dye,
            [(base[0] + top[0]) * 0.5, (base[1] + top[1]) * 0.5],
            &nb,
            [1.0; 3],
        );
        let ear = [
            [top[0] - f * 0.02 * m, top[1] - 0.04 * m],
            [top[0] - f * 0.06 * m, top[1] - 0.17 * m],
            [top[0] + f * 0.03 * m, top[1] - 0.05 * m],
        ];
        st.fan(top, &ear, 0.0, Look::plain(tone, seed + 7.0), 1.0, false);
        let eye = ellipse(
            [head_c[0] + f * 0.04 * m, head_c[1] - 0.02 * m],
            [0.018 * m; 2],
            5,
            0.0,
        );
        st.fan(head_c, &eye, 0.0, Look::plain(INK, seed), 1.0, false);
    }
}
