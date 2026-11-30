//! The headless check: `cargo run -p aurora --bin aurora-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<aurora::Aurora>("aurora")
}
