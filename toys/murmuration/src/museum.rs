//! Murmuration's museum card (`Toy::museum`): where its look and the real thing come from, with links to
//! the originals.

/// The labels of the sheet's "Where this comes from".
pub fn labels() -> Vec<toy_kit::info::Exhibit> {
    use toy_kit::info::Exhibit;
    vec![
        Exhibit::look("Growth", "Yoichiro Kawaguchi, Tokyo, 1983", "Forms grown by a recursive rule from melted spheres, rendered on Osaka's LINKS-1 computer.")
            .see("See it in the SIGGRAPH archive", "https://history.siggraph.org/?p=18349"),
        Exhibit::sound("Yamaha DX7", "Yamaha, Hamamatsu, Japan, 1983", "Six sine oscillators a note, called operators, each able to bend another's frequency: FM synthesis.")
            .see("Read about it at the Deutsches Museum", "https://artsandculture.google.com/asset/synthesizer-dx7-yamaha/ygGQHBnhsh0yaA"),
        Exhibit::real("Starling murmurations", "M. Ballerini and colleagues, 2008", "Each bird follows its six or seven nearest neighbours, however far off they are, and none leads.")
            .see("Read the study", "https://pmc.ncbi.nlm.nih.gov/articles/PMC2234121/"),
        Exhibit::place("Ham Wall, Somerset", "November to February, the hour before dusk", "The roost moves: ring the RSPB's starling hotline the night before, arrive early, bring a torch.")
            .see("Plan a visit with the RSPB", "https://www.rspb.org.uk/days-out/reserves/ham-wall/the-starling-roost"),
    ]
}
