# Hatchlings: sources

What the toy follows and what it draws. It loads no data: the beach, the sea, the hatchlings and every
stroke are made by code (`src/beach.rs`, `src/hatch.rs`, `src/scene.rs`, `src/figures.rs`, `src/brush.rs`,
`src/brush.wgsl`, `src/land.rs`, `src/drawing.rs`, `src/sound.rs`). All pages below were fetched on November 30, 2026.

## The place

- **Tortuguero, Limón, Costa Rica** (about 10.55° N, 83.52° W): the beach on the Caribbean coast inside
  Tortuguero National Park, the green turtle's largest nesting beach in the Atlantic. The Sea Turtle
  Conservancy's page on it: "The black sand beach of Tortuguero draws the largest nesting population of
  green turtles", and "Nesting season for green turtles runs from June through November each year"
  (conserveturtles.org/tortuguero-national-park/). Hence the sand here is painted black, not pale.
- The coast runs north-west to south-east, the open sea to the north-east; a waning crescent rises out of
  the sea in the east before dawn. The view looks out to sea from the foot of the dune; the crescent is put
  a little left of straight out (drawn: the frame's choice, within the eastern sky).

## The rules it follows

From Lohmann & Lohmann, "Orientation and open-sea navigation in sea turtles", *Journal of Experimental
Biology* 199: 73–81 (1996), doi:10.1242/jeb.199.1.73, quoted from its text:

- **They come out at night and go straight.** "Hatchlings nearly always emerge from their nests at night
  (Mrosovsky, 1968; Witherington et al. 1990)." "Hatchlings usually begin to crawl seawards within a few
  seconds of emerging and continue on a straightline course until they enter the ocean." `hatch.rs`: a
  hatchling climbs out facing any way and turns as soon as it can see.
- **The sea is the brighter horizon.** "Because water reflects more moonlight and starlight than does land,
  the oceanic horizon at night is nearly always slightly brighter than the landward horizon." `Beach::horizon`
  gives the seaward half a third more light than the landward, and the crescent's own direction a little
  more. Their eyes do the rest: `steer` compares the brightness each eye sees and turns toward the brighter.
- **Low and bright, away from the dark and high.** "hatchlings find the ocean by crawling towards the lower,
  brighter seaward horizon and away from the dark, elevated silhouettes of vegetation and dunes." "The
  orientation of hatchlings thus appears to depend on both the brightness of the light and its elevation."
  `Beach::horizon` raises the dune's silhouette the nearer the hatchling is to it, and the sky above a high
  skyline is darker. The third switch flattens the dune: the landward horizon goes as low as the sea's, the
  contrast between them drops, and the tracks wander wider.
- **Without the horizon they are lost.** "Hatchlings released on a beach with their eyes covered, for example,
  were disoriented and unable to find the water (Carr and Ogren, 1960; Mrosovsky and Shettleworth, 1968)."
  The second switch takes their sight of the horizon away: they wander.
- **Nearer lights lead them astray.** The Tico Times (Oct 25, 2026, ticotimes.net): "Hatchlings find the sea by
  moving toward the brightest horizon"; "Light from hotels, homes, streets and businesses can outshine it and
  pull the young turtles inland"; at Tortuguero, "In March 2023, the Costa Rican Electricity Institute (ICE)
  installed 71 red-light lamps in Tortuguero to reduce the problem", and a study there "found that 15%
  crawled toward artificial light under white lamps … compared with 5% under red light". A lamp adds its
  light to the horizon falling off with its distance squared (`Beach::horizon`): a torch held near, or the
  village's windows when the first switch lights them. Very near a lamp the same rule makes them circle it.
- **They come up together.** Santos et al., "The anti-predator role of within-nest emergence synchrony in
  sea turtle hatchlings", *Proc. R. Soc. B* 283: 20160697 (2016, PMC4947888; green turtles on Trindade):
  groups of 1 to 175 hatchlings, "Most nests produced all hatchlings within a single group", "The vast
  majority of hatchlings emerged at night"; their walk to the sea is timed at "a crawling speed of 5 m per
  minute". `hatch.rs`: a rush of four a second for eighteen seconds, then the stragglers.

## Drawn (not measured)

- **Time runs about four times fast.** The crawl is 0.3 m/s at full stride (the real is some 5 m a minute),
  with rests; the beach from nest to swash is about four metres (nests at Tortuguero lie anywhere from the
  vegetation down to the high-tide line). A nest's run takes a half minute instead of two.
- A clutch of 75 to 95 coming up (Tortuguero's clutches are about a hundred eggs; not all hatch).
- The turtles' look: five centimetres long, dark above, the pale edges of the shell and flippers (as
  photographs of green turtle hatchlings show; no fetched source), front flippers rowing in alternation
  with the opposite rear one (the gait on land is drawn: no fetched source settles the hatchling's).
- The surf: waves five to nine seconds apart, each running a metre or two up the sand. A hatchling the wash
  reaches is in the sea.
- The torch's and windows' brightness, the eyes' fields (nearly a half turn to each side, dim behind), how hard they
  turn, the rests.
- The camera: crouched 0.9 m up at the foot of the dune, looking out and down; it sways slowly along the
  beach and back, never cutting. Every minute and a quarter, and whenever the village is lit or the dune
  flattened, it turns round (a whip of dragged strokes, not a cut) to the water's edge looking back up the
  beach: the dune (1.6 m of sand and a thicket of sea grape on its crest, 3 m in all), a few palms, and the
  village's houses behind on stilts, tin roofs and lit windows when the switch is on.
- **Paint by Moonlight**: its paints (the dark theme's night, ink, muted and outline; paper; nightshade plum;
  gold; midnight, rose, lavender, moss) are the only colours, and gold only for the crescent, the stars and
  the sparkles; its fill moment (colour flooding out from a touch, two gold sparkles at its edge) is where a
  hatchling reaches the water; its note per fill is the piano's.

## The style: Georges Schwizgebel's paint on cels (Geneva; *La Course à l'abîme*, 1992)

Followed from the Swiss Films director's portrait of Schwizgebel (swissfilms.ch, "5566_Schwizgebel_en.pdf":
Olivier Cotte's essay and his 2006 interview, and the filmography's credits), quoted:

- **Painted, not drawn, with a brush, image by image.** "the most important part of his work is based on the
  use of large touches of vivid colours applied with a brush, image by image. The films are painted and not
  drawn because the contour line is rarely traced … it is research on the light and texture of the acrylic
  media spread on the very smooth base of the celluloid sheet." Credits: "Technique: Acrylic painting on
  cellulose" (*La Course à l'abîme*, *Le sujet du tableau*), "Gouache on cellulose" (*Le vol d'Icare*,
  *Perspectives*), "Painting on cellulose" (*Jeu*). `brush.rs`/`brush.wgsl`: every mark is one stroke of a
  loaded brush on a cel, nothing outlined; each drawing is painted from nothing.
- **Hard brushes.** "Yes, I tend to use hard brushes. Those used for oil painting." The stroke's bristles each
  carry their own paint, clump, wander, run dry toward the stroke's end and break over the cel's tooth.
- **A loose brush over a precise movement.** "when you have a perfectly precise movement, you can be very
  liberal with the brush because the movement is reconstructed. The viewer imagines the precise movement."
  The simulation is exact; each drawing places every stroke again a little differently (the boil).
- **The background animated too.** The background "subsequently darkens and becomes totally animated so that
  the moving characters in the picture are no longer cut out on a fixed background": sky, sea and sand are
  repainted in every drawing like the hatchlings.
- **No cuts; the camera moves through one painting.** "Having to make a cut almost amounts to failure. I
  myself like to have a sequence shot." *La Course à l'abîme*'s camera moves "at a constant speed". The toy
  never cuts: its camera sways slowly along the beach and turns round to the land and back, each view
  sliding into the other with every stroke dragged by the turn; flattened, the dune and its trees sink into
  the sand as the painting changes shape.
- **Drawn here, not from the sources:** twelve drawings a second (each shown for two frames, as on twos; the
  portrait gives "three drawings every two seconds" for one film's decor, so his rates vary); the bristle
  model; the order of laying (sky, crescent, sea, surf, sand, then turned round the village, dune and thicket,
  then nests, tracks, hatchlings, last the creepers);
  a dark card under the cel, covered by a flat ground stroke per row before the textured ones.
- Correction to the brief: *L'Année du daim* is 1995 (the portrait's filmography), not 1985.

## The sound

From the same Swiss Films portrait: his films are "entirely subjugated to the musical framework which is very
clearly chosen upstream"; credits name a piano (*La jeune fille et les nuages*: "Music: Félix Mendelssohn …
Piano Louis Schwizgebel"; *Zig Zag*: Beethoven's Bagatelle Op. 119 No. 9, "Piano: Louis Schwizgebel"), a
string quartet (*L'Année du daim*: "Music: Philippe Koller, Interpretation: Quatuor Ortys"), and sound
effects added "in order to add weight, corporality to the objects painted and animated (this is the case
especially with L'année du daim)". The NFB's page for *Jeu* credits Prokofiev "performed by the Orchestre de
la Suisse Romande, conducted by Philippe Béran, with soloist Louis Schwizgebel-Wang".

- **The piano** (`sound.rs`, struck strings of a few stretched partials with the felt's thump): each hatchling
  that reaches the water plays the next note of a sixteen-note pentatonic cycle in D, held to an eighth-note
  beat (112 a minute), in phrases of four with a breath between, at most three waiting (the rest of a rush
  arrive unsung), so a rush is a tune you can follow. Paint by Moonlight's note per fill, on Schwizgebel's
  instrument. A finger's touch answers at once with a low D.
- **The quartet**: viola and cello hold an open fifth (D2, A2) under the night, bows swelling; a held torch
  adds the violin's high harmonic, trembling near the bridge, for as long as the light is on; the village's
  lights bring the cello's rub a semitone above the root (E♭).
- **The foley**: each flipper stroke a dry tap, like a brush's heel on a cel (as many as are rowing, louder
  the nearer); each wave a brushed wash up the sand and a hiss as it drains; the sea's low murmur.
- Drawn: every timbre, the tune, the levels. Nothing is recorded or sampled.

## Museum card

- **Real** · Sea Turtle Conservancy, "Tortuguero National Park" — https://www.conserveturtles.org/tortuguero-national-park/
  — the black-sand nesting beach, its green turtles and season, from the conservancy that has worked there
  since 1959 (host: conserveturtles.org, the organization itself; fetched 2026-11-30).
- **Real (the science)** · Lohmann & Lohmann 1996, *J. Exp. Biol.* — https://doi.org/10.1242/jeb.199.1.73
  — the review of how hatchlings find the sea: the lower, brighter seaward horizon (host: The Company of
  Biologists; fetched 2026-11-30).
- **Look** · Georges Schwizgebel, *Jeu* (2006), NFB — https://www.nfb.ca/film/jeu/ — the film's page at the
  National Film Board of Canada, its co-producer (fetched 2026-11-30).
- **Sound** · Swiss Films, director's portrait of Georges Schwizgebel —
  https://www.swissfilms.ch/upload/media/legacy/2723/5566_Schwizgebel_en.pdf — his films' music and its
  players, film by film (host: Swiss Films, the Swiss film promotion agency; fetched 2026-11-30).
