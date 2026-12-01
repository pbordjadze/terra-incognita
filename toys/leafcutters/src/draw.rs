//! Laying out a frame on the stand: the animator's pass over every piece, layer by layer, each piece
//! with the shadow the lamp throws of it on what lies below. Called only when the camera is due to
//! take a frame (twelve a second); the pieces lie still between.

use crate::colony::{Ant, Colony, Job, CHOP_HZ};
use crate::cut::{disc, Atlas, Rng};
use crate::flies::{Flies, Mode};
use crate::leaf::{Leaves, BITE};
use crate::pattern::{ellipse, Pattern};
use crate::puppet::{Cast, Caste, Papers, Pose};
use crate::scenery::{Layer, Prop};
use crate::world::World;
use crate::xf::{Inst, Piece, Xf};

/// The papers each caste is cut from.
pub const MEDIA: Papers = Papers {
    near: [0.70, 0.31, 0.16, 1.0],
    far: [0.42, 0.17, 0.10, 1.0],
    head: [0.55, 0.20, 0.11, 1.0],
    pin: [0.28, 0.11, 0.06, 1.0],
};
pub const MAJOR: Papers = Papers {
    near: [0.62, 0.26, 0.14, 1.0],
    far: [0.38, 0.15, 0.09, 1.0],
    head: [0.47, 0.15, 0.08, 1.0],
    pin: [0.25, 0.09, 0.05, 1.0],
};
pub const MINIM: Papers = Papers {
    near: [0.80, 0.44, 0.22, 1.0],
    far: [0.52, 0.25, 0.13, 1.0],
    head: [0.68, 0.32, 0.16, 1.0],
    pin: [0.40, 0.18, 0.09, 1.0],
};
/// A minim riding a leaf: the same ant, cut from a paler, brighter paper so the rider shows on the green.
pub const RIDER: Papers = Papers {
    near: [0.96, 0.70, 0.30, 1.0],
    far: [0.70, 0.42, 0.16, 1.0],
    head: [0.90, 0.56, 0.22, 1.0],
    pin: [0.45, 0.22, 0.08, 1.0],
};
const FLY_BODY: [f32; 4] = [0.22, 0.15, 0.10, 1.0];
const FLY_WING: [f32; 4] = [0.90, 0.89, 0.82, 0.9];
/// The garden's fungus slowly greys a fragment (seconds to go from leaf to garden).
const ROT_S: f32 = 40.0;

/// The phorid's pieces: its humped body, its wings in two positions (swapped each frame).
#[derive(Clone, Default)]
pub struct Phorid {
    body: Piece,
    wings: [Piece; 2],
    /// Bits of litter a finger drags onto the trail.
    crumbs: [Piece; 4],
}

impl Phorid {
    pub fn cut(atlas: &mut Atlas, seed: u32) -> Phorid {
        // the phorid's hunched back and small head, legs folded under
        let body = Pattern::new(0.0, 0.0)
            .paper(ellipse([0.0, 0.0], [2.2, 1.9], -0.3, 14))
            .paper(ellipse([2.4, 0.6], [1.0, 0.9], 0.0, 10))
            .paper(ellipse([-2.6, 0.8], [2.0, 1.2], 0.25, 12))
            .paper(crate::pattern::strip([0.0, 1.0], [-1.0, 3.8], 0.4, 0.3))
            .paper(crate::pattern::strip([1.0, 1.0], [1.6, 3.8], 0.4, 0.3));
        let wing = |a: f32| {
            Pattern::new(0.0, 0.0)
                .paper(ellipse([-3.4 * a.cos(), -3.4 * a.sin()], [3.6, 1.3], a, 14))
                .hole(disc([-4.0 * a.cos(), -4.0 * a.sin()], 0.35, 6))
        };
        let mut crumb = |l: f32, k: u32| {
            let pts = crate::cut::smooth(
                &[
                    [0.0, 0.0],
                    [l * 0.5, -l * 0.3],
                    [l, -0.3 * k as f32],
                    [l * 0.45, l * 0.25],
                ],
                3,
            );
            Pattern::new(0.8, 0.12)
                .paper(pts)
                .cut(atlas, 1.0, seed + 10 + k)
        };
        Phorid {
            crumbs: [crumb(9.0, 0), crumb(13.0, 1), crumb(7.0, 2), crumb(11.0, 3)],
            body: body.cut(atlas, 1.0, seed),
            wings: [
                wing(0.9).cut(atlas, 1.0, seed + 1),
                wing(0.25).cut(atlas, 1.0, seed + 2),
            ],
        }
    }
}

/// Everything a frame is laid from.
pub struct Scene<'a> {
    pub world: &'a World,
    pub colony: &'a Colony,
    pub leaves: &'a Leaves,
    pub flies: &'a Flies,
    pub props: &'a [Prop],
    pub casts: &'a [Cast; 3],
    pub phorid: &'a Phorid,
    pub ppp: f32,
    /// The frame's number (for the wings' swap and the hand's small slips).
    pub frame: i64,
    pub t: f32,
}

/// The frame's pieces, layer by layer, reused frame to frame.
#[derive(Default)]
pub struct Bins {
    layers: [Vec<Inst>; 6],
}

impl Bins {
    fn put(&mut self, layer: usize, i: Inst) {
        if let Some(v) = self.layers.get_mut(layer) {
            if v.len() < crate::stage::MAX_INST / 3 {
                v.push(i);
            }
        }
    }

    /// Every layer's shadows then its paper, into `out`.
    fn flatten(&mut self, ppp: f32, out: &mut Vec<Inst>) {
        out.clear();
        const LIFT: [f32; 6] = [0.6, 1.8, 2.4, 2.6, 5.0, 11.0];
        const DARK: [f32; 6] = [0.18, 0.30, 0.32, 0.30, 0.22, 0.30];
        for (k, layer) in self.layers.iter_mut().enumerate() {
            for i in layer.iter() {
                if out.len() < crate::stage::MAX_INST {
                    out.push(i.shadow(LIFT[k], ppp, DARK[k] * i.color[3]));
                }
            }
            for i in layer.drain(..) {
                if out.len() < crate::stage::MAX_INST {
                    out.push(i);
                }
            }
        }
    }
}

const FAR: usize = 0;
const SET: usize = 1;
const ANTS: usize = 2;
const FRONT: usize = 3;
const AIR: usize = 4;
const GLASS: usize = 5;

impl Scene<'_> {
    pub fn lay(&self, bins: &mut Bins, out: &mut Vec<Inst>) {
        let ppp = self.ppp;
        for p in self.props {
            let bin = match p.layer {
                Layer::Far => FAR,
                Layer::Set => SET,
                Layer::Front => FRONT,
                Layer::Glass => GLASS,
            };
            bins.put(bin, Inst::paper(&p.piece, &p.xf(self.world), ppp, p.color));
        }
        self.garden(bins);
        for &(s, off, turn, k) in &self.colony.debris {
            let st = self.world.at(s);
            let up = crate::colony::surface_up(st.t);
            let p = [st.p[0] + up[0] * off, st.p[1] + up[1] * off];
            let (sn, c) = turn.sin_cos();
            let xf = Xf::new(p, [c, sn], [-sn, c]);
            let color = crate::scenery::paper::LITTER[k % 3];
            bins.put(
                FRONT,
                Inst::paper(&self.phorid.crumbs[k % 4], &xf, self.ppp, color),
            );
        }
        self.scent(bins);
        self.leaves_(bins);
        let mut rng = Rng(0x5a1f ^ self.frame as u64);
        // the stream going out lies behind the stream coming home
        for a in self.colony.ants.iter().filter(|a| a.dir > 0.0) {
            self.ant(a, bins, &mut rng);
        }
        for a in self.colony.ants.iter().filter(|a| a.dir <= 0.0) {
            self.ant(a, bins, &mut rng);
        }
        self.flies_(bins);
        bins.flatten(ppp, out);
    }

    fn garden(&self, bins: &mut Bins) {
        for &(f, at, age) in &self.colony.garden {
            let Some(fr) = self.leaves.frags.get(f) else {
                continue;
            };
            let green = crate::leaf::GREENS[fr.from % crate::leaf::GREENS.len()];
            let u = (age / ROT_S).min(1.0);
            let grey = crate::scenery::paper::GARDEN;
            let c = [
                green[0] + (grey[0] - green[0]) * u,
                green[1] + (grey[1] - green[1]) * u,
                green[2] + (grey[2] - green[2]) * u,
                1.0,
            ];
            let turn = (f as f32 * 2.399).sin() * 3.0;
            let (s, co) = turn.sin_cos();
            bins.put(
                SET,
                Inst::paper(
                    &fr.piece,
                    &Xf::new(at, [co, s], [-s, co]).scaled(0.8),
                    self.ppp,
                    c,
                ),
            );
        }
    }

    fn leaves_(&self, bins: &mut Bins) {
        for l in &self.leaves.leaves {
            if l.gone.is_some() {
                continue;
            }
            let mut xf = l.xf;
            let bin = if l.on_trail.is_some() { ANTS } else { SET };
            if let Some((h, ph)) = l.fall {
                // a falling leaf rocks side to side as paper does, swinging out and back
                let sway = ph.sin();
                let turn = sway * 0.45;
                xf = xf.pin([0.0, 0.0], turn);
                xf.o = [xf.o[0] + sway * 16.0, xf.o[1] - h];
            }
            let mut green = l.green;
            if l.grow < 1.0 {
                // unfolding from the bud: small and a paler, yellower green
                let g = l.grow * l.grow * (3.0 - 2.0 * l.grow);
                xf = xf.scaled(0.2 + 0.8 * g);
                for (c, young) in green.iter_mut().zip([0.62, 0.78, 0.36]) {
                    *c += (young - *c) * (1.0 - g) * 0.7;
                }
            }
            bins.put(bin, Inst::paper(&l.piece, &xf, self.ppp, green));
        }
    }

    fn pose(&self, a: &Ant, rng: &mut Rng) -> Pose {
        let wig = (self.t * 3.1 + a.id as f32).sin();
        let mut pose = Pose {
            gait: a.gait,
            stride: if a.v.abs() > 2.0 { 5.2 } else { 0.0 },
            pitch: 0.0,
            head: 0.05,
            jaw: 0.1,
            scape: 0.55 + 0.18 * wig,
            funic: 0.75 + 0.1 * (self.t * 4.3 + a.id as f32).cos(),
            tuck: 0.0,
            kick: 0.0,
        };
        if a.load.is_some() {
            pose.head = -0.3;
            pose.jaw = 0.0;
        }
        match a.job {
            Job::Cut { t, .. } => {
                // pivoting at the edge, head down, mandibles working
                let chop = (a.chop * std::f32::consts::TAU).sin();
                pose.head = 0.45 + 0.08 * chop;
                pose.jaw = 0.5 + 0.5 * chop;
                pose.pitch = 0.12 + 0.05 * (t * CHOP_HZ * 0.5).sin();
                pose.tuck = 0.25 * (t * 1.3).sin().max(0.0);
            }
            Job::Mill { .. } => {
                // casting about, the antennae sweeping wide
                pose.scape = 0.2 + 0.7 * (self.t * 9.0 + a.id as f32).sin().abs();
                pose.head = 0.2;
            }
            _ => {}
        }
        if a.flail > 0.0 {
            pose.kick = 1.0;
            pose.jaw = 1.0;
            pose.pitch = -0.25;
            pose.gait = a.gait + rng.f() * 0.3;
        }
        if a.pause > 0.0 {
            pose.scape = 1.0 + 0.3 * (self.t * 14.0).sin();
        }
        pose
    }

    fn ant(&self, a: &Ant, bins: &mut Bins, rng: &mut Rng) {
        let (p, way, up) = self.colony.place(a, self.world);
        let at = Xf::new(p, way, [-up[0], -up[1]]);
        let pose = self.pose(a, rng);
        let (cast, papers) = match a.caste {
            Caste::Minim => (&self.casts[0], &MINIM),
            Caste::Media => (&self.casts[1], &MEDIA),
            Caste::Major => (&self.casts[2], &MAJOR),
        };
        let mut v = std::mem::take(&mut bins.layers[ANTS]);
        cast.draw(&at, &pose, papers, self.ppp, &mut v);
        bins.layers[ANTS] = v;
        let Some(f) = a.load else { return };
        let Some(fr) = self.leaves.frags.get(f) else {
            return;
        };
        let grip = cast.grip(&at, &pose);
        // the fragment stands up over the ant, leaning back a little
        let want = (-1.0f32).atan2(-0.32);
        let xf = grip
            .pin([0.0, 0.0], want - fr.lean)
            .scaled(1.0 / cast.scale.max(0.1));
        let green = crate::leaf::GREENS[fr.from % crate::leaf::GREENS.len()];
        bins.put(ANTS, Inst::paper(&fr.piece, &xf, self.ppp, green));
        if let Some(r) = a.rider {
            let top = xf.at([fr.lean.cos() * BITE * 1.25, fr.lean.sin() * BITE * 1.25]);
            let rise = xf.dir([fr.lean.cos(), fr.lean.sin()]);
            let rl = rise[0].hypot(rise[1]).max(1e-4);
            let rise = [rise[0] / rl, rise[1] / rl];
            let mut way = [-rise[1], rise[0]];
            if way[0] * at.x[0] + way[1] * at.x[1] < 0.0 {
                way = [-way[0], -way[1]];
            }
            let rat = Xf::new(top, way, [-rise[0], -rise[1]]);
            let pose = Pose {
                gait: 0.0,
                stride: 0.0,
                pitch: -0.55 * r.up + 0.3 * (1.0 - r.up),
                head: if r.up > 0.5 { -0.2 } else { 0.4 },
                jaw: if r.snap > 0.0 { 1.0 } else { 0.3 * r.up },
                scape: 0.4 + 0.5 * r.up + 0.3 * r.snap,
                funic: 0.6,
                tuck: 0.0,
                kick: r.snap,
            };
            let mut v = std::mem::take(&mut bins.layers[ANTS]);
            self.casts[0].draw(&rat, &pose, &RIDER, self.ppp, &mut v);
            bins.layers[ANTS] = v;
        }
    }

    /// The scent as a dotted thread of pale paper along the trail, each dot as strong as the scent there:
    /// where a finger wiped it, a gap.
    fn scent(&self, bins: &mut Bins) {
        let every = 4;
        for (i, &sc) in self.colony.scent.iter().enumerate().step_by(every) {
            let a = ((sc - 0.15) / 0.6).clamp(0.0, 1.0);
            if a <= 0.02 || !self.colony.on[crate::colony::SCENT] {
                continue;
            }
            let st = self.world.at(i as f32 * crate::world::STEP);
            let up = crate::colony::surface_up(st.t);
            let p = [st.p[0] + up[0] * 0.6, st.p[1] + up[1] * 0.6];
            let k = 0.46;
            let xf = Xf::new(p, [st.t[0] * k, st.t[1] * k], [-st.t[1] * k, st.t[0] * k]);
            let color = [0.97, 0.93, 0.78, 0.85 * a];
            bins.put(
                SET,
                Inst::paper(&self.phorid.crumbs[i / every % 4], &xf, self.ppp, color),
            );
        }
    }

    fn flies_(&self, bins: &mut Bins) {
        for f in &self.flies.flies {
            if matches!(f.mode, Mode::Away { .. }) {
                continue;
            }
            let face = if f.v[0] < 0.0 { -1.0 } else { 1.0 };
            let tilt = (f.v[1] / 200.0).clamp(-0.6, 0.6) * face;
            let (s, c) = tilt.sin_cos();
            let xf = Xf::new(f.p, [c * face, s * face], [-s, c]);
            let landed = matches!(f.mode, Mode::Strike { .. });
            // stop-motion wings: one position this frame, the other the next
            let w = if landed { 1 } else { (self.frame & 1) as usize };
            bins.put(
                AIR,
                Inst::paper(&self.phorid.wings[w], &xf, self.ppp, FLY_WING),
            );
            bins.put(AIR, Inst::paper(&self.phorid.body, &xf, self.ppp, FLY_BODY));
        }
    }
}
