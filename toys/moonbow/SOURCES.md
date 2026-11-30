# Moonbow: sources

What the toy follows and what it draws. It loads no data: the gorge, the spray, the bow and the print are
made by code (`src/optics.rs`, `src/exposure.rs`, `src/print.wgsl`, `src/project.wgsl`, `src/sound.rs`).
All pages below were fetched on November 30, 2026.

## The place

- **Victoria Falls (Mosi-oa-Tunya, "the smoke that thunders")**, on the Zambezi between Zambia and
  Zimbabwe: 1,708 m wide and 108 m high; its spray rises over 400 m and can be seen from 50 km. From
  Zimbabwe (west) to Zambia (east) its sections are the Devil's Cataract, the Main Falls, Rainbow Falls
  and the Eastern Cataract. The river is in flood from February to May, highest in April (Wikipedia,
  "Victoria Falls").
- **The Knife-Edge** (25.858° E, 17.926° S), the bridge on the Zambian side: it "offers a unique
  perspective" back along Rainbow Falls, and "the remainder of the Victoria Falls is obscured from here";
  the Eastern Cataract runs dry in the dry season (siyabona.com, "Knife's Edge").
- **The lunar rainbow** is seen on the nights around the full moon (about three a month), best shortly
  after moonrise, from the Zambian side along the Eastern Cataract, looking west with the moon behind you;
  it looks white or silver to the eye. The best months are about June to August: at peak flow the spray is
  too thick to see much (victoriafalls-guide.net, "Lunar rainbow"). "As the night moves on, the moonbows
  lower deeper into the gorge" (Embassy of Zambia, zambiaembassy.org/node/2880).

## The rules it follows

- **The bow is a circle round the point opposite the moon.** A ray that enters a drop, reflects once and
  leaves bunches at its angle of least deviation (Descartes), about 42° from the antilunar point; a ray that
  reflects twice bunches near 50–53°, its colours reversed (the second bow); between them the sky is darker
  (Alexander's band), and inside the first bow it is brighter (Wikipedia, "Rainbow"). `optics.rs` computes
  each colour's angle from water's index (a Cauchy fit to measured values: 1.3311 at 700 nm, 1.3330 at
  589 nm, 1.3435 at 400 nm), not typed in: the first bow's red at 42.4°, violet at 40.9°; the second's red
  at 50.3°, violet at 53.0°. The bow's centre stands below the horizon by the moon's height.
- **Too dim for colour.** Moonlight is too faint to excite the eye's colour receptors, so a moonbow looks
  white; long-exposure photographs show its colours (Wikipedia, "Moonbow"). The first switch, off, lets the
  eye see colour: the bow fills in on its own.
- **The moon must be low.** A bow shows only while the moon is lower than 42°; above that, the circle is
  wholly below the horizon (Wikipedia, "Moonbow"). The second switch, off, raises the moon to 56°: the bow
  sinks into the gorge and is gone.
- **A second bounce.** The third switch takes the second bow (and Alexander's band) away.
- **The river in flood.** The spray is what makes the bow; the fourth switch, off, is the dry season's low
  water: the plume thins, the Cataract's water turns to bare rock, and the bow fades with the drops.

## Drawn (not measured)

- **The bow is drawn five times wider than it is.** A real moonbow's colours span under two degrees, a few
  pixels on a phone (`optics::WIDEN`). Each band is also smeared by the moon's half-degree disc.
- **The lens**: the first bow spans about 0.43 of the frame's width, wider than any one lens takes in; the
  gorge, the far rim's trees, the near ledge and the leaves are composed, not surveyed.
- **The moon fixed at 22°**, soon after moonrise; the near rim's shadow over the deep chasm (why the bow's
  legs fade before they reach the water) is drawn, as is how much spray each part of the gorge holds.
- **The long exposure**: a held finger is a camera's open shutter. The bands fill one at a time (the first
  after 0.12 s, the next every 0.36 s, each taking 0.6 s to flood the arc from the point nearest the finger,
  1.1 s to drain): a stand-in for the colourists, below, not for any camera.
- **The tune**: "Au clair de la lune" (traditional, French), its first three phrases one note a band,
  played on a C pentatonic scale; its one B is played as a C.

## The style: Élisabeth Thuillier's workshop, hand-coloured prints (Paris, 1897–1912)

- **What it was.** Élisabeth Thuillier ran a colouring workshop in Paris of more than two hundred women who
  coloured films by hand, Méliès's among them; "Each colourist was assigned a single tone", working with a
  brush of a single horsehair, probably from four basic dyes, to more than twenty colours on a film
  (Wikipedia, "Élisabeth and Berthe Thuillier"). In her own words (via ACMI): "We used very fine aniline
  dyes"; "Each specialized worker applied only one color, and there were often more than twenty colors to
  apply on one film"; painters "coloured each frame with brushes as fine as a single camel hair", with a
  magnifying glass. ACMI notes the prints' "soft outlines and multitude of hues, which changed from
  frame-to-frame".
- **Colour over a grey stage.** Méliès's sets, costumes and make-up "were coloured in different tones of
  gray" (Wikipedia, "Georges Méliès"); the dyes went on afterwards, "directly on film stock with brushes"
  (Wikipedia, "A Trip to the Moon").
- **How it wandered.** "colors tended to extend quaveringly beyond the objects", and Tom Gunning: "the color
  hovers over the object rather than inheres in it" (The New Republic, January 22, 2016). The 1993
  Filmoteca de Catalunya print's colour is "surprisingly accurate but at times not very precise"
  (Smithsonian Magazine, on the Lobster Films restoration). filmcolors.org (University of Zurich): "soft
  outlines", the "application of color varies from frame to frame".
- **Speed.** Méliès preferred 12–14 frames a second (Wikipedia, "A Trip to the Moon").

**As built** (`print.wgsl`, `project.wgsl`): the scene is first a grey photograph of a painted stage. Over
it, one colourist a pot lays one transparent dye (Beer–Lambert: the paper's light times the dye's
transmittance to a depth), each in brush strokes with ragged row ends, a wandering edge, streaks and a dye
pooled at its rim; each colourist's registration slips a little on every drawing, so colours boil and
overrun their outlines frame to frame. Drawings are made fourteen a second and projected: gate weave, the
arc lamp's flicker and hot centre, dust and a scratch. Reduce Motion holds the weave and the boil still.
Invented: the strokes' shapes, how far a colour strays, which colourist paints what.

**Paint by Moonlight's palette.** The dyes are Paint by Moonlight's pots on its night and paper: the sky
nightshade, the spray lavender, the trees and leaves moss, the near ledge oxblood, the stars gold, the
rock midnight; the bow's six bands are the six pots in rainbow order (oxblood, rose, gold, moss, midnight,
lavender), each band its colourist's fill, with the gold sparkles of a fill at its flood fronts.

## The sound

A 1902 screening, heard from the seats.

- **The pianist** at an upright under the screen: each band of colour that floods in plays the next note of
  "Au clair de la lune"; a held finger is the sustain pedal (notes ring while the shutter is open, and the
  dampers fall when it closes, with the pedal's wooden thump). Three strings a note a few cents apart, the
  partials a little sharp (a stiff string), the high ones dying first. Silent films were accompanied live,
  often by a pianist in small houses (Pacific Standard, Matt Novak, 2012). Drawn: the voicing, the tuning.
- **The bruiteur's falls.** A rain box, a "canvas covered wooden box containing dried peas or small
  stones", rocked to and fro (V&A S.388:1-2002, about 1900, perhaps from the Britannia Theatre, Hoxton), for
  the spray; and a wind machine, a slatted drum turned against canvas, whose pitch and loudness rise with
  the crank's speed (Wikipedia, "Wind machine"), for the roar. Both thin out at low water. Revolving
  cylinders of lead shot also made water sounds (Pacific Standard). Drawn: every rate and filter.
- **The projector**, cranked by hand: the claw's click fourteen times a second, never quite even.

## Museum card

- https://en.wikipedia.org/wiki/Victoria_Falls — the falls, their sections, size and spray, with
  photographs. Wikimedia (Wikipedia). Fetched November 30, 2026.
- https://en.wikipedia.org/wiki/Moonbow — the lunar rainbow, why it looks white, Victoria Falls among the
  places to see it, with long-exposure photographs. Wikimedia (Wikipedia). Fetched November 30, 2026.
- https://www.acmi.net.au/stories-and-ideas/mother-and-daughter-duo-who-coloured-first-films/ — Élisabeth
  and Berthe Thuillier's workshop and its hand-coloured prints, with frames. ACMI (Australian Centre for the
  Moving Image, Melbourne). Fetched November 30, 2026.
- https://filmcolors.org/timeline-entry/1212/ — hand colouring on early film, with frame scans. Timeline of
  Historical Film Colors, University of Zurich. Fetched November 30, 2026.
- https://collections.vam.ac.uk/item/O74191/sound-machine — a theatre's rain box of about 1900 (the sound).
  Victoria and Albert Museum. Fetched November 30, 2026.

## Corrections to the brief

- The brief set the viewer on the Zambian rainforest path facing the Main Falls. From the Zambian side
  (the Knife-Edge) the Main Falls are hidden; you face Rainbow Falls and the Eastern Cataract, and the
  moonbow viewing is along the Eastern Cataract. The toy is built from there.
- The flood runs February to May (peak April); the moonbow is best about June to August, when the spray
  thins enough to see it.
