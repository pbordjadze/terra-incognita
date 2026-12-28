//! The headless check: `cargo run -p subak --bin subak-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<subak::Subak>("subak")
}
