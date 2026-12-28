//! The headless check: `cargo run -p icejam --bin icejam-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<icejam::IceJam>("icejam")
}
