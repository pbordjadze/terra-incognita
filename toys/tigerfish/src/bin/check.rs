//! The headless check: `cargo run -p tigerfish --bin tigerfish-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<tigerfish::Tigerfish>("tigerfish")
}
