//! The headless check: `cargo run -p uluru --bin uluru-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<uluru::Uluru>("uluru")
}
