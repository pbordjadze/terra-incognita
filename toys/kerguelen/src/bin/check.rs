//! The headless check: `cargo run -p kerguelen --bin kerguelen-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<kerguelen::Kerguelen>("kerguelen")
}
