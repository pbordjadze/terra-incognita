//! The headless check: `cargo run -p maelstrom --bin maelstrom-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<maelstrom::Maelstrom>("maelstrom")
}
