//! The headless check: `cargo run -p locks --bin locks-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<locks::Locks>("locks")
}
