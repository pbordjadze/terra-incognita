//! The toy's words (the demo, the rules, the style's credit, the museum's labels) and its saved state.

use crate::sim::{World, LAYER, MAX_LAYERS, MAX_VENTS, SPAN};
use toy_kit::info::{Demo, Exhibit, Rules, Stroke, Style};

/// Where the demo's finger holds the snow (world m): between the opening's vents, so a new one opens.
pub const DEMO_AT: [f64; 2] = [-1.2, -0.6];

pub fn demo(at: [f64; 2]) -> Demo {
    Demo::new(
        "Hold the snow and its steam freezes into a tower.",
        vec![Stroke::hold(0.5, 3.5, at)],
    )
}

pub fn rules() -> Rules {
    Rules::lines(&[
        "High on Mount Erebus, in Antarctica, the volcano's warm gas melts caves in the ice under the snow.",
        "What builds towers of ice on a volcano? Its steam, freezing as it meets the air, layer on layer, most 6 to 10 m tall, until they fall. Here months pass in seconds.",
        "The rules are above.",
        "Hold the snow to open a vent. Tap the sky and the lava lake bursts. Drag across it for wind.",
    ])
}

pub fn style() -> Style {
    Style {
        name: "The Frog, the Dog and the Devil",
        maker: "Bob Stenhouse",
        place: "Wellington",
        year: 1986,
    }
}

pub fn museum() -> Vec<Exhibit> {
    vec![
        Exhibit::look(
            "The Frog, the Dog and the Devil",
            "Bob Stenhouse, National Film Unit, Wellington, 1986",
            "Every frame is many exposures through mattes on a 35 mm camera, up to 35 passes. That is where its glow comes from.",
        )
        .see(
            "Watch it at NZ On Screen",
            "https://www.nzonscreen.com/title/the-frog-the-dog-and-the-devil-1986",
        ),
        Exhibit::sound(
            "Fairlight CMI",
            "Fairlight Instruments, Sydney, 1979",
            "An early sampler: eight voices of 8-bit sound. Here it plays samples made in code: steam, ice and a boom.",
        )
        .see(
            "See one at the Computer History Museum",
            "https://www.computerhistory.org/collections/catalog/102642918",
        ),
        Exhibit::real(
            "Fumarolic ice towers on Mount Erebus",
            "G. Holdsworth and F. C. Ugolini, Journal of Glaciology, 1965",
            "The towers form as the vents' vapour freezes. Most are 6 to 10 m high, and some are open at the crest.",
        )
        .see(
            "Read the letter",
            "https://www.cambridge.org/core/product/84E2CB5FB87115E72E284ACD58595E45/core-reader",
        ),
        Exhibit::place(
            "Mount Erebus, Ross Island, Antarctica",
            "3,792 m, about 35 km from Scott Base and McMurdo Station",
            "The southernmost active volcano on Earth. Its lava lake has stood open in the crater since at least the early 1970s.",
        )
        .see("Read about it", "https://en.wikipedia.org/wiki/Mount_Erebus"),
    ]
}

/// The vents as "x base height" each, then the wind.
pub fn save(w: &World) -> String {
    let mut s = String::new();
    for v in w.vents.iter().filter(|v| !v.dying) {
        s.push_str(&format!(
            "{:.3} {:.3} {:.3} ",
            v.x,
            v.base,
            v.tower.height()
        ));
    }
    s.push_str(&format!("{:.3}", w.wind_to));
    s
}

/// Puts back what `save` wrote; anything else leaves the toy as it is.
pub fn restore(w: &mut World, saved: &str) {
    let v: Vec<f64> = saved
        .split_whitespace()
        .filter_map(|s| s.parse().ok())
        .filter(|x: &f64| x.is_finite())
        .collect();
    if v.is_empty() || v.len() % 3 != 1 || v.len() / 3 > MAX_VENTS {
        return;
    }
    let mut fresh = World::new(11);
    fresh.vents.clear();
    for c in v[..v.len() - 1].chunks(3) {
        let i = fresh.warm(c[0].clamp(-SPAN, SPAN));
        let vent = &mut fresh.vents[i];
        vent.push = 0.0;
        vent.base = c[1].clamp(0.2, 0.9);
        vent.flux = vent.base;
        let layers = (c[2] / LAYER).round().clamp(0.0, MAX_LAYERS as f64) as usize;
        vent.tower.fall_at = vent.tower.fall_at.max(layers as f64 * LAYER + 0.5);
        fresh.grow(i, layers);
    }
    fresh.blow(v[v.len() - 1]);
    fresh.events.clear();
    fresh.on = w.on;
    *w = fresh;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::FALL;

    #[test]
    fn what_it_saves_comes_back_the_same_even_past_the_fall() {
        let mut w = World::new(2);
        w.on[FALL] = false;
        for _ in 0..(40 * 60) {
            w.step(1.0 / 60.0);
        }
        let saved = save(&w);
        let mut back = World::new(7);
        back.on = w.on;
        restore(&mut back, &saved);
        assert_eq!(save(&back), saved);
    }
}
