# Fonserannes: sources

The Fonserannes locks (écluses de Fonserannes), on the Canal du Midi at Béziers, Hérault, France
(43.345 N, 3.198 E). Every page below was fetched on December 28, 2026; quotations are verbatim. What is
simplified or invented is said under each heading.

## The real thing

**The flight.** "Fonserannes Locks", Wikipedia (https://en.wikipedia.org/wiki/Fonserannes_Locks):

- the locks "consist of eight oval-shaped lock chambers" with nine gates, raising boats "a height of
  21.5 metres (71 ft)" over "a distance of 300 metres (980 ft)";
- the chambers are oval, characteristic of the Canal du Midi;
- built as an eight-rise with a ninth lock across the Orb; "However, in 1858 an aqueduct was built to
  replace the crossing of the Orb." "Boats now enter and leave the lower end of the flight through the
  side of chamber seven", and "The flight is therefore effectively made up of six locks" (fetched again
  December 28, 2026: the museum card says only the aqueduct and the side exit);
- the subcontractors were the brothers Michel and Pierre Medailhes; the inclined plane beside it (1983)
  was abandoned in 2001.

**The canal and its water.** "Canal du Midi", Wikipedia (https://en.wikipedia.org/wiki/Canal_du_Midi):

- "building at Fonserannes a row of eight lock chambers to the Orb"; the work ended at Béziers in 1681;
  "in October 1680, Riquet died during construction"; construction ran from 1666 to 1681;
- "The longest canal pound is 53.87 kilometres (33.47 mi) between Argens Lock and the Fonserannes
  Locks" (the long pound above the flight);
- the key challenge: Riquet "was to convey water from the Montagne Noire"; the Bassin de Saint-Ferréol is
  "a large earth dam across the mouth of the valley of the Laudot stream"; the Rigole was "completed in
  1665 and used to prove that it is possible to bring water to the highest points";
- the locks are "oval shaped locks 30.5 m (100 ft) long, 6 m (20 ft) wide at the gates and 11 m (36 ft) wide
  in the middle", a design "intended to resist the collapse of the walls";
- the early boats "were twenty metres long and were hauled by horses or men"; "Platanus (plane trees)"
  line it.

**The rules as played** (`flight.rs`, `boats.rs`):

- A staircase: chamber k is empty at the level of step k-1 and full at step k, which is the next
  chamber's empty level. So a chamber is filled only from the one above and emptied only into the one
  below, and a full chamber over an empty one shares its water exactly (the chambers are the same size):
  both end at the step between, the upper empty, the lower full. This is the geometry of any staircase
  lock; the sources above give the eight chambers, 21.5 m and the oval's size.
- Water let into a chamber that can't hold it runs over its walls into the chamber below, and on down.
- The flow through raised paddles grows as the square root of the head (Torricelli's law, the ordinary
  orifice law; switchable).
- A mitre gate opens only when the levels either side are equal: the head presses its leaves shut
  (switchable). The keepers open a gate for a waiting boat as soon as the levels are level, and shut it once
  the boat is clear.
- One boat to a chamber; two going opposite ways in neighbouring chambers, levels equal, pass through the
  one gate.
- Drawing a chamber of water from the long pound lowers it; the Montagne Noire's water slowly makes it
  good (switchable: off, the sun and the banks take it).

**Simplified or invented.** The toy shows the flight before 1858, all eight chambers worked, with the basin
below standing for the Orb. It is drawn as a section along the flight (as engineers' plates draw locks), so
each chamber's water stands at its true height beside the next; heights are drawn about seven times larger
than lengths so each step shows. The long pound is drawn cut through at the top gate and then running back
in perspective toward the Montagne Noire; the mud flats along its banks are drawn wider than they would be,
so its water's fall shows (the real pound would lose centimetres). Time runs fast: a
chamber fills in about a second, not minutes, and a boat is through a gate in two. The long pound's area is
set at 24 chambers so the gauge moves (the real pound is 54 km long); the keepers' staff is drawn three
times larger in its own detail circle, as engineers' plates draw details, one bold mark a lockful, its red
foot the mud line (a real staff is marked in centimetres); its mud line, its feed rate and the dry summer's slower feed are ours. The
chambers' freeboard (0.55 m), floors and the barques' draught are ours. The game's goes, the dusk, the
search that sets each go (`solve.rs`, which keeps to taps that leave every chamber empty or full) are the
toy's.

**Béziers on the horizon.** Cathédrale Saint-Nazaire de Béziers, Wikipédia
(https://fr.wikipedia.org/wiki/Cath%C3%A9drale_Saint-Nazaire_de_B%C3%A9ziers): built "sur un large
promontoire qui domine la plaine de l'Orb"; "La cathédrale est dominée par une tour carrée de 48 mètres de
hauteur". Drawn as a square tower and a nave over the roofs on a hill beyond the basin; that it shows from
the locks this way, and where, is ours.

## The look: Épinal's imagerie

Imagerie d'Épinal, Wikipédia (https://fr.wikipedia.org/wiki/Imagerie_d%27%C3%89pinal):

- "Jean-Charles Pellerin, maître cartier, va fonder une imagerie en 1796."
- "une image gravée dans une planche de bois" (xylographie), printed on a hand press called "Gutenberg";
- the colourist, "au moyen de pochoirs, il applique à l'aide d'une brosse ronde les différentes
  couleurs";
- "Les pantins, les théâtres de papier, les constructions puis, lors de la Première Guerre mondiale, les
  sujets militaires sont autant de domaines où la diffusion est importante."
- "Vers 1850, l'apparition de la lithographie offre de plus larges possibilités à l'artiste."

Images d'Épinal, Wikipedia (https://en.wikipedia.org/wiki/Images_d%27%C3%89pinal): prints "rendered in
bright, sharp colors" on a "popular subject"; Pellerin "named the printing house he founded in 1796
Imagerie d'Épinal". A sale listing (https://edition-originale.com/en/works/artworks-12/19th-century-prints-and-lithographs-50/construction-n-106-pont-fortifie-1890-26128)
describes an Épinal "Grande Construction", a sheet to cut out and assemble, "lithographie couleurs" (this
one later and lithographed).

**As built.** The picture is a construction sheet's pieces, printed twice over:

1. `cut.wgsl` lays out the pieces as they lie now, the flight cut through along its length: the sky with
   its sun, Béziers on its hill and the plain's fields, the hill's earth and rock beds hatched as a section
   is, the eight chambers' masonry, water, far walls and gates, the long pound running back between its
   plane trees, the boats, the keeper, the herons; each pixel saying which piece and what it's made of,
   with the marks a woodcutter cuts inside a piece (stone courses, planks, ripples as short dashes, leaves
   as crescents, the clouds scalloped, the vines as ticks).
2. `press.wgsl` prints the key block: a black line wherever one piece meets another, the ink uneven as a
   hand press leaves it, the paper's tooth showing through. Then four stencils, red, blue, yellow and brown,
   each sampled from its own offset (laid a little off the key block, the same all go) with its knife edge
   wandering, brushed through with a round brush (the colour swirls thicker and thinner). Greens are blue
   brushed over yellow. Night is a dark blue wash over the sheet, the lamps left bright.

The pieces move as cut pieces slide, whole; a boat arriving or leaving is laid in a broken dither.
Invented: the four colours' exact pigments, green by overlap, the sun's and clouds' cuts, the night wash.
The sources fetched give three or four colours brushed through stencils but not the order or the inks.

## The sound

No sound goes with an Épinal sheet: prints were sold silent. So the sound is the place's own, live from
the simulation (`sound.rs`), with the pipes of the hills the canal's water comes from:

- the bodega: "Bodega or craba is an Occitan term for a type of French bagpipe played in Montagne Noire",
  "particularly within the French departments of Tarn, Aude, Hérault, and Haute-Garonne"; "The bag is
  generally of goatskin (or sometimes sheepskin)"; a "chanter (graile) on which the melody is played,
  using a double-reed" and a "drone (bonda) which sounds a continuous harmonising note", which "rests on
  the shoulder of the player, and uses a single reed" (Wikipedia, https://en.wikipedia.org/wiki/Bodega_(bagpipe));
- built here: a single-reed drone (a hollow, odd-harmonic tone) and a double-reed chanter (a narrow bright
  pulse through a body resonance), the bag's pressure bending both (flat as it fills, a fall as it empties);
  a grace note above each new note. Played while a boat is hauled, a note for each step a boat climbs
  (up the scale) or comes down (down it), a dance tune when the day's boats are through, the bag let go
  when the pound sits in its mud. Invented: the scale (a mixolydian on G), the tune, the drone's pitch.
  The fetched pages give no tuning or repertoire.
- the paddle gear: a pawl's clicks over the rack while the paddle is wound up, a clatter and a thud
  when it drops; the water through the paddles, higher and harder the greater the head; a hiss where jets
  shoot over the lower water; a falling rush where a chamber runs over; the gate leaves' creak as stick and
  slip in the oak; the cicadas of the plane trees in the heat of the day, quiet at dusk; a scops owl's
  note at night; a heron's croak over the mud. All drawn, not recorded: their pitches and rhythms are
  ours.
