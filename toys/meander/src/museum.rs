//! Meander's museum card (`Toy::museum`): where its look and the real thing come from, with links to
//! the originals.

/// The labels of the sheet's "Where this comes from".
pub fn labels() -> Vec<toy_kit::info::Exhibit> {
    use toy_kit::info::Exhibit;
    vec![
        Exhibit::look("Sand, or Peter and the Wolf", "Caroline Leaf, Harvard, Cambridge, Massachusetts, 1969", "Beach sand on a lightbox, pushed by hand a frame at a time.").at(-71.12, 42.37)
            .see("Her films at the Harvard Film Archive", "https://harvardfilmarchive.org/collections/caroline-leaf-collection"),
        Exhibit::sound("Peter and the Wolf", "Sergei Prokofiev, Moscow, 1936", "The orchestra tells the tale. Each character is an instrument: the bird a flute, the wolf three horns.").at(37.62, 55.75)
            .see("Read about it at Wise Music Classical", "https://www.wisemusicclassical.com/work/31743/"),
        Exhibit::real("River meandering", "Río Beni, Bolivia", "Each bend's outer bank wears away and the bend grows, until its neck breaks. A lake is left.").here()
            .see("See it from the space station", "https://science.nasa.gov/earth/earth-observatory/the-bolivian-lowlands-151450"),
        Exhibit::place("The Beni lowlands, Bolivia", "The dry season, May to October", "The Beni's own bends are remote; from Rurrenabaque, canoes go along the winding Yacuma.")
            .see("Read about the pampas at Rough Guides", "https://www.roughguides.com/destinations/south-america/bolivia/the-amazon/rurrenabaque-and-around/pampas-del-yacuma/"),
    ]
}
