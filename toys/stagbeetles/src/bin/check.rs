//! The headless check: `cargo run -p stagbeetles --bin stagbeetles-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<stagbeetles::StagBeetles>("stagbeetles")
}
