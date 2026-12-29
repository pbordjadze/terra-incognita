# Ice Jam: sources

The Lena's spring ice drift past Yakutsk, Sakha Republic, in May. Ice from upstream lodges at a narrows
below the town, and the water backs up behind it. The toy is played in the cut paper of Mikhail
Tsekhanovsky's *Pochta* (Leningrad, 1929).

Nothing is fetched at run time and the toy loads no data files. The reach, the ice and the town are made
by code from the numbers below. Quotations are from pages fetched while the toy was built (Dec 28, 2026).
Anything not quoted is our reading, and says so.

## The place

- **Yakutsk, 62.03° N, 129.73° E** (`PLACE`). Wikipedia (*Yakutsk*, https://en.wikipedia.org/wiki/Yakutsk)
  says the city "lies entirely on its western bank" of the Lena. The river "is impassable for long periods
  of the year when it contains loose ice", and when "the water level is too high and the river is turbulent
  with spring flooding". The toy's town is on the left bank of the screen, the western bank as the river
  runs north, down the screen.
- **The reach is drawn, not surveyed.** The narrows, the islands and the shoal that ties the island to the
  far bank are made for each spring from its seed (`river.rs`). The real Lena at Yakutsk is many kilometres
  wide and braided with islands. The toy keeps a single gap where the ice can lodge, so that the jam has one
  place to form and can be seen.
- **The town:** one-storey wooden houses in two streets on the low terrace, plots behind them, larches,
  depth stakes on the bank, and a river steamer that passes once the ice has gone. These are drawn from the
  general look of the place. No street plan was used.

## The rules

- **North-flowing rivers break up from upstream.** NASA Earth Observatory, *Floods on the Lena River*
  (https://science.nasa.gov/earth/earth-observatory/floods-on-the-lena-river-7736): "Like other
  north-flowing rivers, the upper reaches of the Lena melt before their downstream counterparts." Its images
  of May 2007 show water spreading upstream "indicating that ice still jams part of the river", and "the May
  floods along the Lena and its tributaries inundated more than 1,000 houses". In the toy, loose ice arrives
  from the top of the screen into a reach whose lower end still holds.
- **Jams are broken by explosives in earnest.** The Deseret News, May 22, 2001
  (https://www.deseret.com/2001/5/22/19587428/bombs-break-up-ice-blockage-in-siberian-river-city-on-alert/),
  from wire reports: Sukhoi-24 bombers dropped 72 bombs over several days on a huge ice jam 35 miles from
  Yakutsk, and the river had already destroyed most of Lensk upstream. The toy's three charges a spring are a
  small version of this. They are three bundles of dynamite on a plank by the narrows, thrown by hand; each
  one thrown leaves a burnt patch where it stood. That part is our invention.
- **Ice grips ice, and the push runs through a few floes.** The floes are discs that collide, with Coulomb
  friction (μ 0.12 between floes and 0.25 against the bank), solved by sequential impulses after Erin Catto's
  method (as in Box2D), ten passes a step at 60 steps a second (`ice.rs`). The load in a packed jam is
  carried along chains of floes, not spread evenly. This is the force-chain picture of granular matter,
  measured in photoelastic discs by T. S. Majmudar and R. P. Behringer, *Contact force measurements and
  stress-induced anisotropy in granular materials*, Nature 435, 1079 (2005). The toy draws a contact as a
  dark line of crushed ice from floe centre to floe centre when its force is large (as the bright fringes run
  through loaded photoelastic discs), with rubble piled where a chain meets the shore. Every floe is the same
  white paper, so only the lines tell which one carries the jam: the floe they meet in.
- **Water backs up behind a jam.** When the ice in the narrows is held still and packed (`Ice::held`), the
  water level rises, fastest at first and slower as it spreads up the wider bank (the river's flow stored over
  a growing area: dL/dt ∝ 1/(0.4 + L)), from the usual level to the crest in 36 s on the first spring and 24 s
  on the hardest. It shows as the water's foamy edge climbing the banded bank, a row of four gauge posts going
  under one after another, and a dark wet mark left on the bank where it stood. When the jam breaks, the stored water surges and carries the ice off. The rise and the surge
  are a sketch, not hydraulics: there is no flow model, only one level for the reach.
- **The current drives the ice.** Each floe is dragged toward the local current with a time constant of
  1.6 s. The current is faster where the channel is narrower and bends round the islands.
- **Fields.** One floe in 48 is a "field", a sheet wider than half the gap. Two such sheets, or one with the
  smaller floes packed behind it, arch across the narrows. Real jams lodge on large sheets, islands and
  shoals. The sizes are chosen so that a newcomer's first spring jams within a few seconds.
- **Losing.** If the water tops the bank, the river's water spreads across the terrace and stands half up
  the houses' walls, floes are stranded among them, and after a few seconds the pressure cracks the jam by itself. The river clears and the next
  spring begins. A real jam flood lasts days, not seconds.
- **Winning.** Once the last of the spring's ice is in and too little is left above the narrows to bridge
  them, the steamer whistles out, a red flag goes up by the dynamite, and the village has one more house the
  next spring.
- **Harder springs:** thicker ice (each charge cracks a thick floe into fewer, bigger pieces), a second
  island, a second bend, a quicker rise, and more ice. Fields get smaller relative to the gap, so the jam is
  carried by an arch of several floes, not one.

## The switches

- *Ice grips ice*: off, the floes slide past each other without friction, and a jam hardly forms.
- *The current drives the ice*: off, the floes drift only on what they had, and the ice comes to rest.
- *Water backs up behind a jam*: off, the level falls back, and a jam never floods the town.

## The style: Pochta, the long way

- Wikipedia, *Mikhail Tsekhanovsky* (https://en.wikipedia.org/wiki/Mikhail_Tsekhanovsky): *Pochta* "ended
  with a mix of traditional and cutout animation (called flat marionettes at the time)". Then "in 1930 a
  musical score by Mikhail Deshevov was added along with a voiceover and some text by Daniil Kharms", and
  "the positive was colorized by hand". (The composer is Vladimir Deshevov. Wikipedia's *Post (film)*,
  https://en.wikipedia.org/wiki/Post_(film), lists "Music by Vladimir Deshevov".)
- **As built.** Each drawing is laid out as cut paper on a stand (`stand.rs`, `scene.rs`). Every outline is
  cut with scissors: resampled into straight cuts with a seeded wobble, and each piece is printed with a
  pattern (hatching, ripples, planks, needles, a crust). Pieces sit in layers, each lifted a little with a
  shadow under it. The stand is shot to a grey picture with a dye number per piece (`camera.rs`,
  `paper.wgsl`). Each lifted piece shows its cut edge: the same outline a hair larger and toward the lamps,
  in the paper's pale core, as a thick sheet's edge catches the light. The terrace is laid as several big
  sheets cut on the diagonal and overlapping, and each log house is three or four papers (its front, its side
  going back on the diagonal, its roof and the roof's far slope), in several shapes and storeys.
- **The print** (`print.wgsl`): a black-and-white print curve, then the dye brushed on by hand per drawing,
  a little off the edges and streaky; grain, a ±1.5% flicker, gate weave, dust, a vignette and an iris that
  opens each spring.
- **On twos.** The paper moves at 12 drawings a second (4 with Reduce Motion), while the projector runs at
  the display's rate.
- Our reading, not from those pages: the palette of dyes (river blue, earth, larch green, red, wood, sand),
  the strength of the brush's slip, and the constructivist ground of flat bands.

## The sound

- compozitor.spb.ru, *Deshevov V. Sonata, Allegro, Meditations, Etudes*
  (https://compozitor.spb.ru/eng/catalog/piano/deshevov-v-sonata-allegro-meditations-etudes/): "Vladimir
  Mikhailovich Deshevov (1889–1955)"; *Rails* (1926) is described as "industrial" incidental music for a
  staging; his piano pieces "attracted attention because of their striking theatricality and choreographical
  plasticity"; and among his works is the music "to the first sounded children's cartoon *Post* (1930,
  after Samuil Marshak)".
- **As built** (`sound.rs`), on the kit's optical track (`toy_kit::voice::optical`), as a 1930 sound print
  was: the band ends near 4.2 kHz, with hiss and the track's overload. A piano of three-partial strings plays
  a walking bass while the ice drifts; while a jam holds, repeated notes in the manner of *Rails* speed up and
  rise with the water; a whole-tone run falls when the jam goes, and a low cluster sounds when the water tops
  the bank. The ice is band noise for grinding and a stick-slip saw for the creak of loaded floes, the water a
  low rumble and a rush in the surge. The town's alarm bell (a bell's inharmonic partials) rings once the water
  is a third of the way up, faster as it nears the crest, and stops when the water is over or the jam goes. A
  charge is a fuse's hiss, a crack, a boom pitched by the floe's size
  and the clatter of pieces. A tap with no charge left is a dull knock. Under a blast the rest of the sound drops away for a
  moment, so it lands as a hit. The steamer whistles on two notes and the piano climbs an E major chord.
- Our reading: none of this is Deshevov's music. The notes, the tempo and the piano's voicing are ours, made
  to sound like the machine music of his years.
