//! The headless check: `cargo run -p jindo --bin jindo-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<jindo::Jindo>("jindo")
}
