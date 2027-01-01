//! Terra's side of the wings' globes: the frame's switch between them (`Chrome::halls`), offered on the bare
//! Earth, and a pick from it.

use toy_kit::chrome::Halls;
use toy_kit::info::Kind;
use toy_kit::sound::{pentatonic, Note};

use crate::{State, Terra};

impl Terra {
    /// The switch, while the Earth is bare: no toy open, no card up.
    pub(crate) fn halls_offer(&self) -> Option<Halls> {
        let bare = matches!(self.state, State::Atlas) && self.card.is_none_or(|c| c.gone.is_some());
        bare.then(|| {
            // a wing no light has a place in (Games, before any traditional game is on the globe) isn't offered
            let mut h = Halls::all(self.life.halls.picked());
            h.wings.retain(|w| self.life.lit_in(w.kind));
            h
        })
    }

    /// Into wing `kind`'s Earth: it dissolves in as every light travels to its place there.
    pub(crate) fn go_hall(&mut self, kind: Kind) {
        // (a wing no light has a place in isn't offered, and a pick of one is ignored)
        if matches!(self.state, State::Atlas) && self.life.lit_in(kind) {
            // (a fan's spokes are of one place, which a wing scatters or empties)
            self.life.close_fan();
            self.life.halls.go(kind, self.t, self.reduce_motion);
        }
    }
}

impl Terra {
    /// As each light lands in its new place, its note, in the wing's own timbre: Animation a bright pluck (a
    /// cartoon's xylophone), Sound a bell, Science a pure glass tone, Place the Earth's own; only lights in view,
    /// quietly, panned where they are.
    pub(crate) fn halls_step(&mut self, t: f64) {
        self.life.halls.step(t, self.reduce_motion);
        let n = self.life.doors.len();
        let landed = self.life.halls.landing(t, n);
        let w = self.globe.view().width as f64 / self.globe.view().ppp;
        let bright = match self.life.halls.kind {
            Kind::Look => 3.0,
            Kind::Sound => 1.2,
            Kind::Real => 0.0,
            Kind::Game => 2.0,
            Kind::Place => 0.9,
        };
        for i in landed.into_iter().take(16) {
            let (p, facing) = self.life.spot(&self.globe, i);
            if facing < 0.3 {
                continue;
            }
            self.bells.strike(Note {
                freq: pentatonic(392.0, self.life.doors[i].degree),
                amp: 0.05,
                decay: if bright > 2.0 { 0.9 } else { 2.4 },
                pan: ((p[0] / w.max(1.0)) * 2.0 - 1.0).clamp(-0.8, 0.8) as f32,
                bright,
            });
        }
    }
}
