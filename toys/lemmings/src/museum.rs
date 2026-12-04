//! The museum card's exhibits: the medium, the sound, the science and the place (`Toy::museum`).

use toy_kit::info::Exhibit;

pub fn museum() -> Vec<Exhibit> {
    vec![
        Exhibit::look(
            "Ceefax",
            "BBC, London, from 1974",
            "Pages sent as codes between the frames of the picture; the set drew them in 40 columns and seven colours.",
        )
        .see(
            "See a 1974 teletext set at the Science Museum",
            "https://collection.sciencemuseumgroup.org.uk/objects/co8068339/gec-prototype-teletext-television-receiver-1974",
        ),
        Exhibit::sound(
            "The BBC Radiophonic Workshop",
            "BBC, London, from 1958",
            "Oscillators and tape, played back at other speeds to change their pitch.",
        )
        .see(
            "Read about the Workshop",
            "https://blog.sciencemuseum.org.uk/bbc-radiophonic-workshop/",
        ),
        Exhibit::real(
            "The lemming cycle",
            "Kausrud and others, Nature, 2008",
            "Loose snow leaves a warm space at the ground. Milder winters ice it, and at one site in Norway no peak had come since 1994.",
        )
        .see(
            "Read about the study",
            "https://www.sciencenews.org/article/climate-change-stifling-lemmings",
        ),
        Exhibit::place(
            "Finse, Hardangervidda, Norway",
            "1,222 m, on the Bergen Line",
            "No road reaches it; the train stops all winter, beside a research station that studies the plateau.",
        )
        .see(
            "Read about the research station",
            "https://www.finse.uio.no/",
        ),
    ]
}
