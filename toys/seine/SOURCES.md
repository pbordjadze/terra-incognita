# Seine: sources

Seine (a working title) is the Anlo-Ewe beach seine, the *yevudor*, hauled in on the beach at Keta, on the
sand bar between the Keta Lagoon and the sea in Ghana's Volta Region, by two lines of fishers pulling to a
haul song. Every page below was fetched on December 29 or 30, 2026; quotations are from those fetches.

## The haul

- **Polly Hill, *Talking with Ewe Seine Fishermen and Shallot Farmers*** (Cambridge African Monographs 6,
  African Studies Centre, Cambridge, 1986), from her fieldwork of April and May 1963;
  <https://www.african.cam.ac.uk/system/files/documents/talking.pdf>.
  - "beach-seining depends on the work of large groups of well-organized men, whose main job is to haul
    ashore the two long wings of the net which trap the fish, driving them into the bag at the end."
  - "known as yevudor (literally European net) it was presumably originally a copy of a European-owned net"
  - "In 1963 the nets, with their attached hauling ropes, which might have been up to half a mile long,
    were cast in the ocean from dug out canoes"
  - The companies "live both on the long sand spit bordering the ocean which lies to the south-east of the
    shallow Keta Lagoon"; the home beaches run "eastwards from the estuary of the Volta river in Ghana
    through to Lome".
  - At Ketu beach, 6 May 1963: "The men went to sea about 7 a.m. and the catch was beached about 3.15 p.m.
    But they have not been hauling the ropes all this time: 'pull and rest, pull and rest'. A man blows a
    whistle while they pull. (If the net is left at sea too long some of the fish may escape.)"
  - "A large glass buoy, encased in rope, marks the end of the bag."
  - "the two wings of the net are crossed in an effort to prevent this" (seaweed entering as the catch nears).
  - "The fish are all alive when the bag is beached; they shimmer like quicksilver or moving water, a few of
    the tiny ones jumping through the mesh"; the catch "mainly consists of very small fish (deyi)"; "The
    fish are placed in big metal basins".
  - At Zongo beach, Keta, 8 May 1963: "Many people, including outsiders who helped with the hauling of the
    net, have fish dashed to them."
- **Keta Lagoon** (Wikipedia, <https://en.wikipedia.org/wiki/Keta_Lagoon>): "separated from the Gulf of
  Guinea by a narrow strip of sandbar"; "In 1992 the Keta Lagoon was placed on the list of Wetlands of
  International Importance by the Ramsar Convention."

What the brief said and the research changed: nothing wrong was found. The brief's "in time to the haul
song" is the songs' own account (below); Hill, watching in 1963, writes of the rhythm as "pull and rest" and
of a whistle blown while they pull, and both are in the toy.

**What is drawn, not measured.** The game's numbers are invented to make one net about a minute: the
song's two-second cycle (a call, then the pull), how much a line brings in a beat (a twenty-second of the haul),
how fast fish slip over a sagging float line or round a lagging wing, the twelve basins of a whole net, a
pull counting within about a sixth of a second of the song's. Hill's real haul took eight hours. That a
slack rope sags the float line and a lagging wing lets fish round its end is the game's reading of "the two
long wings of the net which trap the fish, driving them into the bag", not a measurement. The crew easing
off to let a lagging line catch up (the "Keep the wings even" rule) is invented, as are the caller's
phrases. The women who bring the empty basins down on their heads as the bag comes up, and carry them off
full as the next net goes out (so the sand is clear while it is hauled), are drawn, not quoted: Hill has the
basins, not who carries them.

## The look: *Kirikou et la Sorcière* (Michel Ocelot, 1998)

The poster painting the first builder chose (Ghana's mobile-cinema posters on flour sacks) was already
another toy's, so the look is the West African animated feature of its region instead: Michel Ocelot's
*Kirikou et la Sorcière*, set in a West African village, voiced in Dakar.

- **Kirikou et la Sorcière** (Wikipédia, <https://fr.wikipedia.org/wiki/Kirikou_et_la_Sorci%C3%A8re>, fetched
  December 30, 2026): "sorti en 1998"; for the characters, "Michel Ocelot commence par réaliser des croquis
  et des esquisses", "les dessins montrant chaque personnage de face, de dos, de profil, de trois-quarts";
  "Les dessins sont réalisés à la main, souvent avec un premier crayonné au crayon bleu", then "un tracé
  définitif strict en ligne claire qui facilite l'animation et le coloriage"; "Le film ne contient aucun
  élément modélisé en images de synthèse", "uniquement des dessins plats agencés par couches"; the
  décors, drawn in line, "puis mis en couleur par les coloristes, parfois à la main"; "Les décors complexes
  (comme les forêts) sont réalisés à l'aide d'une série d'éléments dessinés individuellement"; "s'inspire
  alors des tableaux du Douanier Rousseau pour concevoir l'univers visuel du film", and "de l'art égyptien
  antique pour l'apparence des personnages"; animated at "Exist Studio, situé à Budapest en Hongrie, et
  Rija Studio, basé à Riga en Lettonie"; "Le tournage informatique du film a lieu dans deux studios"
  (Angoulême and Brussels).
- **Kirikou and the Sorceress** (Wikipedia, <https://en.wikipedia.org/wiki/Kirikou_and_the_Sorceress>,
  fetched December 30, 2026): "written and directed by Michel Ocelot"; "originally released on 9 December
  1998"; "animated at Rija Films' studio in Latvia and Studio Exist in Hungary"; the voices "performed by a
  cast of West African actors and schoolchildren and recorded in Dakar".

**How the toy follows it.** Every shape is a flat drawing in layers, nothing modelled or shaded: the décor
is drawn once and coloured by hand, each field one flat gouache colour with a drawn edge (the sky's and
sea's bands, the flat sun, the clouds, the sand's shells: `ground.wgsl`), the palms built out of leaves drawn
one by one, the darkest greens laid first and the lighter over them, after the Rousseau jungles
(`shore.rs`); the people, the net, the canoe, the fish and the basins are cels over it, each part traced in
one even clear line and coloured flat inside (`brush.rs`, `brush.wgsl`, `figures.rs`, `scene.rs`), the people
in profile with the big white eye, redrawn twelve times a second on the shared clock. The film was shot by
computer, so nothing is added over the picture: no grain, no gate, no glow (`film.wgsl`).

**What is invented.** The film has no beach seine; the beach, its people and their wrappers are ours, drawn
in its manner. The gouache's slight unevenness and the board's tooth are our reading of colour laid by hand.
The players' bright wrappers and headwraps, and the pennant over your own hauler, are ours, so you can tell
yourself from your friends. The beach's cheer at the catch and the rope handed to a crewman by a friend
who leaves are ours, staged so that a haul's end and a friend's going can't be mistaken for each other.

## The sound

- **Eric Debrah Otchere, "In a World of Their Own: Memory and Identity in the Fishing Songs of a Migrant Ewe
  Community in Ghana"**, *African Music* 10(3), 2017, pp. 7–22, doi 10.21504/amj.v10i3.2193
  (record: <https://data.africamultiple.uni-bayreuth.de/s/amira/item/31981>): the fishing songs of the Anlo
  living among the Fante at Cape Coast, which "have escaped most academic research".
- **STIAS, "Decoding seashore harmonies: Fellow's seminar by Eric Otchere"**
  (<https://www.stias.ac.za/public-lectures-seminars/decoding-seashore-harmonies-fellows-seminar-by-eric-otchere/>):
  "The fishermen practice seine-net fishing which involves many hours spent hauling the catch to shore";
  non-lexical sounds "fill gaps, buy time, give comic relief, and steady the tempo and co-ordination";
  "anyone can join because you don't need to rehearse"; "the counts are never exact, there are internalised
  timing points and recurring beats but no strict metre"; "They don't necessarily use actual musical
  instruments all the time – it may be a log or the edge of a canoe."
- Hill (above): "A man blows a whistle while they pull."
- **The film's score** (the French Wikipédia above): "La bande originale du film emploie des instruments
  comme la kora", and "Youssou N'Dour compose également la chanson du générique de fin".
- **Kora** (Wikipedia, <https://en.wikipedia.org/wiki/Kora_(instrument)>, fetched December 30, 2026): "A
  kora typically has 21 strings, which are played by plucking with the fingers"; "built from a gourd, cut
  in half and covered with cow skin to make a resonator"; "Kora players have traditionally come from jali
  families".
- **Karplus–Strong string synthesis** (Wikipedia,
  <https://en.wikipedia.org/wiki/Karplus%E2%80%93Strong_string_synthesis>, fetched December 30, 2026): "a
  burst of white noise" fed into a delay line "L samples long", whose output an averaging filter feeds back;
  Karplus and Strong, *Computer Music Journal*, 1983.

**What the toy plays** (`sound.rs`): a caller's three-note phrase on each call and the crew's answer on
each pull, sung on vocables by formant voices (a glottal buzz through three vowel resonances); a stick
knocked on a canoe's edge on the pull; a whistle trilled on every other pull; the rope's creak and a grunt
on your pull, a friend's own "hey" on theirs (each seat its own pitch and vowel); the surf; fish splashing
over the float line; metal basins struck as the catch fills them; the beach's cheer as the bag comes up; between hauls, on the
same beat, the crew's song over the catch (with hands clapped on the answer) and the women's, higher, as they
carry it off; and the film's kora
(`kora.rs`): a run up when a friend takes a rope, down when one goes, a note climbing for every basin
filled, a flourish as the bag comes up the sand.
Attested: that the hauling is sung (the singing between hauls is drawn), that the singing steadies the tempo and the co-ordination, the canoe's
edge as a drum, the whistle. Drawn: the melodies, the vocables, the voices' timbre, and the strict
two-second cycle (the real songs keep "no strict metre"; a game needs one). The kora is the film's
instrument, not the Anlo beach's; its strings are made as Karplus and Strong made a plucked string in 1983
(a burst of noise round a delay line that averages its neighbours), with a soft body resonance under them;
its notes are ours.

## Playing together

Up to four haul: seat 0 the left line's front place, seat 1 the right's, seats 2 and 3 the places behind
them; the crew pull the rest, and alone the crew hold every place but yours. Each player wears their seat's
colour (vermilion, cobalt, saffron, leaf green) on every phone; your own hauler has a pennant of it over his
head. The keeper's phone runs the haul on a shared clock and sends it, with who holds each rope and every
pull's mark, so both phones show the same drawing at once (`play.rs`, `tests/together.rs`). A friend who
comes runs in from the side and takes the rope from the crewman, to a run up the kora; for one who goes, a
crewman walks in and takes the rope from their hands, and they step back, wave goodbye over their head and
walk off, to a run down: the rope is never dropped and the net hauls on. When the bag is up, the whole beach,
friends and crew alike, lets the ropes fall and throws both arms up while the basins fill; both phones show
it in the same frames, and everyone stays on the ropes for the next net.
