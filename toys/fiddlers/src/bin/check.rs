//! The headless check: `cargo run -p fiddlers --bin fiddlers-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<fiddlers::Fiddlers>("fiddlers")
}
