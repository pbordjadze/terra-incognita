//! The headless check: `cargo run -p brocken --bin brocken-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<brocken::Brocken>("brocken")
}
