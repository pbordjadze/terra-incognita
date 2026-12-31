//! Where the data comes from: a directory (Linux, the device's bundle) or memory (the web, which
//! fetched it first, or is still fetching some of it: `Arriving`). Nothing is fetched by the library itself.

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

pub trait Assets {
    fn read(&self, name: &str) -> anyhow::Result<Vec<u8>>;
}

pub struct DirAssets(pub PathBuf);

impl Assets for DirAssets {
    fn read(&self, name: &str) -> anyhow::Result<Vec<u8>> {
        let p = self.0.join(name);
        std::fs::read(&p).map_err(|e| anyhow::anyhow!("{}: {e}", p.display()))
    }
}

pub struct MemoryAssets(pub HashMap<String, Vec<u8>>);

impl Assets for MemoryAssets {
    fn read(&self, name: &str) -> anyhow::Result<Vec<u8>> {
        self.0
            .get(name)
            .cloned()
            .ok_or_else(|| anyhow::anyhow!("no asset {name}"))
    }
}

/// A file the page is still fetching (`Arriving`): asked for again a moment later, it may be there.
#[derive(Debug)]
pub struct NotYet(pub String);

impl std::fmt::Display for NotYet {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} is still on its way", self.0)
    }
}

impl std::error::Error for NotYet {}

/// Whether `e` (or what it wraps) is a file still on its way (`NotYet`).
pub fn not_yet(e: &anyhow::Error) -> bool {
    e.chain().any(|c| c.is::<NotYet>())
}

/// The web's data while some of it is still coming: what has come, and the names still on their way, which
/// read as `NotYet` until they come (`add`) or the page gives them up (`gone`). A clone is the same data: the
/// page's shell keeps one to add to while the toys read the other.
#[derive(Clone, Default)]
pub struct Arriving(Arc<Mutex<Held>>);

/// The files in hand and the names still coming.
type Held = (HashMap<String, Vec<u8>>, HashSet<String>);

impl Arriving {
    /// The files in hand, and the names of those still coming.
    pub fn new(
        files: HashMap<String, Vec<u8>>,
        coming: impl IntoIterator<Item = String>,
    ) -> Arriving {
        Arriving(Arc::new(Mutex::new((files, coming.into_iter().collect()))))
    }

    /// A file that has come.
    pub fn add(&self, name: String, bytes: Vec<u8>) {
        if let Ok(mut d) = self.0.lock() {
            d.1.remove(&name);
            d.0.insert(name, bytes);
        }
    }

    /// A file the page gave up on: read from now on as missing, not as on its way.
    pub fn gone(&self, name: &str) {
        if let Ok(mut d) = self.0.lock() {
            d.1.remove(name);
        }
    }
}

impl Assets for Arriving {
    fn read(&self, name: &str) -> anyhow::Result<Vec<u8>> {
        let d = self
            .0
            .lock()
            .map_err(|_| anyhow::anyhow!("no asset {name}"))?;
        if let Some(b) = d.0.get(name) {
            return Ok(b.clone());
        }
        if d.1.contains(name) {
            return Err(NotYet(name.to_string()).into());
        }
        Err(anyhow::anyhow!("no asset {name}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_on_its_way_reads_as_not_yet_then_as_itself() {
        let a = Arriving::new(HashMap::new(), ["sky.png".to_string()]);
        let e = a.read("sky.png").unwrap_err();
        assert!(not_yet(&e) && not_yet(&e.context("Skyglow's sky")));
        assert!(!not_yet(&a.read("nothing.png").unwrap_err()));
        a.clone().add("sky.png".into(), vec![1, 2]);
        assert_eq!(a.read("sky.png").unwrap(), vec![1, 2]);
        let b = Arriving::new(HashMap::new(), ["lost.png".to_string()]);
        b.gone("lost.png");
        assert!(!not_yet(&b.read("lost.png").unwrap_err()));
    }
}
