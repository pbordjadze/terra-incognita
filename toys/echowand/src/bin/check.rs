//! The headless check: `cargo run -p echowand --bin echowand-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<echowand::Echowand>("echowand")
}
