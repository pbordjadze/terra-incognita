//! The headless check: `cargo run -p lokbatan --bin lokbatan-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<lokbatan::Lokbatan>("lokbatan")
}
