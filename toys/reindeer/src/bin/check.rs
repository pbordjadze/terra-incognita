//! The headless check: `cargo run -p reindeer --bin reindeer-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<reindeer::Reindeer>("reindeer")
}
