//! The headless check: `cargo run -p dallol --bin dallol-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<dallol::Dallol>("dallol")
}
