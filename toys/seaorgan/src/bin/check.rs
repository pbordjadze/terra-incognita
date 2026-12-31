//! The headless check: `cargo run -p seaorgan --bin seaorgan-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<seaorgan::SeaOrgan>("seaorgan")
}
