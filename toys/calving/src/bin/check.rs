//! The headless check: `cargo run -p calving --bin calving-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<calving::Calving>("calving")
}
