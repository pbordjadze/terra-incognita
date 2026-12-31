//! Every word the toy shows: the demo's line, the rules, a found bottle's line, the share sheet's words and the
//! museum card (each link fetched first; SOURCES.md quotes what each label says).

use toy_kit::info::Exhibit;

pub const DEMO: &str = "A bottle for a friend. Tap the sea, draw a mark, tap the bottle.";

pub const SHARE: &str = "A bottle, thrown into the Atlantic for you";

pub const RULES: [&str; 3] = [
    "A bottle goes where the sea's surface goes: fast in the Gulf Stream, slow in the middle, parted by eddies. The rules are above.",
    "Where will yours be next month? A friend's link shows it where the real currents have carried it since.",
    "Tap the sea, draw a mark, tap the bottle to throw it. Tap a bottle to uncork it.",
];

fn days(n: f64) -> String {
    let n = n.floor().max(0.0) as i64;
    if n == 1 {
        "1 day".into()
    } else {
        format!("{n} days")
    }
}

/// A number of km with its thousands marked (1,840).
fn km(n: f64) -> String {
    let n = n.round().max(0.0) as i64;
    if n >= 1000 {
        format!("{},{:03}", n / 1000, n % 1000)
    } else {
        n.to_string()
    }
}

/// What a friend is told on opening the link: how long ago it was thrown, how far the sea carried it, or when
/// it came ashore.
pub fn found(ago_days: f64, drifted_km: f64, ashore_after: Option<f64>) -> String {
    if ago_days < 1.0 {
        return "Thrown today. Tap the bottle to uncork it.".into();
    }
    match ashore_after {
        Some(a) => format!(
            "Thrown {} ago. It came ashore after {}. Tap it to uncork it.",
            days(ago_days),
            days(a)
        ),
        None => format!(
            "Thrown {} ago. The sea has carried it {} km. Tap it to uncork it.",
            days(ago_days),
            km(drifted_km)
        ),
    }
}

/// The two lines lettered on the chart beside a found bottle: the days since it was thrown and how far the sea
/// carried it, or how long it floated before it came ashore.
pub fn label(ago_days: f64, drifted_km: f64, ashore_after: Option<f64>) -> [String; 2] {
    match ashore_after {
        Some(a) => ["ashore after".into(), days(a)],
        None => [days(ago_days), format!("{} km", km(drifted_km))],
    }
}

pub fn museum() -> Vec<Exhibit> {
    vec![
        Exhibit::look(
            "The Sinking of the Lusitania",
            "Winsor McCay, New York, 1918",
            "Ink on cels over a held background. The moving sea was a cycle of sixteen drawings.",
        )
        .at(-74.0, 40.71)
        .see(
            "Watch it at the Internet Archive",
            "https://archive.org/details/silent-the-sinking-of-the-lusitania",
        ),
        Exhibit::sound(
            "The photoplayer",
            "American picture palaces, 1910 to 1928",
            "A piano and pipes that played from paper rolls under silent films, the drums and bells pulled by chains.",
        )
        .at(-74.0, 40.71)
        .see("Read about the photoplayer", "https://en.wikipedia.org/wiki/Photoplayer"),
        Exhibit::real(
            "Albert I's floats",
            "The yacht Hirondelle, North Atlantic, 1885 to 1887",
            "He threw casks, copper globes and bottles. 227 came back, from Norway to the Antilles, and charted the currents.",
        )
        .here()
        .see("Read his 1892 paper", "https://zenodo.org/records/2180009"),
        Exhibit::place(
            "Cape Hatteras, North Carolina",
            "Cape Hatteras National Seashore",
            "Climb the lighthouse, the tallest in the United States, and look out over the Graveyard of the Atlantic.",
        )
        .at(-75.53, 35.25)
        .see("Plan a visit", "https://www.nps.gov/caha/index.htm"),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_words_keep_to_their_lengths() {
        assert!(DEMO.len() <= 72);
        assert!(SHARE.len() < 60 && !SHARE.contains('!'));
        for l in RULES {
            assert!(l.len() <= 200 && !l.contains('!'), "{l}");
        }
        assert_eq!(
            found(31.4, 1840.2, None),
            "Thrown 31 days ago. The sea has carried it 1,840 km. Tap it to uncork it."
        );
        assert!(found(212.0, 0.0, Some(1.0)).contains("after 1 day."));
        assert_eq!(
            label(30.2, 1480.4, None),
            ["30 days".to_string(), "1,480 km".into()]
        );
        for e in museum() {
            assert!(e.how.len() <= 160, "{}", e.how);
        }
    }
}
