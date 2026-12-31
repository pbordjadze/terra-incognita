//! What the monkey holds a toy's save and its chrome to: no NaN or inf, no null where a number was, nulls only
//! where the chrome allows them. (Split from check_chaos_monkey.rs at 800 lines.)

use std::collections::HashSet;

/// The chrome's parts that may be `null` (absent); a `null` anywhere else is a number that wasn't one.
pub(super) const NULLABLE: [&str; 15] = [
    ".about",
    ".sheet",
    ".caption",
    ".label",
    ".title",
    ".back",
    ".mark.at",
    ".sheet.style",
    ".sheet.wing",
    ".reaction",
    ".reaction.feel",
    ".together",
    ".together.code",
    ".together.join",
    ".halls",
];

pub(super) fn chrome_nulls(v: &serde_json::Value, path: String, out: &mut Vec<String>) {
    use serde_json::Value as V;
    match v {
        V::Null if !NULLABLE.contains(&path.as_str()) => out.push(path),
        V::Array(a) => a
            .iter()
            .for_each(|x| chrome_nulls(x, format!("{path}[]"), out)),
        V::Object(o) => o
            .iter()
            .for_each(|(k, x)| chrome_nulls(x, format!("{path}.{k}"), out)),
        _ => {}
    }
}

/// "NaN" or "inf" as a word in what a toy saves (a float printed by Rust's `{}`), or None.
pub(crate) fn not_a_number(s: &str) -> Option<&'static str> {
    let b = s.as_bytes();
    let word = |w: &str| {
        s.match_indices(w).any(|(i, _)| {
            let before = i == 0 || !b[i - 1].is_ascii_alphanumeric();
            let j = i + w.len();
            let after = j >= b.len() || !b[j].is_ascii_alphanumeric();
            before && after
        })
    };
    ["NaN", "inf"].into_iter().find(|w| word(w))
}

/// The numbers' paths in a saved JSON value (into `numbers`), and the paths that are null now but held a
/// number before (into `nulls`).
pub(super) fn walk(
    v: &serde_json::Value,
    path: String,
    numbers: &mut HashSet<String>,
    nulls: &mut Vec<String>,
) {
    use serde_json::Value as V;
    match v {
        V::Number(_) => {
            numbers.insert(path);
        }
        V::Null if numbers.contains(&path) => nulls.push(path),
        V::Array(a) => a
            .iter()
            .for_each(|x| walk(x, format!("{path}[]"), numbers, nulls)),
        V::Object(o) => o
            .iter()
            .for_each(|(k, x)| walk(x, format!("{path}.{k}"), numbers, nulls)),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_null_where_a_number_was() {
        let mut seen = HashSet::new();
        let (a, b) = (
            serde_json::json!({"day": 3.5, "flock": [[1.0, 2.0]], "pick": null}),
            serde_json::json!({"day": null, "flock": [[1.0, null]], "pick": null}),
        );
        let mut nulls = Vec::new();
        walk(&a, String::new(), &mut seen, &mut nulls);
        assert!(nulls.is_empty());
        walk(&b, String::new(), &mut seen, &mut nulls);
        assert_eq!(nulls, vec![".day".to_string(), ".flock[][]".to_string()]);
    }
}
