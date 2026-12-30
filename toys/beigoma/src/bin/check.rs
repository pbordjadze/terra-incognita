//! The headless check: `cargo run -p beigoma --bin beigoma-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<beigoma::Beigoma>("beigoma")
}
