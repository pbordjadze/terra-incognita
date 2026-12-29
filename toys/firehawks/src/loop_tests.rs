//! The shared loop's own tests, run here too: CI tests each toy's crate, and `against` is no toy.

pub use against::*;

#[path = "../../against/src/tests.rs"]
mod tests;
