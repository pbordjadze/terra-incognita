//! The headless check: `cargo run -p nardi --bin nardi-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<nardi::Nardi>("nardi")
}
