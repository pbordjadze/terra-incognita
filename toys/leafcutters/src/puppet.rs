//! The ant as a jointed paper puppet, in profile as a shadow-puppet figure is: gaster, waist, the
//! spined mesosoma, the head with its occipital spine and a punched eye, a toothed mandible, an elbowed
//! antenna, and six two-piece legs (the far three cut from darker paper, behind the body). Each piece
//! is pinned to the next where an ant has a joint (the Shanghai cutters hinged theirs with a granule of
//! medical tape between two sheets), and the animator moved the pieces about those pins between frames.
//!
//! Three castes are cut, at their own sizes: minims (the hitchhikers, the smallest workers), the
//! medium foragers who cut and carry, and the big-headed soldiers walking the trail. All sizes in
//! points, the figure facing +x with its feet on the surface at `y = feet`.

use crate::cut::{crescent, disc, smooth, Atlas};
use crate::pattern::{ellipse, strip, Pattern};
use crate::xf::{Inst, Piece, Xf};

/// The castes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Caste {
    Minim = 0,
    Media = 1,
    Major = 2,
}

impl Caste {
    /// The scale a caste is cut at (the puppet's points are a media's at 1).
    pub fn scale(self) -> f32 {
        match self {
            Caste::Minim => 0.5,
            Caste::Media => 0.95,
            Caste::Major => 1.15,
        }
    }
}

/// Where the legs meet the mesosoma, and their femur and tibia lengths (media size): front, mid, hind.
const HIPS: [[f32; 2]; 3] = [[5.2, 1.9], [2.0, 2.3], [-1.0, 2.0]];
const FEMUR: [f32; 3] = [6.6, 7.0, 8.4];
const TIBIA: [f32; 3] = [6.4, 7.2, 9.0];
/// Where each foot rests ahead (+) of its hip.
const REACH: [f32; 3] = [4.6, 0.6, -4.4];
/// The body's height over the surface.
pub const FEET: f32 = 7.4;

/// Where the pieces join (on the parent, media size).
const NECK: [f32; 2] = [8.6, -1.6];
const TAIL: [f32; 2] = [-3.2, -0.2];
const WAIST_TO_GASTER: [f32; 2] = [-5.6, -0.4];
const JAW: [f32; 2] = [6.3, 1.4];
const SCAPE: [f32; 2] = [4.2, -3.0];
const ELBOW: f32 = 6.4;

/// One caste's pieces.
#[derive(Clone, Default)]
pub struct Cast {
    pub scale: f32,
    pub head_k: f32,
    gaster: Piece,
    waist: Piece,
    meso: Piece,
    head: Piece,
    jaw: Piece,
    scape: Piece,
    funic: Piece,
    femur: [Piece; 3],
    tibia: [Piece; 3],
    pin: Piece,
}

/// The papers: near side, far side, the head's darker sheet, the pins.
#[derive(Clone, Copy)]
pub struct Papers {
    pub near: [f32; 4],
    pub far: [f32; 4],
    pub head: [f32; 4],
    pub pin: [f32; 4],
}

/// How the figure stands this frame (the animator's choices).
#[derive(Clone, Copy, Debug, Default)]
pub struct Pose {
    /// The walk's phase (cycles).
    pub gait: f32,
    /// Stride, points (0: standing).
    pub stride: f32,
    /// The body's pitch (radians, + nose down) and the head's on it.
    pub pitch: f32,
    pub head: f32,
    /// The mandible open (radians).
    pub jaw: f32,
    /// The antenna's scape and funiculus angles (radians from straight up-forward).
    pub scape: f32,
    pub funic: f32,
    /// The gaster's tuck (radians).
    pub tuck: f32,
    /// Legs kicking (flailing at a fly), 0..1.
    pub kick: f32,
}

impl Cast {
    /// Cuts a caste's pieces.
    pub fn cut(atlas: &mut Atlas, caste: Caste, seed: u32) -> Cast {
        let scale = caste.scale();
        let head_k = if caste == Caste::Major { 1.15 } else { 1.0 };
        let s = seed.wrapping_mul(31).wrapping_add(caste as u32 * 1009);
        let mut g = |p: &Pattern, k: f32, n: u32| p.cut(atlas, k, s.wrapping_add(n));
        let gaster = g(&gaster(), scale, 1);
        let waist = g(&waist(), scale, 2);
        let meso = g(&mesosoma(), scale, 3);
        let head = g(&head(head_k), scale, 4);
        let jaw = g(&mandible(head_k), scale, 5);
        let scape = g(
            &Pattern::new(0.0, 0.0).paper(strip([0.0, 0.0], [0.0, -ELBOW], 0.9, 0.75)),
            scale,
            6,
        );
        let funic = g(&funiculus(), scale, 7);
        let mut femur = [Piece::default(); 3];
        let mut tibia = [Piece::default(); 3];
        for i in 0..3 {
            femur[i] = g(
                &Pattern::new(0.0, 0.0).paper(strip([0.0, 0.0], [FEMUR[i], 0.0], 1.9, 1.3)),
                scale,
                10 + i as u32,
            );
            tibia[i] = g(&tibia_pattern(TIBIA[i]), scale, 20 + i as u32);
        }
        let pin = g(
            &Pattern::new(0.0, 0.0).paper(disc([0.0, 0.0], 0.55, 10)),
            scale.max(0.8),
            30,
        );
        Cast {
            scale,
            head_k,
            gaster,
            waist,
            meso,
            head,
            jaw,
            scape,
            funic,
            femur,
            tibia,
            pin,
        }
    }

    /// The mandible's tip in the figure's frame (points), for what it holds, given the pose.
    pub fn grip(&self, at: &Xf, pose: &Pose) -> Xf {
        let body = self.body(at, pose);
        let head = body.pin(NECK, pose.head);
        let jaw = head.pin(scaled(JAW, self.head_k), pose.jaw * 0.3);
        jaw.pin([3.6 * self.head_k, 0.6], 0.0)
    }

    /// The body's frame: `at` is the point on the surface under the hips, x the way the figure faces.
    fn body(&self, at: &Xf, pose: &Pose) -> Xf {
        let s = at.scaled(self.scale);
        s.pin([0.0, -FEET], pose.pitch)
    }

    /// Lays the figure's pieces (back to front) as instances.
    pub fn draw(&self, at: &Xf, pose: &Pose, papers: &Papers, ppp: f32, out: &mut Vec<Inst>) {
        let body = self.body(at, pose);
        // the far legs, half a cycle on, darker, a little behind
        let far = body.pin([0.7, -0.5], 0.0);
        for i in 0..3 {
            self.leg(&far, pose, i, 0.5, papers.far, ppp, out);
        }
        let gaster_at = body
            .pin(TAIL, -0.1 + pose.tuck * 0.4)
            .pin(WAIST_TO_GASTER, -0.15 + pose.tuck);
        let waist_at = body.pin(TAIL, -0.1 + pose.tuck * 0.4);
        out.push(Inst::paper(&self.gaster, &gaster_at, ppp, papers.near));
        out.push(Inst::paper(&self.waist, &waist_at, ppp, papers.near));
        // the antenna behind the head
        let head_at = body.pin(NECK, pose.head);
        let scape_at = head_at.pin(scaled(SCAPE, self.head_k), pose.scape);
        let funic_at = scape_at.pin([0.0, -ELBOW], pose.funic);
        out.push(Inst::paper(&self.scape, &scape_at, ppp, papers.head));
        out.push(Inst::paper(&self.funic, &funic_at, ppp, papers.head));
        out.push(Inst::paper(&self.meso, &body, ppp, papers.near));
        let jaw_at = head_at.pin(scaled(JAW, self.head_k), pose.jaw * 0.3);
        out.push(Inst::paper(&self.jaw, &jaw_at, ppp, papers.head));
        out.push(Inst::paper(&self.head, &head_at, ppp, papers.head));
        for i in 0..3 {
            self.leg(&body, pose, i, 0.0, papers.near, ppp, out);
        }
        // the pins at the waist and neck, where the hinges show
        out.push(Inst::paper(
            &self.pin,
            &body.pin(TAIL, 0.0),
            ppp,
            papers.pin,
        ));
        out.push(Inst::paper(
            &self.pin,
            &body.pin(NECK, 0.0),
            ppp,
            papers.pin,
        ));
    }

    /// One leg: its femur from the hip, its tibia from the knee, the foot set on the surface.
    #[allow(clippy::too_many_arguments)] // a leg needs its frame, pose, index, phase, paper, scale and sink
    fn leg(
        &self,
        body: &Xf,
        pose: &Pose,
        i: usize,
        phase: f32,
        color: [f32; 4],
        ppp: f32,
        out: &mut Vec<Inst>,
    ) {
        let hip = HIPS[i];
        // a tripod: front and hind with each other, the middle against them
        let ph = pose.gait + phase + if i == 1 { 0.5 } else { 0.0 };
        let u = ph.rem_euclid(1.0);
        let (dx, lift) = if u < 0.5 {
            (pose.stride * (0.5 - u * 2.0) * 0.5, 0.0)
        } else {
            let v = (u - 0.5) * 2.0;
            (
                pose.stride * (v - 0.5) * 0.5,
                (v * std::f32::consts::PI).sin() * pose.stride.min(4.0) * 0.45,
            )
        };
        let kick = pose.kick * ((pose.gait * 6.0 + i as f32 * 1.7).sin() * 3.0);
        // the foot's target on the surface, then in the body's (pitched) frame
        let v = [REACH[i] + hip[0] + dx, FEET - lift - kick.abs()];
        let (s, c) = (-pose.pitch).sin_cos();
        let foot = [v[0] * c - v[1] * s, v[0] * s + v[1] * c];
        let (a1, a2) = knee(hip, foot, FEMUR[i], TIBIA[i]);
        let femur_at = body.pin(hip, a1);
        let tibia_at = femur_at.pin([FEMUR[i], 0.0], a2 - a1);
        out.push(Inst::paper(&self.femur[i], &femur_at, ppp, color));
        out.push(Inst::paper(&self.tibia[i], &tibia_at, ppp, color));
    }
}

fn scaled(p: [f32; 2], k: f32) -> [f32; 2] {
    [p[0] * k, p[1] * k]
}

/// A two-piece leg reaching from `hip` to `foot`: the femur's and the tibia's angles (the knee above).
fn knee(hip: [f32; 2], foot: [f32; 2], l1: f32, l2: f32) -> (f32, f32) {
    let d = [foot[0] - hip[0], foot[1] - hip[1]];
    let dist = d[0].hypot(d[1]).clamp(0.5, l1 + l2 - 0.05);
    let base = d[1].atan2(d[0]);
    let cos_a = ((l1 * l1 + dist * dist - l2 * l2) / (2.0 * l1 * dist)).clamp(-1.0, 1.0);
    // the knee bends up, away from the surface: on the side toward -y
    let toward_front = d[0] >= 0.0;
    let bend = if toward_front {
        -cos_a.acos()
    } else {
        cos_a.acos()
    };
    let a1 = base + bend;
    let k = [hip[0] + l1 * a1.cos(), hip[1] + l1 * a1.sin()];
    let a2 = (foot[1] - k[1]).atan2(foot[0] - k[0]);
    (a1, a2)
}

fn gaster() -> Pattern {
    // a small oval gaster, blunt behind; a little crescent cut in it
    let pts = vec![
        [0.0, -1.2],
        [-2.6, -3.6],
        [-6.0, -4.2],
        [-9.0, -2.8],
        [-10.0, -0.2],
        [-8.8, 2.4],
        [-5.6, 3.6],
        [-2.4, 2.8],
        [0.0, 1.0],
    ];
    Pattern::new(0.9, 0.06)
        .paper(smooth(&pts, 4))
        .moon(crescent([-5.6, -0.4], 1.5, 0.9, -2.4))
}

fn waist() -> Pattern {
    let mut p = Pattern::new(0.6, 0.04)
        .paper(strip([0.4, -0.4], [-6.2, -0.2], 1.3, 1.3))
        .paper(ellipse([-1.6, -1.6], [1.5, 1.9], 0.0, 12))
        .paper(ellipse([-4.4, -1.0], [1.6, 1.8], 0.0, 12));
    p.snip = 0.6;
    p
}

fn mesosoma() -> Pattern {
    // the profile of the alitrunk with its three pairs of spines (pronotal, mesonotal, propodeal)
    let pts = vec![
        [-3.6, 1.6],
        [-3.8, -1.4],
        [-2.6, -3.0],
        [-3.6, -6.4],
        [-1.2, -3.8],
        [1.6, -4.6],
        [1.8, -8.0],
        [3.4, -4.8],
        [6.0, -4.6],
        [8.0, -7.6],
        [8.4, -4.0],
        [9.4, -1.8],
        [8.8, 1.4],
        [5.0, 2.8],
        [0.0, 2.8],
    ];
    Pattern::new(0.8, 0.05)
        .paper(pts)
        .hole(ellipse([3.6, -0.6], [1.9, 0.9], -0.2, 10))
}

fn head(k: f32) -> Pattern {
    // heart-shaped in profile: the occipital lobe and its spine behind, the clypeus in front
    let pts: Vec<[f32; 2]> = [
        [0.0, -1.0],
        [0.6, -5.6],
        [-0.6, -9.0],
        [2.6, -7.6],
        [5.6, -8.0],
        [8.4, -5.8],
        [9.2, -2.4],
        [8.0, 1.4],
        [4.8, 3.4],
        [1.4, 2.6],
    ]
    .iter()
    .map(|&p| scaled(p, k))
    .collect();
    Pattern::new(0.9, 0.06).paper(smooth(&pts, 3)).hole(disc(
        scaled([6.4, -3.0], k),
        0.8 * k.sqrt(),
        12,
    ))
}

fn mandible(k: f32) -> Pattern {
    // a toothed blade: teeth along its inner edge, cut as a sawtooth
    let mut pts = vec![[0.0, -1.2], [2.8, -0.8], [4.4, 0.2], [4.0, 1.0]];
    for i in 0..5 {
        let x = 3.2 - i as f32 * 0.7;
        pts.push([x, 1.2 + if i % 2 == 0 { 0.6 } else { 0.0 }]);
    }
    pts.push([0.0, 1.4]);
    let pts = pts.iter().map(|&p| scaled(p, k)).collect();
    Pattern::new(0.0, 0.0).paper(pts)
}

fn funiculus() -> Pattern {
    // the beaded flagellum: a chain of small segments, notched between them
    let mut p = Pattern::new(0.0, 0.0);
    for i in 0..6 {
        let y = -0.8 - i as f32 * 1.25;
        p = p.paper(ellipse([0.35 + i as f32 * 0.42, y], [0.62, 0.78], 0.3, 10));
    }
    p.paper(strip([0.0, 0.0], [2.2, -7.0], 0.5, 0.5))
}

fn tibia_pattern(l: f32) -> Pattern {
    // the tibia and its tarsus, a little bent at the claw
    Pattern::new(0.0, 0.0)
        .paper(strip([0.0, 0.0], [l, 0.0], 1.3, 0.9))
        .paper(strip([l - 0.4, 0.0], [l + 2.2, 0.9], 0.7, 0.5))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_leg_reaches_its_foot() {
        let hip = [0.0, 0.0];
        for foot in [[4.0, 7.0], [-5.0, 7.0], [0.0, 9.0]] {
            let (a1, a2) = knee(hip, foot, 7.0, 7.0);
            let k = [7.0 * a1.cos(), 7.0 * a1.sin()];
            let f = [k[0] + 7.0 * a2.cos(), k[1] + 7.0 * a2.sin()];
            assert!(
                (f[0] - foot[0]).abs() < 0.05 && (f[1] - foot[1]).abs() < 0.05,
                "{f:?}"
            );
            assert!(k[1] < foot[1]);
        }
    }
}
