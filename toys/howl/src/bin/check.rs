//! The headless check: `cargo run -p howl --bin howl-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<howl::Howl>("howl")
}
