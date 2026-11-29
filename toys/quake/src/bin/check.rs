//! The headless check: `cargo run -p quake --bin quake-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<quake::Quake>("quake")
}
