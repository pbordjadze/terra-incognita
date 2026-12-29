//! Howl (a working title): the public wolf howls at Algonquin Provincial Park, Ontario (August nights from
//! 1963 until the park ended them in 2022): on the road by a lake at night, a naturalist howls, the crowd
//! holds its breath, and the wolves across the water may answer. Here the wolves are the room's: played
//! round one big screen, each phone is a wolf of the pack on the ridge (hold to howl, slide to bend the
//! note), its howl coming out of that phone, so the room is the chorus. A pack's wolves each keep their
//! own note and bend it, so a few sound like many (`pack.rs`, `voice.rs`); a chorus that sounds like a big
//! pack draws an answer from the pack beyond the far hills, a small one a lone wolf, or nothing.
//!
//! Painted in encaustic as Theodore Ushev painted The Physics of Sorrow (NFB, 2019; `wax.rs`): the ground
//! in gouache and crayon under palm wax, the figures on top in liquid wax, melted with a heat gun and
//! repainted twelve times a second. A phone in the room draws its own wolf in the same wax (`padview.rs`).

pub mod layout;
pub mod mark;
pub mod museum;
pub mod pack;
pub mod pad;
pub mod padview;
pub mod room;
pub mod scene;
pub mod singer;
pub mod sound;
pub mod voice;
pub mod wax;
pub mod wolf;
pub mod words;

mod toy;

use layout::Layout;
use pack::Night;
use pad::Pad;
use sound::Sound;
use toy_kit::together::Role;
use wax::{Strokes, Wax};
use words::Words;

/// Where it is: the public howls' road, Highway 60 through Algonquin Park (lon, lat), by the park's
/// Visitor Centre.
pub const PLACE: (f64, f64) = (-78.40, 45.58);

/// Frames of the film a second (painted on twos at 24), and with Reduce Motion.
const DRAWINGS_HZ: f64 = 12.0;
const STILL_HZ: f64 = 4.0;

pub struct Howl {
    night: Night,
    screen: room::Screen,
    pad: Pad,
    wax: Wax,
    words: Words,
    sound: Sound,
    strokes: Strokes,
    layout: Layout,
    role: Role,
    /// the frame of the film painted last, and whether it waits for the board
    drawing: Option<i64>,
    due: bool,
    /// the ground painted for a phone's view (or the lake's)
    ground_pad: Option<bool>,
    t: f64,
    motion: bool,
    size: [u32; 2],
    /// this device's own finger on the night (alone, or on the big screen)
    finger: Option<u64>,
    loon_at: f64,
    /// the last answer a phone felt, and when it last buzzed for a shared note
    felt_near: f64,
    ppp: f64,
}

fn toy_museum() -> Vec<toy_kit::info::Exhibit> {
    museum::labels()
}

toy_kit::ios_shell!(Howl);
