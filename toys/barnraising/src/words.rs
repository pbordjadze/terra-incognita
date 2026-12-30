//! The toy's words (the narrator's voice): the demo's line, the rules, the switches, the style's credit and
//! the museum's labels. Every fact here is in SOURCES.md.

use crate::game::Rules;
use crate::play::Play;
use crate::Barn;
use toy_kit::info::{self, Exhibit, Stroke};

/// The rules, as the sheet's switches (they name the rule).
pub const RULES: [&str; 3] = [
    "Heave on the call",
    "Braces keep it square",
    "Pegs lock the joints",
];

/// The rules with switch `i` set.
pub fn set(play: &Play, i: usize, on: bool) -> Rules {
    let mut r = play.rules;
    match i {
        0 => r.call = on,
        1 => r.braces = on,
        2 => r.pegs = on,
        _ => {}
    }
    r
}

pub fn demo(barn: &Barn) -> Option<info::Demo> {
    let (peg, sky) = barn.demo_points();
    Some(info::Demo::new(
        "Tap as he calls to lift. Tap a peg to pin it.",
        vec![
            Stroke::tap(0.4, sky),
            Stroke::tap(1.4, sky),
            Stroke::tap(2.4, sky),
            Stroke::tap(3.4, peg),
        ],
    ))
}

pub fn rules() -> info::Rules {
    info::Rules::lines(&[
        "In Lancaster County a barn's frame goes up in a day, bent by bent, by many hands.",
        "Why does one man call? So both sides push at once. Pushed up faster on one side, a bent twists and slips back.",
        "The rules are above. Which would you switch off?",
        "Tap as he calls to lift your crew's side. Tap a peg to pin it. A friend's crew comes by buggy.",
    ])
}

pub fn style() -> info::Style {
    info::Style {
        name: "the Phasmatrope",
        maker: "Henry Renno Heyl",
        place: "Philadelphia",
        year: 1870,
    }
}

pub fn museum() -> Vec<Exhibit> {
    vec![
        Exhibit::look(
            "The Phasmatrope",
            "Henry Renno Heyl, Academy of Music, Philadelphia, February 5, 1870",
            "Posed photographs on wet plates, printed on thin glass and brought one by one into a lantern's beam. Heyl waltzed in it.",
        )
        .see("Read Heyl's account", "https://en.wikisource.org/wiki/Page:Popular_Science_Monthly_Volume_53.djvu/440"),
        Exhibit::sound(
            "The ratchet and pawl",
            "Heyl's wheel, with an orchestra playing the waltz",
            "A bar moved the wheel a picture at a time and worked the shutter. Here the click is the wheel's, and the music is the work.",
        )
        .see("Read about the shutter", "https://en.wikisource.org/wiki/Page:Popular_Science_Monthly_Volume_53.djvu/441"),
        Exhibit::real(
            "Raising the Barn",
            "Victor C. Dieffenbach, near Jonestown, Pennsylvania, 1955",
            "A dozen men lift the bent, the pikers push it up on twelve-foot poles, ropes keep it from going over. Then the plumb line.",
        )
        .see("Read his notes", "https://digitalcommons.ursinus.edu/shoemaker_documents/233"),
        Exhibit::place(
            "Lancaster County, Pennsylvania",
            "Landis Valley Village & Farm Museum, Lancaster",
            "Raisings aren't held for visitors. The State's museum of Pennsylvania German farming is open to them.",
        )
        .see("Visit Landis Valley", "https://www.landisvalleymuseum.org/"),
    ]
}
