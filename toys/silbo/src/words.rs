//! Spanish as La Gomera whistles it: a word's spelling made into the line of one pitch the whistle follows.
//!
//! The rules (SOURCES.md): Silbo keeps Spanish but whistles it on one pitch between about 1 and 3 kHz. The
//! vowels are heights of that pitch, high for i and e, low for a, o and u (Trujillo, 1978: two whistled
//! vowels; later studies hear up to five, so here i sits above e and a above o and u, after the spoken second
//! formant the whistle tracks). The consonants are what happens between the vowels: four kinds, a high or a
//! low bend, each either continuous or broken (the whistle stops). Which consonant is which kind is
//! Wikipedia's table after Trujillo. The durations, the shape of each bend and how far it reaches are ours.
//!
//! A track is the pitch sampled `RATE` times a second, 0 (1 kHz) to 1 (3 kHz), `SILENT` where the whistle
//! stops.

/// Samples a second, in every track.
pub const RATE: f32 = 50.0;
/// The longest track (samples): eight seconds.
pub const MAX: usize = 400;
/// A sample where nothing is whistled.
pub const SILENT: f32 = -1.0;

/// A word on the cards: the Spanish and its English, and how hard it is (0: one syllable; 3: two words).
#[derive(Clone, Copy, Debug)]
pub struct Word {
    pub es: &'static str,
    pub en: &'static str,
    pub tier: u8,
}

const fn w(es: &'static str, en: &'static str, tier: u8) -> Word {
    Word { es, en, tier }
}

/// What a shepherd on La Gomera might whistle across: the flock, the day, the house, the weather.
pub const WORDS: &[Word] = &[
    w("sí", "yes", 0),
    w("no", "no", 0),
    w("ven", "come", 0),
    w("pan", "bread", 0),
    w("sol", "sun", 0),
    w("mar", "sea", 0),
    w("luz", "light", 0),
    w("sal", "salt", 0),
    w("tú", "you", 0),
    w("mil", "thousand", 0),
    w("agua", "water", 1),
    w("cabra", "goat", 1),
    w("leche", "milk", 1),
    w("queso", "cheese", 1),
    w("perro", "dog", 1),
    w("casa", "house", 1),
    w("lluvia", "rain", 1),
    w("vino", "wine", 1),
    w("noche", "night", 1),
    w("mira", "look", 1),
    w("sube", "come up", 1),
    w("baja", "come down", 1),
    w("dime", "tell me", 1),
    w("pino", "pine", 1),
    w("fuego", "fire", 1),
    w("luna", "moon", 1),
    w("niño", "child", 1),
    w("oveja", "sheep", 2),
    w("cabrito", "kid", 2),
    w("camino", "path", 2),
    w("mañana", "tomorrow", 2),
    w("comida", "food", 2),
    w("barranco", "ravine", 2),
    w("cuidado", "careful", 2),
    w("palmera", "palm tree", 2),
    w("escuela", "school", 2),
    w("tomate", "tomato", 2),
    w("miel", "honey", 0),
    w("ven acá", "come here", 3),
    w("sube ya", "come up now", 3),
    w("las cabras", "the goats", 3),
    w("buenos días", "good morning", 3),
    w("qué tal", "how are you", 3),
    w("mucha agua", "lots of water", 3),
    w("la vaca", "the cow", 3),
    w("sí, señor", "yes, sir", 3),
];

/// The four kinds of whistled consonant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Class {
    /// l, ll, n, ñ, r, rr, d, y: the line bends up and goes on
    HighOn,
    /// ch, t, s (and z and c before e or i, which La Gomera says as s): it bends up and stops
    HighBreak,
    /// g, b, v, m, j, f: it bends down and goes on
    LowOn,
    /// k, c, qu, p: it bends down and stops
    LowBreak,
}

/// A sound of the word, in order.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ph {
    V { v: char, stress: bool },
    C(Class),
    Gap,
}

fn plain(c: char) -> (char, bool) {
    match c {
        'á' => ('a', true),
        'é' => ('e', true),
        'í' => ('i', true),
        'ó' => ('o', true),
        'ú' => ('u', true),
        'ü' => ('u', false),
        c => (c, false),
    }
}

fn is_vowel(c: char) -> bool {
    matches!(plain(c).0, 'a' | 'e' | 'i' | 'o' | 'u')
}

/// A word's sounds from its spelling.
pub fn sounds(word: &str) -> Vec<Ph> {
    let mut out = Vec::new();
    for (k, part) in word.split(' ').enumerate() {
        if k > 0 {
            out.push(Ph::Gap);
        }
        let mut one = sounds_of(part);
        stress(&mut one);
        out.extend(one);
    }
    out
}

fn sounds_of(word: &str) -> Vec<Ph> {
    let c: Vec<char> = word
        .chars()
        .flat_map(char::to_lowercase)
        .filter(|c| c.is_alphabetic())
        .collect();
    let at = |i: usize| c.get(i).copied().unwrap_or(' ');
    let front = |i: usize| matches!(plain(at(i)).0, 'e' | 'i');
    let mut out = Vec::new();
    let mut i = 0;
    while i < c.len() {
        let ch = c[i];
        let mut skip = 1;
        let ph = if is_vowel(ch) {
            let (v, s) = plain(ch);
            Some(Ph::V { v, stress: s })
        } else if ch == 'y' {
            // a y before a vowel is a consonant, else the vowel i
            Some(if is_vowel(at(i + 1)) {
                Ph::C(Class::HighOn)
            } else {
                Ph::V {
                    v: 'i',
                    stress: false,
                }
            })
        } else if ch == 'x' {
            out.push(Ph::C(Class::LowBreak));
            Some(Ph::C(Class::HighBreak))
        } else {
            let (class, n) = consonant(ch, at(i + 1), front(i + 1), front(i + 2));
            skip = n;
            class.map(Ph::C)
        };
        out.extend(ph);
        i += skip;
    }
    out
}

/// A consonant's whistle from its letter and the next two (whether each is e or i): its class, if it has
/// one (h is silent), and how many letters it takes.
fn consonant(ch: char, next: char, front1: bool, front2: bool) -> (Option<Class>, usize) {
    use Class::*;
    match ch {
        'c' if next == 'h' => (Some(HighBreak), 2),
        'c' if front1 => (Some(HighBreak), 1),
        'c' | 'k' | 'p' => (Some(LowBreak), 1),
        'q' => (Some(LowBreak), if next == 'u' { 2 } else { 1 }),
        'g' => (Some(LowOn), if next == 'u' && front2 { 2 } else { 1 }),
        'l' | 'r' => (Some(HighOn), if next == ch { 2 } else { 1 }),
        'n' | 'ñ' | 'd' => (Some(HighOn), 1),
        't' | 's' | 'z' => (Some(HighBreak), 1),
        'b' | 'v' | 'm' | 'j' | 'f' | 'w' => (Some(LowOn), 1),
        _ => (None, 1),
    }
}

/// Marks the stressed vowel: the written accent, else Spanish's rule (a word ending in a vowel, n or s
/// stresses its last but one syllable, any other its last).
fn stress(p: &mut [Ph]) {
    if p.iter().any(|x| matches!(x, Ph::V { stress: true, .. })) {
        return;
    }
    // syllables: runs of vowels, a strong pair (a, e, o) split in two
    let mut nuclei: Vec<Vec<usize>> = Vec::new();
    let mut prev: Option<char> = None;
    for (i, x) in p.iter().enumerate() {
        match x {
            Ph::V { v, .. } => {
                let strong = |c: char| matches!(c, 'a' | 'e' | 'o');
                match (prev, nuclei.last_mut()) {
                    (Some(q), Some(n)) if !(strong(q) && strong(*v)) => n.push(i),
                    _ => nuclei.push(vec![i]),
                }
                prev = Some(*v);
            }
            _ => prev = None,
        }
    }
    let Some(last) = p.last() else { return };
    let ends_soft = matches!(
        last,
        Ph::V { .. } | Ph::C(Class::HighOn) | Ph::C(Class::HighBreak)
    );
    let n = nuclei.len();
    if n == 0 {
        return;
    }
    let k = if ends_soft && n > 1 { n - 2 } else { n - 1 };
    // the strongest vowel of that syllable carries it
    let best = nuclei[k]
        .iter()
        .copied()
        .max_by_key(|&i| match p[i] {
            Ph::V { v: 'a', .. } | Ph::V { v: 'e', .. } | Ph::V { v: 'o', .. } => 1,
            _ => 0,
        })
        .unwrap_or(nuclei[k][0]);
    if let Ph::V { stress, .. } = &mut p[best] {
        *stress = true;
    }
}

/// Which rules the whistle keeps (the switches).
#[derive(Clone, Copy, Debug)]
pub struct Rules {
    /// vowels as heights (off: every vowel at one height)
    pub vowels: bool,
    /// consonants as bends and breaks (off: the line glides from vowel to vowel)
    pub consonants: bool,
}

impl Default for Rules {
    fn default() -> Rules {
        Rules {
            vowels: true,
            consonants: true,
        }
    }
}

/// Where a vowel whistles (0 low, 1 high).
pub fn level(v: char, r: Rules) -> f32 {
    if !r.vowels {
        return 0.55;
    }
    match v {
        'i' => 0.86,
        'e' => 0.7,
        'a' => 0.42,
        'o' => 0.28,
        _ => 0.22,
    }
}

fn target(c: Class) -> f32 {
    match c {
        Class::HighOn | Class::HighBreak => 1.0,
        Class::LowOn | Class::LowBreak => 0.0,
    }
}

/// One point of the line: from here to the next it glides (both `on`) or is silent.
#[derive(Clone, Copy, Debug)]
pub struct Key {
    pub t: f32,
    pub p: f32,
    pub on: bool,
}

/// A small random number source for the whistlers' own ways (xorshift).
#[derive(Clone, Copy, Debug)]
pub struct Rng(pub u64);

impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }
    pub fn step(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
    /// 0..1
    pub fn unit(&mut self) -> f32 {
        (self.step() >> 40) as f32 / (1u64 << 24) as f32
    }
    /// -1..1
    pub fn signed(&mut self) -> f32 {
        self.unit() * 2.0 - 1.0
    }
    pub fn below(&mut self, n: usize) -> usize {
        if n == 0 {
            0
        } else {
            (self.step() % n as u64) as usize
        }
    }
}

/// How a whistler says it: how fast (1 the book's pace) and how far each height may wander.
#[derive(Clone, Copy, Debug)]
pub struct Manner {
    pub pace: f32,
    pub wander: f32,
    pub seed: u64,
}

impl Manner {
    pub const BOOK: Manner = Manner {
        pace: 1.0,
        wander: 0.0,
        seed: 1,
    };
}

/// The line of a word's sounds, as keys, starting `lead` seconds in.
pub fn keys(p: &[Ph], r: Rules, m: Manner, lead: f32) -> Vec<Key> {
    let mut rng = Rng::new(m.seed);
    let pace = m.pace.clamp(0.6, 1.6);
    let mut k: Vec<Key> = Vec::new();
    let mut t = lead;
    // the height the line is at now, while it sounds
    let mut cur: Option<f32> = None;
    let push = |k: &mut Vec<Key>, t: f32, p: f32, on: bool| {
        k.push(Key {
            t,
            p: p.clamp(0.0, 1.0),
            on,
        })
    };
    let next_vowel = |i: usize| {
        p[i + 1..].iter().find_map(|x| match x {
            Ph::V { v, .. } => Some(*v),
            Ph::Gap => Some(' '),
            _ => None,
        })
    };
    for (i, x) in p.iter().enumerate() {
        let jitter = m.wander * rng.signed();
        match *x {
            Ph::V { v, stress } => {
                let l = level(v, r) + jitter;
                let last = !matches!(next_vowel(i), Some(c) if c != ' ');
                let d = (if stress { 0.42 } else { 0.3 } + if last { 0.16 } else { 0.0 }) * pace;
                if cur.is_some() {
                    t += 0.1 * pace;
                }
                push(&mut k, t, l, true);
                t += d;
                push(&mut k, t, l, true);
                cur = Some(l);
            }
            Ph::C(c) if r.consonants => {
                let tg = target(c);
                let broken = matches!(c, Class::HighBreak | Class::LowBreak);
                let after = next_vowel(i).filter(|c| *c != ' ');
                match cur {
                    Some(now) => {
                        let reach = if broken { 0.45 } else { 0.7 };
                        t += if broken { 0.07 } else { 0.11 } * pace;
                        push(&mut k, t, now + (tg - now) * reach, true);
                    }
                    None if !broken => push(&mut k, t, tg * 0.8 + 0.1, true),
                    None => {}
                }
                if broken {
                    // the whistle stops, and starts again from the consonant's side of the next vowel
                    let now = k.last().map(|q| q.p).unwrap_or(tg);
                    push(&mut k, t, now, false);
                    t += 0.11 * pace;
                    match after {
                        Some(v) => {
                            let l = level(v, r);
                            push(&mut k, t, l + (tg - l) * 0.5, true);
                            cur = Some(l + (tg - l) * 0.5);
                        }
                        None => {
                            // at a word's end: a short tick on the consonant's side
                            push(&mut k, t, tg * 0.85 + 0.075, true);
                            t += 0.07 * pace;
                            push(&mut k, t, tg * 0.85 + 0.075, true);
                            push(&mut k, t, tg, false);
                            cur = None;
                        }
                    }
                } else {
                    cur = k.last().map(|q| q.p);
                }
            }
            Ph::C(_) => {}
            Ph::Gap => {
                let now = cur.unwrap_or(0.5);
                push(&mut k, t, now, false);
                t += 0.22 * pace;
                cur = None;
            }
        }
    }
    let now = k.last().map(|q| q.p).unwrap_or(0.5);
    push(&mut k, t, now, false);
    k
}

/// The keys sampled into a track, `RATE` a second, up to `MAX` samples.
pub fn sample(keys: &[Key]) -> Vec<f32> {
    let end = keys.last().map(|k| k.t).unwrap_or(0.0);
    let n = ((end * RATE).ceil() as usize + 2).min(MAX);
    let mut out = vec![SILENT; n];
    let mut j = 0;
    for (s, o) in out.iter_mut().enumerate() {
        let t = s as f32 / RATE;
        while j + 1 < keys.len() && keys[j + 1].t <= t {
            j += 1;
        }
        if j + 1 >= keys.len() {
            break;
        }
        let (a, b) = (keys[j], keys[j + 1]);
        if a.on && b.on && t >= a.t {
            let u = if b.t > a.t {
                ((t - a.t) / (b.t - a.t)).clamp(0.0, 1.0)
            } else {
                1.0
            };
            let u = u * u * (3.0 - 2.0 * u);
            *o = a.p + (b.p - a.p) * u;
        }
    }
    glide(&mut out);
    out
}

/// A whistle never sits still on a vowel nor jumps to the next: each sounding run is eased by a short
/// running mean (a tenth of a second), so the pitch slides on through the vowels as a whistler's does.
fn glide(t: &mut [f32]) {
    const HALF: usize = 3;
    let src: Vec<f32> = t.to_vec();
    for (i, o) in t.iter_mut().enumerate() {
        if src[i] < 0.0 {
            continue;
        }
        let (mut sum, mut n) = (0.0, 0.0);
        for (k, v) in src
            .iter()
            .enumerate()
            .take((i + HALF + 1).min(src.len()))
            .skip(i.saturating_sub(HALF))
        {
            if *v >= 0.0 {
                // nearer samples count more
                let wgt = 1.0 + HALF as f32 - k.abs_diff(i) as f32;
                sum += v * wgt;
                n += wgt;
            }
        }
        *o = sum / n;
    }
}

/// A word whistled as the book has it.
pub fn line(word: &str, r: Rules) -> Vec<f32> {
    sample(&keys(&sounds(word), r, Manner::BOOK, 0.0))
}

/// A word's line as the book has it (all rules on), made when asked (a few hundred numbers: nothing is kept
/// after the toy is left).
pub fn book(i: usize) -> Vec<f32> {
    line(WORDS[i.min(WORDS.len() - 1)].es, Rules::default())
}

/// The part of a track that sounds (leading and trailing silence cut), every other sample.
fn voiced(a: &[f32]) -> &[f32] {
    let s = a.iter().position(|x| *x >= 0.0).unwrap_or(a.len());
    let e = a.iter().rposition(|x| *x >= 0.0).map_or(s, |e| e + 1);
    &a[s..e.max(s)]
}

/// How unlike two tracks are (0 the same), lined up in time as best they go (dynamic time warping, in a
/// band a third of the longer wide): the shepherd's ear.
pub fn unlike(a: &[f32], b: &[f32]) -> f32 {
    let a: Vec<f32> = voiced(a).iter().step_by(2).copied().collect();
    let b: Vec<f32> = voiced(b).iter().step_by(2).copied().collect();
    let (n, m) = (a.len(), b.len());
    if n == 0 || m == 0 {
        return if n == m { 0.0 } else { 1.0 };
    }
    let cost = |x: f32, y: f32| match (x >= 0.0, y >= 0.0) {
        (true, true) => (x - y).abs(),
        (false, false) => 0.0,
        _ => 0.3,
    };
    let band = (n.max(m) / 3).max(n.abs_diff(m) + 2);
    let inf = f32::MAX / 4.0;
    let mut prev = vec![inf; m + 1];
    let mut row = vec![inf; m + 1];
    prev[0] = 0.0;
    for i in 1..=n {
        row.fill(inf);
        let c = i * m / n;
        let lo = c.saturating_sub(band).max(1);
        let hi = (c + band).min(m);
        for j in lo..=hi {
            let best = prev[j].min(prev[j - 1]).min(row[j - 1]);
            row[j] = best + cost(a[i - 1], b[j - 1]);
        }
        std::mem::swap(&mut prev, &mut row);
    }
    let d = prev[m];
    if d >= inf {
        return 1.0;
    }
    (d / n.max(m) as f32).min(1.0)
}

/// Seconds a track lasts.
pub fn seconds(track: &[f32]) -> f32 {
    track.len() as f32 / RATE
}

/// The words of a tier (or the nearest that has some).
pub fn of_tier(tier: u8) -> Vec<usize> {
    let tier = tier.min(3);
    (0..WORDS.len())
        .filter(|&i| WORDS[i].tier == tier)
        .collect()
}

/// Two other words for the cards beside `word`, each whistled unlike it and unlike each other, from its
/// tier: the answer's place among the three, and the three.
pub fn choices(word: usize, rng: &mut Rng) -> (usize, [usize; 3]) {
    let word = word.min(WORDS.len() - 1);
    let lines: Vec<Vec<f32>> = (0..WORDS.len()).map(book).collect();
    let mut pool: Vec<usize> = (0..WORDS.len())
        .filter(|&i| i != word && WORDS[i].tier.abs_diff(WORDS[word].tier) == 0)
        .collect();
    let mut picked: Vec<usize> = Vec::new();
    for need in [0.09, 0.05, 0.0] {
        let mut tries = pool.clone();
        while picked.len() < 2 && !tries.is_empty() {
            let k = rng.below(tries.len());
            let c = tries.swap_remove(k);
            let far = std::iter::once(word)
                .chain(picked.iter().copied())
                .all(|o| unlike(&lines[c], &lines[o]) > need);
            if far {
                picked.push(c);
                pool.retain(|&x| x != c);
            }
        }
    }
    while picked.len() < 2 {
        picked.push((word + 1 + picked.len()) % WORDS.len());
    }
    let at = rng.below(3);
    let mut three = [picked[0], picked[1], picked[1]];
    three[at] = word;
    let mut others = picked.iter();
    for (k, slot) in three.iter_mut().enumerate() {
        if k != at {
            *slot = *others.next().unwrap_or(&word);
        }
    }
    (at, three)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vowels_whistle_high_and_low() {
        let r = Rules::default();
        assert!(level('i', r) > level('e', r));
        assert!(level('e', r) > 0.6 && level('a', r) < 0.5);
        let si = line("sí", r);
        let no = line("no", r);
        // the vowel is the line's end: where it holds
        let end = |t: &[f32]| voiced(t).last().copied().unwrap_or(0.0);
        assert!(
            end(&si) > 0.8 && end(&no) < 0.4,
            "{} {}",
            end(&si),
            end(&no)
        );
    }

    #[test]
    fn spelling_to_sounds() {
        use Class::*;
        let s = sounds("leche");
        assert_eq!(
            s.iter().filter(|p| matches!(p, Ph::C(_))).count(),
            2,
            "{s:?}"
        );
        assert!(matches!(s[2], Ph::C(HighBreak)), "ch: {s:?}");
        assert!(matches!(sounds("queso")[0], Ph::C(LowBreak)));
        assert!(matches!(sounds("perro")[2], Ph::C(HighOn)));
        assert_eq!(sounds("perro").len(), 4);
        // stress: "cabra" on its first a, "mañana" on its second
        assert!(matches!(sounds("cabra")[1], Ph::V { stress: true, .. }));
        let m = sounds("mañana");
        assert!(matches!(m[3], Ph::V { stress: true, .. }), "{m:?}");
    }

    #[test]
    fn a_broken_consonant_stops_the_whistle() {
        let t = line("casa", Rules::default());
        let v = voiced(&t);
        assert!(v.iter().any(|x| *x < 0.0), "casa's s should break it");
        let off = Rules {
            consonants: false,
            ..Rules::default()
        };
        let v2 = line("casa", off);
        assert!(!voiced(&v2).iter().any(|x| *x < 0.0));
    }

    #[test]
    fn every_word_fits_and_differs() {
        let r = Rules::default();
        for w in WORDS {
            let l = line(w.es, r);
            assert!(l.len() < MAX && l.len() > 10, "{}: {}", w.es, l.len());
            assert!(l.iter().all(|x| x.is_finite()));
        }
        assert!(unlike(&line("agua", r), &line("agua", r)) < 1e-6);
        assert!(unlike(&line("sí", r), &line("no", r)) > 0.2);
        assert!(unlike(&line("leche", r), &line("cabra", r)) > 0.15);
    }

    #[test]
    fn the_cards_hold_the_word_and_two_others() {
        let mut rng = Rng::new(7);
        for word in 0..WORDS.len() {
            let (at, three) = choices(word, &mut rng);
            assert_eq!(three[at], word);
            assert!(three[0] != three[1] && three[1] != three[2] && three[0] != three[2]);
        }
    }

    #[test]
    fn a_shepherd_whistles_the_word_close_to_the_book() {
        let r = Rules::default();
        let mut wins = 0;
        let mut rng = Rng::new(3);
        for word in 0..WORDS.len() {
            let (at, three) = choices(word, &mut rng);
            let m = Manner {
                pace: 1.1,
                wander: 0.04,
                seed: word as u64,
            };
            let said = sample(&keys(&sounds(WORDS[word].es), r, m, 0.3));
            let heard = (0..3)
                .min_by(|&a, &b| {
                    let da = unlike(&said, &line(WORDS[three[a]].es, r));
                    let db = unlike(&said, &line(WORDS[three[b]].es, r));
                    da.total_cmp(&db)
                })
                .unwrap_or(0);
            wins += usize::from(heard == at);
        }
        assert!(wins * 10 >= WORDS.len() * 9, "{wins} of {}", WORDS.len());
    }
}
