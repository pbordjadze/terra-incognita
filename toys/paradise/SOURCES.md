# Paradise: sources

A male Lawes's parotia (*Parotia lawesii*) dancing on his display court in the forest of the Tari valley,
Hela Province, Papua New Guinea (Tari: 5.85 S, 142.95 E). Every page below was fetched on December 3, 2026;
quotations are verbatim. What is drawn or invented rather than recorded is said under each heading.

## The real thing

**The bird and its range.** Australian Museum, "Lawes' Parotia" (Birds of Paradise exhibition,
https://australian.museum/about/history/exhibitions/birds-of-paradise/lawes-parotia/):

- Distribution: "New Guinea: central mountain ranges of east central third from Bismarck, Schrader, Hagen, and
  Giluwe Ranges" "and Tari Valley to southern slopes of Owen Stanley Range."
- Habitat: "Mid montane forests, disturbed forests, secondary growth and forest patches within village
  gardens;" "500-2300 m, mainly 1200-1900m."
- "Sexually dimorphic. Male, 27 cm, female, 25 cm." "Adult male entirely jet black except for white stripe from
  lower forehead across base of upper bill," "intense iridescent emerald green to greenish-yellow breast shield
  and three plumes like wires" "with expanded ends above and behind each eye." "Adult female with black head,
  mottled throat and facial stripe, drab brown upperparts and tail, and barred underparts."
- Courtship: "Polygynous. Males form exploded leks over dispersed terrestrial courts." "Male clears court in
  anticipation of display, then stands upright with plumage sleeked," "followed by bow when crest feathers are
  spread forward over bill." "He flicks wings, stretches upwards and raises his flank feathers into 'skirt',"
  "which is maintained as he dances around court, moving head plumes;" "interspersed is static posture while
  raising and lowering his body;" "finally lunges across court with plumage sleeked and head forward and
  horizontal to ground."

`court.rs` and `dance.rs` play that sequence, figure by figure: Sleek, Bow, Raise (the wing-flick and the
skirt), Ballet (the dance about the court), Bounce (the still posture, raising and lowering), Lunge, then a
rest with the skirt down. Their durations, the dance's sideways swing (14 cm, 1.4 s a swing), the head's
waggle (3.2 a second) and every angle are ours.

**The dance's parts.** E. Scholes, "Structure and composition of the courtship phenotype in the bird of
paradise *Parotia lawesii* (Aves: Paradisaeidae)", *Zoology* 111 (2008): 260–278 (abstract, PubMed 18359213,
fetched through NCBI's E-utilities): "Results show P. lawesii to have 15 courtship and mating behaviors (11
males, 4 females) hierarchically arranged within a complex seven-level structure. At the finest level
examined, male displays are comprised of 49 modular sub-units (elements)". We play six of the male's
behaviours and none of the females' (no mating is shown). The name "ballerina dance" for the skirted dance is
Scholes's, as Cornell's Macaulay Library video records cite it (seen only in search results: the library's
pages refused this session's fetches). Search results also listed Macaulay Library recordings Scholes made in
2006 "in the Tari Valley, Southern Highlands" at a "terrestrial courtship display court"; we could not open
those records, so the Tari valley rests on the Australian Museum's range.

**Silent dancers.** C. B. Frith and D. W. Frith, "Displays of Lawes's Parotia *Parotia lawesii*
(Paradisaeidae), with reference to those of congeneric species and their evolution", *Emu* 81 (1981): 227–238
(abstract, https://connectsci.au/mu/article/81/4/227/278645/): two captive males "called, displayed, cleared
their courts"; their dances were "complex, stereotyped" on cleared ground; "male parotias are silent and
mostly colourless", a black silhouette lit by iridescent feathers (our fetch's summary of the abstract, which
the fetch would not quote whole). So the sound gives the dance no voice: only its noise (`sound.rs`).

**The breast shield.** D. G. Stavenga, H. L. Leertouwer, N. J. Marshall and D. Osorio, "Dramatic colour changes
in a bird of paradise caused by uniquely structured breast feather barbules", *Proc. R. Soc. B* 278 (2011):
2098–2104 (https://pmc.ncbi.nlm.nih.gov/articles/PMC3107630/; abstract via PubMed 21159676): "The breast-plate
plumage of male Lawes' parotia (Parotia lawesii) produces dramatic colour changes when this bird of paradise
displays on its forest-floor lek." "The unique property of the parotia barbules is their boomerang-like cross
section. This allows each barbule to work as three coloured mirrors: a yellow-orange reflector in the plane of
the feather, and two symmetrically positioned bluish reflectors at respective angles of about 30°. Movement
during the parotia's courtship displays thereby achieves much larger and more abrupt colour changes than is
possible with ordinary iridescent plumage." `light.wgsl` gives the shield exactly those three mirrors: square
on to the light it shines yellow-orange, tilted about 30° (0.52 rad) it shines blue, between and beyond it is
dark; the widths of the two lobes are ours. The dance's turns (`dance.rs`) swing it through them.

**Females and the lek.** Females visit males' courts and choose among them: S. G. Pruett-Jones and M. A.
Pruett-Jones, "Sexual selection through female choice in Lawes' Parotia, a lek-mating bird of paradise",
*Evolution* 44 (1990): 486–501, and "The use of court objects by Lawes' Parotia", *Condor* 90 (1988): 538–545 (both
known to us only from search results: the publishers' pages and SORA's PDF refused the fetch). Search
summaries of them say the patterns of "female visits to courts" suggested female choice, that males
collected objects at their courts, and that courts were cleared under a display perch (a horizontal branch or
vine above the court); we follow that layout but don't lean on its numbers. That young males in female
plumage visit courts too, and females mount females: "Video evidence of mountings by female-plumaged birds of
paradise (Aves: Paradisaeidae) in the wild", *Ethology* (PMC7617153,
https://pmc.ncbi.nlm.nih.gov/articles/PMC7617153/): "courtship typically takes place at display courts", and
in Pruett-Jones & Pruett-Jones's "3-year study of Lawes' parotia" "13 cases involved individuals who were
confirmed to be female". (Not shown.)

**Invented, for the toy.** A female's patience (22–40 s on the branch, then she flies on to another court),
and that she tires of him three times as fast when he dances turned away from her (the "Face her" switch); how
often the forest drops a leaf (every 5–10 s; a tap shakes three loose at once) and how he clears one (he
breaks off any figure but the lunge, walks to it, picks it up and throws it off the court with a flick of the
head); the other males of the lek heard calling from out of sight; his call's
timbre; that he faces partly toward the lens as well as toward her, so the camera sees what she sees, and
stands side on between figures; the females' small moves on the branch (a cock of the head, a peer down, a
hop) and their eye colour, which no source we read gives; leaves fresh from the canopy greener than the
litter. No mating is shown.

## The place

Wikipedia, "Tari, Papua New Guinea" (https://en.wikipedia.org/wiki/Tari,_Papua_New_Guinea): "in the Hela
Province of Papua New Guinea"; elevation "1,675.02 m"; Tari is "the centre of Huli country". The Huli are a
living people whose own dress uses these birds' plumes; the toy shows no people and borrows nothing of their
art. The forest is drawn from the Australian Museum's habitat line and our own idea of a mid-montane forest
(tree ferns, mossy trunks); the species of trees are not modelled.

## The look: Dušan Marek's plasticine films

Art Gallery of South Australia, "Dušan and Voitre Marek: Surrealists at sea", educator resource, "Life in
Australia: surrealism, dreams, travel and the ocean"
(https://agsa.sa.gov.au/education/resources-educators/Du%C5%A1an-and-Voitre-Marek-Surrealists-at-sea/life-in-australia-surrealism-dreams-travel-and-the-ocean):

- "While in Sydney Dušan purchased a 16mm camera and produced two films, Light of the Darkness and Fisherman's
  Holiday."
- "Dušan's surreal animations Light of the Darkness, Fisherman's Holiday and Nightmare are all silent
  three-dimensional puppet or plasticine works, with some carved wooden puppet heads in Nightmare."
- "Dušan's animated work was informed by the lively tradition of Czech animation, which began in the 1920s
  with advertising films."
- "In 1954 Dušan and Helena moved to New Guinea where Dušan was employed as a photographer, later working on
  plantations in Rabaul before accepting a role as an engineer on boats that transported copra (dried or
  roasted coconut). While in New Guinea Dušan produced paintings and several films in addition to making film
  recordings of the local environment and people."
- "Dušan Marek, born Bítouchov, Czechoslovakia 7 March 1926, died Adelaide 9 March 1993".

That is the documented tie between New Guinea and animation that this toy rests on: Papua New Guinea has no
animation history we could find (a search turned up live-action films only), and Marek, an animator, lived and
filmed there from 1954. What his New Guinea films were is not known to us.

How it is made here, the long way: every figure and the set are pieces of plasticine (`clay.rs`), each a rolled
sausage or a pressed ball, modelled anew from the puppets' poses for every exposure (`rig.rs`, `stage.rs`):
the male's skirt is ten plume lobes that lift and spread one after the next with his steps and swing out
behind his turns, his shield a bib that flares into a band across the breast as he displays, his wires are wire (thin rolls of horn-coloured clay) with clay
spatules on their ends, laid back along his head until he displays; each female is a side-on bird of separate
pieces (body, barred belly, a cinnamon wing over it, long tail, neck, head, bill, toes round the branch);
every fallen leaf is a pointed blade on a stalk with a darker midrib, one in four curled. Remodelling
shows: each piece's outline is lumpy and the lumps are new every exposure (the boil of handled clay), and the
puppets never go back to quite the same place between holds. A few big thumb dents and tool scrapes stay where
they were pressed until the hand moves that piece again. Clay meets clay point by point (a dome's depth
against another's), so pressed-together pieces crease. Twelve exposures a second, each projected for two
frames (on twos; Marek's frame rate is not known to us). One lamp from high on the left pools light on the
court and the perch and lights each lump in two or three flat tones, the puppets throw shadows on the floor
behind them, and the far forest fades into a backdrop of sponged paint (`light.wgsl`). The camera is low in
front, as on a tabletop. The film (`camera.wgsl`) is 16 mm colour reversal: saturated dyes, deep blacks, its
grain as dye clouds new each frame, coarse enough to see, the weave of a film in the gate, a lamp's flicker
from exposure to exposure, now and then a speck of dust.

Invented: colour (we have no source saying whether Marek's films were colour or black and white); the shield
as a pressed piece of coloured foil; the set's design; the puppets' design; every light. His surrealism is not
imitated: these are naturalistic puppets in his materials and process.

## The sound

Marek's films were silent (above), so the sound is its decade's instrument for this place: a field recording on
a portable tape recorder. Wikipedia, "Nagra" (https://en.wikipedia.org/wiki/Nagra): the Nagra I, "The very first
prototype with clockwork motor and miniature tubes, appearing in 1951"; the Nagra II, "The first production
model, miniature tubes equipped, clockwork motor, which appeared in 1953"; "All of the above machines use 1/4"
tape". That machine is the pattern; no source says one was used in New Guinea.

`sound.rs`: one track (the machine's own), a microphone at the court's edge. Heard: his footfalls on the swept
earth (a low knock with a grain of grit), the skirt opening (a rising rush of feathers) and closing, the
wing-flick (a whirr), the wires' spatules ticking twice each waggle of his head while he dances, the bill at
the earth, a leaf thrown and landing, the canopy letting one go; the females' wingbeats (nine a second) and a
short "chk" as they land; his call between displays and, far off and dulled, other males of the lek; drips and
an insect's band. Every one is ours: the display is silent (Frith & Frith), and we found no recording of these
sounds to follow. The machine is heard as a 1950s portable's limits: a valve's soft overload on loud things,
the clockwork's wow (0.55 Hz) and flutter (8.7 Hz) as a tape read at a wandering speed, the low end cut at
70 Hz, the top rolled off near 7 kHz, and hiss. Those figures are ours, not measurements of a Nagra II.
