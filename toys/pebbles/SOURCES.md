# Pebbles: sources

A party game for three or more round one phone or iPad: the Adélie penguins of Cape Royds building their
nests of stones and taking them from each other. Every page below was fetched on December 28, 2026; quotes
are from the pages as fetched. What is drawn rather than measured is said so.

## The real thing

**V. Morandini, K. M. Dugger, A. Lescroël, A. E. Schmidt and G. Ballard, "Maintenance of nest quality in
Adélie penguins *Pygoscelis adeliae*: an additional benefit to life in the center", *Polar Biology* (2021),
doi:10.1007/s00300-021-02894-5** (the public-access copy: https://par.nsf.gov/servlets/purl/10278376).
Watched at Cape Royds and Cape Crozier, Ross Island, in December 2017.

- "Cape Royds (~ 3000 breeding pairs) and Cape Crozier (~ 300,000 breeding pairs)".
- "stones must be gathered singly, so more stones reflect more individual effort" (the one stone in the bill;
  the switch "One stone at a time").
- "the bird recently relieved from incubation/brooding/guarding duties typically collects stones for its nest
  from the surrounding area, including taking stones from other birds' nests" (the moraine and the raids).
- "bigger nests (i.e., nests with more stones) are less likely to be flooded by melt water (Levick 1914;
  Tenaza 1971; Moreno et al. 1995, 1999)" (the melt that ends a round; the highest nest stays dry).
- A layer of stones is "required to insulate the nest contents from the ground and protect them from melt
  water as ambient temperatures increased during incubation. The diameter of the stones used in building the
  nests is ~ 2 cm".
- At a nest with no bird on it, "without any birds to dissuade potential intruders, there was no barrier to
  successful stone removal (i.e., stone removal success = 100%)"; a stone attempt failed when "the owner of the source nest prevented stone removal by engaging in
  aggressive behavior, e.g., threat, pecking, or hitting it with rapid flipper strokes" (the switch "A watched
  nest fights back"; the owner's strike, bill open and flipper beating).
- "peripheral nests experienced lower breeding success and higher number of individuals attempting to remove
  stones with higher removal success rates than from nests toward the center."

**Wikipedia, "Cape Royds"** (https://en.wikipedia.org/wiki/Cape_Royds): "it supports the southernmost
established Adélie penguin colony known"; "the explorer Ernest Shackleton built a hut that housed his party
during the winter of 1908"; "An area of 6200 ha at the cape is protected as Antarctic Specially Protected
Area" (ASPA 121). **Wikipedia, "Adélie penguin"** (https://en.wikipedia.org/wiki/Ad%C3%A9lie_penguin):
"Adélies build rough nests of stones"; "Two eggs are laid; these are incubated for 32 to 34 days by the parents
taking turns".

What is ours, not the paper's:

- The odds. A thief at an unwatched nest whose owner is away always gets its stone (the paper's 100%); at a
  nest whose bird sits dozing, 80%; at a nest whose bird is watching, 12%. The paper measured success by a
  nest's place in the colony, not by these states; the two lower numbers are chosen for the game.
- One bird a nest. Mates take turns, so during incubation the nest's other bird is usually away at sea; the
  toy shows only the one at home, which both sits and gathers.
- The "looking away": a computer's bird dozes with its head turned back over its shoulder (as sleeping
  penguins hold their heads) or watches with its bill open; a player's bird watches while a finger is held on
  its nest. The paper's "attended" and "unattended" are the bird being there or not.
- The melt. Real melt comes over weeks of incubation; here it comes at the end of a minute, rises over the
  ground's hollows first, then over the nests until only the highest is dry. Where the water stands is chosen
  so that the highest nest stays dry; the ground is flat but for a stone's height of hollows.
- The ecstatic display (head and bill straight up, flippers beating, braying) is a real Adélie display;
  that the driest bird makes it at the end of the round is ours.
- The number of stones (seven a nest at the start, fifteen a seat loose on the moraine, at most seventy-one
  in a nest) and the nest's tiers. Real nests hold far more, smaller stones.
- Four seats, each a nest at the middle of one edge of the screen.

## The game

Each player takes an edge. A finger belongs to the edge it came down nearest to (as a share of the screen's
half across that edge) until it lifts. A finger held on your nest: your bird watches it, and comes home if it
was out. A finger elsewhere on your side, or dragged from your nest: your bird goes for the loose stone or the
rival's nest nearest where the finger is (it follows the finger as it moves), takes one stone and carries it
home, where it is laid on the nest. A round lasts 58 seconds; from 40 seconds the melt comes; at the end the
one highest nest gets a white quartz stone at its edge (a tie gets none), and the first to three wins. A seat
nobody touches for 35 seconds is the colony's own again; with nobody playing, the colony plays its own rounds.
`src/game.rs` is the seam the shared party pieces will take over.

## The look

**Jan Švankmajer, *Spiel mit Steinen* / *Hra s kameny* (*A Game with Stones*), Studio A, Linz, 1965.**

- Wikipedia, "A Game with Stones" (https://en.wikipedia.org/wiki/A_Game_with_Stones): made by Studio A in
  Austria; "Švankmajer's first collaboration with producer Alexander Hans Puluj and cinematographer Peter
  Puluj"; "The whole film was shot in an Austrian farmhouse"; stop-motion animation; "a motif of clocks and
  stones", a score of xylophone and music box with "bizarre sounds", "an emphasis on the dichotomy of black
  and white".
- Wikipedia, "Jan Švankmajer" (https://en.wikipedia.org/wiki/Jan_%C5%A0vankmajer): "In 1965, he made the
  film *Spiel mit steinen* (Playing with Stones) practically alone, with the help of Eva Švankmajerová and
  cinematographer Petr Puluj in Austria"; the filmography lists it as 8 minutes, Studio A, Linz; "He sees
  film animation not as a technique, but as a magical means capable of animating inanimate matter."
- Labocine (https://www.labocine.com/films/a-game-with-stones): "Clocks and stones in a symphony to the sound
  of a xylophone, in a stop motion animation in black and white."
- Dr. Grob's Animation Review (https://drgrobsanimationreview.com/2011/05/12/a-game-with-stones-hra-s-kameny/):
  "an odd construction, consisting of a clock, a tap and a bucket, produces stones by the hour"; the stones
  "form patterns to the music of a music box until the bucket is emptied"; its fourth game has faces made of
  many small pebbles.

Done the long way, as the film's own process:

- Every stone is a stone on a table: a small solid of its own size, shape, turn, grey and grain (speckle, a
  pale vein, the pits of a vesicular lava), lit by one lamp over the table (`set.rs`). The picture keeps each
  stone's height, so the camera finds the shadows from the heights themselves (`camera.wgsl`).
- The penguins are laid out of stones, as the film lays out figures and faces: dark basalt back, head and
  flipper, white quartz belly, a white stone ring round the eye, two small stones for the bill, pale ones for
  the feet (`figure.rs`). They lie flat in profile, head away from their player, and each drawing their
  stones are moved to the next pose part by part.
- Moved by hand between exposures: twelve drawings a second, each photographed twice (on twos); a stone on
  its way somewhere is set down a little off its line each drawing, a new error each time; a stone left alone
  is not touched (`scene.rs`).
- Shot from above on black-and-white stock: each single exposure a little lighter or darker than the last,
  the film sitting a little differently in the gate each drawing, the grain new each frame, a speck of dirt
  now and then, the projector's fall-off at the corners.
- The melt is water standing on the table, dark over what it covers, the lamp lying on it, the edge wet.

What is ours: that the camera hangs straight down over a table (so everyone round it sees their own side; the
film's own angles are not described in the sources); the moraine's grey grit as the table's dressing; the
lamp's place. The film's black-and-white is attested (Labocine, Wikipedia's "dichotomy of black and white");
we have not seen the film itself.

Antarctica has no animation history of its own to draw on; the style was chosen for its stones.

## The sound

The film's score is a xylophone and a music box with "bizarre sounds" (Wikipedia, above); "to the sound of a
xylophone" (Labocine). Nothing is recorded; everything is made live from the colony (`sound.rs`):

- A music box: a pinned cylinder plucking "the tuned teeth (or lamellae) of a steel comb" (Wikipedia, "Music
  box", https://en.wikipedia.org/wiki/Music_box; large boxes were "spring-wound and driven"). Each tine is a
  clamped steel bar, its overtones at 6.27 and 17.55 times the fundamental (the cantilever's modes), quick to
  die. Its spring is wound with a ratchet's clicks at the start of each round and runs down as the melt comes,
  so the tune slows; it stops after the round. The tune is ours.
- A xylophone: each stone laid on a nest strikes a bar tuned with its second mode at the third harmonic, a
  pentatonic step higher for each tier of the nest, so a nest is heard climbing; a stone taken from a nest
  knocks a low, dull bar.
- Stone on stone: a click, a short burst of noise and a high ping. Footfalls on grit.
- An owner's strike: a woodblock struck three times and a rush of air beating eighteen times a second (the
  "rapid flipper strokes").
- The birds' calls: a buzzing reed through two throat resonances, pulsed ("ka ka ka") then held and falling,
  as the brays of the Adélies' displays are pulsed then long; ours, not a recording or a measured call.
- The melt water: single bubbles, each a short decaying sine.
- All of it on a 35 mm print's optical track: its highs softened above 6.5 kHz, the faint hiss of its grain.

## Code and data

No data files: everything is made from code. The kit's `voice::optical::Track` is the optical track.
