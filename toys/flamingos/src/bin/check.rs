//! The headless check: `cargo run -p flamingos --bin flamingos-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<flamingos::Flamingos>("flamingos")
}
