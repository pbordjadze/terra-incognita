//! The headless check: `cargo run -p crossing --bin crossing-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<crossing::Crossing>("crossing")
}
