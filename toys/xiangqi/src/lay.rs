//! Laying the hide on the screen: every piece's place, turn and size from the table as it is, as the
//! troupe's players hold their figures to the cloth. A piece pressed flat is sharp and dark; one held off it
//! toward the lamp is bigger, softer and paler, as a shadow is.

use crate::discs::Home;
use crate::game::{Kind, Side};
use crate::hands::Hand;
use crate::layout::Layout;
use crate::play::{Play, Who};
use crate::screen::{Laid, MOST};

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
                    // the beaten one falls back toward its own player's edge
                    let up = self.lay.seats.seat(side.index()).edge.up();
                    let drop = 0.3 * g * k.max(0.0);
                    let at = [d.pos[0] - up[0] * drop, d.pos[1] - up[1] * drop];
                    self.ending(self.sheet.discs[slot], at, angle, size, [k, t]);
                    continue;
                }
            }
            // the beaten side's figures go slack: their shadows soften and pale as they fall away
            let slack = if taken {
                0.0
            } else {
                self.fallen(play, side, t).unwrap_or(0.0).max(0.0)
            };
            if slack > 0.0 {
                let rect = self.sheet.discs[slot];
                let s = size / rect[2];
                self.put(Put {
                    rect,
                    anchor: [rect[2] * 0.5, rect[3] * 0.5],
                    at: d.pos,
                    dir: dir_of(angle + 0.25 * slack),
                    scale: [s * (1.0 - 0.12 * slack), s],
                    lod: 0.9 * slack,
                    fade: 1.0 - 0.4 * slack,
                });
                continue;
            }
            self.centred(self.sheet.discs[slot], d.pos, angle, size, d.lift);
        }
    }

    /// At the end, how far a side's general has gone: below 0 it is the winner's, held up to the lamp; above 0
    /// the loser's, falling (0 to 1). None while the game is on, or for a draw.
    fn fallen(&self, play: &Play, side: Side, t: f64) -> Option<f64> {
        let e = play.ended_at()?;
        let w = play.game.end?.winner()?;
        let k = ((t - e - 0.35) / 0.9).clamp(0.0, 1.0);
        let k = k * k * (3.0 - 2.0 * k);
        Some(if side == w { -k } else { k })
    }

    /// A general at the end of the game: the loser's turns edge-on to the cloth and falls over (narrower,
    /// tipped, its shadow softening); the winner's is raised a little toward the lamp, and bobs.
    fn ending(&mut self, rect: [f64; 4], at: [f64; 2], angle: f64, size: f64, kt: [f64; 2]) {
        let [k, t] = kt;
        let s = size / rect[2];
        let (sx, sy, turn, lod, fade) = if k >= 0.0 {
            (
                s * (1.0 - 0.55 * k),
                s,
                angle + 1.1 * k,
                0.8 * k,
                1.0 - 0.2 * k,
            )
        } else {
            let up = -k;
            let bob = 1.0 + 0.04 * up * (t * 3.1).sin();
            (
                s * (1.0 + 0.3 * up) * bob,
                s * (1.0 + 0.3 * up) * bob,
                angle,
                0.0,
                1.0,
            )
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
        let s = 1.3 * g / 280.0;
        // a thinking hand's fingers drum: it closes a little and lifts, again and again
        let drum = if h.drum > 0.0 {
            (h.drum * 4.3 * std::f64::consts::TAU).sin().max(0.0)
        } else {
            0.0
        };
        let closed = h.closed > 0.5 || drum > 0.6;
        let rect = if closed { sh.hand_closed } else { sh.hand_open };
        let gripping = h.closed > 0.5;
        let off = if gripping { 0.1 } else { 0.35 + 0.15 * drum };
        let (lod, fade) = (1.4 * off, 1.0 - 0.3 * off);
        let grip = [165.0, 152.0];
        let wrist_in = [24.0, 152.0];
        let wrist = [
            h.pos[0] - dir[0] * (grip[0] - wrist_in[0]) * s,
            h.pos[1] - dir[1] * (grip[0] - wrist_in[0]) * s,
        ];
        let _ = t;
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

    /// The toy's lamp for a side: as many flames as its strength, burning tall on its turn and banked low on
    /// the other's; the next spout holds a spark that breathes, a flame waiting for a finger to light it.
    pub fn lamp(&mut self, side: Side, strength: u8, lit: bool, t: f64) {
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
        for k in 0..4usize {
            let spark = k == lit_n;
            if k > lit_n {
                break;
            }
            // each spout's tip, on the lamp's own sheet
            let tip = [
                66.0 + 57.0 * k as f64 - sh.lamp[2] * 0.5,
                98.0 - sh.lamp[3] * 0.5,
            ];
            let p = [
                at[0] + (d[0] * tip[0] + e[0] * tip[1]) * s,
                at[1] + (d[1] * tip[0] + e[1] * tip[1]) * s,
            ];
            let flick =
                1.0 + 0.08 * (t * 11.0 + k as f64 * 1.7).sin() + 0.05 * (t * 23.0 + k as f64).sin();
            let tall = if spark {
                0.16 + 0.07 * (t * 2.2).sin()
            } else if lit {
                0.62
            } else {
                0.3
            };
            let fs = tall * self.lamp_tall() / 1.75 / sh.flame[3] * flick;
            self.put(Put {
                rect: sh.flame,
                anchor: [64.0, 114.0],
                at: p,
                dir: d,
                scale: [fs, fs],
                lod: if lit && !spark { 0.3 } else { 1.0 },
                fade: if spark { 0.6 } else { 1.0 },
            });
        }
    }

    /// How tall the lamp stands (points): a board's spacing and three quarters, less where the strip is shallow
    /// (an iPad's), so it stays on the screen.
    fn lamp_tall(&self) -> f64 {
        (1.75 * self.lay.g).min(0.62 * self.lay.strip_depth().max(0.0))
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
                let lit = play.to_move() == Some(side);
                self.lamp(side, play.strength[side.index()], lit, t);
            }
        }
    }
}
