//! Laying the hide on the screen: every piece's place, turn and size from the table as it is, as the
//! troupe's players hold their figures to the cloth. A piece pressed flat is sharp and dark; one held off it
//! toward the lamp is bigger, softer and paler, as a shadow is.

use crate::discs::Home;
use crate::game::{Kind, Side};
use crate::hands::Hand;
use crate::layout::Layout;
use crate::play::{Play, Who, FALL_FOR, FALL_FROM};
use crate::screen::{Laid, MOST};

/// The lamp's spouts as angles on its sheet (degrees, y down), in the order they are lit, and how far out their
/// tips are (sheet px from its middle): tools/toys/xiangqi/puppet.py's SPOUTS and SPOUT_TIP.
const SPOUTS: [f64; 4] = [-18.0, 162.0, 18.0, 198.0];
const SPOUT_TIP: f64 = 118.0;
/// Seconds between the ember's catching and throwing a spark.
const EMBER_EVERY: f64 = 2.2;
/// A flame's length at its tallest, in board spacings (on a phone; less with the lamp on a shallow strip).
const FLAME: f64 = 1.1;

/// The pieces' rectangles on the hide sheet (px), read from hide.json.
#[derive(Clone, Debug)]
pub struct Sheet {
    pub size: [f64; 2],
    pub discs: [[f64; 4]; 14],
    pub mark: [f64; 4],
    pub ring: [f64; 4],
    pub tally: [f64; 4],
    pub tally_won: [f64; 4],
    pub flame: [f64; 4],
    pub board: [f64; 4],
    pub sleeve: [f64; 4],
    pub hand_open: [f64; 4],
    pub hand_closed: [f64; 4],
    pub lamp: [f64; 4],
    pub rod: [f64; 4],
    pub corridor: [f64; 4],
    /// the board's first point on the sheet and its spacing (px)
    pub first: [f64; 2],
    pub spacing: f64,
}

impl Sheet {
    pub fn load(json: &[u8]) -> anyhow::Result<Sheet> {
        let v: serde_json::Value = serde_json::from_slice(json)?;
        let rect = |name: &str| -> anyhow::Result<[f64; 4]> {
            let r = v["rects"][name]
                .as_array()
                .ok_or_else(|| anyhow::anyhow!("hide.json has no {name}"))?;
            let n: Vec<f64> = r.iter().filter_map(|x| x.as_f64()).collect();
            anyhow::ensure!(n.len() == 4, "hide.json's {name} isn't a rectangle");
            Ok([n[0], n[1], n[2], n[3]])
        };
        let mut discs = [[0.0; 4]; 14];
        for (i, d) in discs.iter_mut().enumerate() {
            let side = if i < 7 { "red" } else { "black" };
            *d = rect(&format!("{side}-{}", i % 7))?;
        }
        let num = |p: &serde_json::Value| p.as_f64().unwrap_or(0.0);
        Ok(Sheet {
            size: [num(&v["size"][0]).max(1.0), num(&v["size"][1]).max(1.0)],
            discs,
            mark: rect("mark")?,
            ring: rect("ring")?,
            tally: rect("tally")?,
            tally_won: rect("tally-won")?,
            flame: rect("flame")?,
            board: rect("board")?,
            sleeve: rect("sleeve")?,
            hand_open: rect("hand-open")?,
            hand_closed: rect("hand-closed")?,
            lamp: rect("lamp")?,
            rod: rect("rod")?,
            corridor: rect("corridor")?,
            first: [num(&v["board"]["first"][0]), num(&v["board"]["first"][1])],
            spacing: num(&v["board"]["spacing"]).max(1.0),
        })
    }
}

/// How a piece is laid: the point of it (sheet px, from its rectangle's corner) put at a place on the screen
/// (points), its sheet x along `dir`, `scale` points a sheet px (across, along its y), held `lift` off.
pub struct Put {
    pub rect: [f64; 4],
    pub anchor: [f64; 2],
    pub at: [f64; 2],
    pub dir: [f64; 2],
    pub scale: [f64; 2],
    pub lod: f64,
    pub fade: f64,
}

pub struct Lay<'a> {
    pub sheet: &'a Sheet,
    pub lay: &'a Layout,
    pub ppp: f64,
    pub out: &'a mut Vec<Laid>,
}

fn dir_of(angle: f64) -> [f64; 2] {
    [angle.cos(), angle.sin()]
}

fn unit(v: [f64; 2]) -> [f64; 2] {
    let n = v[0].hypot(v[1]);
    if n > 1e-9 && n.is_finite() {
        [v[0] / n, v[1] / n]
    } else {
        [1.0, 0.0]
    }
}

impl Lay<'_> {
    pub fn put(&mut self, p: Put) {
        if self.out.len() >= MOST {
            return;
        }
        let [x, y, w, h] = p.rect;
        let d = unit(p.dir);
        let e = [-d[1], d[0]];
        let c = [w * 0.5 - p.anchor[0], h * 0.5 - p.anchor[1]];
        let (sx, sy) = (p.scale[0] * self.ppp, p.scale[1] * self.ppp);
        let at = [p.at[0] * self.ppp, p.at[1] * self.ppp];
        let pos = [
            at[0] + d[0] * c[0] * sx + e[0] * c[1] * sy,
            at[1] + d[1] * c[0] * sx + e[1] * c[1] * sy,
        ];
        let all = [pos[0], pos[1], sx, sy, p.lod, p.fade];
        if !all.iter().all(|v| v.is_finite()) {
            return;
        }
        let [sw, sh] = self.sheet.size;
        self.out.push(Laid {
            pos: [pos[0] as f32, pos[1] as f32],
            ax: [(d[0] * w * 0.5 * sx) as f32, (d[1] * w * 0.5 * sx) as f32],
            ay: [(e[0] * h * 0.5 * sy) as f32, (e[1] * h * 0.5 * sy) as f32],
            uv: [
                (x / sw) as f32,
                (y / sh) as f32,
                (w / sw) as f32,
                (h / sh) as f32,
            ],
            look: [p.lod.clamp(0.0, 4.0) as f32, p.fade.clamp(0.0, 1.0) as f32],
        });
    }

    /// A piece centred at `at`, turned by `angle`, `size` points across its rectangle's width.
    fn centred(&mut self, rect: [f64; 4], at: [f64; 2], angle: f64, size: f64, lift: f64) {
        let s = size / rect[2];
        let grow = 1.0 + 0.24 * lift;
        self.put(Put {
            rect,
            anchor: [rect[2] * 0.5, rect[3] * 0.5],
            at,
            dir: dir_of(angle),
            scale: [s * grow, s * grow],
            lod: 2.6 * lift,
            fade: 1.0 - 0.38 * lift.min(1.0),
        });
    }

    pub fn board(&mut self) {
        let sh = self.sheet;
        let g = self.lay.g;
        let s = g / sh.spacing;
        // the sheet's first point is file a, rank 9 (its top left)
        let at = self.lay.board(0.0, 9.0);
        self.put(Put {
            rect: sh.board,
            anchor: sh.first,
            at,
            dir: self.lay.right,
            scale: [s, s],
            lod: 0.0,
            fade: 1.0,
        });
    }

    pub fn discs(&mut self, play: &Play, t: f64) {
        let g = self.lay.g;
        let shown = play.shown.filter(|(_, at)| t - at < 3.0);
        for d in &play.discs.d {
            let (Some(side), Some(kind)) = (d.piece.side(), d.piece.kind()) else {
                continue;
            };
            let slot = kind.index() + if side == Side::Black { 7 } else { 0 };
            let taken = matches!(d.home, Home::Taken { .. });
            let mut angle = match d.home {
                Home::Taken { by, .. } => self.lay.angle(by),
                _ => self.lay.angle(side),
            };
            angle += d.shake * 0.14 * (t * 38.0).sin();
            if let Some((law, at)) = shown {
                if Play::governed(law).contains(&kind) {
                    let k = (1.0 - (t - at) / 3.0).max(0.0);
                    angle += 0.22 * k * (t * 9.0).sin();
                }
            }
            let size = if taken { 0.58 } else { 0.92 } * g * 256.0 / 224.0;
            if kind == Kind::General && !taken {
                if let Some(k) = self.fallen(play, side, t) {
                    self.ending(self.sheet.discs[slot], d.pos, angle, size, side, [k, t]);
                    continue;
                }
            }
            self.centred(self.sheet.discs[slot], d.pos, angle, size, d.lift);
        }
    }

    /// At the end, how far a side's general has gone: below 0 it is the winner's, held up to the lamp (-1 to 0,
    /// eased); above 0 the loser's, the seconds since it began to fall. None while the game is on, or for a
    /// draw.
    fn fallen(&self, play: &Play, side: Side, t: f64) -> Option<f64> {
        let e = play.ended_at()?;
        let w = play.game.end?.winner()?;
        let s = t - e - FALL_FROM;
        if side == w {
            let k = (s / 0.9).clamp(0.0, 1.0);
            Some(-(k * k * (3.0 - 2.0 * k)))
        } else {
            Some(s.max(0.0))
        }
    }

    /// A general at the end of the game. The loser's tips over as a figure struck down does: it turns edge-on to
    /// the cloth as it goes (narrow, soft, off the screen), falls back toward its own player's edge with its
    /// character turned on its side, knocks down, rocks, and lies flat and sharp. The winner's is raised a little
    /// toward the lamp, and bobs.
    fn ending(
        &mut self,
        rect: [f64; 4],
        at: [f64; 2],
        angle: f64,
        size: f64,
        side: Side,
        kt: [f64; 2],
    ) {
        let [k, t] = kt;
        let s = size / rect[2];
        let g = self.lay.g;
        let (at, sx, sy, turn, lod, fade) = if k >= 0.0 {
            // falling as a weight does: slow off the balance, quick at the end
            let u = (k / FALL_FOR).clamp(0.0, 1.0);
            let fall = u * u;
            let land = (k - FALL_FOR).max(0.0);
            let rock = 0.16 * (-land * 6.0).exp() * (land * 19.0).sin();
            let edge = (std::f64::consts::PI * u).sin();
            let up = self.lay.seats.seat(side.index()).edge.up();
            let drop = 0.42 * g * fall;
            (
                [at[0] - up[0] * drop, at[1] - up[1] * drop],
                s * (1.0 - 0.8 * edge),
                s * (1.0 + 0.1 * edge),
                angle + std::f64::consts::FRAC_PI_2 * fall + rock,
                1.6 * edge,
                1.0 - 0.3 * edge,
            )
        } else {
            let up = -k;
            let bob = 1.0 + 0.04 * up * (t * 3.1).sin();
            let grow = (1.0 + 0.3 * up) * bob;
            (at, s * grow, s * grow, angle, 0.0, 1.0)
        };
        self.put(Put {
            rect,
            anchor: [rect[2] * 0.5, rect[3] * 0.5],
            at,
            dir: dir_of(turn),
            scale: [sx, sy],
            lod,
            fade,
        });
    }

    /// The marks of a lifted disc: a rosette at each point it may go, a ring round each disc it may take.
    pub fn marks(&mut self, play: &Play, t: f64) {
        let Some(l) = &play.lifted else { return };
        let g = self.lay.g;
        let over = play.over(self.lay);
        let side = play.discs.d[l.disc].piece.side().unwrap_or(Side::Red);
        let angle = self.lay.angle(side);
        for m in &l.moves {
            let p = m.to as usize;
            let at = self.lay.point(p);
            let here = over == Some(p);
            let breathe = 1.0 + 0.04 * (t * 3.0 + p as f64).sin();
            if play.discs.on(p).is_some() {
                let s = if here { 1.16 } else { 1.06 } * g * breathe;
                self.centred(self.sheet.ring, at, angle, s, 0.0);
            } else {
                let s = if here { 1.15 } else { 0.9 } * g * breathe;
                self.centred(self.sheet.mark, at, angle, s, 0.0);
            }
        }
    }

    /// A toy's hand: its sleeve and hand on the cloth, its rod off it, soft.
    pub fn hand(&mut self, h: &Hand, t: f64) {
        let sh = self.sheet;
        let g = self.lay.g;
        let anchor = h.anchor(self.lay);
        let dir = unit([h.pos[0] - anchor[0], h.pos[1] - anchor[1]]);
        // a winner's hand is lifted off the cloth toward the lamp (bigger, softer) and waves
        let wave = h.cheer * 0.24 * (t * 4.6).sin();
        let dir = [
            dir[0] * wave.cos() - dir[1] * wave.sin(),
            dir[0] * wave.sin() + dir[1] * wave.cos(),
        ];
        let s = 1.3 * g / 280.0 * (1.0 + 0.32 * h.cheer);
        // a thinking hand's fingers drum: it closes a little and lifts, again and again
        let drum = if h.drum > 0.0 {
            (h.drum * 4.3 * std::f64::consts::TAU).sin().max(0.0)
        } else {
            0.0
        };
        let closed = h.closed > 0.5 || drum > 0.6;
        let rect = if closed { sh.hand_closed } else { sh.hand_open };
        let gripping = h.closed > 0.5;
        let off = if gripping { 0.1 } else { 0.35 + 0.15 * drum } + 0.55 * h.cheer;
        let (lod, fade) = (1.4 * off, 1.0 - 0.3 * off);
        let grip = [165.0, 152.0];
        let wrist_in = [24.0, 152.0];
        let wrist = [
            h.pos[0] - dir[0] * (grip[0] - wrist_in[0]) * s,
            h.pos[1] - dir[1] * (grip[0] - wrist_in[0]) * s,
        ];
        self.put(Put {
            rect,
            anchor: grip,
            at: h.pos,
            dir,
            scale: [s, s],
            lod,
            fade,
        });
        self.put(Put {
            rect: sh.sleeve,
            anchor: [586.0, 112.0],
            at: wrist,
            dir,
            scale: [s, s],
            lod,
            fade,
        });
        let len = (wrist[0] - anchor[0]).hypot(wrist[1] - anchor[1]);
        self.put(Put {
            rect: sh.rod,
            anchor: [294.0, 16.0],
            at: wrist,
            dir,
            scale: [len / 284.0, 0.09 * g / 7.0],
            lod: 2.0,
            fade: 0.7,
        });
    }

    /// The toy's lamp for a side, seen from above on the table: as many flames as its strength, burning tall on
    /// its turn and banked low on the other's, leaping at a win (`flare`) and as a finger lights one (`new_flame`
    /// seconds ago); the next spout holds an ember that
    /// catches now and then and throws a spark, a wick waiting for a finger to light it. Its spouts point out to
    /// either side, so its flames lean out and never hang, from either chair.
    pub fn lamp(
        &mut self,
        side: Side,
        strength: u8,
        lit: bool,
        flare: f64,
        t: f64,
        new_flame: f64,
    ) {
        let sh = self.sheet;
        let at = self.lamp_at(side);
        let angle = self.lay.angle(side);
        let s = self.lamp_tall() / sh.lamp[3];
        let d = dir_of(angle);
        let e = [-d[1], d[0]];
        self.put(Put {
            rect: sh.lamp,
            anchor: [sh.lamp[2] * 0.5, sh.lamp[3] * 0.5],
            at,
            dir: d,
            scale: [s, s],
            lod: 0.0,
            fade: 1.0,
        });
        let lit_n = strength.min(4) as usize;
        for (k, &deg) in SPOUTS.iter().enumerate().take(lit_n + 1) {
            let spark = k == lit_n;
            let a = deg.to_radians();
            // the spout's way out, on the screen, and its tip
            let o = [
                d[0] * a.cos() + e[0] * a.sin(),
                d[1] * a.cos() + e[1] * a.sin(),
            ];
            // (the flame's root sits just inside the spout's mouth)
            let tip = [
                at[0] + o[0] * (SPOUT_TIP - 10.0) * s,
                at[1] + o[1] * (SPOUT_TIP - 10.0) * s,
            ];
            // the flame's sheet runs up its -y: turned so that runs out along the spout
            let fd = [-o[1], o[0]];
            let flick =
                1.0 + 0.08 * (t * 11.0 + k as f64 * 1.7).sin() + 0.05 * (t * 23.0 + k as f64).sin();
            let phase = (t / EMBER_EVERY).rem_euclid(1.0);
            let catch = (-((phase - 0.12) / 0.07).powi(2)).exp();
            let tall = if spark {
                0.13 + 0.04 * (t * 2.2).sin() + 0.24 * catch
            } else if lit {
                0.8 + 0.4 * flare
            } else {
                0.45
            };
            // the wick a finger has just lit catches with a leap
            let leap = if k + 1 == lit_n {
                0.55 * (1.0 - new_flame / 0.8).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let tall = tall + leap;
            let fs = tall * FLAME * self.lamp_tall() / 1.3 / sh.flame[3] * flick;
            self.put(Put {
                rect: sh.flame,
                anchor: [64.0, 114.0],
                at: tip,
                dir: fd,
                scale: [fs, fs],
                lod: if lit && !spark { 0.3 } else { 1.0 },
                fade: if spark { 0.55 + 0.35 * catch } else { 1.0 },
            });
            if spark && (0.12..0.62).contains(&phase) {
                // the spark it throws, flying out and going out
                let q = (phase - 0.12) / 0.5;
                let g = self.lay.g;
                let fly = g * (0.15 + 0.75 * q);
                let p = [
                    tip[0] + o[0] * fly - e[0] * 0.2 * g * q * q,
                    tip[1] + o[1] * fly - e[1] * 0.2 * g * q * q,
                ];
                let ss = 0.09 * FLAME * self.lamp_tall() / 1.3 / sh.flame[3];
                self.put(Put {
                    rect: sh.flame,
                    anchor: [64.0, 64.0],
                    at: p,
                    dir: fd,
                    scale: [ss, ss],
                    lod: 0.5,
                    fade: 0.8 * (1.0 - q),
                });
            }
        }
    }

    /// How wide the lamp's dish and spouts are (points): a board's spacing and a third, less where the strip is
    /// shallow (an iPad's), so it stays on the screen.
    fn lamp_tall(&self) -> f64 {
        (1.3 * self.lay.g).min(0.55 * self.lay.strip_depth().max(0.0))
    }

    pub fn lamp_at(&self, side: Side) -> [f64; 2] {
        let depth = self.lay.strip_depth();
        let y = (depth * 0.36).max(0.55 * self.lamp_tall());
        self.lay.strip(side, 0.73, y)
    }

    /// The Long Corridor in each player's strip, upright for them, its bench along their edge.
    pub fn corridor(&mut self) {
        let r = self.sheet.corridor;
        for side in [Side::Red, Side::Black] {
            let seat = self.lay.seats.seat(side.index());
            let across = seat.size()[0];
            let s = across / r[2];
            let at = self.lay.strip(side, 0.5, self.lay.strip_depth() * 0.7);
            self.put(Put {
                rect: r,
                anchor: [r[2] * 0.5, r[3] * 0.5],
                at,
                dir: dir_of(self.lay.angle(side)),
                scale: [s, s],
                lod: 0.6,
                fade: 0.55,
            });
        }
    }

    /// Everything, in any order: the shadows multiply.
    pub fn all(&mut self, play: &Play, t: f64) {
        self.corridor();
        self.board();
        self.marks(play, t);
        self.discs(play, t);
        for side in [Side::Red, Side::Black] {
            if play.who[side.index()] == Who::Toy {
                self.hand(&play.hands[side.index()], t);
                let won = play.game.end.and_then(|e| e.winner()) == Some(side);
                let lit = won || play.to_move() == Some(side);
                let flare = if won { play.flare() } else { 0.0 };
                let since = t - play.lit_at[side.index()];
                self.lamp(side, play.strength[side.index()], lit, flare, t, since);
            }
        }
    }
}
