//! The headless check: `cargo run -p singingice --bin singingice-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<singingice::SingingIce>("singingice")
}
