//! The headless check: `cargo run -p dungbeetles --bin dungbeetles-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<dungbeetles::DungBeetles>("dungbeetles")
}
