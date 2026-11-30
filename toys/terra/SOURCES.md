# Terra Incognita: sources

What is measured, what is drawn, and from where. Each toy Terra holds has its own (`toys/<toy>/SOURCES.md`);
inside Terra they are the same toys, unchanged.

## Measured

- **The Earth**: the kit's globe (toy-kit `globe`), the month's ground from NASA's Blue Marble in Terra's
  light key, the sea by depth (GEBCO), the month's sea ice; by night the Black Marble's lights. The month
  is the reader's own (the device's clock).
- **The rivers** (painting-company row 258; off the globe since Nov 13, 2026, their data kept for when they return): HydroSHEDS' HydroRIVERS v1.0, every river reach with at least
  300 km2 upstream, its lines smoothed a little (they trace a 15-second grid) and simplified to about 220 m
  (`tools/toys/terra/rivers.py`, `toys/terra/data/rivers.bin`). Which show is drawn: a river comes in once its
  catchment is large for the scale on screen, so the closer the Earth, the more of them. HydroRIVERS is free for
  non-commercial and commercial use under the HydroSHEDS licence; cite: Lehner, B., Grill, G. (2013): Global river
  hydrography and network routing: baseline data and new approaches to study the world's large river systems.
  Hydrological Processes, 27(15): 2171-2186. Data available at www.hydrosheds.org.
- **The ground round the scenes** (painting-company row 258): Copernicus Sentinel-2 L2A true colour (TCI) from the
  AWS open-data bucket `sentinel-cogs` (found with Element 84's earth-search), 200 km squares at about 100 m a pixel
  round the Rio Beni (Meander) and Ham Wall (Murmuration), and 20 km at 10 m round the
  last (`tools/toys/terra/region.py`, `toys/terra/data/*.jpg`); the scenes' dates from mid-July to mid-September
  2024 (Ham Wall's from April 2023 to September 2024, Britain being seldom clear). Drawn: a later scene matched in
  colour to the one under it; toward a square's edge its broad colour eased into the month's ground; by a dusk, its light put into the night's tones. Licence: Copernicus open data; credit: contains modified Copernicus
  Sentinel data 2023-2024. Meander's own sheet is its own (`toys/meander/SOURCES.md`).
- **The places of the lights**: where each toy opens. Murmuration: Ham
  Wall, Somerset (the toy's `PLACE`). Fireflies:
  Elkmont, Great Smoky Mountains (the toy's `PLACE`, `toys/elkmont/SOURCES.md`). Swell: Nazaré (the toy's `PLACE`). Battle: Cannae, Apulia. Throats: near Los Banos,
  California (the side-blotched lizards' study population, `toys/throats/SOURCES.md`). Meander: the Rio Beni's
  floodplain, Bolivia (the toy's Sentinel-2 scene). Frost: Oymyakon, Yakutia. Pando: the aspen clone by Fish Lake, Utah (the toy's `PLACE`, `toys/pando/SOURCES.md`).

## Drawn

- Every light's likeness of its toy: a small flock,
  a scatter of glows bursting together every few seconds (the fireflies' beat, quickened), an aspen grove's gold crowns with a gust turning them pale, a train of crests, an engraving's two inks closing. They are pictures of the rules, not the
  toys' simulations.
- The flights, the night falling, the crossfades, the Earth mark, the bells; a scene's window onto the toy in its
  light, growing with the zoom, and the Earth falling into that scene's dusk or night as it grows.

## The lantern (the home as a lantern slide; branch `claude/project-thread-1kvenq`, Nov 30, 2026)

The Earth home drawn as the astronomical rackwork slides of Carpenter & Westley, London (c. 1850), were
painted and shown (`src/lantern/`). Quoted only from pages fetched on Nov 30, 2026.

**The slides.** The Science Museum Group holds Carpenter & Westley's set of ten "Moveable Astronomical
Sliders", among them No. 7 "The Diurnal Motion of the Earth", c. 1850, 100 x 221 x 11 mm, of mahogany,
lignum vitae, brass, steel, glass and paper (objects 1955-66/5 and co18273:
collection.sciencemuseumgroup.org.uk/objects/co8593815, …/co18273). A rackwork slide is "a revolving circular
glass slide held in a toothed brass ring all held inside a wooden frame", turned by a handle that "revolves one
slide in front of another stationary one to produce the effect of motion" (object 1990-5036/13256, …/co8599482).
Sets were "accompanied by lecture outlines" (Royal Museums Greenwich, Newton & Co.'s set, rmgc-object-11260).
Carpenter printed the outlines from copper plates and they were coloured by hand (Wikipedia, Magic lantern and
Dissolving views: the copper-plate process "introduced in 1823").

**The paint.** Chadwick, *The Magic Lantern Manual* (2nd ed., 1886), p. 115: "Prussian blue, burnt sienna,
crimson lake, and yellow", with "a little ox-gall"; "mastic-varnish, pale drying-oil, and gold size"; p. 116
"a very thin coat of transparent enamel varnish"; p. 112 grounds "stopped out with Indian-ink … upon a black
ground"; p. 117 "Daylight effects should be kept warm in tone; moonlights, cold"; p. 118 "the change from day to
night". Fell, *The Magic Lantern: its Construction and Use* (c. 1890), p. 56 "For yellow use gamboge", only
colours "by their nature transparent"; p. 60 the stars pricked "with needles of different sizes", planets with
punches, orbits "by needle pricks", a prick shining "with far more intensity" than a scratch on blackened
glass, and coloured gelatine "far more serviceable than coloured glass" (archive.org: magiclanternmanu00chad,
magiclanternitsc00fell).

**The light.** Limelight: lime heated by an oxy-hydrogen flame, Drummond's of 1826 (Wikipedia, Limelight;
Hepworth, *The Book of the Lantern*, 1888, p. 5); a centred jet gives "a brilliant disc of light equally
illuminated all over" (Fell, p. 45). Screens: "linen or cotton sheet" (Fell, p. 63). Biunial lanterns from 1840
(the "Biscenascope", Royal Adelaide Gallery) and a dissolver closing one lantern's diaphragm as it opens the
other's (Wikipedia, Dissolving views). Sound: "A little music will add much to the charm of an exhibition"
(Chadwick, p. 128); lectures "more effective when spoken than read" (p. 127).

**How it is done here.** Each glaze absorbs by its own colour and coats multiply (Beer–Lambert): Prussian blue
for the sea (a second coat over deep water), gamboge for the land with Prussian blue over green ground and burnt
sienna over dry, crimson lake and umber round the rim; the ice and snow left bare glass. Which pot a region gets
is read from the month's Blue Marble at a coarse scale, as a painter reads a map. The wash wanders off the
printed coast by eye and pools darker at its own edge. The copper-plate prints the coast and the hour lines (a
meridian every fifteen degrees), the equator and the dotted tropics. The fixed glass washes the night side in
umber and Prussian blue ("moonlights, cold"), set to the real sun of the reader's clock. Round the Earth, the
toothed brass ring (a tooth every three degrees of the turn) and a lamp-black ground pricked with needles of
different sizes. The lantern: a limelight's warm white, the condenser's disc of light, a lens soft and coloured
toward its rim, a steady flame, a cotton screen's weave. The toys' lights are needle holes backed with gelatine
of their colour; rings are pricked round as the orbits were.

**What is invented.** The slides' own colours are not recorded in what was read: the pots and their strengths
are chosen. The star pricks are random, not a constellation. Painting the whole globe (an orthographic Earth
the reader turns any way) is the software's liberty: a rackwork slide turns its disc in its own plane. The
circle of light grows to fill the screen as the reader comes down. The card's mahogany frame and paper label
follow the slides' materials (mahogany, paper) but not a measured slide. The musical box (a cylinder box's steel
comb: a cantilevered tine's modes at 1, 6.27 and 17.55 times its lowest) stands for Chadwick's "little music";
no source ties it to Carpenter's lectures. The jet's hiss and the rack's teeth are drawn from how they work,
not recorded.
