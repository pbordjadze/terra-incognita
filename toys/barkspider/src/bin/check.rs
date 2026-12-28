//! The headless check: `cargo run -p barkspider --bin barkspider-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<barkspider::BarkSpider>("barkspider")
}
