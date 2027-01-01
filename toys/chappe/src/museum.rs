//! The words: the rules on the sheet and the museum's labels (every fact from SOURCES.md).

use toy_kit::info::Exhibit;

pub const RULES: &[&str] = &[
    "Lille to Paris, 1794: each tower copies the one before it, by telescope. Who reads the news?",
    "No one. Only Lille and Paris hold the code. The rules are above: what if mist no longer hid the towers?",
    "Copy the tower before you with the small arms below, then tap the beam.",
];

pub fn museum() -> Vec<Exhibit> {
    vec![
        Exhibit::look(
            "The Diorama",
            "Louis Daguerre and Charles-Marie Bouton, Paris, 1822",
            "One cloth painted on both faces. Lit from the front it was day; as the light moved behind, night came through.",
        ).at(2.35, 48.86)
        .see("Read Daguerre's own account", "https://archive.org/details/historiqueetdesc00dagu"),
        Exhibit::sound(
            "The serinette",
            "a small barrel organ, eastern France, from the first half of the 1700s",
            "A crank turns a pinned barrel and ten small pipes play, to teach canaries their tunes. Here each signal is two of its notes.",
        ).at(6.13, 48.30)
        .see("Read about the serinette", "https://en.wikipedia.org/wiki/Serinette"),
        Exhibit::real(
            "The Chappe telegraph",
            "Lille to Paris, 1794",
            "About fifteen towers over 230 km. On 15 August 1794 it brought Paris the news that Le Quesnoy was retaken, about an hour after.",
        ).here()
        .see("Read about the telegraph", "https://en.wikipedia.org/wiki/Chappe_telegraph"),
        Exhibit::place(
            "Montmartre",
            "Saint-Pierre de Montmartre, Paris",
            "The line's first station out of Paris stood on this church. Walk up the hill; a street there is named for Chappe.",
        )
        .see("Read about Paris's stations", "https://www.unjourdeplusaparis.com/?p=8637"),
    ]
}
