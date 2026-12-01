//! The headless check: `cargo run -p uyuni --bin uyuni-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<uyuni::Uyuni>("uyuni")
}
