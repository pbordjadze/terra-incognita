# Sunstone: sources

What the toy rests on, what is measured and what is drawn. Every page below was fetched while building it
(December 28–29, 2026); quotes are from those pages.

## The real thing

- **The sunstone's two images.** Guy Ropars and colleagues, "A depolarizer as a possible precise sunstone
  for Viking navigation by polarized skylight", *Proc. R. Soc. A* (2011), DOI 10.1098/rspa.2011.0369
  (the publisher's page refused the fetch; its record and the press were read). Phys.org's report
  (https://phys.org/news/2011-11-viking-sunstone-myth.html): put a dot on top of the crystal and look
  through it from below, "two dots will appear"; rotate the crystal until "the two points have exactly the
  same intensity or darkness", and then "the upward-facing surface indicates the direction of the Sun";
  "a precision of a few degrees can be reached even under dark twilight conditions". Wikipedia's
  "Sunstone (medieval)" (https://en.wikipedia.org/wiki/Sunstone_(medieval)): the method "was tested to
  estimate the direction towards the sun to within ±5° in twilight conditions"; a crystal was found "in the
  wreck of a 16th-century warship" off Alderney, "an Elizabethan ship that sank near Alderney in 1592";
  attempts to replicate the work in 2014 "failed". Whether the Norse used it is a hypothesis, and the rules
  say "perhaps".
- **The crossing and how often to take the sun.** Dénes Száz and Gábor Horváth, "Success of
  sky-polarimetric Viking navigation: revealing the chance Viking sailors could reach Greenland from
  Norway", *R. Soc. Open Sci.* 5: 172187 (2018), https://pmc.ncbi.nlm.nih.gov/articles/PMC5936938/:
  "1000 three-week-long Viking voyages along the latitude 60°21′55″ N", "starting from Hernam (nowadays
  the Norwegian Bergen)" to "their settlement Hvarf in south Greenland"; "The speed of the Viking ships was
  set to 11 km h−1"; navigating every 1, 2 or 3 h "the navigation success s is between 92.2 and 100%", every
  4 h "only 32.1–58.7%". The toy's veering swell between sightings is this paper's reason to navigate
  often, made into the game.
- **The route.** The sailing directions of Landnámabók (Hauksbók, ch. 2), as given by the Viking Ship
  Museum's page (https://www.viking.no/the-viking-travels/the-vikings-at-sea/how-to-sail-from-norway-to-greenland/):
  keep "far enough north of the Shetlands" that they are barely visible in clear weather, far enough south
  of the Faroes that their mountains are "halfway up over the horizon", and far enough south of Iceland that
  no land is seen, only "coast-bound birds"; on reaching Greenland's east coast, follow the current west
  round Cape Farvel. The toy's lands come over the horizon by the Earth's curve (radius bent by the air's
  usual refraction, k = 0.13), and its birds come out near Iceland.

## What is drawn (invented or simplified)

- **The crystal balances twice a turn, not four times.** Through real calcite the two images are equal
  four times in a full turn (every 90°); the navigator told the true pair apart. Here they balance only
  along the line to the sun, toward it or away, so a reader needs no rule to tell them apart. The images'
  difference is drawn as the sine of the angle off the sun's bearing, at 90% polarisation.
- **The three weeks are one day.** The crossing (about 2,500 km along 61° N) is sailed in one day of sun,
  sunrise to sunset at an equinox in 44 seconds; the sun's bearing and height are computed for 61° N at
  that hour. The latitude is 61° N, near Száz and Horváth's (their 60°22′ passes over Shetland, which the
  directions keep to the south).
- **The swell and the steersman.** The steersman holds the course by the angle of the swell; the swell
  veers by a random walk (a typical 0.2° a second, each veer lasting about 6 seconds) and is set one way
  for the whole crossing (0.25° to 0.4° a second, the same way as the departure's guess is out, 6° to
  14°); the ship yaws a degree or two. A sighting is the stone held within 5° of the sun's line, nearly
  still, for half a second, after it has been at least 10° off the line since the last: each is a fresh
  search, never a glance along a course that happens to lie on it, and none counts until the stone has
  been turned this crossing. All invented, tuned so that a navigator who sights every five seconds within
  half a degree lands about 60 km from the landing, one who sights every fifteen within 3.5° about
  120 km, and a ship no one navigates about 870 km off, never nearer than about 390 km (`voyage.rs`'s
  test, 24 crossings each). A ship that ends more than 260 km up or down the coast from Hvarf, south of
  Cape Farewell, or still at sea is drawn lost, sailing on past the landing with its wake behind it: every ship no one navigates is, and a round no one navigated shows its ship alone.
- **The landfall.** Hvarf's place is taken as Greenland's east coast at 61° N (where it was is argued;
  the paper names it the goal). Its cairn of foil and three turf houses are drawn, not a record of the
  place; the coast from the sea is a frieze of cut peaks before the inland ice, the cape on the left.
- **The coasts** (`geo.rs`) are drawn by hand from the charts to a few kilometres; heights are the named
  summits and glaciers', drawn eight times their height over the horizon. The ship is a knarr of about 16 m, its shape drawn, not measured. The
  overcast's clouds and their grey paper are ours: Eggeling's film has no clouds.

## The look: Diagonal-Symphonie

Viking Eggeling (born Lund, Sweden, 1880; died Berlin, 1925) and Erna Niemeyer.
- Wikipedia, "Symphonie Diagonale" (https://en.wikipedia.org/wiki/Symphonie_Diagonale): "Paper cut-outs
  and tin foil figures were photographed a frame at a time"; it grew out of Eggeling's scroll drawings made
  with Hans Richter from 1921; it was re-shot three times; the final version was shown in 1925 at UFA's
  theatre on the Kurfürstendamm.
- Wikipedia, "Viking Eggeling" (https://en.wikipedia.org/wiki/Viking_Eggeling): worked on from 1923 with
  Erna Niemeyer, built from series of black sheets of paper with cut-out geometric shapes; completed 1924;
  first public screening in Berlin in May 1925; he died 16 days later.

As built (`cut.rs`, `paper.wgsl`, `camera.rs`, `print.wgsl`): every frame is laid afresh on black card
from pieces of white paper, tin foil and (ours) grey paper, cut with short straight scissor cuts (Lökbatan's
and Pisa's cutting code); foil's crumpled facets catch the stand's lamps, a little differently each time it
is laid; eighteen exposures a second, each printed as black-and-white silent film (soft lens, halation round
the foil's highlights, the print's curve, silver grain, dust, the gate's weave and a
flicker kept within ±1.2%). The swell is drawn as Eggeling drew: combs of parallel lines; the stem post a
harp of three curves; things appear and go piece by piece (the sun ray by ray, the sun's line on the sea
segment by segment, the coast laid and the crossing taken off the card a piece at a time),
as his figures grow and recede.

## The sound: the Elektrophon

120 Years of Electronic Music, "The 'Electrophon', 'Sphäraphon', 'Partiturophon' and the 'Kaleidophon'"
(https://120years.net/the-electrophon-spharaphon-partiturophon-and-the-kaleidophon1921-1930), paraphrased:
Jörg Mager's Elektrophon (1921) had no keys; the player rotated a metal handle for a continuous glissando,
over a semicircular plate marked with the chromatic intervals; it used the heterodyne principle of the
theremin, two radio-frequency oscillators (about 50 kHz each) whose difference tone is heard; tone colour
was changed with filters; Mager was in Berlin after the war, where his 1924 book *Eine Neue Epoche der
Musik durch Radio* was published; the Sphäraphon (1924) kept the handle. Wikipedia, "Jörg Mager"
(https://en.wikipedia.org/wiki/J%C3%B6rg_Mager): "a keyboard instrument that produced sound using
heterodyning". None survives: all were destroyed in the Second World War.

As built (`sound.rs`): the two oscillators are the stone's two images; their difference tone glides as
they come apart and together, panned to the brighter image's side; near the zero beat it growls and then
locks into silence (two oscillators pulling each other into step, the heterodyne's own artefact); a second
voice swells on the reckoning's note as the hold builds, and the sighting sweeps the handle up a fifth. The
sea is the valves' hiss through the tone filter, swelling with each crest; land is a low far tone; the
landfall glides down the plate and the mark is struck on a note as high as the landing was near. The
waveform (a sine bent by the detector into its even harmonics) and every musical choice are ours.
