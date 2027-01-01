//! The headless check: `cargo run -p honeyguide --bin honeyguide-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<honeyguide::Honeyguide>("honeyguide")
}
