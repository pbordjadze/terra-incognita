//! The headless check: `cargo run -p pagoda --bin pagoda-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<pagoda::Pagoda>("pagoda")
}
