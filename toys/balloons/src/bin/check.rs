//! The headless check: `cargo run -p balloons --bin balloons-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<balloons::Balloons>("balloons")
}
