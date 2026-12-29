//! The headless check: `cargo run -p abusimbel --bin abusimbel-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<abusimbel::AbuSimbel>("abusimbel")
}
