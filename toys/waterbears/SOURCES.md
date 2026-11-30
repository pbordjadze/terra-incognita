# Water Bears: sources

Everything on screen and in the speaker is made by code; the toy loads no data. What follows is what the
code follows, where it comes from, and where it is my reading rather than the record. Fetched November 30,
2026.

## The place

- **The moss on a Sapporo pavement.** *Ramazzottius varieornatus*, the tardigrade whose reared line became
  the standard strain YOKOZUNA-1, "was collected from dry moss that was vegetating on concrete pavement in
  Sapporo, Japan (43°03'48"N, 141°22'24"E) in 2004"; "the moss samples were immersed in tap water for
  several hours" and the active animals picked out. Horikawa, D. D. et al. (2008), *Establishment of a
  rearing system of the extremotolerant tardigrade Ramazzottius varieornatus: a new model animal for
  astrobiology*, Astrobiology 8(3): 549–556, doi:10.1089/ast.2007.0139 (Methods, read on Gale OneFile; the
  abstract on PubMed, PMID 18554084). `PLACE` is those coordinates. A later review by the same author says
  "originally collected from the dry moss vegetation on a bridge in Sapporo", with a photograph of the
  bridge and "dry moss inhabits the pavement of the bridge" (Horikawa, D. D. 2008, *The tardigrade
  Ramazzottius varieornatus as a model animal for astrobiological studies*, Biological Sciences in Space
  22(3): 93–98, J-STAGE PDF). The genome paper says the strain "was established from a single individual"
  (Hashimoto et al. 2016, Nature Communications 7: 12808).

## The animals and what they do

- **The film of water.** "Even terrestrial tardigrades … require a film of water surrounding them for
  activities such as feeding, growth, and reproduction"; drying, their body water falls "to between 1% to 3%
  wt/wt in association with body shrinkage"; "the contracted dry animal, referred to as a tun, shows no
  visible signs of life, but can resume activity within 1 h … when placed in a drop of water"; in this
  species body water fell "from 78.6% in the active state to 2.5%", and the adults "contracted into the tun
  formation" (Horikawa 2008, BSS). The strain "had an anhydrobiotic capacity throughout their life cycle in
  egg, juvenile, and adult stages" (Horikawa et al. 2008). So in the toy a bear stays active only where the
  film is (`bear::DRY`), curls into a tun as it goes (pulling in legs, then head, shortening into a creased
  barrel), and a tun wakes when wetted. **Sped up:** curling takes 2.2 s and waking 3.5–7 s here, against
  minutes to an hour in life.
- **Walking.** Tardigrades (*Hypsibius exemplaris*, measured) walk at "163.0 ± 49.9 μm/s", about half a
  body length a second; the swing of the legs runs as "a posterior-to-anterior wave" along each side, the
  sides out of phase, "a tetrapod-like stepping pattern"; the fourth pair is "used primarily for grasping
  rather than propulsion" (Nirody, J. A. et al. 2021, *Tardigrades exhibit robust interlimb coordination
  across walking speeds and terrains*, PNAS 118(35): e2107289118). `bear.rs` walks at 0.5 body lengths a
  second, the three front pairs swinging back to front a third of a stride apart, the sides half a stride
  apart, the hind pair trailing.
- **Feeding.** "A pair of stylets composed of the mineral aragonite pierce the prey; the pharynx muscles
  then pump the fluids from the prey into the gut" (Wikipedia, *Tardigrade*). *R. varieornatus* is
  "herbivorous" and was reared on the green alga *Chlorella* (Horikawa et al. 2008). In the moss, piercing
  the moss's own cells is my reading of "herbivorous" for an animal living on moss; the toy's bears stop at
  a green cell, push the stylets in, and pump it empty in about two and a half seconds, a pump every 0.3 s.
- **The carnivore.** *Milnesium tardigradum* was collected from moss in Sapporo too (Horikawa, D. D. &
  Higashi, S. 2004, *Desiccation tolerance of the tardigrade Milnesium tardigradum collected in Sapporo,
  Japan, and Bogor, Indonesia*, Zoological Science 21: 813–816, as cited in Horikawa 2008, BSS). It is "a
  strain of carnivorous tardigrade" reared on "the monogonont rotifer Lecane inermis"; "the first period of
  egg laying accompanied the third moult"; "mean clutch size was 6.9 eggs" (Suzuki, A. C. 2003, *Life
  history of Milnesium tardigradum Doyère (Tardigrada) under a rearing environment*, Zoological Science 20:
  49–57, abstract on PubMed). Adults swallowing rotifers whole is from the same paper as summarised in a
  search (not fetched in full): treated as my reading. Its larger size, its ring of papillae round the
  mouth and its eyes are drawn from general knowledge of the genus, not from a fetched description.
- **Moults and eggs.** "Smooth eggs can be laid freely or within the exuvia, while ornamented eggs are laid
  freely"; ornamented eggs laid freely evolved "convergently in the family Ramazzottidae"; "most
  terrestrial and freshwater species lay their eggs within the exuvia during the ecdysis process", the
  newborns leaving "from the anterior opening produced by the mother" (Guidetti, R. et al. 2024, *Evolution
  of egg deposition strategies, exaptations of exuvia, and thanatochresis in tardigrades*, Organisms
  Diversity & Evolution, the authors' PDF at iris.unimore.it). In the reared *R. varieornatus* "molting
  individuals and their exuviae were observed occasionally after maturation", eggs took "4-9 d" to hatch,
  "life span was 35 ± 16.4 d" (Horikawa et al. 2008). So in the toy a herbivore moults now and then and
  lays one to three ornamented eggs beside its cast cuticle (sometimes the cuticle alone); the carnivore
  lays three to six smooth eggs inside the cuticle it leaves. **Sped up:** a moult every 70–130 s of wet
  time, eggs hatching after 35–60 s.
- **Rotifers and nematodes.** Bdelloid rotifers are "between 150 and 700 μm"; "inch-worming (or crawling)
  involves taking alternate steps with the head and tail, as do certain leeches"; they have "a well-developed
  corona, divided into two parts, on a retractable head" and "use rings of cilia in the corona organ to
  create currents of water"; they survive drying in "anhydrobiosis" (Wikipedia, *Bdelloidea*). Tardigrades
  "consume prey such as nematodes" (Wikipedia, *Tardigrade*). Nematodes sharing the moss and coiling as
  they dry is my reading of the moss-fauna literature found in search (not fetched in full).
- **Sizes.** Tardigrades are "0.1–1.0 mm in body length" (Horikawa 2008, BSS); the herbivores here are
  0.3 mm, the carnivore 0.62 mm (my choice within that range).

## The moss (my reading)

The paper names no moss. A pavement moss's leaves are drawn on the plan of a wall screw-moss (*Tortula
muralis*), a common moss of concrete and walls: a blade with a costa running out into a hair point, long
empty (hyaline) cells at the base and small green cells above, the leaf folding and twisting as it dries
and spreading within seconds of wetting. **Drawn bigger:** the green cells are 26 µm here, about twice
their size, so one bear's meal shows. The field of view is 1.2 mm across its shorter side.

## The style: Len Lye's *Tusalava* (London, 1929)

What is attested (fetched):

- Lye, in a 1979 interview: "It was a ten minute film and there are sixteen drawings to a second"; "you had
  to turn the crank shaft of the camera … you're giving it one turn with your hand … you then put on another
  cartoon paper and you come back"; "the speed of the turns fluctuates like mad, and you come out with … the
  final negative - some are overexposed, some are underexposed"; "I'd never animated anything at all; I'd
  just learned how to do it in Australia"; he drew "some bloody imaginary grub" (Art New Zealand 17,
  *An Interview with Len Lye*).
- "An animation made up of over 4400 drawings, carefully registered and photographed with a Rostrum
  camera"; "nearly two years"; the protagonist "based on the Witchetty grub, a venerated emblem of the
  Arrernte people"; the shapes "organic and cellular" that "morph and change"; the title a Samoan phrase,
  "just the same" (Len Lye Foundation, *Tusalava at the Tate Modern*). Counts differ: about 4,400 (the
  Foundation, AGSA: "Lye made 4400 drawings, which he then photographed"), "more than 9.500 drawings" in
  1926–8 (LUX), 9,500 at "eight images a day" (Porter Pictures).
- "An abstract, monochrome world of globules and microorganisms", "strings of amorphous, pulsating blobs";
  Lye later learned the forms resembled "microscopic organisms like viruses and antibodies"; Moving Image
  Source calls the process "cel-animation" (Moving Image Source, *Free Radical*). The visual style "came
  from the primitive art and the cell structures of plants and animals that fascinated Lye" (Il Cinema
  Ritrovato; "9' a 24 f/s", 35 mm, black and white, BFI copy).

How the toy follows it (my reading where marked):

- **Each drawing made anew, sixteen a second** (Lye's own number): the scene is drawn again in full for each
  drawing (`camera::DRAWINGS_HZ`), every line, ring and dot, onto a fresh sheet; nothing is moved or
  filtered between drawings. The marks are a pen's: a line's wobble, its swelling pressure, a blot where the
  nib went down, a pen now and then running dry; dotted fills dotted again dot by dot, so the dots are never
  where they were (`ink.rs`). The sheet sits on the pegs a little differently each time.
- **Ringed outlines, dotted fills, cells and rings**, the look Lye's sources describe (my reading of the
  stills I know; the toy does not copy any frame): a line inside a line round each body and leaf, storage
  cells as loose rings, the gut a dotted fill, and the carnivore engulfing a rotifer whole.
- **Black ink on cartoon paper, shown white on black.** The film is seen as pale forms on black; how Lye got
  there (shooting black on white and printing the negative, or drawing white on black) I did not find
  attested. The toy draws black ink on white paper and the camera's pass shows its negative (`camera.wgsl`).
- **The hand-cranked camera:** each frame its own exposure, now and then one well off, as Lye said; the
  film's weave in the gate, its grain, halation round the brightest lines, the paper's fibres ghosting in
  the black, a speck of dust now and then. These are photography of the drawing, not a filter on it.
- Reduce Motion keeps the drawing still between drawings (the same hand every time, no weave or flicker).

## The sound: one piano for a two-piano score

- Jack Ellitt wrote "a live, two-piano score" for *Tusalava*, shown by the London Film Society "on 1
  December 1929 at the New Gallery Cinema"; the Society supplied only one piano, Ellitt refused to play, and
  the other pianist played alone; Ellitt later "destroyed records of the score"; Lye suggested Eugene
  Goossens's *Rhythmic Dance, op. 30* as a stand-in (Wikipedia, *Jack Ellitt*). The score is lost (Len Lye
  Foundation; AGSA: "a piano score, composed by Jack Ellitt, which sadly has been lost"). A biographer's
  suggestion that it resembled Stravinsky's or Antheil's two-piano writing appeared in a search summary only
  (not fetched): my reading follows it loosely.
- So the toy's voice is one cinema piano playing a part meant for two (`piano.rs`): struck strings, each note
  a stiff string's few slightly sharpened partials, two strings a note a few cents apart, the hammer's knock,
  the key's thud on its bed; the dampers fall when a key is let go unless the pedal is down, and the pedal
  is the water. The hall (a Schroeder reverberator) stands in for the New Gallery Cinema. The writing is
  octatonic (`sound.rs`): my reading of the 1920s two-piano modernism, not Ellitt's notes.
- Driven by the moss: each bear's front feet play its note softly and short, the other feet knock their
  keys on the bed; a pierced cell is a string plucked high inside the case, its sucking a soft repeated note
  sinking as the cell empties; curling into a tun runs down into a low cluster, waking climbs back; a drop is
  a high note; the carnivore swallowing a rotifer is a forearm on the bass; a rotifer's wheels a high tremolo.
  Plucking strings inside the case is my addition, not attested for this score.

## Museum card

For `Toy::museum()` once the kit has it (`info::Exhibit`); not wired in yet. Both pages fetched on
November 30, 2026: ACMI's page streams the digitised *Tusalava* ("This work has been digitised and can be
viewed in the display above"; silent, as no original score was found); PMC holds the open text of the
*Ramazzottius varieornatus* genome paper, which calls its anhydrobiosis "a reversible ametabolic state".
(Horikawa et al. 2008, the Sapporo collection, refused a fetch from PubMed and the publisher that day.) No
exhibit for the sound: Ellitt's score was destroyed and no recording of it exists.

```rust
fn museum(&self) -> Vec<toy_kit::info::Exhibit> {
    use toy_kit::info::Exhibit;
    vec![
        Exhibit::look(
            "Tusalava",
            "Len Lye, London, 1929",
            "Some 4,400 ink drawings on cartoon paper, each shot once, sixteen to a second of film.",
        )
        .see("See it at ACMI", "https://www.acmi.net.au/works/116609--tusalava/"),
        Exhibit::real(
            "A water bear that dries and comes back",
            "Hashimoto, Horikawa and others, Japan, 2016",
            "Ramazzottius varieornatus, the moss's plant eater here, dries to a tun and revives; its genome shows some of how.",
        )
        .see("Read the study", "https://pmc.ncbi.nlm.nih.gov/articles/PMC5034306/"),
    ]
}
```

Wired in on November 30, 2026, with two more labels. The sound: Ellitt's score, on ACMI's page for the film (which says
no original score was found). The place: Carleton College's Microbial Life page on tardigrades, "How to Find Terrestrial
Tardigrades" (soak moss or lichen 3 to 24 hours, squeeze it over a dish, look under a stereo microscope), fetched that day;
the page notes it has not been significantly updated since 2009.
