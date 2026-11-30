//! The headless check: `cargo run -p naneghat --bin naneghat-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<naneghat::Naneghat>("naneghat")
}
