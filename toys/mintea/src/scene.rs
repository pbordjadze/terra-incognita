//! The table as it is laid for one frame, in the order the papers lie (first lowest): the brown paper,
//! the wall of red-earth plaster with an arch onto the evening and the Koutoubia's minaret, the zellige
//! below it, the low table and its brass tray, the glasses kept at the players' places, the glass under
//! the spout, the stream, the pot in the host's hand, the drops, and a served glass held up to the lamp.

use crate::cut::{bar, ellipse, hash, Ink, Look, Stand};
use crate::glass::{self, Extra, Pose};
use crate::pot::{self, PotPose, TURN};
use crate::pour::{Glass, DEPTH, H_MAX};
use crate::tea::{Host, Phase, Tea, PLAYERS, SERVE, SWAP};

/// Where things are on the screen, in pixels.
#[derive(Clone, Copy, Debug)]
pub struct Layout {
    pub w: f32,
    pub h: f32,
    pub ppp: f32,
    /// px a centimetre
    pub s: f32,
    /// the mouth of the glass under the spout
    pub mouth: [f32; 2],
    /// the tray: its middle and radii
    pub tray: [f32; 2],
    pub tray_r: [f32; 2],
    /// the kept glasses' mouths, and their scale against the one poured
    pub seats: [[f32; 2]; PLAYERS],
    pub seat_k: f32,
}

impl Layout {
    pub fn of(w: f32, h: f32, ppp: f32) -> Layout {
        let w = w.max(8.0);
        let h = h.max(8.0);
        let rim = h * 0.775;
        // the glass right of the middle, and the scale small enough that the pot and the host's hand,
        // held back from the glass by the stream's throw, stay inside the frame: about 25 cm of table to
        // the glass's left, and 12 cm above the spout at its highest for the pot tipped over
        let mouth = [w * 0.6, rim];
        let s = ((rim - h * 0.02) / (H_MAX + 12.0))
            .min(mouth[0] / 25.0)
            .max(0.5);
        let foot = rim + (DEPTH + 1.1) * s;
        let tray = [w * 0.5, foot - 0.6 * s];
        let tray_r = [w * 0.49, (h * 0.055).min(w * 0.14)];
        let seat_k = 0.8;
        let sy = foot - 2.4 * s - (DEPTH + 1.1) * s * seat_k;
        let seats = [
            [w * 0.11, sy],
            [w * 0.27, sy - 0.5 * s],
            [w * 0.8, sy - 0.5 * s],
            [w * 0.935, sy],
        ];
        Layout {
            w,
            h,
            ppp,
            s,
            mouth,
            tray,
            tray_r,
            seats,
            seat_k,
        }
    }
    /// The glass under the spout's frame.
    pub fn pose(&self) -> Pose {
        Pose {
            at: self.mouth,
            turn: 0.0,
            k: self.s,
        }
    }
    /// A point on the screen (px) as the spout's height above the rim (cm).
    pub fn height_at(&self, y: f32) -> f32 {
        (self.mouth[1] - y) / self.s.max(0.1)
    }
}

const PLASTER: [f32; 3] = [0.74, 0.4, 0.3];
/// Tea spilt on the brass, darker than the brass so a clumsy pour shows.
const SPILT: [f32; 3] = [0.42, 0.19, 0.05];

/// The puddle `spilled` ml leave round a glass's foot (px), at `k` px a cm: the more, the wider, with
/// the lamp's light caught on it.
fn puddle(st: &mut Stand, foot: [f32; 2], spilled: f32, k: f32, seed: f32) {
    if spilled.is_nan() || spilled < 0.8 {
        return;
    }
    let r = (spilled.sqrt() * 0.9).min(6.5) * k;
    let c = [foot[0] + 0.4 * k, foot[1] + 0.3 * k];
    let rr = [r + 2.4 * k, r * 0.3 + 0.7 * k];
    st.flat(
        &ellipse(c, rr, 16, seed),
        c,
        0.0,
        Look::inked(SPILT, Ink::Tea, 4.0, 0.0, seed),
        0.8,
    );
    let shine = [c[0] + rr[0] * 0.45, c[1] + rr[1] * 0.25];
    st.flat(
        &ellipse(shine, [rr[0] * 0.25, rr[1] * 0.22], 8, seed + 1.0),
        shine,
        0.0,
        Look::plain([1.0, 0.86, 0.55], seed + 1.0),
        0.5,
    );
}

/// The room, laid once (it doesn't move).
fn room(st: &mut Stand, at: &Layout) {
    let (w, h, p) = (at.w, at.h, at.ppp);
    let full = [[0.0, 0.0], [w, 0.0], [w, h], [0.0, h]];
    st.flat(
        &full,
        [0.0, 0.0],
        0.0,
        Look::inked([0.62, 0.46, 0.31], Ink::Kraft, 0.0, 0.0, 1.0),
        1.0,
    );
    // the plaster wall, torn along its foot where the zellige begins
    let dado = h * 0.6;
    // its sides and top well past the frame, so the tear's ragged edge never shows at the borders
    let m = 16.0 * p;
    let wall = [[-m, -m], [w + m, -m], [w + m, dado], [-m, dado]];
    st.torn(
        &wall,
        [0.0, 0.0],
        0.0,
        Look::inked(PLASTER, Ink::Plaster, 40.0 * p, 0.0, 2.0),
        [0.0, 1.5 * p],
    );
    arch(st, at);
    // the zellige dado, and a band of carved plaster above it
    let tiles = [
        [-m, dado],
        [w + m, dado],
        [w + m, at.tray[1]],
        [-m, at.tray[1]],
    ];
    st.piece(
        &tiles,
        [0.0, dado],
        0.0,
        Look::inked([0.9, 0.85, 0.74], Ink::Zellige, 26.0 * p, 0.0, 6.0),
    );
    let band = [
        [-m, dado - 4.0 * p],
        [w + m, dado - 4.0 * p],
        [w + m, dado + 5.0 * p],
        [-m, dado + 5.0 * p],
    ];
    st.piece(
        &band,
        [0.0, dado],
        0.0,
        Look::inked([0.86, 0.74, 0.5], Ink::Crayon, 0.0, 0.0, 7.0),
    );
    // the low table under the tray, a woven cloth on it
    let table_top = at.tray[1] + at.tray_r[1] * 0.4;
    let table = [
        [-m, table_top],
        [w + m, table_top],
        [w + m, h + 4.0],
        [-m, h + 4.0],
    ];
    st.piece(
        &table,
        [0.0, table_top],
        0.0,
        Look::inked([0.6, 0.16, 0.14], Ink::Stripes, 22.0 * p, 0.0, 8.0),
    );
    // the tray: brass, its rim a ring of darker brass
    let rim = ellipse(
        at.tray,
        [at.tray_r[0] + 3.0 * p, at.tray_r[1] + 3.0 * p],
        40,
        0.0,
    );
    st.piece(&rim, at.tray, 0.0, Look::plain([0.6, 0.42, 0.14], 10.0));
    let face = ellipse(at.tray, at.tray_r, 40, 0.0);
    let squash = at.tray_r[0] / at.tray_r[1].max(1.0);
    st.flat(
        &face,
        at.tray,
        0.0,
        Look::inked([0.86, 0.64, 0.26], Ink::Brass, at.tray_r[0], squash, 11.0),
        1.0,
    );
}

/// The arch onto the evening: the sky in pastel, its stars, the Koutoubia's minaret and the roofs.
fn arch(st: &mut Stand, at: &Layout) {
    let (w, h, p) = (at.w, at.h, at.ppp);
    // the arch: a horseshoe onto the evening, in a frame of darker plaster
    let (cx, top, bot, r) = (w * 0.7, h * 0.11, h * 0.52, w * 0.2);
    let frame = horseshoe([cx, top + r], r + 6.0 * p, bot + 5.0 * p);
    st.piece(
        &frame,
        [cx - r, top],
        0.0,
        Look::inked([0.56, 0.27, 0.21], Ink::Plaster, 30.0 * p, 0.0, 5.0),
    );
    let arch = horseshoe([cx, top + r], r, bot);
    st.flat(
        &arch,
        [cx - r, top],
        0.0,
        Look::inked([0.5, 0.3, 0.3], Ink::Dusk, bot - top, 0.0, 3.0),
        1.0,
    );
    // stars, pastel pricks
    for i in 0..9 {
        let fi = i as f32;
        let q = [
            cx + (hash(fi, 1.0) - 0.5) * r * 1.4,
            top + r * (0.3 + 0.9 * hash(fi, 2.0)),
        ];
        let rr = (0.9 + hash(fi, 3.0)) * p;
        st.flat(
            &ellipse(q, [rr, rr], 5, fi),
            q,
            0.0,
            Look::inked([1.0, 0.95, 0.8], Ink::Pastel, 0.0, 0.0, 9.0 + fi),
            0.9,
        );
    }
    minaret(st, at, [cx - r * 0.42, bot], (bot - top) * 0.62);
    // palms and the town's roofs against the sky's foot
    let roofs = [
        [cx - r, bot],
        [cx - r, bot - h * 0.03],
        [cx - r * 0.2, bot - h * 0.03],
        [cx - r * 0.2, bot - h * 0.045],
        [cx + r * 0.4, bot - h * 0.045],
        [cx + r * 0.4, bot - h * 0.025],
        [cx + r, bot - h * 0.025],
        [cx + r, bot],
    ];
    st.piece(&roofs, roofs[0], 0.0, Look::plain([0.45, 0.22, 0.2], 4.0));
}

/// An eight-pointed star's outline (two squares, one turned an eighth): `r` to its points.
pub(crate) fn star(c: [f32; 2], r: f32, turn: f32) -> Vec<[f32; 2]> {
    (0..16)
        .map(|i| {
            let a = turn + std::f32::consts::PI * i as f32 / 8.0;
            let k = if i % 2 == 0 { r } else { r * 0.77 };
            [c[0] + k * a.cos(), c[1] + k * a.sin()]
        })
        .collect()
}

/// A horseshoe arch's outline: a circle of `r` round `c`, carried past its half below the springing,
/// then straight down to `foot`.
fn horseshoe(c: [f32; 2], r: f32, foot: f32) -> Vec<[f32; 2]> {
    let open = 0.55f32;
    let mut pts = Vec::with_capacity(34);
    pts.push([c[0] - r * open.cos(), foot]);
    let n = 30;
    for i in 0..=n {
        // from below the left springing over the top to below the right
        let a =
            std::f32::consts::PI + open - (std::f32::consts::PI + 2.0 * open) * i as f32 / n as f32;
        pts.push([c[0] + r * a.cos(), c[1] - r * a.sin()]);
    }
    pts.push([c[0] + r * open.cos(), foot]);
    pts
}

/// The Koutoubia's minaret, its foot at `foot`, `tall` px high: a square shaft, its merlons, the lantern
/// and the three balls of its finial, cut from one dark paper.
fn minaret(st: &mut Stand, at: &Layout, foot: [f32; 2], tall: f32) {
    let w = tall * 0.2;
    let shaft_top = foot[1] - tall * 0.74;
    let shaft = [
        [foot[0] - w / 2.0, foot[1]],
        [foot[0] + w / 2.0, foot[1]],
        [foot[0] + w / 2.0, shaft_top],
        [foot[0] - w / 2.0, shaft_top],
    ];
    let dark = [0.32, 0.16, 0.16];
    st.piece(&shaft, foot, 0.0, Look::plain(dark, 20.0));
    for i in 0..4 {
        let x = foot[0] - w / 2.0 + w * (i as f32 + 0.5) / 4.0;
        let m = [
            [x - w * 0.08, shaft_top],
            [x + w * 0.08, shaft_top],
            [x + w * 0.08, shaft_top - w * 0.15],
            [x - w * 0.08, shaft_top - w * 0.15],
        ];
        st.piece(&m, m[0], 0.0, Look::plain(dark, 21.0 + i as f32));
    }
    let lw = w * 0.42;
    let lan_top = shaft_top - tall * 0.16;
    let lantern = [
        [foot[0] - lw / 2.0, shaft_top],
        [foot[0] + lw / 2.0, shaft_top],
        [foot[0] + lw / 2.0, lan_top],
        [foot[0] - lw / 2.0, lan_top],
    ];
    st.piece(&lantern, foot, 0.0, Look::plain(dark, 25.0));
    let dome = ellipse([foot[0], lan_top], [lw * 0.5, lw * 0.35], 10, 0.0);
    st.piece(&dome, foot, 0.0, Look::plain(dark, 26.0));
    for (i, r) in [0.16f32, 0.13, 0.1].iter().enumerate() {
        let c = [foot[0], lan_top - lw * 0.35 - w * (0.2 + 0.28 * i as f32)];
        let rr = w * r;
        st.piece(
            &ellipse(c, [rr, rr], 8, 0.0),
            c,
            0.0,
            Look::plain([0.85, 0.66, 0.3], 27.0 + i as f32),
        );
    }
    // its window panels, a lighter stroke of crayon
    let p = at.ppp;
    for i in 0..3 {
        let y = foot[1] - tall * (0.15 + 0.2 * i as f32);
        let win = [
            [foot[0] - 1.6 * p, y],
            [foot[0] + 1.6 * p, y],
            [foot[0] + 1.6 * p, y - 7.0 * p],
            [foot[0] - 1.6 * p, y - 7.0 * p],
        ];
        st.flat(
            &win,
            win[0],
            0.0,
            Look::inked([0.5, 0.3, 0.26], Ink::Crayon, 0.0, 0.0, 28.0),
            1.0,
        );
    }
}

/// What the table needs to lay a frame.
pub struct Frame<'a> {
    pub tea: &'a Tea,
    pub at: Layout,
    pub drawing: i64,
}

pub(crate) fn smooth(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

impl Frame<'_> {
    pub fn lay(&self, st: &mut Stand) {
        let at = self.at;
        let key = (at.w as u64) * 7919 + at.h as u64;
        st.still(key, |s| room(s, &at));
        let d = self.drawing as f32;
        st.nudge = [
            (hash(d, 1.0) - 0.5) * 0.7 * at.ppp,
            (hash(d, 2.0) - 0.5) * 0.7 * at.ppp,
        ];
        self.stains(st);
        self.kept(st);
        let tea = self.tea;
        let base = at.pose();
        // the glass under the spout, unless it is in the host's hand going back to the pot, or held up
        let (g_pose, held) = self.glass_pose();
        let extra = Extra {
            rising: true,
            seed: 100.0,
            drawing: self.drawing,
            dry: false,
        };
        if let Some(leaving) = &tea.leaving {
            if let Phase::Swap(t) = tea.phase {
                let u = smooth(t / SWAP);
                let p = Pose {
                    at: [base.at[0] - u * at.w * 0.7, base.at[1] - u * at.h * 0.35],
                    turn: 0.3 * u,
                    k: base.k,
                };
                glass::lay(st, leaving, p, &extra);
            }
        }
        let done = matches!(tea.phase, Phase::Done(_));
        if !held && !done {
            glass::lay(st, &tea.glass, g_pose, &extra);
        }
        let pp = self.pot_pose();
        let spout = pp.cm(pot::SPOUT);
        if !held {
            pot::lay_stream(
                st,
                &tea.pour,
                spout,
                tea.glass.surface(),
                base,
                self.drawing,
            );
            pot::lay_crown(st, &tea.pour, tea.glass.surface(), base, self.drawing);
        }
        pot::lay_pot(st, pp, self.pot_frame(pp), at.w);
        self.back_stream(st, pp);
        pot::lay_drops(st, &tea.pour, base);
        if held {
            self.served(st, g_pose);
        }
        crate::lineup::lay(st, tea, &at, self.drawing);
    }

    /// The frame the pot is drawn in: the glass's, moved over toward the glass waiting at its player's
    /// place (as far as the frame lets the pot and hand stay in sight), so whose turn it is reads.
    fn pot_frame(&self, pp: PotPose) -> Pose {
        let at = self.at;
        let base = at.pose();
        let u = smooth(self.tea.over);
        let Some(player) = self.tea.glass.player.filter(|_| u > 0.0) else {
            return base;
        };
        let seat = at.seats[player % PLAYERS];
        // to a glass on the right the spout goes over it; to one on the left (the spout pointing away)
        // the pot's belly goes over it; the belly kept inside the frame
        let belly = base.px(pp.cm([0.0, 0.0]))[0];
        let spout = base.px(pp.cm(pot::SPOUT))[0];
        let over = if seat[0] > base.at[0] { spout } else { belly };
        let lo = at.w * 0.13 - belly;
        let hi = at.w * 0.82 - belly;
        let dx = ((seat[0] - over) * u).clamp(lo.min(0.0), hi.max(0.0));
        Pose {
            at: [base.at[0] + dx, base.at[1] + (seat[1] - base.at[1]) * u],
            ..base
        }
    }

    /// Where the pot is: its spout where the pour holds it, turned by its tip.
    fn pot_pose(&self) -> PotPose {
        let p = &self.tea.pour;
        PotPose::holding([p.spout_x(), p.height], p.tip * TURN)
    }

    /// The glass's pose, and whether it is held up (served) rather than on the tray.
    fn glass_pose(&self) -> (Pose, bool) {
        let at = self.at;
        let base = at.pose();
        match self.tea.phase {
            Phase::Host(Host::Back, t) => {
                // lifted to the pot's lid, tipped into it, set back
                let pp = self.pot_pose();
                let lid = base.px(pp.cm([0.0, 7.0]));
                let up = smooth(t / 0.6) * (1.0 - smooth((t - 1.6) / 0.6));
                let tilt = smooth((t - 0.45) / 0.4) * (1.0 - smooth((t - 1.5) / 0.4));
                let to = [lid[0] + 3.0 * at.s, lid[1] - 6.5 * at.s];
                let pose = Pose {
                    at: [
                        base.at[0] + (to[0] - base.at[0]) * up,
                        base.at[1] + (to[1] - base.at[1]) * up,
                    ],
                    turn: 2.0 * tilt,
                    k: base.k,
                };
                (pose, false)
            }
            Phase::Serve(t) => {
                let player = self.tea.glass.player.unwrap_or(0) % PLAYERS;
                let seat = at.seats[player];
                // raised beside the pot, up on the bare wall left of the arch, so the pot and the
                // minaret stay in sight
                let k_show = (at.w * 0.34 / (2.0 * crate::pour::R_TOP + 0.6)).min(at.s * 1.9);
                let show = [at.w * 0.27, at.h * 0.13];
                let rise = smooth(t / 0.7);
                let go = smooth((t - (SERVE - 0.75)) / 0.75);
                let mid = [
                    base.at[0] + (show[0] - base.at[0]) * rise,
                    base.at[1] + (show[1] - base.at[1]) * rise,
                ];
                let k_mid = base.k + (k_show - base.k) * rise;
                let pose = Pose {
                    at: [
                        mid[0] + (seat[0] - mid[0]) * go,
                        mid[1] + (seat[1] - mid[1]) * go,
                    ],
                    turn: 0.0,
                    k: k_mid + (base.k * at.seat_k - k_mid) * go,
                };
                (pose, true)
            }
            Phase::Swap(t) => (self.brought(t / SWAP), false),
            // the glass waits at its player's place, the pot moved over to it
            Phase::Wait(_) => (self.brought(0.0), false),
            _ => (base, false),
        }
    }

    /// The glass whose turn it is, brought from its player's place to the pot (`u` 0 at the place, 1
    /// under the spout), so the table shows whose turn it is.
    fn brought(&self, u: f32) -> Pose {
        let at = self.at;
        let base = at.pose();
        let Some(player) = self.tea.glass.player else {
            return base;
        };
        let seat = at.seats[player % PLAYERS];
        let u = smooth(u);
        // lifted a little on its way, as a hand carries it
        let lift = (u * std::f32::consts::PI).sin() * 3.0 * at.s;
        Pose {
            at: [
                seat[0] + (base.at[0] - seat[0]) * u,
                seat[1] + (base.at[1] - seat[1]) * u - lift,
            ],
            turn: 0.0,
            k: base.k * (at.seat_k + (1.0 - at.seat_k) * u),
        }
    }

    /// The host's glass poured back into the pot: a short stream from its rim into the lid.
    fn back_stream(&self, st: &mut Stand, pp: PotPose) {
        let Phase::Host(Host::Back, t) = self.tea.phase else {
            return;
        };
        if !(0.6..1.6).contains(&t) || self.tea.glass.tea < 1.0 {
            return;
        }
        let at = self.at;
        let base = at.pose();
        let (g, _) = self.glass_pose();
        let lip = g.px([-crate::pour::R_TOP, 0.0]);
        let lid = base.px(pp.cm([0.0, 6.6]));
        st.flat(
            &bar(lip, lid, 0.7 * at.s),
            lip,
            0.0,
            Look::inked(glass::TEA, Ink::Tea, 20.0, 0.0, 90.0),
            0.95,
        );
    }

    /// The served glass held up to the lamp: a warm ground behind it, and its head plain to see.
    fn served(&self, st: &mut Stand, pose: Pose) {
        let Phase::Serve(t) = self.tea.phase else {
            return;
        };
        let glow = smooth(t / 0.6) * (1.0 - smooth((t - (SERVE - 0.8)) / 0.6));
        // how good the glass is (its head, less its spill), 0..1: the rosette behind it is as big, and
        // has as many papers, as the glass is good; a poor glass is shown on the plain wall
        let good = (self.tea.served / 20.0).clamp(0.0, 1.0);
        if glow > 0.02 && good > 0.45 {
            // a rosette of cut paper behind it, an eight-pointed star opening like a fan; its heart is
            // dark so the cream head stands out on it
            let c = [pose.at[0], pose.at[1] + (DEPTH * 0.3) * pose.k];
            let r = (crate::pour::R_TOP + 0.6) * pose.k * (1.1 + 0.9 * good) * glow;
            let papers = 1 + (good * 2.99) as usize;
            for (j, (rr, col)) in [
                (1.0f32, [0.95, 0.78, 0.4]),
                (0.8, [0.12, 0.4, 0.32]),
                (0.6, [0.16, 0.2, 0.42]),
            ]
            .iter()
            .enumerate()
            .take(papers)
            {
                let turn = 0.25 * (1.0 - glow) + j as f32 * std::f32::consts::FRAC_PI_8;
                st.piece(
                    &star(c, r * rr, turn),
                    c,
                    0.0,
                    Look::inked(*col, Ink::Acrylic, 0.0, 0.0, 95.0 + j as f32),
                );
            }
        }
        let extra = Extra {
            rising: false,
            seed: 100.0,
            drawing: self.drawing,
            dry: false,
        };
        glass::lay(st, &self.tea.glass, pose, &extra);
        // the best glass yet is given the sprig of mint as it is held up
        if self.tea.crowned && t > 0.9 {
            glass::sprig(st, pose, 150.0);
        }
    }

    /// The kept glasses at the players' places, the best with its sprig of mint; a mark for a place
    /// still empty (a folded napkin in the player's colour).
    fn kept(&self, st: &mut Stand) {
        let at = self.at;
        let best = self.tea.best();
        let pk = at.s * at.seat_k;
        for (i, seat) in at.seats.iter().enumerate() {
            let pose = Pose {
                at: *seat,
                turn: 0.0,
                k: pk,
            };
            let foot = pose.px([0.0, -DEPTH - 1.1]);
            // the player's napkin under their glass, folded in their colour
            let nap = [
                [foot[0] - 4.2 * pk, foot[1] + 0.6 * pk],
                [foot[0] + 4.0 * pk, foot[1] + 0.9 * pk],
                [foot[0] + 3.0 * pk, foot[1] - 0.9 * pk],
                [foot[0] - 3.4 * pk, foot[1] - 1.1 * pk],
            ];
            st.piece(
                &nap,
                foot,
                0.0,
                Look::inked(glass::TINTS[i], Ink::Crayon, 0.0, 0.0, 120.0 + i as f32),
            );
            let Some(m) = &self.tea.marks[i] else {
                continue;
            };
            // its spill, a puddle round its foot (left on the tray as the glasses are lined up)
            puddle(st, foot, m.spilled, pk, 130.0 + i as f32);
            if matches!(self.tea.phase, Phase::Done(_)) {
                continue;
            }
            let g: Glass = m.glass(i);
            let extra = Extra {
                rising: false,
                seed: 140.0 + 7.0 * i as f32,
                drawing: 0,
                dry: false,
            };
            glass::lay(st, &g, pose, &extra);
            // (while a better glass is held up, the sprig is in it)
            let taken = self.tea.crowned && matches!(self.tea.phase, Phase::Serve(t) if t > 0.9);
            if best == Some(i) && !taken {
                glass::sprig(st, pose, 150.0);
            }
        }
    }

    /// This round's stains on the tray round the glass under the spout, and the puddle its spill makes.
    fn stains(&self, st: &mut Stand) {
        let at = self.at;
        let s = at.s;
        if !matches!(self.tea.phase, Phase::Serve(_)) && self.tea.glass.player.is_some() {
            let foot = at.pose().px([0.0, -DEPTH - 1.1]);
            puddle(st, foot, self.tea.glass.spilled, s, 129.0);
        }
        for (i, stn) in self.tea.pour.stains.iter().enumerate() {
            let x = (at.mouth[0] + stn.x * s).clamp(
                at.tray[0] - at.tray_r[0] * 0.9,
                at.tray[0] + at.tray_r[0] * 0.9,
            );
            let y = at.tray[1] + (stn.back - 0.5) * at.tray_r[1] * 1.2;
            let r = stn.r * s;
            let c = [x, y];
            st.flat(
                &ellipse(c, [r * 1.3, r * 0.45], 8, i as f32),
                c,
                0.0,
                Look::inked(SPILT, Ink::Tea, 3.0, 0.0, 160.0 + i as f32),
                0.85,
            );
        }
    }
}
