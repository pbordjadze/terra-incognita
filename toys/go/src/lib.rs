//! Go (a working title): the game of go by the Japanese rules, at Jakkō-ji in Kyoto, the temple whose
//! sub-temple Honinbo gave Japan's first go house its name. A kaya board lies flat between two players
//! (`toy_kit::seats`), each with a bowl of stones by their own edge and its lid for prisoners; a touch
//! lifts a stone and sets it on a point with a click. Alone, the computer plays the other side (a Monte
//! Carlo tree search, `engine/`); before any touch it plays itself, two cut-out arms reaching across.
//! The rules are a pure module (`game/`); the table's life is `table.rs`; it is drawn as Yasuji Murata's
//! kirigami cut-outs were shot (`cut.rs`, `scene.rs`, `camera.rs`), and heard close (`sound.rs`).

pub mod camera;
pub mod count;
pub mod cut;
pub mod engine;
pub mod game;
pub mod hand;
pub mod keep;
pub mod layout;
pub mod scene;
mod scene_count;
pub mod sound;
pub mod table;
mod toy;
mod toy_museum;

pub use toy::Go;

/// The museum card (`Toy::museum`), for the wings' globes in Terra.
pub fn museum() -> Vec<toy_kit::info::Exhibit> {
    toy_museum::exhibits()
}

/// Jakkō-ji, on Niōmon-dōri in Sakyō-ku, Kyoto (lon, lat; OpenStreetMap's).
pub const PLACE: (f64, f64) = (135.7774, 35.0112);

toy_kit::ios_shell!(Go);
