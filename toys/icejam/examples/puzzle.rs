//! The puzzle judged by trying every answer: each time a jam has held a few seconds, every floe at the
//! narrows is blasted in a copy of the spring, and the copy run on, to see which ones free it. Prints, per
//! jam, the candidates (size, its rank by size, the dark lines on it, whether it frees the jam) and, over
//! all the springs, how often the biggest floe is an answer, how often the floe the lines meet in is
//! (the "key" anchor's pick, `Go::keystone`), and how many answers and wrong floes a jam offers.
//!
//!     cd toys && cargo run --release -p icejam --example puzzle -- [springs per go=6] [gos=0,1,2,4] [-v]
use icejam::go::{Go, Phase};

/// Whether blasting floe `i` frees the jam: `secs` on, the jam's hold has stayed below a third for its
/// last second and a half (the pieces of a blast flying apart move the ice for a moment either way).
fn frees(go: &Go, i: usize, secs: f32) -> bool {
    let mut g = go.clone();
    g.ice.crack(i);
    let dt = 1.0 / 60.0;
    let mut t = 0.0;
    let mut loose = 0.0;
    while t < secs {
        g.step(dt);
        t += dt;
        loose = if g.ice.held(&g.river) < 0.35 {
            loose + dt
        } else {
            0.0
        };
    }
    loose >= 1.5
}

#[derive(Default)]
struct Tally {
    picks: [u32; 4],
    jams: u32,
    biggest_right: u32,
    key_right: u32,
    answers: u32,
    wrong: u32,
    decoys: u32,
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let verbose = a.iter().any(|s| s == "-v");
    let springs: u32 = a.get(1).and_then(|s| s.parse().ok()).unwrap_or(6);
    let gos: Vec<u32> = a
        .get(2)
        .map(|s| s.split(',').filter_map(|x| x.parse().ok()).collect())
        .unwrap_or_else(|| vec![0, 1, 2, 4]);
    for number in gos {
        let mut tally = Tally::default();
        for seed in 1..=springs {
            let mut go = Go::new([1.0, 2.17], seed * 17 + 3);
            if number > 0 {
                go.saved = number;
                go.next_spring();
            }
            let dt = 1.0 / 60.0;
            let mut wait = 0.0;
            while go.t < 150.0 && matches!(go.phase, Phase::Drift) {
                go.step(dt);
                go.events.clear();
                let held = go.ice.held(&go.river);
                wait = if held > 0.7 { wait + dt } else { 0.0 };
                if wait < 3.0 || go.charges == 0 || !go.throws.is_empty() {
                    continue;
                }
                wait = 0.0;
                judge(&go, number, seed, verbose, &mut tally);
                // play on as the player the anchor stands for
                if let Some(k) = go.keystone() {
                    go.tap(go.ice.floes[k].p);
                }
            }
        }
        let mut out = String::new();
        for who in ["key", "biggest", "field"] {
            let mut saved = 0;
            let mut taps = 0;
            for seed in 1..=springs {
                let (won, used) = spring(number, seed * 17 + 3, who);
                saved += won as u32;
                taps += used;
            }
            out.push_str(&format!(
                " {who} saves {saved}/{springs} ({:.1} charges)",
                taps as f32 / springs as f32
            ));
        }
        println!("go {number}:{out}");
        let j = tally.jams.max(1) as f32;
        println!(
            "go {number}: {} jams; biggest frees it {:.0}%, the key {:.0}%; answers {:.1}, wrong big floes {:.1}, decoy junctions {:.1} a jam",
            tally.jams,
            100.0 * tally.biggest_right as f32 / j,
            100.0 * tally.key_right as f32 / j,
            tally.answers as f32 / j,
            tally.wrong as f32 / j,
            tally.decoys as f32 / j,
        );
        println!(
            "  heuristics right: load {:.0}% wall {:.0}% both-walls {:.0}% lowest-pan {:.0}%",
            100.0 * tally.picks[0] as f32 / j,
            100.0 * tally.picks[1] as f32 / j,
            100.0 * tally.picks[2] as f32 / j,
            100.0 * tally.picks[3] as f32 / j
        );
    }
}

/// Other ways to read the floe that holds the jam: the most loaded; the most force into the shore; the
/// most force into both the bank and the island; the lowest pan.
fn heuristics(go: &Go, cands: &[usize]) -> [Option<usize>; 4] {
    let nf = go.ice.floes.len();
    let (mut wall, mut bank, mut isle) = (vec![0.0f32; nf], vec![0.0f32; nf], vec![0.0f32; nf]);
    for c in go.ice.contacts.iter().filter(|c| c.b.is_none()) {
        wall[c.a] += c.force;
        if c.at[0] < go.river.center(c.at[1]) {
            bank[c.a] += c.force;
        } else {
            isle[c.a] += c.force;
        }
    }
    let best = |score: &dyn Fn(usize) -> f32| {
        cands
            .iter()
            .copied()
            .filter(|&i| score(i) > 0.0)
            .max_by(|&a, &b| score(a).total_cmp(&score(b)))
    };
    [
        best(&|i| go.ice.floes[i].load),
        best(&|i| wall[i]),
        best(&|i| bank[i].min(isle[i]) + 0.01 * (bank[i] + isle[i])),
        best(&|i| {
            if go.ice.floes[i].pan {
                go.ice.floes[i].p[1]
            } else {
                0.0
            }
        }),
    ]
}

fn judge(go: &Go, number: u32, seed: u32, verbose: bool, tally: &mut Tally) {
    let r = &go.river;
    let n = r.narrows;
    let big = r.floe_r[1] * 1.3;
    let lines = go.lines();
    let mut cands: Vec<usize> = go
        .ice
        .floes
        .iter()
        .enumerate()
        .filter(|(i, f)| {
            !f.stranded && f.p[1] > n - 0.4 && f.p[1] < n + 0.1 && (f.r > big || lines[*i] > 0)
        })
        .map(|(i, _)| i)
        .collect();
    cands.sort_by(|&a, &b| go.ice.floes[b].r.total_cmp(&go.ice.floes[a].r));
    let key = go.keystone();
    tally.jams += 1;
    let picks = heuristics(go, &cands);
    let mut right = vec![];
    if verbose {
        println!(
            "go {number} seed {seed} t {:.1}: level {:.2}",
            go.t, go.level
        );
    }
    for (rank, &i) in cands.iter().enumerate() {
        let f = go.ice.floes[i];
        let ok = frees(go, i, 5.0);
        let on = lines.get(i).copied().unwrap_or(0);
        if ok {
            right.push(i);
            tally.answers += 1;
        } else {
            tally.wrong += 1;
            if on >= 2 {
                tally.decoys += 1;
            }
        }
        if rank == 0 && ok {
            tally.biggest_right += 1;
        }
        if key == Some(i) && ok {
            tally.key_right += 1;
        }
        if verbose {
            println!(
                "  {} {:?} r {:.3} (#{rank}) at {:.2},{:.2} lines {on} {}",
                if key == Some(i) { "KEY" } else { "   " },
                picks
                    .iter()
                    .map(|p| *p == Some(i))
                    .map(|b| b as u8)
                    .collect::<Vec<_>>(),
                f.r,
                f.p[0],
                f.p[1],
                if ok { "FREES" } else { "holds" }
            );
        }
    }
    for (k, p) in picks.iter().enumerate() {
        if p.is_some_and(|p| right.contains(&p)) {
            tally.picks[k] += 1;
        }
    }
}

/// A whole spring played by `who`: "key" taps the floe the lines meet in, "biggest" the biggest floe at
/// the narrows, "field" a big floe at the narrows chosen at random. Whether it was saved, charges used.
fn spring(number: u32, seed: u32, who: &str) -> (bool, u32) {
    let mut go = Go::new([1.0, 2.17], seed);
    if number > 0 {
        go.saved = number;
        go.next_spring();
    }
    let before = go.saved;
    let dt = 1.0 / 60.0;
    let mut wait = 0.0;
    let mut pick = seed;
    while go.t < 170.0 && matches!(go.phase, Phase::Drift) {
        go.step(dt);
        go.events.clear();
        wait = if go.ice.held(&go.river) > 0.7 {
            wait + dt
        } else {
            0.0
        };
        if wait < 3.0 || go.charges == 0 || !go.throws.is_empty() {
            continue;
        }
        wait = 0.0;
        let n = go.river.narrows;
        let mut big: Vec<usize> = go
            .ice
            .floes
            .iter()
            .enumerate()
            .filter(|(_, f)| !f.stranded && f.p[1] > n - 0.4 && f.p[1] < n + 0.1)
            .map(|(i, _)| i)
            .collect();
        big.sort_by(|&a, &b| go.ice.floes[b].r.total_cmp(&go.ice.floes[a].r));
        big.truncate(4);
        let i = match who {
            "key" => go.keystone(),
            "biggest" => big.first().copied(),
            _ => {
                pick = pick.wrapping_mul(1_103_515_245).wrapping_add(12345);
                (!big.is_empty()).then(|| big[(pick >> 16) as usize % big.len()])
            }
        };
        if let Some(i) = i {
            go.tap(go.ice.floes[i].p);
        }
    }
    (go.saved > before, 3 - go.charges)
}
