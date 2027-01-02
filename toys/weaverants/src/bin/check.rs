//! The headless check: `cargo run -p weaverants --bin weaverants-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<weaverants::WeaverAnts>("weaverants")
}
