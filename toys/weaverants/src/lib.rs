//! Weaver Ants (a working title): green tree ants (*Oecophylla smaragdina*) in the Daintree, Queensland,
//! folding leaves into a nest. Close on one seam: the ants pull a leaf's edge toward its neighbour's, in
//! chains where the gap is wider than one ant, each gripping the waist of the one in front; the leaf comes
//! only when enough pull at once, holds what they gain, and springs back when too few pull; shut, larvae
//! carried along it spin the silk that holds it; three seams make a nest, before the rain (`sim.rs`).
//!
//! Played round one big screen (toy-kit `together_screen.rs`): the screen shows the seam and keeps the
//! nest; every phone that scans its code is one ant in a chain, held and pulled down in the hand, its pull
//! felt and heard there (`room.rs`, `pad.rs`). Alone it is whole: the colony pulls, and a finger is one more.
//!
//! Drawn as Harry Julius made *Cartoons of the Moment* for the Australasian Gazette (Sydney, 1915–16): white
//! cut-outs on a dark board, filled in by the artist's hand as the camera watches, moved only in their
//! jointed parts and laid down again by hand for each exposure, a frame at a time; the print coloured by
//! hand (`stand.rs`, `hand.rs`, `chalk.rs`, `ant.rs`, `scene.rs`, `camera.rs`, `dye.rs`). The sound is the picture palace's
//! piano and strings (`sound.rs`, `music.rs`).

pub mod ant;
pub mod camera;
pub mod chalk;
pub mod dye;
pub mod finale;
pub mod hand;
pub mod marks;
pub mod music;
pub mod pad;
mod padsound;
pub mod plan;
pub mod room;
pub mod scene;
pub mod shows;
pub mod sim;
pub mod sound;
pub mod stand;

mod toy;

pub use toy::{museum, WeaverAnts};

/// Where it is: the Daintree, by Cape Tribulation (lon, lat).
pub const PLACE: (f64, f64) = (145.42, -16.17);

toy_kit::ios_shell!(WeaverAnts);
