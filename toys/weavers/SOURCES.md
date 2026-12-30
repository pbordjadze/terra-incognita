# The Weavers: sources

Every page below was fetched on December 30, 2026 before it was quoted. The toy loads no data: the camelthorn,
the nest, the birds and the dunes are drawn from code. What the toy invents is said under each heading.

## The real thing

**The nest and its chambers.** Wikipedia, *Sociable weaver* (https://en.wikipedia.org/wiki/Sociable_weaver):
the nests "are amongst the largest built by any bird, and are large enough to house over 100 pairs of birds";
"The nests consist of separate chambers, each of which is occupied by a pair (sometimes with offspring)"; the
trees "generally used for nest-building are" *Acacia erioloba* (the camelthorn); stiff grasses such as
*Stipagrostis ciliata* are "an important nesting material"; "Sharp spikes of straw may be placed to deter
predators from entering"; "Snakes, especially Cape cobras and boomslangs, are the most common nest predators";
skinks listen to the weavers' alarm calls to "determine when a pygmy falcon, one of its main predators, is
approaching". These are the toy's rules (`nest.rs`, `day.rs`): one thatch mass, a chamber for each pair entered
from below, straw pulled from the grass and pushed in, spiky straws at the doors (a switch), a pygmy falcon
living in one chamber, and the colony's alarm when a raider climbs.

**Warm in winter.** Lowney, Bolopo, Krochuk and Thomson, *The Large Communal Nests of Sociable Weavers Provide
Year-Round Insulated Refuge for Weavers and Pygmy Falcons*, Frontiers in Ecology and Evolution 8 (2020)
(https://www.frontiersin.org/journals/ecology-and-evolution/articles/10.3389/fevo.2020.570006/full): "Internal
nest temperatures are cooler than external temperatures in summer and warmer than external temperatures in
winter"; "multiple individuals (up to 8) will roost in a single chamber"; central chambers gave more insulation
than those at the edge; the study site, Tswalu Kalahari in the Northern Cape, "can exceed 40°C in summer and drop
below 0°C during winter". The toy's night (`nest.rs`): each chamber's warmth rises with the thatch over and
beside it, and a chamber under thin thatch is counted cold; four birds sleep in each chamber. The rule "Thatch
holds the heat" is this; switched off, every chamber is as cold as the night.

**The raider.** Africa Geographic, *Sociable weavers* (https://africageographic.com/?p=10307): nest sites are
chosen "to deter predators such as Cape Cobras, Black Mambas, Boomslangs, baboons, rats or genets", and the sharp
grass spikes about the tunnel entrances may protect against them; the pygmy falcon is among the nest's "guests".
The toy's raider is a small-spotted genet, one of those named, climbing the trunk to a door (`day.rs`, drawn in
`ink.rs`).

**The place.** Wikipedia, *Kgalagadi Transfrontier Park* (https://en.wikipedia.org/wiki/Kgalagadi_Transfrontier_Park):
"the dry riverbeds of the Nossob and Auob Rivers", where "water flows underground, providing life for grass and
Vachellia erioloba trees growing in river beds"; "The terrain consists of red dunes, sparse vegetation,
occasional trees"; "Winter nights can be quite cold, with temperatures below freezing"; "Extreme temperatures of
−11 °C (12 °F) and up to 45 °C (113 °F) have been recorded". The Sociable weaver page's pictures show the birds
in the Kgalagadi. The scene: a camelthorn in the Auob's bed by Twee Rivieren, red dunes behind, tufts of grass.

**Invented, for the game:** the day's length (a round is 44 s: a winter's day, its dusk, the night and the
dawn); the grid of 126 cells and six straws a cell, the later straws of a cell lying further out so a thin rim
swells as it fills; ten chambers and six taken at first, one more drawn at dawn after a night when every bird
slept warm; the warmth's arithmetic (up to 23 °C over the night's air under the thickest thatch,
a chamber counted warm at 5 °C: Wikipedia's "inside temperatures in occupied chambers have been found to vary
over a range of only 7-8 C" and a later paper's citation of White et al. 1975 for "as much as 23 °C" are where the
number comes from, but we could fetch neither the 1975 paper nor that later paper's text); the nights growing
colder round by round, from −1 °C toward −10 °C; the wind at dawn taking straws; the genet's hour, its climb and
its wait at a door (its patience kept when a peck knocks it back); the weavers flying round it, scolding and
pecking it until it runs back down the trunk and off over the sand (the pages name alarm calls, not mobbing, so
the mob is ours); the colony's errands, a straw every five or six seconds a bird; the speed of the flights.

## The style: Alpha Film Studio's drawtoons (South Africa, from 1947)

Shanaz Shapurjee, *A historical enquiry into the animation unit, situated within the South African Broadcasting
Corporation (SABC) 1976-1988*, MA, University of the Witwatersrand, 2009
(https://wiredspace.wits.ac.za/items/e774a306-52f8-406c-9f27-2df84c231cdd, its PDF fetched and read), citing
Kersh (1997): "In 1947 Boxer persuaded Denis Purchase, an English animator, to relocate to South Africa to
produce animated commercials, affectionately called 'drawtoons commercials' for the studio"; "Alpha studios
specialised in animated commercials and a popular limited animation form known as the 'drawtoon,' which was
essentially a lightning sketch"; "In order to achieve the required effect seamlessly the scene was first drawn
up in pencil, and then erased so that only the animator could see the faint guidelines. Once placed on the
animation stand, the animator could then begin inking the sketch, a section at a time, pausing briefly for the
cameraman to shoot the images in succession. If the production deadline for the commercial was tight some
sections of the sketch would be pre-inked and hidden under the animator's palm until the time came for it to be
revealed"; "it was Denis Purchase who created the bulk of the animation at the studio"; the studio's output "was
completed by a dedicated team of twelve skilled colourists"; and for its cel work, "the animators used
cellophane in place of traditional cels".

How the toy is made the long way, as that process was:
- **The pencil first, rubbed back** (`scene.rs`): the whole nest's outline and every chamber's door are sketched
  in pencil, twice round and broken where the eraser took them, and left faint under everything, so the ink has
  somewhere to go.
- **Inked a section at a time under the camera** (`thatch.rs`): every straw is a pen stroke laid while the
  camera shoots it, the nib moving for a fifth of a second (thin where it lands, fuller in the middle, a little
  pool where it lifts), then kept on the sheet, so the thatch builds up on the paper as a drawtoon's drawing
  built up before the lens. Nothing is ever erased: a straw in is ink on paper.
- **The figures drawn again for every exposure** (`picture.rs`, `ink.rs`): the weavers, the genet and the falcon
  are drawn afresh twelve times a second, outline in ink over the colourists' wash, as limited animation drawn on
  twos; each drawing's lines fall a little differently from the last (the boil of a figure redrawn by hand),
  and each weaver's pencil construction (its body's and head's ovals, its line of action) is sketched again
  under the ink and shows past it. Invented: the boil and the construction lines are ours; the thesis describes
  the pencil guides, not how each figure was built.
- **The pencil before the ink** (`thatch.rs`, `picture.rs`): every straw still to come is a faint pencil line
  in the thatch, which the pen goes over as it is pushed in; a tap pencils a ring where the weaver is sent
  before its straw is inked there.
- **The colourists' washes** (`scene.rs`, `thatch.rs`): flat brush washes laid in after the ink (the dunes' red
  run out a brush-load at a time, the straw's dry gold building under the thatch, the camelthorn's grey-green).
- **The stand camera and its print** (`camera.wgsl`): the sheet under two fixed lamps on cartridge paper, the
  gate's small weave frame to frame, the lamps' flicker, grain, the stand's zoom in on the nest for the night.

**Our reading, not in the sources:** colour (the source does not say whether the drawtoons were in colour; the
washes are our reading of "twelve skilled colourists"); the friends' coloured inks (vermilion, ultramarine,
viridian, violet), so each weaver's straws stay its own; the speed lines; the paper's texture and the print's
artefacts. No drawtoon survives that we could see, so nothing is copied from one.

## The sound: kwela, in the decade the drawtoons were made

Wikipedia, *Kwela* (https://en.wikipedia.org/wiki/Kwela): "Kwela is a genre of street music originating from
southern Africa"; "It is distinguished by its prominent use of the pennywhistle"; "One reason for the use of the
pennywhistle is its affordability and portability"; "Kwela brought South African music to international
prominence in the 1950s"; "It evolved from the marabi sound"; on its chords, "others maintain that there is no
specific kwela chord progression", but "I-IV-V-I and I-I-IV-V are particularly prevalent"; "Artists such as Lemmy
Mabaso were renowned for their pennywhistle skills", and Spokes Mashiyane "was one of the most prominent with his
kwela pennywhistle tunes".

What the toy plays, live from the game (`sound.rs`, on `toy_kit::voice`):
- **Each weaver a pennywhistle**: a fipple's tone with its breath and a chiff at each note, yours and each
  friend's in its own register, the colony's small and high. A straw pushed in is a note, higher for a straw
  higher on the nest; a friend's straw is heard in the friend's whistle, a peck as a knock and a quick run, a
  friend arriving a rising phrase and leaving a falling one.
- **A guitar's vamp** under them, plucked strings (Karplus and Strong's 1983 method), swung, on I–I–IV–V in G:
  fuller while the colony builds, thinner while the genet is up and the colony's whistles chatter in alarm,
  soft through the night, when each warm chamber is a note and the night's count a strummed chord.
- **Heard off an optical track**: the highs softened, the low end thin, the grain's hiss, the projector's flutter.

**Our reading, not in the sources:** the guitar (the page names the pennywhistle and marabi, not the guitar); the
bend up into each note; the pentatonic scale; the tempo; the optical track's character (as in `docs/voices.md`).
Nothing is recorded or borrowed; no kwela tune is quoted.

## Playing together

Each friend's weaver is in its seat's ink on every phone (the first seat vermilion, the second ultramarine);
its straws stay that ink in the nest after the friend leaves, the work still theirs, the same on every phone.
A friend gone leaves their chamber to the colony: a pair of its birds flies in with straw and the door warms
as they settle (invented: real weaver chambers are taken over by other members of the colony, but not on cue).
The chamber that goes is the room's, not each phone's: the keeper's (the lowest seat) stays a person's, so a
phone left alone by its keeper moves its weaver into the keeper's chamber, and both phones of a pair keep the
same chambers (`tests/together.rs`). The keeper (the lowest seat) keeps the day's clock, the genet and the nest, and sends
them a few times a second; the others adopt them, and every shared thing (the colony's straws, the genet, the
night's judging) moves on a fixed step of 1/60 s so phones at different frame rates agree (`game.rs`, its test).
