//! Android's chrome reader, read as Kotlin (`Chrome.kt` › `Chrome.parse`): every `get…("key")` it makes, with the
//! place in the chrome it reads from, so `frames.rs` can hold each read to the key the kit writes there (and not
//! to a key of the same name somewhere else: `About.name` used to answer for a renamed `Wing.name`).
//!
//! It follows the shapes `Chrome.kt` is written in, and stops on any it can't place (so a new shape is taught
//! here, not passed): a variable or parameter given an object (`val m = o.getJSONObject("mark")`, `fun sheet(o:
//! JSONObject)`), a lambda over a nullable object (`o.obj("about")?.let { … }`, `?.let { l -> … }`,
//! `?.let(::sheet)`), and a lambda over a list's objects (`o.getJSONArray("buttons").objects().map { … }`). A
//! list's place is its key: `["sheet", "exhibits"]` is each exhibit's object.

use std::collections::HashMap;

/// One `get…` read: where (keys from the chrome's top), the key, and the `get…`'s kind (`String`, `Int`, …).
#[derive(Debug)]
pub(crate) struct Read {
    pub(crate) at: Vec<String>,
    pub(crate) key: String,
    pub(crate) kind: String,
}

const KINDS: [&str; 6] = [
    "String",
    "Boolean",
    "Double",
    "Int",
    "JSONArray",
    "JSONObject",
];

/// The name ending at byte `end` of `s` (letters, digits, `_`).
fn name_before(s: &str, end: usize) -> &str {
    let start = s[..end]
        .rfind(|c: char| !(c.is_alphanumeric() || c == '_'))
        .map_or(0, |k| k + 1);
    &s[start..end]
}

/// The quoted key at the start of `s` (`"mark")…`), if there is one.
fn quoted(s: &str) -> Option<&str> {
    let s = s.strip_prefix('"')?;
    Some(&s[..s.find('"')?])
}

struct Reader<'a> {
    src: &'a str,
    /// Each open bracket's names (innermost last).
    scopes: Vec<HashMap<String, Vec<String>>>,
    /// Names the next bracket to open will hold (a function's parameter, a lambda's).
    pending: HashMap<String, Vec<String>>,
    /// A function's parameter's place, from where it is passed (`?.let(::sheet)`).
    funs: HashMap<String, Vec<String>>,
    reads: Vec<Read>,
}

impl Reader<'_> {
    fn place(&self, name: &str) -> Option<Vec<String>> {
        self.scopes.iter().rev().find_map(|s| s.get(name).cloned())
    }

    /// The place `R.obj("k")` or `R.getJSON…("k")` ending at `end` names, if the text before `end` is one.
    fn child(&self, end: usize) -> Option<Vec<String>> {
        let head = &self.src[..end];
        let k = head.strip_suffix("\")")?.rfind('"')?;
        let key = &head[k + 1..end - 2];
        let call = head[..k].strip_suffix('(')?;
        let recv = ["obj", "getJSONObject", "getJSONArray"]
            .iter()
            .find_map(|f| call.strip_suffix(f)?.strip_suffix('.'))?;
        let mut at = self.place(name_before(recv, recv.len()))?;
        at.push(key.to_string());
        Some(at)
    }

    /// At a `{` (or a function's `(` … `) =`): the lambda's parameter, from the text before it.
    fn open_lambda(&mut self, k: usize) {
        let head = self.src[..k].trim_end();
        let over = head
            .strip_suffix("?.let")
            .or_else(|| head.strip_suffix(".objects().map"))
            .and_then(|h| self.child(h.len()));
        if let Some(at) = over {
            let after = &self.src[k + 1..];
            let param = after
                .split_once("->")
                .map(|(p, _)| p.trim())
                .filter(|p| p.chars().all(|c| c.is_alphanumeric() || c == '_') && !p.is_empty())
                .unwrap_or("it");
            self.pending.insert(param.to_string(), at);
        }
    }

    /// What starts at byte `k`, if it names a place or reads a key; where to go on from (past a function's
    /// parameters, so that its body, not its parameter list, holds them).
    fn statement(&mut self, k: usize) -> usize {
        let rest = &self.src[k..];
        let word_start = k == 0 || !self.src.as_bytes()[k - 1].is_ascii_alphanumeric();
        if let Some(decl) = rest.strip_prefix("val ").filter(|_| word_start) {
            // (`val m = o.getJSONObject("mark")`)
            let name = &decl[..decl.find(|c: char| !c.is_alphanumeric()).unwrap_or(0)];
            let line = &decl[..decl.find('\n').unwrap_or(decl.len())];
            if let Some(eq) = line.find(" = ") {
                let value_end = k + 4 + eq + 3 + line[eq + 3..].trim_end().len();
                if let Some(at) = self.child(value_end) {
                    self.scopes.last_mut().unwrap().insert(name.to_string(), at);
                }
            }
        } else if let Some(decl) = rest.strip_prefix("fun ").filter(|_| word_start) {
            // (`fun sheet(o: JSONObject)`: `o` is where `::sheet` was passed from)
            let (Some(open), Some(close)) = (decl.find('('), decl.find(')')) else {
                return k;
            };
            let params = &decl[open + 1..close];
            if let (Some((p, "JSONObject")), Some(at)) = (
                params.split_once(':').map(|(p, t)| (p.trim(), t.trim())),
                self.funs.get(&decl[..open]),
            ) {
                self.pending.insert(p.to_string(), at.clone());
            }
            return k + 4 + close;
        } else if let Some(f) = rest.strip_prefix("?.let(::") {
            let f = &f[..f.find(')').unwrap_or(0)];
            if let Some(at) = self.child(k) {
                self.funs.insert(f.to_string(), at);
            }
        } else if let Some(kind) = rest.strip_prefix(".get").and_then(|r| {
            KINDS
                .iter()
                .find(|kind| r.starts_with(&format!("{kind}(\"")))
        }) {
            let key = quoted(&rest[4 + kind.len() + 1..]).unwrap();
            let recv = name_before(self.src, k);
            let at = self.place(recv).unwrap_or_else(|| {
                panic!("Chrome.kt reads `{key}` from `{recv}`, which this test can't place: teach kotlin.rs its shape")
            });
            self.reads.push(Read {
                at,
                key: key.to_string(),
                kind: kind.to_string(),
            });
        }
        k
    }
}

/// Every `get…("key")` read in `Chrome.parse` and the functions it calls (`src`: Chrome.kt without comments).
pub(crate) fn reads(src: &str) -> Vec<Read> {
    let parse = src.find("fun parse(").expect("Chrome.kt has no fun parse");
    let start = parse + src[parse..].find('{').expect("parse has no body");
    let end = src.find("object Say").unwrap_or(src.len());
    let src = &src[..end];
    let mut r = Reader {
        src,
        scopes: vec![HashMap::new()],
        pending: HashMap::new(),
        funs: HashMap::new(),
        reads: Vec::new(),
    };
    // (parse's `val o = JSONObject(json)`: the chrome itself, held by parse's body)
    r.pending.insert("o".into(), Vec::new());
    let b = src.as_bytes();
    let mut k = start;
    while k < b.len() {
        match b[k] {
            b'"' => {
                k += 1 + src[k + 1..].find('"').unwrap_or(0);
            }
            b'{' | b'(' => {
                if b[k] == b'{' {
                    r.open_lambda(k);
                }
                let names = std::mem::take(&mut r.pending);
                r.scopes.push(names);
            }
            b'}' | b')' => {
                r.scopes.pop();
                if r.scopes.is_empty() {
                    r.scopes.push(HashMap::new());
                }
            }
            _ => k = r.statement(k),
        }
        k += 1;
    }
    r.reads
}
