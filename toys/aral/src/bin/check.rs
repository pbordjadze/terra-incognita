//! The headless check: `cargo run -p aral --bin aral-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<aral::Aral>("aral")
}
