//! The headless check: `cargo run -p chappe --bin chappe-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<chappe::Chappe>("chappe")
}
