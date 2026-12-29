//! Every word the toy shows: its one line, its rules, its switches and its museum card.

use toy_kit::info::Exhibit;

pub const DEMO: &str = "Flick the four dice on your side, then slide a piece along.";

pub const RULES: &[&str] = &[
    "The Royal Game of Ur, from the graves at Ur in Iraq, about 2600 BC: seven pieces each race along the board and off it.",
    "Throw four dice and count the white tips up. Land on a rosette and throw again; on the middle one, no one can knock you off.",
    "Land on a piece in the middle row and it goes back to start. A piece leaves only with the exact throw.",
    "The rules are above. Flick the dice; lift a piece to see where it may go. Each side of the table is a player.",
];

pub const SWITCHES: [&str; 3] = [
    "Rosettes throw again",
    "Middle rosette is safe",
    "Exact throw to bear off",
];

pub fn museum() -> Vec<Exhibit> {
    vec![
        Exhibit::look(
            "Lapis lazuli cylinder seal",
            "Grave of Pu-abi, Royal Cemetery of Ur, about 2600 BC",
            "Cut with drill and graver, before the cutting wheel, and rolled across wet clay: its banquet repeats round and round.",
        )
        .see(
            "See it in the British Museum",
            "https://artsandculture.google.com/asset/lapis-lazuli-cylinder-seal/eAGHetPBOwCC5w",
        ),
        Exhibit::sound(
            "Lyre with a bull's head",
            "Grave 789, Royal Cemetery of Ur, about 2450 BC",
            "Gut strings over a wide bridge that buzzes. Here nine strings, tuned by fifths and fourths as Old Babylonian tablets from Ur say.",
        )
        .see(
            "See it in the Penn Museum",
            "https://artsandculture.google.com/asset/lyre-fragment-bull-head/xwFWpRfCWqVzUg",
        ),
        Exhibit::real(
            "The Royal Game of Ur",
            "Royal Cemetery of Ur, 2600 to 2400 BC",
            "Twenty shell squares, five of them rosettes. Irving Finkel found its rules on a tablet written in Babylon in 177 BC.",
        )
        .see(
            "See the board in the British Museum",
            "https://artsandculture.google.com/asset/the-royal-game-of-ur/MwE2MMZNSKiTwQ",
        ),
        Exhibit::place(
            "Ur, Iraq",
            "Tell el-Muqayyar, Dhi Qar",
            "Its ziggurat still stands over the desert that was marsh. A World Heritage site since 2016, with Uruk and Eridu.",
        )
        .see("Read about it at UNESCO", "https://whc.unesco.org/en/list/1481/"),
    ]
}
