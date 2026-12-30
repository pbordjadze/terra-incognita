//! The headless check: `cargo run -p flycast --bin flycast-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<flycast::Flycast>("flycast")
}
