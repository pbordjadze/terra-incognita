//! The headless check: `cargo run -p hail --bin hail-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<hail::Hail>("hail")
}
