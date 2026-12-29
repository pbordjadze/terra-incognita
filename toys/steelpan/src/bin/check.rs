//! The headless check: `cargo run -p steelpan --bin steelpan-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<steelpan::Steelpan>("steelpan")
}
