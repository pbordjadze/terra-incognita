//! The headless check: `cargo run -p denison --bin denison-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<denison::Denison>("denison")
}
