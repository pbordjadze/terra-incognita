//! The reader's touch: a finger on the manipulator (the machine's model at hand height, in the bottom of the
//! picture) or on the machine itself turns the piece it took, the model at once under the finger and the
//! machine after it on its ropes; a tap on a wing moves it a notch, a tap on the beam finishes the signal or
//! puts it back to work.

use crate::scene::{self, Seen};
use crate::{ai, sig, Chappe, FINGERS, TAP_PT};
use std::f32::consts::{PI, TAU};
use toy_kit::{Phase, PointerEvent};

/// How fast the manipulator's pieces go to where they are set, once no finger holds them (radians a second).
const HAND_TURN: f32 = 16.0;

pub(crate) struct Finger {
    pub id: u64,
    pub piece: usize,
    /// Whether it took the manipulator (else the machine above).
    pub hand: bool,
    pub down: [f32; 2],
    pub moved: bool,
}

impl Chappe {
    pub(crate) fn own(&self) -> Seen {
        self.at.seen(self.mine())[0]
    }

    /// The piece under `q`, on the manipulator first, then on the machine.
    fn take_at(&self, q: [f32; 2], slack: f32) -> Option<(usize, bool)> {
        let hand = self.at.hand(self.mine());
        if let Some(p) = scene::piece_at(&hand, self.hand, q, slack) {
            return Some((p, true));
        }
        let ang = self.world.towers[self.mine()].ang;
        scene::piece_at(&self.own(), ang, q, slack).map(|p| (p, false))
    }

    /// The angle a finger at `q` gives a piece: the beam's from the horizontal, a wing's from the beam.
    fn angle_at(&self, piece: usize, hand: bool, q: [f32; 2]) -> f32 {
        let (s, ang) = if hand {
            (self.at.hand(self.mine()), self.hand)
        } else {
            (self.own(), self.world.towers[self.mine()].ang)
        };
        if piece == 0 {
            return scene::angle(s.pivot, q).rem_euclid(PI);
        }
        let k = scene::pieces(&s, ang);
        let (o, base) = if piece == 1 {
            (k.left, ang[0] + PI)
        } else {
            (k.right, ang[0])
        };
        let a = scene::angle(o, q);
        let rel = if piece == 1 { base - a } else { a - base };
        rel.rem_euclid(TAU)
    }

    fn touch_piece(&mut self, piece: usize, hand: bool, q: [f32; 2]) {
        let a = self.angle_at(piece, hand, q);
        self.held[piece] = Some(a);
        let t = self.mine();
        let pos = if piece == 0 {
            sig::nearest_reg(a)
        } else {
            sig::nearest_wing(a)
        };
        self.world.set_piece(t, piece, pos);
    }

    fn tap_piece(&mut self, piece: usize) {
        let t = self.mine();
        let w = self.world.towers[t].want;
        match piece {
            0 => self.world.tap_beam(t),
            1 => self.world.set_piece(t, 1, w.l % sig::POSITIONS + 1),
            _ => self.world.set_piece(t, 2, w.r % sig::POSITIONS + 1),
        }
    }

    pub(crate) fn press(&mut self, e: PointerEvent) {
        let k = self.ppp as f32;
        let q = [e.x as f32 * k, e.y as f32 * k];
        match e.phase {
            Phase::Down => {
                if self.fingers.len() >= FINGERS || self.fingers.iter().any(|f| f.id == e.id) {
                    return;
                }
                if let Some((piece, hand)) = self.take_at(q, 30.0 * k) {
                    self.touched = e.t;
                    let m = self.mine();
                    self.world.towers[m].ai = ai::Ai::default();
                    self.fingers.push(Finger {
                        id: e.id,
                        piece,
                        hand,
                        down: q,
                        moved: false,
                    });
                }
            }
            Phase::Move => {
                let Some(i) = self.fingers.iter().position(|f| f.id == e.id) else {
                    return;
                };
                if scene::dist(self.fingers[i].down, q) > TAP_PT * k {
                    self.fingers[i].moved = true;
                }
                if self.fingers[i].moved {
                    self.touched = e.t;
                    let (piece, hand) = (self.fingers[i].piece, self.fingers[i].hand);
                    self.touch_piece(piece, hand, q);
                }
            }
            Phase::Up | Phase::Cancel => {
                let Some(i) = self.fingers.iter().position(|f| f.id == e.id) else {
                    return;
                };
                let f = self.fingers.swap_remove(i);
                self.touched = e.t;
                if e.phase == Phase::Up && !f.moved {
                    self.tap_piece(f.piece);
                } else if e.phase == Phase::Up {
                    self.touch_piece(f.piece, f.hand, q);
                }
                if !self.fingers.iter().any(|g| g.piece == f.piece) {
                    self.held[f.piece] = None;
                }
            }
        }
    }

    /// The manipulator's pieces this frame: under a finger where it holds one, else turning quickly to
    /// where the reader's station is set.
    pub(crate) fn move_hand(&mut self, dt: f32) {
        let want = self.world.towers[self.mine()].want.angles();
        for k in 0..3 {
            let p = if k == 0 { PI } else { TAU };
            let to = self.held[k].unwrap_or(want[k]);
            let d = sig::turn(self.hand[k], to, p);
            let step = HAND_TURN * dt;
            self.hand[k] = if d.abs() <= step {
                to.rem_euclid(p)
            } else {
                (self.hand[k] + d.signum() * step).rem_euclid(p)
            };
        }
    }
}
