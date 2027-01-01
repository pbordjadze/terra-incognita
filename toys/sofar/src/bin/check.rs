//! The headless check: `cargo run -p sofar --bin sofar-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<sofar::Sofar>("sofar")
}
