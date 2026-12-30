//! The headless check: `cargo run -p carousel --bin carousel-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<carousel::Carousel>("carousel")
}
