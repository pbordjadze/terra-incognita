//! The headless check of the toy with forty strangers in its world (`weavers::crowd`): the same commands as
//! `weavers-check`, e.g. `cargo run -p weavers --bin weavers-crowd --release -- play ../tools/toys/weavers/crowd.json <out-dir>`
//! (`tools/toys/weavers/crowd.sh` plays and films it).
fn main() {
    toy_kit::check::main::<weavers::crowd::Crowd>("weavers")
}
