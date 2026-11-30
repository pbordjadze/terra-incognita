//! Meander's museum card (`Toy::museum`): where its look and the real thing come from, with links to
//! the originals.

/// The labels of the sheet's "Where this comes from".
pub fn labels() -> Vec<toy_kit::info::Exhibit> {
    use toy_kit::info::Exhibit;
    vec![
        Exhibit::look("Sand, or Peter and the Wolf", "Caroline Leaf, Harvard, Cambridge, Massachusetts, 1969", "Beach sand poured on a lightbox and moved by hand, a frame at a time.")
            .see("Her films at the Harvard Film Archive", "https://harvardfilmarchive.org/collections/caroline-leaf-collection"),
        Exhibit::real("River meandering", "Río Beni, Bolivia", "Each bend's outer bank wears away and the bend grows, until its neck breaks, leaving a lake.")
            .see("See it from the space station", "https://science.nasa.gov/earth/earth-observatory/the-bolivian-lowlands-151450"),
    ]
}
