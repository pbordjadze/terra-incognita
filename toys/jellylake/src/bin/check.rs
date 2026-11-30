//! The headless check: `cargo run -p jellylake --bin jellylake-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<jellylake::JellyfishLake>("jellylake")
}
