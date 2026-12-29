//! What a go keeps when the app is put away: which go and river, how late it is, where she sits, what
//! the web has caught this go, and a web if one is up (its bridge, its drop and how it gives). Restored, the go goes on from
//! there; a line in the air isn't kept (she casts again).

use crate::go::Kind;
use crate::play::{Phase, Play};
use crate::silk::{Line, State};
use crate::web::{Sort, Web};

pub fn save(p: &Play) -> String {
    let tally: String = p
        .got
        .iter()
        .map(|s| match s {
            Sort::Mayfly => 'm',
            Sort::Damselfly => 'd',
            Sort::Dragonfly => 'D',
        })
        .collect();
    let mut s = format!(
        "bark2 {} {} {:.4} {:.3} {}",
        p.n,
        p.seed,
        p.light,
        p.perch,
        if tally.is_empty() { "-" } else { &tally }
    );
    if let (Some(w), Some(l), Phase::Build | Phase::Catch) = (&p.web, p.bridge(), p.phase) {
        let kind = match l.state {
            State::Taut(Kind::Branch) => 0,
            State::Taut(Kind::Leafy) => 1,
            _ => 2,
        };
        let e = l.end();
        s.push_str(&format!(
            " {:.3} {:.3} {:.3} {:.3} {:.3} {:.3} {}",
            w.top[0], w.top[1], w.anchor[1], w.slack, e[0], e[1], kind
        ));
    }
    s
}

pub fn restore(saved: &str, on: [bool; 3]) -> Option<Play> {
    let f: Vec<&str> = saved.split_whitespace().collect();
    if f.len() < 6 || f[0] != "bark2" {
        return None;
    }
    let num = |i: usize| {
        f.get(i)
            .and_then(|s| s.parse::<f64>().ok())
            .filter(|x| x.is_finite())
    };
    let n: u32 = f[1].parse().ok().filter(|n| *n < 1000)?;
    let seed: u64 = f[2].parse().ok()?;
    let tally: Vec<Sort> = f[5]
        .chars()
        .filter_map(|c| match c {
            'm' => Some(Sort::Mayfly),
            'd' => Some(Sort::Damselfly),
            'D' => Some(Sort::Dragonfly),
            _ => None,
        })
        .take(Play::wanted(n) - 1)
        .collect();
    let mut p = Play::new(n, seed, tally, on);
    p.light = num(3)?.clamp(0.05, 1.0);
    p.perch = num(4)?.clamp(crate::go::PERCH[0], crate::go::PERCH[1]);
    p.target = p.perch;
    if f.len() >= 13 {
        let v: Option<Vec<f64>> = (6..12).map(num).collect();
        let v = v?;
        let kind = match f[12] {
            "0" => Kind::Branch,
            "1" => Kind::Leafy,
            _ => Kind::Reed,
        };
        let w = p.go.w;
        let top = [v[0].clamp(0.3, w), v[1].clamp(1.0, 20.0)];
        let anchor = [top[0], v[2].clamp(0.0, top[1] - 0.4)];
        let end = [v[4].clamp(0.5, w + 8.0), v[5].clamp(0.0, 25.0)];
        let mut line = Line::new(p.spinneret());
        line.p.clear();
        line.p.push(p.spinneret());
        line.p.push(end);
        line.state = State::Taut(kind);
        p.line = Some(line);
        let mut web = Web::new(top, anchor, v[3].clamp(0.0, 1.0), seed ^ n as u64);
        web.built = 3.0;
        p.web = Some(web);
        let span = (end[0] - p.spinneret()[0]).abs().max(0.5);
        p.u = ((top[0] - p.spinneret()[0]) / span).clamp(0.0, 1.0);
        p.phase = Phase::Catch;
    } else {
        p.line = None;
    }
    p.events.clear();
    Some(p)
}

/// Where the reader should hang the web: over the post nearest the mayflies.
pub fn mark(p: &Play) -> f64 {
    let sw = p.go.swarm;
    p.go.posts
        .iter()
        .map(|q| q.x)
        .min_by(|a, b| (a - sw).abs().total_cmp(&(b - sw).abs()))
        .unwrap_or(sw)
}
