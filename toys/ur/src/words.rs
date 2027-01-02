//! Every word the toy shows: its one line, its rules, its switches and its museum card.

use toy_kit::info::Exhibit;

pub const DEMO: &str = "Flick your four dice at the board, then slide a piece on.";

pub const RULES: &[&str] = &[
    "From Ur's royal graves: race seven pieces round and off; each one off rolls your seal a figure on, and seven wins.",
    "Flick the dice; count white tips up. None passes the turn. A rosette throws again.",
    "In the middle lane, landing on the other's piece sends it back, unless it is on the rosette.",
    "The seated man on a clay tag is the toy, playing that end: tap him and he plays harder. Touch his end to play it yourself. The rules are above.",
];

pub const SWITCHES: [&str; 3] = [
    "Rosettes throw again",
    "Middle rosette is safe",
    "Exact throw to bear off",
];

/// The museum card (`Toy::museum`), and where each label comes from for its wing's globe in Terra.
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
        )
        // cut for Pu-abi's grave at Ur, the toy's own place
        .here(),
        Exhibit::sound(
            "Lyre with a bull's head",
            "Grave 789, the King's Grave, Royal Cemetery of Ur, about 2450 BC",
            "Gut strings over a wide bridge that buzzes. Here nine strings, tuned by fifths and fourths as later Babylonian tablets say.",
        )
        .see(
            "See it in the Penn Museum",
            "https://artsandculture.google.com/asset/lyre-fragment-bull-head/xwFWpRfCWqVzUg",
        )
        // from the King's Grave at Ur, the toy's own place
        .here(),
        Exhibit::real(
            "The Royal Game of Ur",
            "Royal Cemetery of Ur, 2600 to 2400 BC",
            "Twenty shell squares, five of them rosettes. Irving Finkel found its rules on a tablet written in Babylon in 177 BC.",
        )
        .see(
            "See the board in the British Museum",
            "https://artsandculture.google.com/asset/the-royal-game-of-ur/MwE2MMZNSKiTwQ",
        )
        // found in the Royal Cemetery at Ur, the toy's own place
        .here(),
        Exhibit::place(
            "Ur, Iraq",
            "Tell el-Muqayyar, Dhi Qar",
            "Its ziggurat still stands over the desert that was marsh. A World Heritage site since 2016, with Uruk and Eridu.",
        )
        .see("Read about it at UNESCO", "https://whc.unesco.org/en/list/1481/"),
    ]
}
