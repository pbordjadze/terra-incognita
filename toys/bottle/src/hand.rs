//! The reader's hand: a note taken out (a new one, or a bottle uncorked), marks drawn on it, the marks of an
//! uncorked bottle drawing themselves again, the note put away or thrown, which shares its link.

use crate::fleet::Kind;
use crate::note::{Leg, Note, Stroke};
use crate::sound::Hit;
use crate::{ink, pitch_of, words, Bottle, Out, PEN};
use toy_kit::gift::Share;
use toy_kit::Ctx;

impl Bottle {
    pub(crate) fn take_out(&mut self, at: (f64, f64), from: Option<usize>, mut note: Note) {
        let leg = note.legs.len() as u8;
        if from.is_none() {
            for s in self.draft.drain(..) {
                note.strokes.push(Stroke { leg, ..s });
            }
        }
        self.out = Some(Out {
            at,
            from,
            note,
            opened: self.t,
            closing: None,
            inked: 0.0,
            played: 0.0,
        });
        self.dirty = true;
    }

    pub(crate) fn uncork(&mut self, ctx: &mut Ctx, i: usize) {
        let b = &self.fleet.bottles[i];
        let at = b.at(self.now);
        let note = b.note.clone();
        self.sound.hit(Hit::Bell, 1174.66, 0.5);
        self.sound.hit(Hit::Bell, 1567.98, 0.3);
        ctx.haptic();
        self.take_out(at, Some(i), note);
    }

    /// The note goes back in its bottle unthrown: a new one's marks kept for next time.
    pub(crate) fn put_away(&mut self) {
        if let Some(o) = self.out.as_mut() {
            if o.from.is_none() {
                self.draft = o.note.strokes.clone();
            }
            o.closing = Some(self.t);
            self.sound.key(2, 0.2);
            self.dirty = true;
        }
    }

    pub(crate) fn throw(&mut self, ctx: &mut Ctx) {
        let Some(o) = self.out.as_mut() else {
            return;
        };
        let Some(sea) = self.sea.as_ref() else {
            return;
        };
        o.closing = Some(self.t);
        let mut note = o.note.clone();
        let at = o.at;
        let from = o.from;
        note.legs.push(Leg {
            lon: at.0,
            lat: at.1,
            t: self.now,
        });
        // the bottle kept here is the one the link carries, its place and time rounded as the link rounds them,
        // so its eddies (seeded by both) take it the same way on the friend's phone as on this one
        let note = Note::read(&note.bytes(), self.now).unwrap_or(note);
        if let Some(i) = from {
            self.fleet.remove(i);
        }
        self.draft.clear();
        if let Some(i) = self.fleet.add(Kind::Mine, note.clone(), sea) {
            self.fleet.ghost(i);
            self.ghost_t = self.t;
            self.splash = Some((self.fleet.bottles[i].at(self.now), self.t));
        }
        self.sound.hit(Hit::Drum, 0.0, 0.9);
        self.sound.hit(Hit::Cymbal, 0.0, 0.6);
        for k in 0..4 {
            self.sound.key(10 - k * 2, 0.3);
        }
        ctx.feel(toy_kit::Haptic::Thud);
        self.share = Some(Share {
            toy: "bottle".into(),
            bytes: note.bytes(),
            words: words::SHARE.into(),
        });
        self.dirty = true;
    }

    pub(crate) fn stroke_down(&mut self, px: [f32; 2]) -> bool {
        let Some(o) = self.out.as_mut() else {
            return false;
        };
        if o.closing.is_some() || !o.note.has_room() {
            return false;
        }
        let Some(p) = self.card.paper(px) else {
            return false;
        };
        let leg = o.note.legs.len() as u8;
        o.note.strokes.push(Stroke {
            leg,
            points: vec![p],
        });
        // what was in the bottle stops drawing itself: all of it shows
        o.inked = f32::MAX;
        self.sound.key(pitch_of(p), 0.4);
        self.dirty = true;
        true
    }

    pub(crate) fn stroke_move(&mut self, px: [f32; 2], path: &mut f32) {
        let Some(o) = self.out.as_mut() else {
            return;
        };
        let Some(p) = self.card.paper([
            px[0].clamp(
                self.card.square[0],
                self.card.square[0] + self.card.square[2],
            ),
            px[1].clamp(
                self.card.square[1],
                self.card.square[1] + self.card.square[2],
            ),
        ]) else {
            return;
        };
        let room = o.note.has_room();
        let Some(s) = o.note.strokes.last_mut() else {
            return;
        };
        let last = *s.points.last().unwrap_or(&p);
        let d = ((p[0] as f32 - last[0] as f32).powi(2) + (p[1] as f32 - last[1] as f32).powi(2))
            .sqrt();
        if d < 3.0 || !room || s.points.len() >= 255 {
            return;
        }
        s.points.push(p);
        *path += d;
        if *path > 28.0 {
            *path = 0.0;
            self.sound.key(pitch_of(p), 0.28);
        }
        self.dirty = true;
    }

    /// The uncorked marks drawing themselves: the head moves on, and plays as it passes.
    pub(crate) fn pen(&mut self, dt: f32) {
        let Some(o) = self.out.as_mut() else {
            return;
        };
        if o.inked == f32::MAX || self.t - o.opened < 0.45 {
            return;
        }
        o.inked += PEN * self.view.ppp as f32 * dt;
        let total = ink::length(&self.card, &o.note.strokes);
        if o.inked >= total {
            o.inked = f32::MAX;
            return;
        }
        if o.inked - o.played > 26.0 * self.view.ppp as f32 {
            o.played = o.inked;
            if let Some(p) = ink::head(&self.card, &o.note.strokes, o.inked) {
                self.sound.key(pitch_of(p), 0.3);
            }
        }
        self.dirty = true;
    }
}
