# Brooks Falls: sources

Every quotation below was read on the page it is credited to (fetched December 3, 2026). What the toy
invents is said so.

## The falls, the fish and the bears

- **The falls' height.** Wikipedia, *Brooks Falls* (https://en.wikipedia.org/wiki/Brooks_Falls): "6 foot
  (1.8 m) falls", "a mile and a half (2.4 km) from Brooks Lake and an equal distance from Naknek Lake",
  58°33′18″N 155°47′29″W. The toy's place is that point.
- **How few leaps clear it.** Katmai National Park, *One fish, two fish* (rangers' blog,
  https://home.nps.gov/katm/blogs/one-fish-two-fish.htm): "Brooks Falls acts as a natural barrier, or at
  least a hurdle, to salmon"; a colleague estimates "only 6% to 7% of all jumps are successful"; "they jump -
  and jump - and jump - until they make it"; at the run's height "upwards of 300 sockeye salmon jumping per
  minute". The toy: each leap clears with a chance of 0.065 (`falls::CLEARS`), about 2.4 leaps a second in
  pulses across the part of the falls in view (`RATE`, invented within that count).
- **How the bears fish.** Katmai National Park, *Brown Bear Frequently Asked Questions*
  (https://home.nps.gov/katm/learn/photosmultimedia/brown-bear-frequently-asked-questions.htm): "Bears will
  stand on top of Brooks Falls and wait for sockeye salmon to jump"; "Bears will sit just underneath Brooks
  Falls in several places, like the plunge pool or 'jacuzzi'"; "The plunge pools below the falls are the
  most coveted fishing spots and are typically occupied by the most dominant bears"; "Typically, the largest
  and most dominant bears along the river fish at Brooks Falls"; bears may fully submerge to find fish
  "even in the jacuzzi"; "a large and dominant male bear will sometimes catch and eat more than 30 fish per
  day"; "Bears can be seen fishing at Brooks Falls and in the lower Brooks River throughout the month of
  July"; "Early in the salmon run, Brooks Falls creates a temporary barrier to migrating salmon."
- **Seeing it.** *Brooks Falls Bearcam*
  (https://home.nps.gov/katm/learn/photosmultimedia/brown-bear-salmon-cam-brooks-falls.htm): "Brooks Falls
  Wildlife Viewing Platform at Brooks Camp"; "Live streams are also only available from mid June to mid
  October." *Bear Safety at Brooks Camp* (https://home.nps.gov/katm/planyourvisit/bear-safety-brooks-camp.htm):
  "you must attend a brief bear safety orientation at the visitor center"; "Remain at least 50 yards (46
  meters) from any bear at all times."

**Invented:** the half chance a lip bear's lunge gets its fish (and the opening's first, always caught);
the pool bear's 55 % when it ducks and how often it ducks; the leaps' heights and their spread; the times
a bear holds and eats a fish (a bear eats far longer and often only the skin and eggs late in the run; the
toy keeps it short); two bears rather than the dozens of July. The water's speed down the face is
`sqrt(2 g 1.8 m)`, 5.9 m/s.

## The look: Joan C. Gratz's clay painting

- Oregon Public Broadcasting, Katrina Sarson, *Animator Joan Gratz Embraces Technology To Create Her
  Newest Films* (April 21, 2017,
  https://www.opb.org/television/programs/oregon-art-beat/article/portland-animator-joan-gratz-clay-painting-mona-lisa-descending-staircase/):
  "She was one of the first employees at Will Vinton Studios and remembers creating clay figures for films
  and commercials in a room behind a barbershop at Northwest 19th Avenue and Northwest Lovejoy Street in
  Portland." "Back then, Gratz began experimenting with mixing mineral oil into the clay. She created a
  substance that she said 'was really behaving much more like oil paint and not like clay.' She used this
  material to pioneer a style of animation that she calls 'clay painting.'" Of her later films: "She still
  uses a camera and stop-motion techniques to capture images of clay".
- Wikipedia, *Joan C. Gratz* (https://en.wikipedia.org/wiki/Joan_C._Gratz): she "started to explore the
  idea of 'making paintings breathe' with a technique she explained as 'clay painting'"; *Mona Lisa
  Descending a Staircase* (1992, the Academy Award for Best Animated Short Film) moves through modern art
  "through metamorphic transitions between each work of art"; "In 1976, Gratz was asked to work for Will
  Vinton in the new up and coming Will Vinton Studios"; "In 1987, Gratz established Gratzfilm".
- Silent Frame, *Mona Lisa Descending a Staircase*
  (https://www.silent-frame.com/articles/mona-lisa-descending-a-staircase-joan-c-gratz): made "using only
  clay and her bare hands, and captures the result on film".

**Why her.** Alaska has no animation history of its own that can be documented from fetchable sources (a
search found documentary film projects, none animated). The nearest documented tradition on the same coast is
Portland's, and its most singular technique is Gratz's: one painting, changed and shot frame by frame.

**As built (`canvas.rs`, `board.rs`, `water.rs`, `figures.rs`, `sockeye.rs`, `clay.wgsl`).** One surface of clay, 240 by
520 cells, each its colour and how thick it lies. Nothing is ever drawn onto the screen directly: the hand
has three moves, a press (a thumb pushing a lump of one colour on, the skin's ridges running along it and
the clay pushed into a rim at its edge), a smear (a finger dragged through, carrying colour from where it
began) and the painter laying the scene's colour back over a place. The scene is pressed once, back to
front. Then every frame (twelve a second, each shown for two film frames; three with Reduce Motion) the
water is pressed again a little further on, the scene laid back about six tenths of the way over where each
figure was, so the last frame's ghost shows through, and the figures pressed fresh, each press a little
different, so the clay boils as hand-made frames do. Before a figure is pressed again, the hand moves the
clay it left: a bear's fur is dragged after its head and body wherever they moved (`figures::remodel`), a
leaping fish drags the water's clay up behind it, and wherever a body hits the water the clay is pushed out
from it in strokes all round, then laid back over a few frames. The lamp: one warm key light raking from high on the
left over the clay's relief (its thickness read as height), a little oily shine on the thickest ridges, the
clay's grain, the exposure varying a little film frame to film frame.
**Invented:** the frame rate (her rate is not in the sources), the lamp, the surface's size; that the
scene is a wildlife scene at all (her films are of art and abstraction); the palette, chosen by eye. Her
films were shot on film; the toy has no film grain beyond the exposure's flicker.

## The sound

Gratz's films are scored; the sources fetched name no instrument, so the toy's score is played on the
instrument most widely used by independent scores of the time, six-operator FM in the manner of Yamaha's
DX7 (1983; `toy_kit::voice::fm`, whose attested facts are in `docs/voices.md`). The Deutsches Museum's DX7
(Google Arts & Culture, https://artsandculture.google.com/asset/synthesizer-dx7-yamaha/ygGQHBnhsh0yaA):
"a global bestseller" whose frequency-modulation sounds shaped 1980s pop.

- **Drawn from the falls:** the roar (two pink noises through a low band and a hiss of spray, louder as the
  churn is worked); a slap of noise as each fish leaves the water; a splash when it falls back; the clack of
  a bear's jaws; a gulp of water as the pool bear ducks.
- **The score, played by what happens:** each leap a woody FM pluck (a log drum: a 3.5:1 modulator whose
  index dies in hundredths of a second) pitched by how high the fish means to go, on D major's pentatonic,
  placed where it leaps; a lower pluck under each splash; a fish over the lip, a bell rising a fifth; a
  catch, a low hollow knock. All of it is invented; none of it is a recording.
