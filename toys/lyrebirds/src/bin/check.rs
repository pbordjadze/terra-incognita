//! The headless check: `cargo run -p lyrebirds --bin lyrebirds-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<lyrebirds::Lyrebirds>("lyrebirds")
}
