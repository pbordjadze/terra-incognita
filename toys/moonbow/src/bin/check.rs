//! The headless check: `cargo run -p moonbow --bin moonbow-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<moonbow::Moonbow>("moonbow")
}
