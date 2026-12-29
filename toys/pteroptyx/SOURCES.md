# Pteroptyx: sources

Pteroptyx (a working title) is the synchronous fireflies of the Selangor River at Kampung Kuantan, Kuala
Selangor, Malaysia, seen at night from a boat: the males perched on the berembang trees along the bank,
each tree flashing in a rhythm of its own. You are a firefly too; friends on their own phones are others.
Every page below was fetched on December 28, 2026 and is quoted from that fetch. Nothing is bundled: the
toy loads no files, and the river, the trees, the fireflies, the film and the sound are all made by code.

## The place

- *Arthropod Communities on Sonneratia caseolaris along Selangor River, Kampung
  Kuantan, Kuala Selangor, Malaysia*, Borneo Journal of Resource Science and Technology (abstract,
  https://publisher.unimas.my/ojs/index.php/BJRST/article/view/4463): the tree is "commonly known as
  mangrove apple or Berembang in the Malay language"; "Area of S. caseolaris along Selangor River in
  Kampung Kuantan has become a natural habitat for a variety of arthropods"; "During the night, the
  firefly, that belongs to the Lampyridae family showed the highest arthropod composition"; "the S.
  caseolaris area is important in maintaining a diverse community of fireflies".
- Pteroptyx, Wikipedia (https://en.wikipedia.org/wiki/Pteroptyx): Kampung Kuantan "received over 57,000
  visitors in 2018 to observe the synchronized flashing"; "Boat tours for observing the congregating,
  synchronous flashing of Pteroptyx species are popular" (the museum's place label).
- The trees' shapes (a broad crown of leaf masses, branches hanging toward the water, the breathing roots
  standing up out of the mud at the foot) are drawn from what a mangrove apple looks like, not surveyed;
  how many trees, where, and how big are our own (`river::lay_out`).

## The phenomenon

- Pteroptyx, Wikipedia (above): the genus "has long been noted for the ability to perform synchronous
  flashing"; "These synchronizing species have been found on so-called 'firefly trees'"; "The males of two
  species, P. malaccae and P. tener, are often found in large groups on certain trees" and "perform
  synchronized flashing displays to attract females for mating"; "The first report of these synchronous
  displays was recorded in Thailand over a century ago".
- A firefly cameraman's account in the Singapore Medical Association's news
  (https://www.sma.org.sg/sma_news/3104/news/3104n12.html): *Pteroptyx tener* is about 5 mm long and
  flashes "up to 4 times per second"; "This species can establish synchrony within two or three flash
  cycles"; the fireflies perch in trees in aggregations rather than patrolling. The author found the
  Kampung Kuantan site and filmed it for the BBC in 1982.
- The rule behind the unison, by name: John Buck's review, *Synchronous Rhythmic Flashing of Fireflies*,
  Quarterly Review of Biology, September 1988 (as cited by the NetLogo Fireflies model,
  https://ccl.northwestern.edu/netlogo/models/Fireflies, which "generalizes two main strategies used by
  such insects to synchronize with each other" and names *Pteroptyx malaccae* among them); J. Buck, E.
  Buck, J. F. Case and F. E. Hanson, *Control of flashing in fireflies*, Journal of Comparative Physiology
  A, 1981 (doi:10.1007/BF00612560); G. B. Ermentrout, *An adaptive model for synchrony in the firefly
  Pteroptyx malaccae*, Journal of Mathematical Biology 29, 1991 (doi:10.1007/BF00164052). Only their
  titles and citations were fetched (the abstracts are closed): we do not quote their findings.

How the toy follows these (`river.rs`):

- Each male is a clock; when it runs out it flashes (lit for an eighth of a second, our figure). A flash
  seen nudges a watcher's clock by a phase response: one that has just flashed waits a little, one about to
  flash goes a little sooner (`river::prc`, a sine; the shape is the textbook one for pulse-coupled
  oscillators, our choice). Each watches its nearest neighbours and, more faintly, its whole crown.
  The tree flashes about every 0.36 s, a little under three times a second, within the page's "up to 4"; a
  firefly's clock alone runs a little faster (0.3 s), since a tree's flashes hold back those that have
  just flashed. From scattered clocks a tree comes into one rhythm in a few seconds (the test
  `a_tree_falls_into_one_rhythm_in_a_few_seconds`), slower than the page's "two or three flash cycles";
  the trees open already in step.
- Every clock differs from its tree's by up to 3 %, and each tree's mean by up to 0.3 %: invented, so
  trees apart drift.
- **Invented for the game:** a firefly here sees only its own tree and its near neighbours, so trees apart
  keep rhythms of their own (switch "See only nearby" off and every tree sees the whole river, and it
  falls into one rhythm by itself). Whether real neighbouring Berembang trees keep separate rhythms we did
  not find in a fetched source. The player's firefly is one firefly made stronger: its flash nudges the
  whole tree it flashes in (`river::PLAYER_WEIGHT`), so a finger can bring a tree round in a few seconds.
  A night (dusk, about 80 s of flashing, dawn) is a round; the river in one rhythm (its order parameter,
  `river::ONE`, past 0.9 for 1.5 s) wins it and leaves a star in the sky.
- **Invented for the game:** the far bank (`bank.rs`). Beyond the trees you play with, small with
  distance, stand more berembang trees down the river, some with fireflies keeping rhythms of their own.
  Once your trees flash as one, the far trees take up the same beat one after another outward from the
  middle (a wave about a third of the river's width a second, our figure), so the whole bank ends the night
  flashing together; each night won lights more of them, and once your river is one every far tree the
  beat reaches lights with it, the whole bank. A won river's light grows beat by beat for five seconds
  (its flashes linger longer, a wash of their green holds over each crown and in the water between
  flashes) and holds until dawn takes it: ours, for the game's best moment. A far tree is drawn with one clock for all its
  fireflies, spread a little round it, not a clock each. Whether a real riverbank comes into one rhythm
  this way we did not find in a fetched source.
- Between one night and the next the boat moves on: the trees slide off through the day and the next
  night's come in at dusk (`River::pan`), the far bank going past slower, as further things do.

## The look: Payut Ngaokrachang's *Amazing Incidents* (Bangkok, 1955)

The brief suggested Filem Negara Malaysia's *Hikayat Sang Kancil* (Anandam Xavier, 1978), Malaysia's first
animated film. Its process isn't described in any page we could fetch (Malaysian animation, Wikipedia,
https://en.wikipedia.org/wiki/Malaysian_animation: "A set designer working for the Unit named Anandam
Xavier was asked to handle an animation project in 1961", the short finished in 1978 and released in 1983;
nothing on how it was made), so we chose the nearest documented one: Payut Ngaokrachang's 1955 short, from
the country of the first report of synchronous fireflies.

- Payut Ngao-krachang, Father of Thai Animation, Google Arts & Culture
  (https://artsandculture.google.com/story/sAXhQtVXnGgZWQ): "a 7-minute short called "Amazing
  Incidents""; "The 16mm silent film was screened in 1955"; it "displays a smooth, flowing hand-drawn
  images depicting a street scene in Bangkok". Payut learned that "Saneh had drawn images on sheets of
  cellulose to compose a cartoon story", and "Payut then began experimenting with discarded X-ray films
  from hospitals." "For each second in the film, Payut needed 24 hand-drawn cels." "The camera stand
  captures each cel and creates motion pictures from a series of still images."
- Payut Ngaokrachang, Wikipedia (https://en.wikipedia.org/wiki/Payut_Ngaokrachang), quoting John A. Lent:
  "I used a combat camera and adapted it"; "I made a lot of my equipment from pieces I got from junk of
  World War II military surplus". (Wikipedia gives the 1955 short as 12 minutes; Google Arts & Culture as
  7.)

How the toy follows these:

- Every drawing is new, 24 a second (`DRAWINGS_HZ`): the cel is inked and painted afresh each time, so its
  lines boil a little as a traced drawing does (`cel.rs`). With Reduce Motion they hold still.
- The cel is a sheet of X-ray film cleaned of its picture (`board.wgsl`): a blue-grey base, its density
  uneven, faint pale stains where the emulsion didn't wash off, and fine scratches, different on every
  sheet because every drawing is on a new one. The pages say Payut experimented with discarded X-ray
  film; whether every cel of the 1955 short was one, how the sheets were cleaned and what tint they had, they
  don't say: the blue-grey is our choice.
- The cel is inked on its front and painted on its back, as cels were: "The outline of the drawing is
  inked or photocopied onto the cel", and "gouache, acrylic or a similar type of paint is used on the
  reverse sides of the cels" (Traditional animation, Wikipedia,
  https://en.wikipedia.org/wiki/Traditional_animation). So each leaf mass is an ink line of its own weight
  with the paint inside it laid separately, a little off the line and uneven in tone, both done again for
  every drawing (`cel.rs`). Each mass is inked and painted before the next is laid over it, so only the
  line of the mass in front shows, scalloped; the paint goes on in a flat coat and a lighter stroke toward
  the sky, dragged dry across it (our reading of a painted cel tree, not from the pages above). How Payut himself inked and painted, the pages above don't say.
- Over the boat, from the near bank, the fronds of the nipa palm, inked dark against the sky: "It is the
  only palm considered adapted to the mangrove biome"; "Nipa palms grow in soft mud and slow-moving tidal
  and river waters"; "it prefers the brackish waters of estuaries"; "The leaves extend up to 9 metres (30
  feet) in height"; native to the "Malay Peninsula" (Nypa fruticans, Wikipedia,
  https://en.wikipedia.org/wiki/Nypa_fruticans). That nipa grows at this bend of the Selangor River we
  did not find in a fetched source: it is the estuary's palm, put here by us (`scenery.rs`).
- The stars are spattered on the board, white gouache flicked from a brush, a painter's way with a night
  sky (our choice, not from the pages above). At dawn a mist lies along the water (ours).
- Under it, the board, painted once in gouache: the night sky, the far bank's line of mangroves, the river
  in long flat strokes. Over it on the cel, the trees inked and the fireflies painted as dabs of
  yellow-green with a soft ring of the same paint, the way a light is painted on a cel. Gouache and the
  colours are our choice: the sources don't say what Payut painted with, or whether the 1955 film was in
  colour.
- Shot on 16 mm (`camera.wgsl`): the grain coarse for the gauge, the frame weaving in the gate of a camera
  made over from war surplus, the exposure flickering, the light falling off at the corners, dust.

## The sound: a piphat ensemble

The 1955 film was silent. Its policeman directs traffic swaying "in the manner of Thai classical dancers"
(Wikipedia, above), so the river is played as a Thai classical ensemble would play it, live from the river.

- Piphat, Wikipedia (https://en.wikipedia.org/wiki/Piphat): the ensemble of the ranat ek ("treble
  xylophone"), the khong wong yai ("bass gongs hung in a nearly full circular track"), the ching ("small
  cymbals"), drums and the pi; the ching is the "main beat" or "main timekeeper".
- Ching (instrument), Wikipedia (https://en.wikipedia.org/wiki/Ching_(instrument)): the ching are "struck
  together in a cyclical pattern to keep time and regulate the melody"; "The rhythm typically consists of
  alternating the accented closed stroke with an unaccented open "ching" stroke."
- Ranat ek, Wikipedia (https://en.wikipedia.org/wiki/Ranat_ek): 22 bars "typically made from rosewood",
  two mallets, hard ones "sharp, bright"; a "leading instrument in the piphat ensemble"; each octave
  "divided into seven equal parts".

How the toy follows these (`sound.rs`), and what is drawn:

- Your tap is a ranat ek bar struck with a hard mallet, doubled at the octave (our reading of how the ranat
  is often played; the page doesn't say), over a low bar of the same degree; a friend's tap is a khong wong
  gong. Each tap lands with a small stroke of the ching too (closed for yours, open for a friend's; ours).
  A friend coming is a run of three gongs rising, one going two falling (ours). Each tree's own flashes,
  when its fireflies flash together, are a softer, lower bar (a ranat thum: our choice, not on the pages
  above), so a river in many rhythms ripples and a river in one strikes one chord on the beat.
- Once the river nearly agrees, the ching marks its beat, struck as the river's mean clock comes round
  (the middle of its flash), closed and open strokes in turn, louder once the river is one.
- A night won is a run up the ranat and a low gong.
- The scale is seven equal steps to the octave; each tree has its degree. The bars' and gongs' modes (their
  overtones' ratios, levels and ring) are our own modal synthesis, not measured instruments.
- Under it, very low, the river against the boat (filtered noise; ours).

## Playing together

Friends join by a code or a link (toy-kit `together`), each a firefly on the same river on their own
phone, and every phone shows the same river at the same moment (`sim.rs`, `net.rs`). The river moves in
ticks of a 120th of a second on a shared clock the keeper (the lowest seat) sets; every tap and switch is
numbered by the keeper at its own tick and sent to all, and a phone that hears of one for a tick it has
passed goes back to what it kept a moment before and plays on again with it. The river's arithmetic is the
same to the bit on every platform (`det.rs`: no library sine or exp in it), so the same inputs give the
same fireflies lit. A phone that comes, or whose river ever differs from the keeper's fingerprint, is sent
the keeper's whole river (`snap.rs`). Your own tap answers at once, as a guess, and is put right when the
keeper's numbered copy comes back.
Each player's firefly has a colour of its own by seat, the same on every phone (seat 0 amber, seat 1 blue,
then rose and violet): a tap flies it to the tree in a short arc with a painted trail, and its flash is a
burst of that colour, a ring spreading as far as the fireflies that see it, and a haze of it over the tree
it nudged, so you can see what a friend did and where. A friend coming flies in from the river's edge and
flashes once; one going rises off into the dark, and the river goes on. A firefly left a few seconds
settles into its tree and is gone from sight until it flies again, and by dawn none shows.

## Tools

- `examples/tapper.rs`: a steady tapper for a plan (`plans/night.json`'s taps came from it, and
  `plans/together.json`'s with a friend tapping beside it); run as its header says.
- `examples/step_cost.rs`: what a tick of river costs (the going back in `sim.rs` plays many in a frame).
- `tools/toys/pteroptyx/gates.sh`: the monkey and every plan in one run, each film made into an MP4 at once
  so the frames never fill the disk; run as its header says.
