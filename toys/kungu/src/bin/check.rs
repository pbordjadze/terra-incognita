//! The headless check: `cargo run -p kungu --bin kungu-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<kungu::Kungu>("kungu")
}
