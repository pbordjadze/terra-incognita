//! Where a toy comes from: the style from animation's history it is drawn in (`Style`, credited in one line at
//! the foot of its sheet) and its museum card (`Exhibit`, the sheet's "Where this comes from"). Both are
//! `info`'s, re-exported there.

use crate::info::Rules;

/// One label of a toy's museum card ("Where this comes from", `Toy::museum`): what its look, its sound or the
/// real thing it shows comes from, credited as a museum's wall label is (the work, who made it, where and when,
/// how it was made), with a way to go and see or hear the original for oneself. Nothing of the original is
/// bundled: the link opens in the system's browser, outside the app.
#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub struct Exhibit {
    pub kind: Kind,
    /// The work or the science ("Abstronic"; "Dielectric breakdown").
    pub title: &'static str,
    /// Who, where and when ("Mary Ellen Bute, New York, 1952").
    pub by: &'static str,
    /// One short line on how it was made or what it found.
    pub how: &'static str,
    /// Where to see or hear the original: its words ("Watch it at the Library of Congress") and an https URL.
    pub see: Option<Link>,
    /// Where on the Earth it comes from, for that wing's globe (Terra's halls): where the film was made, where
    /// the instrument or machine came from, where the study was done (`Exhibit::at`), or the toy's own place
    /// (`Exhibit::here`). A place label is always at the toy's own place. The frames never read it.
    #[serde(skip)]
    pub at: Option<Origin>,
}

/// Where a label's work comes from on the Earth.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Origin {
    /// The toy's own place (the label names nowhere else: the phenomenon was studied where it happens).
    Here,
    /// Longitude and latitude, degrees.
    At([f64; 2]),
}

/// What a museum label credits: the toy's look, its sound, or the real thing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Look,
    Sound,
    Real,
    /// The game a toy plays, where it began (chess's chaturanga in India): only traditional games have one.
    Game,
    Place,
}

impl Kind {
    /// The museum's wings, in the order the sheet shows them.
    pub const ALL: [Kind; 5] = [Kind::Look, Kind::Sound, Kind::Real, Kind::Game, Kind::Place];
    /// The wing's name on its door ("Animation", "Sound", "Science", "Games", "Place").
    pub fn wing(self) -> &'static str {
        match self {
            Kind::Look => "Animation",
            Kind::Sound => "Sound",
            Kind::Real => "Science",
            Kind::Game => "Games",
            Kind::Place => "Place",
        }
    }
    /// The wing by its name, in any case ("place").
    pub fn by_wing(name: &str) -> Option<Kind> {
        Kind::ALL
            .into_iter()
            .find(|k| k.wing().eq_ignore_ascii_case(name))
    }
}

/// A link out of the app, opened by the system's browser.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub struct Link {
    pub label: &'static str,
    pub url: &'static str,
}

impl Exhibit {
    fn new(kind: Kind, title: &'static str, by: &'static str, how: &'static str) -> Exhibit {
        Exhibit {
            kind,
            title,
            by,
            how,
            see: None,
            at: (kind == Kind::Place).then_some(Origin::Here),
        }
    }
    /// The film or process the toy's look follows.
    pub fn look(title: &'static str, by: &'static str, how: &'static str) -> Exhibit {
        Exhibit::new(Kind::Look, title, by, how)
    }
    /// The machine or music the toy's sound follows.
    pub fn sound(title: &'static str, by: &'static str, how: &'static str) -> Exhibit {
        Exhibit::new(Kind::Sound, title, by, how)
    }
    /// The real phenomenon and the science or data behind the toy.
    pub fn real(title: &'static str, by: &'static str, how: &'static str) -> Exhibit {
        Exhibit::new(Kind::Real, title, by, how)
    }
    /// The traditional game the toy plays: its name where it began, where and when ("Gupta India, about
    /// 600"), and how it reached us. Give it `.at` where it was first played; a game made up for the toy has none.
    pub fn game(title: &'static str, by: &'static str, how: &'static str) -> Exhibit {
        Exhibit::new(Kind::Game, title, by, how)
    }
    /// Where the real thing is, and when to go and see it for oneself.
    pub fn place(title: &'static str, by: &'static str, how: &'static str) -> Exhibit {
        Exhibit::new(Kind::Place, title, by, how)
    }
    /// Where to go and see or hear it (an https URL).
    pub fn see(mut self, label: &'static str, url: &'static str) -> Exhibit {
        debug_assert!(url.starts_with("https://"), "a museum link is https: {url}");
        self.see = Some(Link { label, url });
        self
    }
    /// Where its work comes from (longitude, latitude in degrees): the city where the film was made, where the
    /// instrument or machine came from, where the study was done. A city is near enough.
    pub fn at(mut self, lon: f64, lat: f64) -> Exhibit {
        debug_assert!(
            (-180.0..=180.0).contains(&lon) && (-90.0..=90.0).contains(&lat),
            "a museum label's place is longitude, latitude: {lon}, {lat}"
        );
        self.at = Some(Origin::At([lon, lat]));
        self
    }
    /// From the toy's own place: the label names nowhere else (a phenomenon studied where it happens).
    pub fn here(mut self) -> Exhibit {
        self.at = Some(Origin::Here);
        self
    }
}

/// The style a toy is drawn in, from the history of animation (`Toy::style`): the film or process it
/// follows, who made it, where and when. Shown as one line at the foot of the sheet's rules.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Style {
    /// The film or process ("BEFLIX", "Growth", "the pinscreen").
    pub name: &'static str,
    /// Who made it ("Ken Knowlton").
    pub maker: &'static str,
    /// Where ("Bell Labs, New Jersey").
    pub place: &'static str,
    pub year: u16,
}

impl Style {
    /// The sheet's line: "Drawn in the style of BEFLIX: Ken Knowlton, Bell Labs, New Jersey, 1963."
    pub fn credit(&self) -> String {
        format!(
            "Drawn in the style of {}: {}, {}, {}.",
            self.name, self.maker, self.place, self.year
        )
    }
    /// The rules with the credit at their foot (under any note of their own).
    pub fn under(&self, mut rules: Rules) -> Rules {
        rules.note = if rules.note.is_empty() {
            self.credit()
        } else {
            format!("{}\n{}", rules.note, self.credit())
        };
        rules
    }
}
