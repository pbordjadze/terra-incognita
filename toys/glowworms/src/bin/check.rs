//! The headless check: `cargo run -p glowworms --bin glowworms-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<glowworms::Waitomo>("glowworms")
}
