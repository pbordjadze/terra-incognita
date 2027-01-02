//! Crickets (a working title): snowy tree crickets on an August night in Medford, Massachusetts, where Amos
//! Dolbear of Tufts heard "all the crickets in a field chirping synchronously, keeping time as if led by the
//! wand of a conductor", and found the rate set by the temperature ("The Cricket as a Thermometer", 1897).
//! The chorus (`chorus.rs`) keeps one beat because each cricket answers its neighbours (Walker, 1969), and
//! slows as the night cools; a thermometer on its post reads the temperature the chorus says.
//!
//! Played round one big screen (`toy_kit::together`, `room.rs`): the screen shows the field, and each phone
//! that joins is a cricket on a leaf, in a colour and mark of its own; a tap chirps, out of the phone. Alone, the field's crickets
//! sing with you: tap to chirp, drag up or down to warm or cool the night.
//!
//! Drawn as Max Fleischer's Stereoptical Process shot its cartoons (Fleischer Studios, New York, 1936):
//! painted cards stood at depth on a platform that pivots a step a frame, lit through turning light wheels
//! (`set.wgsl`), with the characters inked and painted on a cel in front (`cel.rs`), photographed on
//! three-strip Technicolor (`camera.wgsl`).

pub mod cel;
pub mod chorus;
pub mod letters;
pub mod museum;
pub mod pad;
pub mod room;
pub mod sound;
pub mod stage;
mod toy;

pub use toy::Crickets;

/// Medford, Massachusetts (lon, lat): Tufts' hill, where Dolbear taught.
pub const PLACE: (f64, f64) = (-71.1190, 42.4075);
