//! The headless check: `cargo run -p shogi --bin shogi-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<shogi::Shogi>("shogi")
}
