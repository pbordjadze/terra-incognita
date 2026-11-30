//! The headless check: `cargo run -p strokkur --bin strokkur-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<strokkur::Strokkur>("strokkur")
}
