//! The people, as a wet plate took them: men in light shirts (blue and lavender take bright on collodion),
//! dark trousers, suspenders and broad hats, mostly seen from behind at the work; women in dark dresses and
//! white caps at the tables. Each is a posed figure: a body of a few joints (`Body`) put in one of a handful
//! of poses (standing, pushing on a pike, lifting overhead, swinging a mallet, walking, calling), the way the
//! Phasmatrope's dancers were photographed in a few held positions. Faces are never drawn: brims, backs
//! and distance.

use crate::sheet::{Dye, Ink, Sheet, NO_DYE};

pub type P2 = [f32; 2];

fn at(o: P2, s: f32, x: f32, y: f32) -> P2 {
    [o[0] + x * s, o[1] - y * s]
}

fn mix(a: P2, b: P2, t: f32) -> P2 {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
}

fn len(a: P2, b: P2) -> f32 {
    ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2)).sqrt()
}

/// A body's joints in the picture (pixels).
#[derive(Clone, Copy, Debug)]
pub struct Body {
    pub s: f32,
    pub feet: [P2; 2],
    pub knees: [P2; 2],
    pub hip: P2,
    pub neck: P2,
    pub hands: [P2; 2],
    pub head: P2,
}

/// How a person is dressed (exposures) and dyed.
#[derive(Clone, Copy, Debug)]
pub struct Dress {
    pub shirt: f32,
    pub dye: Dye,
    pub wash: f32,
    /// the hat's exposure: black felt dark, straw a mid grey
    pub hat: f32,
    pub woman: bool,
    /// a ghost's cover (something that moved while the plate was open)
    pub a: f32,
}

impl Dress {
    pub fn man(k: u32) -> Dress {
        // shirts the plate took bright (blues, lavenders, greens are dark: a few)
        let shirts = [0.82, 0.74, 0.88, 0.62, 0.78, 0.5, 0.85];
        Dress {
            shirt: shirts[(k as usize) % shirts.len()],
            dye: NO_DYE,
            wash: 0.0,
            hat: if k.is_multiple_of(3) { 0.12 } else { 0.4 },
            woman: false,
            a: 1.0,
        }
    }
    pub fn woman(k: u32) -> Dress {
        Dress {
            shirt: [0.62, 0.48, 0.7, 0.3][(k as usize) % 4],
            dye: NO_DYE,
            wash: 0.0,
            hat: 0.96,
            woman: true,
            a: 1.0,
        }
    }
    pub fn dyed(self, d: Dye) -> Dress {
        Dress {
            dye: d,
            wash: 0.85,
            shirt: self.shirt.max(0.72),
            ..self
        }
    }
    pub fn ghost(self, a: f32) -> Dress {
        Dress {
            a: self.a * a,
            ..self
        }
    }
}

/// Two-bone reach: the elbow-less arm's hand toward `want`, no farther than `reach`.
fn reach(from: P2, want: P2, reach: f32) -> P2 {
    let d = len(from, want);
    if d <= reach || d < 1e-3 {
        want
    } else {
        mix(from, want, reach / d)
    }
}

impl Body {
    /// Standing at rest, hands down; `sway` a little lean.
    pub fn stand(f: P2, s: f32, sway: f32) -> Body {
        Body {
            s,
            feet: [at(f, s, -0.12, 0.0), at(f, s, 0.12, 0.0)],
            knees: [at(f, s, -0.1, 0.5), at(f, s, 0.11, 0.5)],
            hip: at(f, s, 0.0, 0.93),
            neck: at(f, s, sway * 0.05, 1.47),
            hands: [at(f, s, -0.24, 0.85), at(f, s, 0.25, 0.86)],
            head: at(f, s, sway * 0.06, 1.62),
        }
    }

    /// Leaning into a pike held at these two places (pixels).
    pub fn push(f: P2, s: f32, grips: [P2; 2], effort: f32) -> Body {
        let lean = ((grips[0][0] - f[0]) / s).clamp(-0.5, 0.5) * 0.5;
        let dip = 0.06 * effort;
        let hip = at(f, s, lean * 0.3, 0.9 - dip);
        let neck = at(f, s, lean, 1.42 - dip * 1.5);
        let arm = 0.62 * s;
        let sh = [at(neck, s, -0.16, -0.05), at(neck, s, 0.16, -0.05)];
        Body {
            s,
            feet: [at(f, s, -0.16, 0.0), at(f, s, 0.2, -0.04)],
            knees: [
                at(f, s, -0.12, 0.48),
                at(f, s, 0.16 + lean * 0.1, 0.46 - dip),
            ],
            hip,
            neck,
            hands: [reach(sh[0], grips[0], arm), reach(sh[1], grips[1], arm)],
            head: at(neck, s, lean * 0.12, 0.14),
        }
    }

    /// Lifting with both hands over the head, to these places.
    pub fn lift(f: P2, s: f32, hands: [P2; 2]) -> Body {
        let mut b = Body::stand(f, s, 0.0);
        let sh = [at(b.neck, s, -0.17, -0.04), at(b.neck, s, 0.17, -0.04)];
        b.hands = [
            reach(sh[0], hands[0], 0.66 * s),
            reach(sh[1], hands[1], 0.66 * s),
        ];
        b.knees = [at(f, s, -0.14, 0.47), at(f, s, 0.14, 0.47)];
        b
    }

    /// Walking, at a step's phase (0..1), toward the picture's left (-1) or right (1).
    pub fn walk(f: P2, s: f32, phase: f32, dir: f32) -> Body {
        let st = (phase * std::f32::consts::TAU).sin();
        let mut b = Body::stand(f, s, dir * 0.4);
        b.feet = [at(f, s, -0.2 * st, 0.0), at(f, s, 0.2 * st, 0.0)];
        b.knees = [
            at(f, s, -0.12 * st + 0.04 * dir, 0.5),
            at(f, s, 0.12 * st + 0.04 * dir, 0.5),
        ];
        b.hands = [
            at(f, s, -0.2 + 0.12 * st, 0.86),
            at(f, s, 0.22 - 0.12 * st, 0.86),
        ];
        b
    }

    /// Swinging a mallet: up, or down on the peg at `peg` (pixels).
    pub fn mallet(f: P2, s: f32, up: bool, peg: P2) -> Body {
        let mut b = Body::stand(f, s, 0.0);
        b.knees = [at(f, s, -0.16, 0.42), at(f, s, 0.16, 0.42)];
        b.hip = at(f, s, 0.0, 0.8);
        b.neck = at(f, s, 0.06, 1.3);
        b.head = at(b.neck, s, 0.05, 0.14);
        let h = if up {
            at(b.neck, s, 0.1, 0.42)
        } else {
            mix(at(b.neck, s, 0.0, -0.3), peg, 0.6)
        };
        b.hands = [h, at(h, s, -0.05, -0.12)];
        b
    }

    /// Calling the lift: one arm up when `up`, else at his side.
    pub fn call(f: P2, s: f32, up: f32) -> Body {
        let mut b = Body::stand(f, s, 0.0);
        let k = up.clamp(0.0, 1.0);
        b.hands[1] = mix(at(f, s, 0.25, 0.86), at(f, s, 0.32, 2.02), k);
        b
    }

    /// Holding a plumb line out at arm's length.
    pub fn plumb(f: P2, s: f32) -> Body {
        let mut b = Body::stand(f, s, 0.0);
        b.hands[1] = at(f, s, 0.55, 1.42);
        b
    }

    /// Hands at a rope held low, leaning back.
    pub fn haul(f: P2, s: f32, rope: P2) -> Body {
        let mut b = Body::stand(f, s, -0.6);
        b.hip = at(f, s, -0.06, 0.88);
        b.neck = at(f, s, -0.16, 1.4);
        b.head = at(b.neck, s, -0.04, 0.15);
        let sh = at(b.neck, s, 0.0, -0.06);
        b.hands = [
            reach(sh, rope, 0.6 * s),
            reach(at(sh, s, 0.05, 0.0), rope, 0.55 * s),
        ];
        b
    }

    /// The point a hand is at, for a tool held there.
    pub fn hand(&self, i: usize) -> P2 {
        self.hands[i.min(1)]
    }

    /// Draws the figure: `away` seen from behind (no face), else toward the camera (a face too small and
    /// shaded by the brim to have features).
    pub fn draw(&self, sh: &mut Sheet, d: &Dress, away: bool) {
        let s = self.s;
        let ink = |tone: f32| Ink::tone(tone).ghost(d.a);
        let shirt = Ink::dyed(d.shirt, d.dye, d.wash).ghost(d.a);
        let dark = ink(if d.woman { d.shirt } else { 0.09 });
        let skin = ink(0.36);
        let shoulders = [
            [self.neck[0] - 0.19 * s, self.neck[1] + 0.03 * s],
            [self.neck[0] + 0.19 * s, self.neck[1] + 0.03 * s],
        ];
        if d.woman {
            self.draw_woman(sh, d, away);
            return;
        }
        // legs (trousers), shoes
        for k in 0..2 {
            sh.seg(self.hip, self.knees[k], 0.15 * s, 0.13 * s, dark);
            sh.seg(self.knees[k], self.feet[k], 0.13 * s, 0.11 * s, dark);
            sh.oval(
                [self.feet[k][0], self.feet[k][1] - 0.02 * s],
                0.08 * s,
                0.035 * s,
                ink(0.05),
            );
        }
        // the shirt's body and its sleeves, the suspenders over it
        let waist = [
            [self.hip[0] - 0.15 * s, self.hip[1]],
            [self.hip[0] + 0.15 * s, self.hip[1]],
        ];
        sh.poly(&[shoulders[0], shoulders[1], waist[1], waist[0]], shirt);
        sh.oval(
            [self.hip[0], self.hip[1] - 0.02 * s],
            0.155 * s,
            0.05 * s,
            dark,
        );
        for k in 0..2 {
            let el = mix(shoulders[k], self.hands[k], 0.5);
            sh.seg(shoulders[k], el, 0.1 * s, 0.085 * s, shirt);
            sh.seg(el, self.hands[k], 0.085 * s, 0.07 * s, shirt);
            sh.oval(self.hands[k], 0.045 * s, 0.045 * s, skin);
        }
        let susp = 0.025 * s;
        if away {
            let mid = mix(self.neck, self.hip, 0.45);
            sh.seg(shoulders[0], mid, susp, susp, dark);
            sh.seg(shoulders[1], mid, susp, susp, dark);
            sh.seg(mid, waist[0], susp, susp, dark);
            sh.seg(mid, waist[1], susp, susp, dark);
        } else {
            sh.seg(shoulders[0], waist[0], susp, susp, dark);
            sh.seg(shoulders[1], waist[1], susp, susp, dark);
        }
        self.draw_head(sh, d, away);
    }

    /// A woman: the cape dress (blue or plum, bright on the plate), the black apron, the white prayer cap.
    fn draw_woman(&self, sh: &mut Sheet, d: &Dress, away: bool) {
        let s = self.s;
        let ink = |tone: f32| Ink::tone(tone).ghost(d.a);
        let skin = ink(0.36);
        // the cape dress (blue or plum, bright on the plate), the black apron, the white prayer cap
        let dress = Ink::tone(d.shirt).ghost(d.a);
        let waist = [mix(self.neck, self.hip, 0.75), self.hip];
        let w0 = [waist[0][0] - 0.14 * s, waist[0][1]];
        let w1 = [waist[0][0] + 0.14 * s, waist[0][1]];
        let hem0 = [self.feet[0][0] - 0.2 * s, self.feet[0][1] - 0.08 * s];
        let hem1 = [self.feet[1][0] + 0.2 * s, self.feet[1][1] - 0.08 * s];
        let sh0 = [self.neck[0] - 0.16 * s, self.neck[1] + 0.04 * s];
        let sh1 = [self.neck[0] + 0.16 * s, self.neck[1] + 0.04 * s];
        sh.poly(&[sh0, sh1, w1, w0], dress);
        sh.poly(&[w0, w1, hem1, hem0], dress.shade(0.9));
        for k in 0..2 {
            sh.oval(
                [self.feet[k][0], self.feet[k][1] - 0.02 * s],
                0.06 * s,
                0.03 * s,
                ink(0.05),
            );
        }
        if !away {
            let a0 = [w0[0] + 0.06 * s, w0[1] - 0.02 * s];
            let a1 = [w1[0] - 0.06 * s, w1[1] - 0.02 * s];
            let b0 = mix(a0, [hem0[0] + 0.12 * s, hem0[1]], 0.75);
            let b1 = mix(a1, [hem1[0] - 0.12 * s, hem1[1]], 0.75);
            sh.poly(&[a0, a1, b1, b0], ink(0.1));
        }
        for k in 0..2 {
            let shk = if k == 0 { sh0 } else { sh1 };
            let el = mix(shk, self.hands[k], 0.5);
            sh.seg(shk, el, 0.08 * s, 0.07 * s, dress);
            sh.seg(el, self.hands[k], 0.07 * s, 0.06 * s, dress);
            sh.oval(self.hands[k], 0.04 * s, 0.04 * s, skin);
        }
        sh.seg(
            self.neck,
            [self.head[0], self.head[1] + 0.05 * s],
            0.07 * s,
            0.07 * s,
            skin,
        );
        sh.oval(
            self.head,
            0.1 * s,
            0.115 * s,
            if away { ink(0.25) } else { skin },
        );
        sh.oval(
            [self.head[0], self.head[1] - 0.04 * s],
            0.11 * s,
            0.085 * s,
            ink(d.hat),
        );
        sh.oval(
            [self.head[0], self.head[1] - 0.06 * s],
            0.09 * s,
            0.06 * s,
            ink(d.hat * 0.92),
        );
    }

    /// A man's head (the back of it, or a face in the brim's shade, with the beard under) and his hat.
    fn draw_head(&self, sh: &mut Sheet, d: &Dress, away: bool) {
        let s = self.s;
        let ink = |tone: f32| Ink::tone(tone).ghost(d.a);
        let skin = ink(0.36);
        // the head (the back of it, or a face in the brim's shade, with the beard under), the hat
        sh.seg(
            self.neck,
            [self.head[0], self.head[1] + 0.05 * s],
            0.08 * s,
            0.08 * s,
            skin,
        );
        if away {
            sh.oval(self.head, 0.095 * s, 0.105 * s, ink(0.2));
        } else {
            sh.oval(self.head, 0.09 * s, 0.105 * s, skin);
            sh.oval(
                [self.head[0], self.head[1] + 0.07 * s],
                0.075 * s,
                0.07 * s,
                ink(0.14),
            );
        }
        let top = [self.head[0], self.head[1] - 0.08 * s];
        sh.oval(top, 0.21 * s, 0.045 * s, ink(d.hat));
        sh.quad(
            [top[0] - 0.1 * s, top[1]],
            [top[0] + 0.1 * s, top[1]],
            [top[0] + 0.09 * s, top[1] - 0.11 * s],
            [top[0] - 0.09 * s, top[1] - 0.11 * s],
            ink(d.hat * 0.85),
        );
        sh.seg(
            [top[0] - 0.1 * s, top[1] - 0.02 * s],
            [top[0] + 0.1 * s, top[1] - 0.02 * s],
            0.025 * s,
            0.025 * s,
            ink(0.05),
        );
    }
}
