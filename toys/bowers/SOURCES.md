# Bowers: sources

Two satin bowerbirds (*Ptilonorhynchus violaceus*) on the forest floor of the Bunya Mountains, Queensland
(26.87 S, 151.58 E). Every page below was fetched on December 28, 2026; quotations are verbatim (some pages
let only short excerpts be quoted, and the excerpts are marked). What is drawn or invented rather than
observed is said under each heading.

## The real thing

**The thefts.** J. M. Wojcieszek, J. A. Nicholls, N. J. Marshall and A. W. Goldizen, "Theft of bower
decorations among male Satin Bowerbirds (*Ptilonorhynchus violaceus*): why are some decorations more
popular than others?", *Emu* 106(3), 175–180, 2006
(https://connectsci.au/mu/article/106/3/175/93266/Theft-of-bower-decorations-among-male-Satin). From
its abstract, as the page lets it be quoted and summarised: they followed the decorations on the bowers of
21 adult males at the Bunya Mountains through one mating season; "tail feathers of Crimson Rosella
(*Platycercus elegans*) were stolen more than any other class of decoration", blue plastic bottle tops were
the most popular relative to how many there were, and the decorations stolen most were darker blue than
those never stolen.

J. M. Wojcieszek, J. A. Nicholls and A. W. Goldizen, "Stealing behavior and the maintenance of a visual
display in the satin bowerbird", *Behavioral Ecology* 18(4), 689–695, 2007
(https://econpapers.repec.org/RePEc:oup:beheco:v:18:y:2007:i:4:p:689-695). Summarised from its abstract:
at the Bunya Mountains, most stealing was reciprocal, males with nearby bowers stole from each other more,
and the successful stealers had more decorations.

**The bird and its bower.** BirdLife Australia, "Satin Bowerbird"
(https://www.birdlife.org.au/bird-profile/satin-bowerbird): the bower "consists of two parallel walls of
sticks, is built on the ground"; "A mixture of chewed vegetable matter and saliva is used to paint the
walls of the bower"; away from people, blue parrot feathers, flowers and snail shells make up most
decorations; females and young males are "green" birds, "olive-green above, off-white with dark
scalloping below"; when a female arrives the male "leaps into a ritualised display of exaggerated
movements, such as strutting and bowing". On its voice: "Satin Bowerbirds have an amazing variety of
sounds, including whistles, buzzing and hissing, as well as mimicry", and a loud "weeoo".

R. Chappell's notes, "Satin Bowerbird" (https://faculty.ucr.edu/~chappell/INW/birds9/satinbowerbird.shtml):
"Males spend a lot of time defending their bower, but they also take any opportunity to trash a neighbor's
bower", "often stealing the blue decorations"; the display with "an odd mechanical buzzing sound"; and a
famous male, Jock, "in the vicinity of O'Reilly's guest house in Lamington National Park".

Wikipedia, "Satin bowerbird" (https://en.wikipedia.org/wiki/Satin_bowerbird): "Male satin bowerbirds are
known to destroy and steal from the bowers of one another"; "Females visit these and choose which male they
will allow to mate with them".

**The place.** Wikipedia, "Bunya Mountains National Park"
(https://en.wikipedia.org/wiki/Bunya_Mountains_National_Park): "The park encompasses the most westerly area
of subtropical rainforest in southern Queensland", with "the largest population of bunya pines remaining in
the world"; crimson rosellas and eastern whipbirds among its commonly seen birds; declared in 1908.

**What the toy takes, and what it invents.** Taken: two neighbouring males, each with an avenue of two
parallel stick walls and blue decorations laid before it; blue taken, other colours left (switchable);
theft between neighbours; a male defending his bower; crimson rosella tail feathers as a decoration and the
one most stolen; the female, olive above and scalloped below, visiting and choosing; the male's display
when she comes. Invented, for the game: that a male at home always flies at a raider and that the raider
always drops what he carries; that the female chooses by the count of blue alone (the studies find
decoration and the male's display both matter); the eighteen-second round; rosellas dropping feathers
as they cross (moulted feathers are found, not watched falling); the court drawn as a mat of straw
spreading toward the middle of the screen from the avenue's mouth (on real bowers the decorations lie on a
platform at one end of the avenue); the bird's speed after a finger, far faster than any bird hops.

## The look

The style is Yoram Gross's for *Dot and the Kangaroo* (Yoram Gross Films, Sydney, 1977): drawn and
hand-painted animals laid over live-action film of the Australian bush.

- Wikipedia, "Dot and the Kangaroo (film)" (https://en.wikipedia.org/wiki/Dot_and_the_Kangaroo_(film)):
  "The film's backdrop was filmed on location in and around Jenolan Caves" and the Warragamba Dam
  catchment in the Blue Mountains; its animation was "set against photographic backgrounds", which set the
  style of Gross's later films; score by Bob Young.
- Wikipedia, "Yoram Gross" (https://en.wikipedia.org/wiki/Yoram_Gross): he "used a special aerial image
  technique of drawings over live action backgrounds"; the family "established Yoram Gross Film Studio in
  their house"; he wrote *The First Animated Step* (1975), a book on making animated films.
- The NFSA's notes (search result excerpts; its pages refused the fetch): "simple animation combined with
  live action backgrounds of the Australian bush", put onto filmed backgrounds with an aerial image
  projector, a process then uncommon; about two years of animation by a small team.
- What an aerial image is: NASA Tech Brief, "Aerial-image enables diagrams and animation to be
  inserted in motion pictures", October 1967 (https://ntrs.nasa.gov/citations/19670000398): "Aerial-image
  unit makes it possible to insert diagrams and animation into live motion pictures", a camera-projector
  system with a field lens; Wikipedia, "Aerial image" (https://en.wikipedia.org/wiki/Aerial_image): used for
  "combining animation and live action footage onto one piece of film". From the search's reading of the
  NASA brief: a projector throws the live-action frame up onto a field lens in the stand's bed, the cels lie
  on it, and the camera above photographs both at once.

**As built.** The plate is the location film: a forest floor of leaf litter made once a screen
(`plate.wgsl`: three depths of pointed leaves with their midribs, twigs, moss at the ends), at half the
screen's pixels, because a projected print is softer than the cels on the lens. Each frame it is projected
(`camera.wgsl`) as a print running at 24 frames a second: it weaves a little in the projector's gate, its
grain is new each frame, a speck of dust crosses it now and then, the sun's flecks through the canopy drift
across the floor (the location's own movement), the field lens is brighter at its middle than its rim, and
the colour is a 1970s print's, warm in the lights and greenish in the shadows. The animals are cels
(`cels.rs`), painted as an ink-and-paint department painted them: the ink line traced first, the flat
colours filled inside it, so the line shows only at a figure's edge; a painted translucent shadow under each.
They are drawn twelve times a second and each is shot on twos, so the animals step at 12 while the plate runs
at 24. Invented: the colours (no frame of the film was studied), the litter's species, and the camera's look
straight down on the floor (the film's bush was shot at eye level).

## The sound

*Dot and the Kangaroo* is a musical: Bob Young's score and songs, with lyrics by John Palmer and Marion Von
Alderstein (Wikipedia, as above). The sound here is our reading of a 1977 children's musical's means, not
its score: a small studio band and the birds' own calls, mixed to one 35 mm print's mono optical track
(`toy_kit::voice::optical::Track`: its highs rolled off at about 7 kHz, its grain's hiss; both our reading,
not measured). All made live from the game (`sound.rs`), nothing recorded:

- each blue thing laid on a court strikes the next step up a major pentatonic scale, a marimba for the near
  player, a glockenspiel for the far, so a growing hoard is a rising run and each player hears their own;
- a theft is a bassoon's falling two notes; a pick-up a small tick;
- a male flying at a raider gives a harsh churr, noise chopped about thirty times a second through a nasal
  band (the "hissing" BirdLife names; its shape is ours);
- the chosen male displays with a buzzing, whirring pulse ("an odd mechanical buzzing sound") and a
  clarinet's run; a draw is two low bassoon notes;
- the female's coming is a flute's three notes; a rosella's crossing a short piping;
- while a finger moves a bird, its wingbeats are heard as filtered bursts at about seven a second;
- a plucked bass walks under the round, quicker as the female's time comes;
- the count-in is a woodblock, and the round starts with an eastern whipbird's whistle and crack (a bird of
  the park; the call's shape is drawn from memory of the species, not from a recording).

## Code

All code in this crate is ours (MIT, the repository's licence), on the toy kit.
