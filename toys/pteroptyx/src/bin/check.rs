//! The headless check: `cargo run -p pteroptyx --bin pteroptyx-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<pteroptyx::Pteroptyx>("pteroptyx")
}
