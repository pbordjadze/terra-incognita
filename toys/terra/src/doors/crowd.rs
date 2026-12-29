//! A study of the Earth crowded (`TERRA_CROWD=<file>`, read only by the headless check and the tests: Linux,
//! never a phone or the web): every line of the file, `<id> <lon> <lat> <a|t|m>`, a light more, for seeing
//! how 160 toys or more read before they are built (`tools/toys/terra/crowd.py`). Each opens the second
//! toy on the map; `t` marks it for two and `m` for a group (`play.rs`).

use super::Door;

type Study = Vec<(&'static str, [f64; 2], char)>;

/// The study's lights and who each is for, if `TERRA_CROWD` names a readable file (read once; never on a
/// phone or the web).
pub fn study() -> &'static Study {
    static STUDY: std::sync::OnceLock<Study> = std::sync::OnceLock::new();
    STUDY.get_or_init(read)
}

fn read() -> Study {
    #[cfg(not(any(target_arch = "wasm32", target_os = "ios", target_os = "android")))]
    if let Some(t) = std::env::var_os("TERRA_CROWD").and_then(|p| std::fs::read_to_string(p).ok()) {
        return t
            .lines()
            .filter_map(|l| {
                let f: Vec<&str> = l.split_whitespace().collect();
                let (lon, lat) = (f.get(1)?.parse().ok()?, f.get(2)?.parse().ok()?);
                let id: &'static str = Box::leak(f[0].to_string().into_boxed_str());
                Some((id, [lon, lat], f.get(3)?.chars().next()?))
            })
            .collect();
    }
    Vec::new()
}

/// The study's lights as doors, each like `like` but its own place, name and colour.
pub fn doors(like: &Door) -> Vec<Door> {
    study()
        .iter()
        .enumerate()
        .map(|(k, &(id, at, _))| {
            let h = (k as f32 * 0.618).fract() * std::f32::consts::TAU;
            Door {
                id,
                name: id,
                at,
                tint: [
                    0.5 + 0.45 * h.cos(),
                    0.6 + 0.3 * (h + 2.0).cos(),
                    0.6 + 0.35 * (h + 4.0).cos(),
                ],
                ..*like
            }
        })
        .collect()
}
