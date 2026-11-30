//! Murmuration's museum card (`Toy::museum`): where its look and the real thing come from, with links to
//! the originals.

/// The labels of the sheet's "Where this comes from".
pub fn labels() -> Vec<toy_kit::info::Exhibit> {
    use toy_kit::info::Exhibit;
    vec![
        Exhibit::look("Growth", "Yoichiro Kawaguchi, Tokyo, 1983", "Forms grown by a recursive rule from melted spheres, rendered on Osaka's LINKS-1 computer.")
            .see("See it in the SIGGRAPH archive", "https://history.siggraph.org/?p=18349"),
        Exhibit::real("Starling murmurations", "M. Ballerini and colleagues, 2008", "Each bird follows its six or seven nearest neighbours, however far off they are, and none leads.")
            .see("Read the study", "https://pmc.ncbi.nlm.nih.gov/articles/PMC2234121/"),
    ]
}
