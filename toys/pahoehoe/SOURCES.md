# Pāhoehoe: sources

What the toy follows and what it draws. It loads no data: the lava, the coast, the film and the record are
made by code (`src/flow.rs`, `src/coast.rs`, `src/stencil.rs`, `src/batik.rs`, `src/batik.wgsl`,
`src/sound.rs`). Every quotation below is from a page fetched while building it (November 30, 2026).

## The place

- **Kalapana, Puna, on Kīlauea's south coast, Hawaiʻi** (19.355° N, 154.98° W). In 1990 lava from the
  Kūpaʻianahā vent of the Puʻu ʻŌʻō eruption "destroyed and partly buried most of the town", and Kaimū
  Bay beside it now lies "buried beneath more than 50 feet (15 meters) of lava"; "The lava flow created a new
  coastline." (Wikipedia, "Kalapana, Hawaii".) The cooling and inflation the toy follows were measured on
  those flows: "Most of the data were collected from flows advancing through the town of Kalapana during
  the spring of 1990" (Hon, Kauahikaua and Mackay, USGS Open-File Report 93-342-A, 1993).
- The ocean entry the toy draws (steam, laze, black sand, a lava delta that slumps) is the coast's general
  behaviour during the eruption; the best documented, the Kamokuna entry of 2016–17, is in the national park
  about 10 km west of Kalapana. The brief's "Kalapana ocean entry" is loose in that way: Kalapana's own
  shore took lava in 1990, the famous entries of 2016–17 were Kamokuna's.

## The rules it follows

- **Pāhoehoe advances by toes.** "Inflated sheet flows ... initially propagated as thin sheets of fluid
  pahoehoe lava, generally 20-30 cm thick" (Hon, Kauahikaua, Denlinger and Mackay, 1994, GSA Bulletin
  106(3), abstract, pubs.usgs.gov/publication/70017862), and grow by budding: a toe of fluid lava pushes
  out, swells and stops; the measured toes "inflated rapidly to 0.25 m in about 2 minutes then ceased
  inflating" (OFR 93-342-A, appendix F). `flow.rs`: one point on the screen is a centimetre of ground,
  toes are about 25–60 cm across, a toe grows for a few seconds and stops, and the next buds from near the front.
- **The skin chills from yellow to black in about a minute.** The surface temperature of a toe on
  3 May 1990 at Kalapana, by radiometer: 875 °C at 0.013 h (47 s), 782 °C at 61 s, 648 °C at 90 s,
  588 °C at 151 s, about 500 °C at 6 minutes (OFR 93-342-A, appendix F, run 2). `flow.rs` follows that
  table from 47 s on; the first 47 s, from the lava's eruption temperature (about 1150 °C) down to the first
  reading, are drawn (interpolated). Its colours are the usual colours of incandescence (yellow-white above
  about 1050 °C, orange, cherry red, dull red below 800, no glow by about 650), which is drawn, not measured.
  The toy's clock runs eight times faster than the measured cooling (`CLOCK`), so a bud goes from yellow
  to red in about 6 seconds on the screen and dark in about 11.
- **A growing toe stays hotter.** "The slow growth and stretching of the skin kept hotter material near
  the surface for a longer time; once the toe stopped growing the cooling profiles returned to a relatively
  normal pattern" (OFR 93-342-A). `flow.rs` ages a growing toe's skin at about half speed and keeps its
  bud fresh.
- **Pressure breaks the thinnest crust.** The OFR's discussion and the 1994 paper's model have the crust
  thickening with the square root of time ("crustal cooling follows square root of time relationships",
  quoted from the paper by a search summary; the paper itself was not fetched). `flow.rs`: lava coming in
  builds pressure; when it is high a breakout comes from a lobe whose crust is youngest (weighted by
  1/(1 + 0.15·√age)) and with open ground ahead, downhill preferred. A lobe's core stays molten long after
  its surface goes black ("the flow quit inflating at about 300 hours (12 days), which is in agreement with
  our observational inferences regarding stagnation of the liquid lava core", OFR 93-342-A), so breakouts
  come from cold-looking lobes too. Inflation clefts (cracks that open along a swelling lobe and show the
  glow) are drawn from that, not measured.
- **The crust crackles.** An HVO video of a pāhoehoe breakout (fissure 8, 2018): "crackles can also be
  heard as flakes of glassy lava pop off the top of the solid crust" (usgs.gov, "pahoehoe breakout 1").
  That is the sound's glass tinkles.
- **At the sea.** "The ocean entry produces a white plume called "laze," which drifts downwind. Laze is
  composed of steam, hydrochloric acid and tiny volcanic glass particles" (USGS, "Kīlauea Volcano — Laze
  Plume", June 7, 2018). The delta: "Most of the delta is composed of lava rubble that accumulates on this
  slope, fragmented during the interaction between the active lava flow and the cold sea water ... the lava
  deltas that we see are built upon a naturally unstable base. Over time, most (if not all) deltas
  experience collapses"; at Kamokuna, "Starting at mid-afternoon on December 31, 2016, the lava delta
  abruptly began to collapse piecemeal into the ocean" (USGS HVO, "Preliminary Analysis of Hazards at the
  Kamokuna Ocean Entry", March 29, 2017). `coast.rs`: a toe in the sea chills many times faster, steams
  while hot, throws glassy fragments that land as black sand, pushes the shore out (the delta), and a
  delta that has stood out a while slumps in slices with a burst of steam.
- **The trade wind** blows from the east-northeast here, so the plume drifts west along the coast (to the
  screen's left; north is up). Drawn from the general climate, not a measurement.

## Museum card

`fn museum` in `src/lib.rs`. Every link fetched November 30, 2026, and resolving (200).

- **Look**: https://www.walkerart.org/collections/artwork/early-abstractions/ — Harry Everett Smith,
  *Early Abstractions*, Walker Art Center collection, "1937-1947", "16mm film (color, sound)", accession
  RB1997.252 (the reel that holds Nos. 2 and 3; the page gives no description and no stills). Host:
  walkerart.org, a museum. The label's line on the batik process is Sitney's retelling of Smith (› The
  style).
- **Sound**: https://timeline.carnegiehall.org/stories/caribbean-and-latin-connections-in-jazz — Carnegie
  Hall's *Timeline of African American Music*, "Caribbean and Latin Connections in Jazz" by Paul Austerlitz:
  Bauzá introduced Gillespie "to the Afro-Cuban percussionist, singer, and dancer Chano Pozo"; "Pozo also
  brought Afro-Cuban polyrhythms and Afro-Cuban percussion instruments such as the conga drum to North
  American music"; "Pozo and Gillespie collaborated in the composition of “Manteca”". Host: Carnegie Hall.
  The dates are from Wikipedia, "Manteca (song)" (https://en.wikipedia.org/wiki/Manteca_(song)): "first
  performed by the big band at Carnegie Hall on September 29, 1947"; "The big band recorded the tune on
  December 22, 1947"; selected for the National Recording Registry in 2004. Not reached: the Discography
  of American Historical Recordings (adp.library.ucsb.edu, 403 from here) and the Library of Congress's
  registry pages (403).
- **Real**: https://www.usgs.gov/media/images/kilaueas-puu-oo-lava-flow-advances-toward-ocean-0 —
  "Kīlauea's Pu‘u ‘Ō‘ō lava flow advances toward the ocean", USGS, July 7, 2016, public domain: "the new
  lava appeared more shiny or silvery compared with the older lava beneath it. Molten "toes" of lava
  breaking out from the leading edges of the flow can be seen in the lower right quadrant of the photo."
  Host: usgs.gov.
- **Place**: https://www.nps.gov/havo/learn/nature/lava.htm — Hawaiʻi Volcanoes National Park, "Lava":
  "Two types of lava flows can be seen in the park, pāhoehoe and ʻa‘ā"; pāhoehoe "may have many flow units
  known as "toes"". Host: nps.gov. The label's access line is from the park's other pages:
  https://www.nps.gov/havo/planyourvisit/hours.htm ("open 24 hours a day, 7 days a week, as well as all
  holidays"), https://www.nps.gov/havo/planyourvisit/fees.htm ("Private Vehicle $30.00") and
  https://www.nps.gov/havo/planyourvisit/eruption-viewing.htm ("Kīlauea volcano continues to erupt
  intermittently from Halemaʻumaʻu crater"; "there are many safe, open viewpoints along the caldera rim").

## The switches

1. *A crust chills on the lava*: off, nothing chills; the lava stays yellow-hot, no toe is stopped by its
   skin, and it runs on as one sheet.
2. *Pressure breaks out new toes*: off, the toes out finish and nothing new buds; the flow goes black in
   seconds.
3. *The sea quenches the lava*: off, lava runs into the water as on land, no steam, no sand, no delta.

## The style: Harry Smith's batiked films (Nos. 2 and 3)

What Smith did, from fetched pages:

- His own catalogue note (Film-Makers' Cooperative), as quoted by P. Adams Sitney in *Artforum*
  ("Animating the Absolute: Harry Smith"): "batiked abstractions made directly on film between 1939 and
  1946"; "No. 2: Batiked animation, etc., etc. The action takes place either inside the sun or in Zurich,
  Switzerland. (Approx. 10 min.) No. 3: Batiked animation made of dead squares, the most complex handdrawn
  film imaginable. (Approx. 10 min.)". Sitney adds: "The dates assigned to the films in this note are
  unreliable, especially regarding the earlier films." (Other dates in print: 1946–49 for Nos. 1–3.)
- The process, from Smith's interview in *Film Culture* as Sitney retells it: "placing "come clean" dots on
  35mm film, spraying color on it, then covering the strip with vaseline before removing the dots. Another
  spraying will give two colors, one inside and one outside the circle. Of course the process can be
  multiplied with different colors." Nos. 2 and 3 were "colored by spray paint and dyes, also directly
  applied to the film."
- Where and when: Smith lived in Berkeley from about 1946 and moved to a room in San Francisco's Fillmore
  district in 1948 (Wikipedia); the toy credits the Bay Area, 1947.
- What it looks like, Sitney again: Smith "maintained the vibrancy of directly applied color with its
  frame-by-frame fluctuations which otherwise would be lost. There is also a minimum of arbitrary blending
  and/or an absence of color at the points where the circles meet the base. This, and a discreet amount of
  flaking especially on the inlaid squares, give the film a textural immediacy." No. 2 uses "motion from the
  top to the bottom of the screen", "a sense of gravity", and "primary colors".
- The stickers: "cutting stickers of the type used to reinforce the holes in 3-ring binder paper. These were
  applied to 16 mm movie film and used like a stencil. Layers of vaseline and paint were used to color each
  frame in this manner" (Wikipedia, "Harry Everett Smith", filmography, No. 2; Sitney says 35 mm). "Smith
  placed down shapes, spray-painted over them with one color, and covered the whole with Vaseline. He then
  removed the dots and sprayed the film again with a different color before finally scraping off the
  Vaseline" (handmadecinema.com, Early Abstractions).
- The dots' source, Smith to Arthur Cantrill (the interview reprinted as "With a Bullroarer", Emergency Horse): "that dotted technique which is
  prevalent all over Australia, but is particularly developed among the Warramunga, was one of my
  inspirations for my earliest films."

How the toy does it (`stencil.rs`, `batik.rs`, `batik.wgsl`):

- **Every frame laid and sprayed anew**, 24 a second (each 24th of a second a new frame; the phone shows it
  until the next). Each toe is a dot cut to its shape and laid on the clear frame by hand, so it sits a
  little differently on every frame (up to 0.7 pt); the sea and the sand are strips of tape.
- **Inlay, not a gradient.** A stencil gets one dye, sprayed: the toe's heat picks the dye (white-hot,
  yellow, orange, vermilion, crimson, maroon, the grey of fresh glassy skin, two blacks for crust), and a
  glowing flow gets a ring of the next cooler dye round its edge (the reinforcement ring, its skin). One
  spraying of a dye covers every toe of that heat, so toes run together into one flow and change colour in
  steps from the young front back to the crust, with the bud breaking through the skin at each toe's front
  in the hottest dye: inlays, not a blend. The dyes: primaries for hot lava, ultramarine for the sea.
- **The spray**: droplets laid fresh on every frame and for each dye apart, its density uneven across a
  stencil (a mouth atomizer), darker where droplets pooled; light dyes sprayed thin, the blacks thick, so the
  bare base glints through the crust.
- **Seams**: where two stencils meet, a hairline of bare base: bright where a glowing inlay meets the
  ground or the crust, a dark grey line between two crusts (the lobes' outlines); two glowing dyes butt
  against each other.
- **Flaking**: now and then a speck of paint gone from a hot inlay.
- **Vaseline**: steam and laze are the grease, drawn as wisps scraped across the frame, milky and streaked.
- **The projection**: the lamp's warm light through the base, a hot centre, a slight flicker and gate weave,
  grain, and dust on the print.

Invented: the palette's exact colours, the droplet and smear textures, the rings round glowing toes (Smith
used the rings; their meaning here is ours), the 24-a-second rate (his films ran at sound speed when cut to
records; whether every frame was distinct is not in what we fetched), and the whole idea of a
representational subject: his films are non-objective. Not seen by us: the films themselves (no frames were
fetched); the look is built from the descriptions above.

## The sound: a 78 of the time

- Smith and bebop: "the handmade films now known as No. 1, 2, 3, and 5 were accompanied by an improvising
  jazz band on May 12, 1950 when they premiered as part of the Art in Cinema series", "though Smith had
  originally intended them to be accompanied by recordings of beat favorite Dizzy Gillespie" (Wikipedia,
  "Harry Everett Smith"); No. 1 was "Initially intended to be screened with and synchronized to Dizzy
  Gillespie's "Manteca" or "Guarachi Guaro"." Cantrill to Smith: "Early Abstraction Number 2 was cut down
  from 30 minutes in order to synchronize it to a Dizzy Gillespie number". Sitney quotes Smith: "I had a
  really great illumination the first time I heard Dizzy Gillespie play. ... It was at that point that I
  realized music could be put to my films."
- So the toy's voice is a late-1940s 78 rpm record, made, not recorded (`sound.rs`): hand drums (conga
  open tones from about 350 Hz down to 200 Hz, a breakout's size its drum) on the next eighth of a 116-a-minute
  pulse (a finger's sound at once), a brushed snare as busy as the crust chilling, glassy tinkles for the
  crust's crackle, a hiss for steam, a sizzle for water on hot lava, a low drum and a rumble for a slump;
  then the record: one channel, about 90 Hz to 4.8 kHz (24 dB an octave above), a little wow (0.35% at the
  turntable's 1.3 turns a second), saturation, surface hiss and crackle, and a tick each turn. The
  instruments, tempo and filter numbers are drawn, not measured; nothing quotes Gillespie's or Chano Pozo's
  playing.
