//! Pebbles (a working title): the Adélie penguins of Cape Royds, Ross Island, building their nests of
//! stones, a party game for three or more round one phone or iPad. Each player has a nest at their edge
//! of the screen and the bird on it (`colony.rs`, `play.rs`): drag from your side to a loose stone or a
//! rival's nest and your bird goes for it, one stone in its bill; hold a finger on your nest and the bird
//! watches it and fights off thieves; lift it and the bird dozes, its head turned away. A nest left alone
//! gives up its stones every time. At the end of a round the snow melts, the water rises over the low
//! nests, and the highest stays dry: its bird stands up in the ecstatic display. Nobody playing, the
//! colony plays itself; a finger on any side joins (`game.rs`).
//!
//! It is laid out in stones as Jan Švankmajer made *A Game with Stones* (Studio A, Linz, 1965): real
//! pebbles on a table under a camera, moved by hand between exposures, figures made of stones, in black
//! and white. Every stone here is a small solid on the table (`set.rs`), moved a drawing at a time
//! (`scene.rs`), the penguins laid out of stones part by part (`figure.rs`), photographed by the camera
//! over the table (`camera.wgsl`). The sound is a xylophone and a music box (`sound.rs`).

pub mod colony;
pub mod figure;
pub mod game;
pub mod play;
pub mod rng;
pub mod scene;
pub mod set;
pub mod sound;
mod toy;

pub use toy::Pebbles;

/// Where it is: the Adélie colony at Cape Royds, Ross Island, Antarctica (lon, lat).
pub const PLACE: (f64, f64) = (166.1683, -77.5533);

/// The museum card (`Toy::museum`), and where each label comes from for its wing's globe in Terra.
pub fn museum() -> Vec<toy_kit::info::Exhibit> {
    use toy_kit::info::Exhibit;
    vec![
        Exhibit::look(
            "A Game with Stones",
            "Jan Švankmajer, Studio A, Linz, 1965",
            "Real stones moved by hand a frame at a time, black and white ones, laid into patterns, figures and faces.",
        )
        .at(14.29, 48.31)
        .see("Read about it", "https://en.wikipedia.org/wiki/A_Game_with_Stones"),
        Exhibit::sound(
            "A xylophone and a music box",
            "The film's score",
            "A pinned cylinder plucks a steel comb as the spring runs down. Here each stone laid on a nest strikes a bar.",
        )
        .at(14.29, 48.31)
        .see("Read about the music box", "https://en.wikipedia.org/wiki/Music_box"),
        Exhibit::real(
            "Maintenance of nest quality in Adélie penguins",
            "Morandini, Dugger, Lescroël, Schmidt and Ballard, Polar Biology, 2021",
            "They watched thieves at Cape Royds and Cape Crozier. With no bird on a nest, nothing stops a thief. An owner at home drives thieves off with threats, pecks and flipper blows, but nests at the colony's edge are raided most and lose most.",
        )
        .here()
        .see("Read the paper", "https://par.nsf.gov/servlets/purl/10278376"),
        Exhibit::place(
            "Cape Royds, Ross Island, Antarctica",
            "The southernmost Adélie colony known",
            "About 3,000 pairs nest beside the hut Shackleton's party wintered in, in 1908. The cape is a protected area.",
        )
        .see("Read about it", "https://en.wikipedia.org/wiki/Cape_Royds"),
    ]
}
