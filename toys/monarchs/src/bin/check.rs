//! The headless check: `cargo run -p monarchs --bin monarchs-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<monarchs::Monarchs>("monarchs")
}
