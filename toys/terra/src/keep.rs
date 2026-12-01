//! What Terra keeps between launches: the Earth as it was left (a toy open is put away on the way out: Terra
//! reopens on the Earth), the toys it already knew (`doors/fresh.rs`), the toys whose demo has played (each
//! plays once, ever), whether the Earth's own demo has been seen, and the reader's reactions and times in each
//! toy (`tally.rs`).

use serde::{Deserialize, Serialize};
use toy_kit::Camera;

use crate::{State, Terra};

#[derive(Serialize, Deserialize)]
struct Saved {
    camera: Camera,
    known: Option<Vec<String>>, // the toys no longer new; None: a save from before the list
    #[serde(default)]
    shown: Vec<String>, // the toys whose demo has played; empty in a save from before: each plays once more
    #[serde(default)]
    introduced: Option<bool>, // None: a save from before, by someone who has used Terra already
    #[serde(default)]
    tally: crate::tally::Tallies, // the reader's reactions and times in each toy (`tally.rs`)
}

impl Terra {
    pub(crate) fn saved(&self) -> Option<String> {
        let camera = self.globe.camera;
        let ids = |set: &std::collections::HashSet<usize>| {
            let mut v: Vec<String> = set
                .iter()
                .map(|&i| self.life.doors[i].id.to_string())
                .collect();
            v.sort();
            v
        };
        serde_json::to_string(&Saved {
            camera: Camera {
                zoom: camera.zoom.min(2.5),
                ..camera
            },
            known: Some(self.life.known()),
            shown: ids(&self.seen),
            introduced: Some(self.introduced),
            tally: self.tally.clone(),
        })
        .ok()
    }

    pub(crate) fn take_back(&mut self, saved: &str) {
        let Ok(s) = serde_json::from_str::<Saved>(saved) else {
            return;
        };
        let new = self.life.know(s.known.as_deref());
        self.introduced = s.introduced.unwrap_or(true);
        self.tally = s.tally;
        self.seen = s
            .shown
            .iter()
            .filter_map(|id| self.life.doors.iter().position(|d| d.id == id))
            .collect();
        if matches!(self.state, State::Atlas) {
            // turned toward a toy an update brought, so its mark is in view
            self.globe.camera = new.map_or(s.camera, |at| Camera::new(at[0], at[1], s.camera.zoom));
        }
    }
}
