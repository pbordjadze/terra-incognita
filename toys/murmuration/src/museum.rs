//! Murmuration's museum card (`Toy::museum`): where its look and the real thing come from, with links to
//! the originals.

/// The labels of the sheet's "Where this comes from".
pub fn labels() -> Vec<toy_kit::info::Exhibit> {
    use toy_kit::info::Exhibit;
    vec![
        Exhibit::look("Growth", "Yoichiro Kawaguchi, Tokyo, 1983", "Melted spheres grown by one rule, over and over, rendered on Osaka's LINKS-1 computer.").at(139.69, 35.69)
            .see("See it in the SIGGRAPH archive", "https://history.siggraph.org/?p=18349"),
        Exhibit::sound("Yamaha DX7", "Yamaha, Hamamatsu, Japan, 1983", "Six sine oscillators a note, each able to bend another's frequency. That bending is FM synthesis.").at(137.73, 34.71)
            .see("Read about it at the Deutsches Museum", "https://artsandculture.google.com/asset/synthesizer-dx7-yamaha/ygGQHBnhsh0yaA"),
        Exhibit::real("Starling murmurations", "M. Ballerini and colleagues, 2008", "Physicists stood on a roof in Rome, photographed them again and again, and counted. Six or seven neighbours each, however far.").at(12.50, 41.90)
            .see("Read the study", "https://pmc.ncbi.nlm.nih.gov/articles/PMC2234121/"),
        Exhibit::place("Ham Wall, Somerset", "November to February, the hour before dusk", "The roost moves. Ring the RSPB's starling hotline the night before, come early, bring a torch.")
            .see("Plan a visit with the RSPB", "https://www.rspb.org.uk/days-out/reserves/ham-wall/the-starling-roost"),
    ]
}
