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
decoration and the male's display both matter), and with the courts level waits up to eight seconds for
one to lead, then goes by everything on them, then by her own fancy (a coin); the eighteen-second round; rosellas dropping feathers
as they cross (moulted feathers are found, not watched falling); the court drawn as a mat of straw
spreading toward the middle of the screen from the avenue's mouth (on real bowers the decorations lie on a
platform at one end of the avenue); the bird's speed after a finger, far faster than any bird hops.

**Who plays which bird** (`duel.rs`). Before anyone touches, both birds play themselves. A seat a finger
has landed in is that player's for the whole match: a lifted thumb sends the bird home to guard, never back
to the toy. A seat no one has touched plays itself as a weaker bird (slower, slower to decide, a raider less
often, sometimes distracted), so one player alone can beat it with effort and a first try sometimes does.
A raider chased off lets what he holds fall off the court as he flees, anyone's who picks it up.
`tests/bots.rs` plays whole matches of bots (idle, mash, a sensible player, a flailing newcomer, the toy's
own bird) over forty floors each way round and holds the duel to that.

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
(`plate.wgsl`: three depths of pointed leaves with their midribs, twigs), at half the screen's pixels,
because a projected print is softer than the cels on the lens. The animals are cels (`cels.rs`,
`birds.rs`), painted as an ink-and-paint department's tracers and painters painted them: the line traced
first, the flat colours filled inside it from the back, so the line shows only at a figure's edge. Each
bird is built from one model sheet (`Plumage`, its colour model): its masses painted first in the shadow
tone, then the body colour over them a little higher, then the gloss higher again, so what shows of each
is the shade under the bird and the light along its back, as cel painters laid a tone and a highlight in
flat shapes. The line is traced in a dark of the figure's own colour (a "self-coloured" line, our reading
of how soft characters were inked, not seen on a Gross cel), heavier under a figure than on top, and
traced anew for each drawing, so it shimmers a hair as a hand-traced line does. A flying bird is a cycle
of four key drawings (wings up, passing, down, passing), not a wing swung smoothly. The cels are drawn
twelve times a second and shot on twos, so the animals step at 12 while the plate runs at 24.

The court is the largest cel, and painted as a background painter paints a large prop on a cel
(`court.rs`), in flat tones one over another from the back: the shadow the mat casts on the litter, away
from the light (from the top left, as the plate's flecks fall); the straw in its shade tone over the whole
lumpy shape; the body tone over most of it, shifted toward the light, so the shade shows only along the
side away from the sun; two or three soft pools where the sun falls fullest. Then the straw itself, two
hundred stems drawn one by one, each with the thin shade it casts, most lying every which way and some
pointing back into the avenue as the male lays them; a few twigs among them, and stems straying over the
rim, so the mat has no drawn edge, only its shadow and its stems. Our reading of a cel painter's way with a
prop, not a studied Gross cel.

The stand's camera photographs plate and cels together (`stand.rs`, `camera.wgsl`): the plate as projected,
weaving a little in the projector's gate, its print's grain new each frame, a speck of dust now and then,
the sun's flecks through the canopy drifting over the floor (the location's own movement), the field
lens brighter at its middle than its rim; then both, plate and cels, through the same negative and print,
a 1970s print's colour (warm in the lights, greenish in the shadows) and the negative's finer grain, so
the cels sit in the same photograph as the bush. When the female chooses, the camera's iris closes down
round the chosen court (the iris-in, a period film's way of holding a moment), and further for the
match's winner. Invented: the colours (no frame of the film was studied), the litter's species, and the
camera's look straight down on the floor (the film's bush was shot at eye level).

**The male, painted.** BirdLife Australia (as above), fetched December 28, 2026: "Adult males are wholly
glossy blue-black with a pale creamy-yellow bill and violet/mauve iris", and "The adult male has
striking glossy blue-black plumage, a pale bluish-white bill and a violet-blue iris". Wikipedia (as
above): "Mature males have violet-blue eyes", and the feathers' surface gives the plumage a metallic, deep
shiny blue (summarised).

**Whose is whose.** Wild satin bowerbirds are banded: Wikipedia (as above) gives the species' "record
longevity in the wild of twenty-six years" as "the greatest for any banded passerine". Each player's male
wears their colour as a leg band high on each shank, over a narrow metal band, as banded birds are ringed,
drawn larger than real bands so they read; a ring of the same colour
round him says which is yours. Each bower has a stake with flagging tape of that colour, where every round
the female chooses you is tied as a streamer: a flat ribbon knotted twice round the stake, its short end
sticking out, twisting as it flutters (its paler back showing past each turn), its cut end fraying into two
tails; a round still to win is a short tag hanging limp. That field workers mark watched bowers with coloured tape on
a stake is our reading of common practice, not from a fetched page; the two colours and the ring are
invented, for the game.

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
