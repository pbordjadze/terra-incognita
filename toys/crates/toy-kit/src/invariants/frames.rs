//! The chrome as data, between the kit and the three frames that read and answer it (`chrome.rs`; the iPhone's
//! `ios/Sources`, Android's `Chrome.kt`, the web's `terra-web/index.html`). The two sides are written in four
//! languages and nothing compiles them against each other: a key renamed on one side is found only on a phone,
//! where the frame drops what it can't read (`Frame::send_json` logs and drops a message; Swift's decoder fails
//! the whole chrome over one missing key, and the frame shows nothing of it). What must hold, read from the
//! frames' own sources:
//!
//! - every message a frame sends (Swift's `tell(…)`, Kotlin's `Say`, the web's `send(…)`) is an `In` the kit
//!   reads: a value the frame writes as a literal (`true`, `"look"`, a template's quotes) as written, any other
//!   stood in by its key (`value_for`), so a key and its place are checked, and a type only where it is written;
//! - every chrome the kit writes, with every part present and with none, and every event, decodes as the
//!   iPhone's `Decodable` structs say: each key they require is there, not null, and of their type;
//! - every key Android reads with a `get…` (which throws when it's missing) is one the kit writes, of that type
//!   (anywhere in the chrome: where a key sits is checked on the iPhone's side only).

use crate::chrome::{
    About, Button, Chrome, Credit, Feel, In, Mark, MarkKind, Out, Page, Reaction, Senses, Sheet,
    Visit, Wing,
};
use crate::info::Exhibit;
use crate::museum::Kind;
use crate::switches::Switch;
use crate::{Haptic, Label};
use serde_json::{json, Value};
use std::collections::HashMap;

const SWIFT: [(&str, &str); 5] = [
    (
        "Chrome.swift",
        include_str!("../../../../ios/Sources/Chrome.swift"),
    ),
    (
        "Controls.swift",
        include_str!("../../../../ios/Sources/Controls.swift"),
    ),
    (
        "Sheet.swift",
        include_str!("../../../../ios/Sources/Sheet.swift"),
    ),
    (
        "main.swift",
        include_str!("../../../../ios/Sources/main.swift"),
    ),
    (
        "Reactions.swift",
        include_str!("../../../../ios/Sources/Reactions.swift"),
    ),
];
const KOTLIN: &str =
    include_str!("../../../../android/app/src/main/java/com/pbordjadze/terraincognita/Chrome.kt");
const WEB: &str = include_str!("../../../../terra-web/index.html");

/// What a frame puts under a key, as the test stands it in (a key no frame has sent before stops the test, to be
/// given its value here: a guess would pass whatever the kit reads).
fn value_for(key: &str) -> Value {
    match key {
        "t" => json!(12.5),
        "i" => json!(1),
        "on" | "native_chrome" => json!(true),
        "laggy" => json!(false),
        "feel" => json!("love"),
        "kind" => json!("look"),
        "scale" => json!(1.25),
        _ => panic!("a frame sends `{key}`, which this test has no value for: add it to value_for"),
    }
}

/// `s` with each `//` comment taken out (to the line's end; not inside a string).
fn uncommented(s: &str) -> String {
    let mut out = String::new();
    for line in s.lines() {
        let mut in_str = false;
        let mut prev = ' ';
        let mut cut = line.len();
        for (k, c) in line.char_indices() {
            if c == '"' && prev != '\\' {
                in_str = !in_str;
            }
            if !in_str && c == '/' && prev == '/' {
                cut = k - 1;
                break;
            }
            prev = c;
        }
        out.push_str(&line[..cut]);
        out.push('\n');
    }
    out
}

/// The end of the expression starting at `s`: the first `,` or `close` outside brackets and strings.
fn expr_end(s: &str, close: char) -> usize {
    let (mut depth, mut quote, mut prev) = (0i32, None::<char>, ' ');
    for (k, c) in s.char_indices() {
        match quote {
            Some(q) if c == q && prev != '\\' => quote = None,
            Some(_) => {}
            None if c == '"' || c == '\'' => quote = Some(c),
            None if "([{".contains(c) => depth += 1,
            None if depth == 0 && (c == ',' || c == close) => return k,
            None if ")]}".contains(c) => depth -= 1,
            None => {}
        }
        prev = c;
    }
    s.len()
}

/// A dictionary literal (Swift's `["k": v]`, the web's `{ k: v }` and `{ k }`) as the JSON it becomes, each
/// value that isn't itself a literal stood in by its key (`value_for`); with what follows it.
fn literal(s: &str, open: char, close: char) -> (Value, &str) {
    let mut s = s.trim_start().strip_prefix(open).expect("a literal");
    let mut obj = serde_json::Map::new();
    loop {
        s = s.trim_start();
        if let Some(rest) = s.strip_prefix(close) {
            return (Value::Object(obj), rest);
        }
        let quoted = s.starts_with('"') || s.starts_with('\'');
        let body = if quoted { &s[1..] } else { s };
        let n = body
            .find(|c: char| !(c.is_alphanumeric() || c == '_'))
            .unwrap_or(body.len());
        let key = body[..n].to_string();
        s = body[n + usize::from(quoted)..].trim_start();
        let value = match s.strip_prefix(':') {
            Some(rest) if rest.trim_start().starts_with(open) => {
                let (v, rest) = literal(rest, open, close);
                s = rest;
                v
            }
            Some(rest) => {
                s = rest;
                // (a value the frame writes as a literal is the frame's own: `true`, `1`, `"x"`)
                let written = rest[..expr_end(rest, close)].trim().replace('\'', "\"");
                serde_json::from_str(&written).unwrap_or_else(|_| value_for(&key))
            }
            None => value_for(&key),
        };
        // (past the value: Swift's ` as [String: Any]`, an expression's own words)
        s = &s[expr_end(s, close)..];
        s = s.strip_prefix(',').unwrap_or(s);
        obj.insert(key, value);
    }
}

/// The message a call sends, from just after its `(`: a word (`"close"`, `'close'`) or a literal.
fn message(after: &str, open: char, close: char) -> Option<Value> {
    let mut a = after.trim_start();
    // (the web's own `shell.send(JSON.stringify({ … }))`)
    if let Some(inner) = a.strip_prefix("JSON.stringify(") {
        a = inner;
    }
    if let Some(q) = a.chars().next().filter(|c| *c == '"' || *c == '\'') {
        let end = a[1..].find(q)?;
        let word = &a[1..1 + end];
        // (a word built from a variable is the caller's own, not a message)
        return (!word.contains('\\') && !word.is_empty()).then(|| json!(word));
    }
    a.starts_with(open).then(|| literal(a, open, close).0)
}

/// Every message sent through `call` in `src` (not its own definition).
fn sent(src: &str, call: &str, open: char, close: char) -> Vec<Value> {
    let src = uncommented(src);
    src.match_indices(call)
        .filter(|(k, _)| !src[..*k].ends_with("func ") && !src[..*k].ends_with("fn "))
        .filter_map(|(k, _)| message(&src[k + call.len()..], open, close))
        .collect()
}

/// Kotlin's `Say`: each template with its `$x` and `${…}` stood in by the key before it.
fn kotlin_say() -> Vec<Value> {
    let start = KOTLIN.find("object Say").expect("Chrome.kt's Say");
    let mut out = Vec::new();
    for line in KOTLIN[start..].lines().skip(1).take_while(|l| *l != "}") {
        let template = if let Some((_, t)) = line.split_once("= \"\"\"") {
            t.rsplit_once("\"\"\"").map(|(t, _)| t.to_string())
        } else {
            line.split_once("= \"\\\"")
                .and_then(|(_, t)| t.split_once("\\\"\""))
                .map(|(w, _)| format!("\"{w}\""))
        };
        if let Some(t) = template {
            out.push(
                serde_json::from_str(&kotlin_fill(&t)).unwrap_or_else(|e| panic!("Say: {t}: {e}")),
            );
        }
    }
    out
}

fn kotlin_fill(t: &str) -> String {
    let mut out = String::new();
    let mut rest = t;
    while let Some(k) = rest.find('$') {
        out.push_str(&rest[..k]);
        let after = &rest[k + 1..];
        let n = if let Some(inner) = after.strip_prefix('{') {
            // (to its own closing brace, over the braces and strings inside)
            1 + expr_end(inner, '}') + 1
        } else {
            after
                .find(|c: char| !(c.is_alphanumeric() || c == '_'))
                .unwrap_or(after.len())
        };
        // (inside a string, `"$kind"`: the value is the string, its quotes the template's)
        let quoted = out.ends_with('"');
        if quoted {
            out.pop();
        }
        let key = out.rsplit('"').nth(1).expect("a key before a value");
        let value = value_for(key);
        // (written inside quotes, it is a string, whatever the kit wants there)
        match (quoted, value.as_str()) {
            (true, Some(text)) => out.push_str(&json!(text).to_string()),
            (true, None) => out.push_str(&json!(value.to_string()).to_string()),
            (false, _) => out.push_str(&value.to_string()),
        }
        rest = &after[n + usize::from(quoted)..];
    }
    out + rest
}

#[test]
fn every_message_a_frame_sends_is_one_the_kit_reads() {
    let swift: Vec<Value> = SWIFT
        .iter()
        .flat_map(|(_, s)| sent(s, "tell(", '[', ']'))
        .collect();
    let kotlin = kotlin_say();
    let web = sent(WEB, "send(", '{', '}');
    // (a reader that found nothing would pass anything)
    for (frame, msgs, least) in [
        ("iPhone", &swift, 18),
        ("Android", &kotlin, 13),
        ("web", &web, 13),
    ] {
        assert!(
            msgs.len() >= least,
            "{frame}: only {} messages found: {msgs:?}",
            msgs.len()
        );
        for m in msgs {
            if let Err(e) = serde_json::from_value::<In>(m.clone()) {
                panic!("{frame} sends {m}, which the kit can't read: {e}");
            }
        }
    }
}

/// A chrome with every part present: each option some, each list holding one.
fn full_chrome() -> Chrome {
    let exhibit = Exhibit::look(
        "Abstronic",
        "Mary Ellen Bute, New York, 1952",
        "Drawn with light.",
    )
    .see("Watch it", "https://example.org/abstronic");
    Chrome {
        about: Some(About {
            name: "Murmuration".into(),
            place: "Rome".into(),
            line: "Starlings.".into(),
        }),
        mark: Mark {
            what: MarkKind::Sheet,
            off: true,
            glint: true,
            at: Some([300.5, 40.25]),
        },
        sheet: Some(Sheet {
            page: Page::Origins,
            lines: vec!["Each bird matches its neighbours.".into()],
            note: "A note.".into(),
            switches: vec![Switch::new("Match heading", false)],
            style: Some(Credit {
                name: "Abstronic".into(),
                maker: "Mary Ellen Bute".into(),
                place: "New York".into(),
                year: 1952,
                credit: "In the style of Abstronic".into(),
            }),
            demo: true,
            origins: true,
            wings: Kind::ALL
                .iter()
                .map(|&k| Wing {
                    kind: k,
                    name: k.wing(),
                })
                .collect(),
            wing: Some(Kind::Look),
            exhibits: vec![
                exhibit.clone(),
                Exhibit::real("Flocking", "Reynolds, 1987", "Three rules."),
            ],
            top: true,
        }),
        caption: Some("Drag through the flock".into()),
        label: Some(Label {
            at: [10.0, 20.0, 200.0, 80.5],
            alpha: 0.75,
            dark: true,
            lines: vec!["Rome".into()],
        }),
        title: Some("A song".into()),
        buttons: vec![Button {
            label: "The flock".into(),
            at: [120.0, 300.5],
        }],
        back: Some("Back to the Earth".into()),
        back_shown: true,
        music: true,
        senses: Senses {
            shake: true,
            gravity: true,
            field: true,
            heading: true,
        },
        reaction: Some(Reaction {
            feel: Some(Feel::Meh),
            laggy: true,
        }),
    }
}

fn events() -> Vec<Out> {
    let visit = |feel| Visit {
        toy: "murmuration".into(),
        seconds: 42,
        returning: true,
        reaction: Reaction { feel, laggy: false },
    };
    let mut out: Vec<Out> = [Haptic::Tick, Haptic::Soft, Haptic::Firm, Haptic::Thud]
        .into_iter()
        .map(|haptic| Out::Haptic { haptic })
        .collect();
    // (each kind of event: a new one must be added here, or this stops compiling)
    let _every = |o: &Out| match o {
        Out::Haptic { .. } | Out::File | Out::Visit { .. } => (),
    };
    out.extend([
        Out::File,
        Out::Visit {
            visit: visit(Some(Feel::Love)),
        },
        Out::Visit { visit: visit(None) },
    ]);
    out
}

/// The Swift structs that decode the chrome and the events: each one's fields, as (name, type).
fn swift_structs() -> HashMap<String, Vec<(String, String)>> {
    let mut out = HashMap::new();
    for (_, src) in SWIFT {
        let src = uncommented(src);
        for (k, _) in src.match_indices("struct ") {
            let head = &src[k + 7..];
            let name: String = head.chars().take_while(|c| c.is_alphanumeric()).collect();
            let (Some(colon), Some(brace)) = (head.find(':'), head.find('{')) else {
                continue;
            };
            if !head[colon..brace].contains("Decodable") && !head[colon..brace].contains("Codable")
            {
                continue;
            }
            out.insert(name, swift_fields(&head[brace + 1..]));
        }
    }
    out
}

/// The `let` fields of a struct's body (its own, not a nested struct's).
fn swift_fields(body: &str) -> Vec<(String, String)> {
    let mut fields = Vec::new();
    let mut depth = 0;
    let mut k = 0;
    let b = body.as_bytes();
    while k < b.len() && depth >= 0 {
        match b[k] {
            b'{' => depth += 1,
            b'}' => depth -= 1,
            b'l' if depth == 0
                && body[k..].starts_with("let ")
                && (k == 0 || !b[k - 1].is_ascii_alphanumeric()) =>
            {
                let decl = &body[k + 4..];
                let end = decl.find([';', '\n', '=', '{', '}']).unwrap_or(decl.len());
                if let Some((name, ty)) = decl[..end].split_once(':') {
                    fields.push((name.trim().to_string(), ty.trim().to_string()));
                }
            }
            _ => {}
        }
        k += 1;
    }
    fields
}

/// What Swift's `JSONDecoder` would fail on, decoding `v` as `ty` (`snake`: `.convertFromSnakeCase`).
fn swift_decode(
    v: Option<&Value>,
    ty: &str,
    structs: &HashMap<String, Vec<(String, String)>>,
    snake: bool,
    path: &str,
    wrong: &mut Vec<String>,
) {
    if let Some(inner) = ty.strip_suffix('?') {
        if !matches!(v, None | Some(Value::Null)) {
            swift_decode(v, inner, structs, snake, path, wrong);
        }
        return;
    }
    let Some(v) = v.filter(|v| !v.is_null()) else {
        return wrong.push(format!("{path}: missing or null, a {ty}"));
    };
    let fits = match ty {
        "String" => v.is_string(),
        "Bool" => v.is_boolean(),
        "Double" => v.is_number(),
        "Int" => v.is_i64() || v.is_u64(),
        _ => true,
    };
    if !fits {
        return wrong.push(format!("{path}: {v}, not a {ty}"));
    }
    if let Some(item) = ty.strip_prefix('[').and_then(|t| t.strip_suffix(']')) {
        match v.as_array() {
            Some(a) => a.iter().enumerate().for_each(|(i, x)| {
                swift_decode(
                    Some(x),
                    item,
                    structs,
                    snake,
                    &format!("{path}[{i}]"),
                    wrong,
                )
            }),
            None => wrong.push(format!("{path}: {v}, not a list")),
        }
    } else if let Some(fields) = structs.get(ty) {
        for (name, fty) in fields {
            let key = if snake {
                snake_case(name)
            } else {
                name.clone()
            };
            swift_decode(
                v.get(&key),
                fty,
                structs,
                snake,
                &format!("{path}.{key}"),
                wrong,
            );
        }
    } else if !["String", "Bool", "Double", "Int"].contains(&ty) {
        wrong.push(format!(
            "{path}: a {ty}, which this test can't find a Decodable struct for"
        ));
    }
}

/// `backShown` as the kit writes it: `back_shown`.
fn snake_case(name: &str) -> String {
    name.chars()
        .flat_map(|c| {
            let lower = c.to_ascii_lowercase();
            (c.is_ascii_uppercase().then_some('_').into_iter()).chain([lower])
        })
        .collect()
}

#[test]
fn every_chrome_the_kit_writes_decodes_on_the_iphone() {
    let structs = swift_structs();
    for needed in [
        "Chrome", "Mark", "Sheet", "Exhibit", "Label", "ToyEvent", "Visit",
    ] {
        assert!(
            structs.contains_key(needed),
            "no Decodable struct {needed} in ios/Sources"
        );
    }
    let mut wrong = Vec::new();
    for (name, c) in [("full", full_chrome()), ("bare", Chrome::default())] {
        let v = serde_json::to_value(&c).unwrap();
        swift_decode(Some(&v), "Chrome", &structs, true, name, &mut wrong);
    }
    let v = serde_json::to_value(events()).unwrap();
    swift_decode(
        Some(&v),
        "[ToyEvent]",
        &structs,
        false,
        "events",
        &mut wrong,
    );
    assert!(
        wrong.is_empty(),
        "the iPhone's frame can't decode: {wrong:#?}"
    );
}

/// Every (key, kind of value) anywhere in `v`.
fn keys(v: &Value, out: &mut Vec<(String, &'static str)>) {
    match v {
        Value::Object(o) => o.iter().for_each(|(k, x)| {
            let kind = match x {
                Value::String(_) => "String",
                Value::Bool(_) => "Boolean",
                Value::Number(n) if n.is_i64() || n.is_u64() => "Int",
                Value::Number(_) => "Double",
                Value::Array(_) => "JSONArray",
                Value::Object(_) => "JSONObject",
                Value::Null => "null",
            };
            out.push((k.clone(), kind));
            keys(x, out);
        }),
        Value::Array(a) => a.iter().for_each(|x| keys(x, out)),
        _ => {}
    }
}

#[test]
fn every_key_android_requires_is_one_the_kit_writes() {
    let mut written = Vec::new();
    keys(&serde_json::to_value(full_chrome()).unwrap(), &mut written);
    let src = uncommented(KOTLIN);
    let mut read = 0;
    for kind in [
        "String",
        "Boolean",
        "Double",
        "Int",
        "JSONArray",
        "JSONObject",
    ] {
        for (k, _) in src.match_indices(&format!(".get{kind}(\"")) {
            let after = &src[k + kind.len() + 6..];
            let key = &after[..after.find('"').unwrap()];
            read += 1;
            // (an Int read where the kit writes a number with no fraction; a Double reads any number)
            let fits = |w: &str| w == kind || (kind == "Double" && w == "Int");
            assert!(
                written.iter().any(|(wk, w)| wk == key && fits(w)),
                "Android reads `{key}` as a {kind}, which the kit never writes as one"
            );
        }
    }
    assert!(read >= 30, "only {read} reads found in Chrome.kt");
}
