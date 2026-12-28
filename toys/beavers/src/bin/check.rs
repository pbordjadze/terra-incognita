//! The headless check: `cargo run -p beavers --bin beavers-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<beavers::Beavers>("beavers")
}
