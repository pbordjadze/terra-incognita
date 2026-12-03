# Gates: sources

Gates (a working title) shows the eastern ridge from the terrace by Bete Giyorgis, Lalibela, Ethiopia, at
sunrise, through the year. The idea is an old one: an early astronomical text (1 Enoch, the Astronomical
Book, chapters 72 to 82, scripture in the Ethiopian Orthodox Tewahedo Church and kept in Ge'ez) describes
the sun rising and setting through six "gates" in the east and six in the west, a month in each, and the
storehouses of the winds, snow, hail and mist. The toy follows that scheme without naming it: nothing in the
app (its words, its switches, its museum card) mentions the text or quotes it. It is cited here, in the
repository only, as the source of the six spans and the clouds that open.

Fetched pages are quoted below; what is invented says so.

## The place and the ridge

- **The viewpoint.** The terrace on the rock west of Bete Giyorgis (39.0410 E, 12.0320 N; eye 2,426 m on the
  terrain model), looking east over the church to the ridge above the town.
- **The ridge** is the real skyline from there, built by `tools/toys/gates/horizon.py` from the AWS Terrain
  Tiles (Terrarium encoding, zoom 12, about 37 m a pixel: SRTM and others, via Mapzen's elevation tiles on the
  AWS Open Data registry), every tenth of a degree of azimuth from 40 to 140, the Earth's curvature and the
  usual refraction (k = 0.13) taken off. It stands 8 to 12.3 degrees above the level, the nearest hills
  0.4 to 4.9 km away; there is a notch at 84 to 88 degrees (8.3 degrees high) and a summit at 104 degrees.
  The terrain model's 37 m pixels smooth the nearest few hundred metres, so the line's small notches are
  approximate. `toys/gates/data/horizon.json` is the result; never hand-edit it.
- **Lalibela** (Wikipedia, fetched): "Lalibela is roughly 2,500 metres (8,200 ft) above sea level"; "The
  rock-hewn churches were declared a World Heritage Site in 1978"; "The best time to visit the city is during
  the dry season from October to March".
- Visit Ethiopia, "Lalibela" (https://visitethiopia.et/space/lalibela-1, fetched): "Comprising eleven
  churches and two chapels"; "a quadrangle of trenches up to 15 meters deep would be hand-cut into a
  horizontal rock surface"; "Bete Giyorgis is a free-standing monolith carved in the shape of a cross"; "Lalibela
  Airport, 25km from the town center along a surfaced road, is serviced by daily Ethiopian Airlines flights".
  The museum card's place label links here. (UNESCO's own page refused this session's fetches.)
- **Drawn, not surveyed:** the church's roof (three crosses stepped within one another, as its roof is
  carved), the pit round it, the round stone houses with thatched cones on the slope, the grass; their sizes
  and places are the drawing's, not measured. The seven stones on the ridge (junipers, cairns, standing
  stones) are invented markers: no horizon calendar is known at Lalibela.

## The sun

- **Declination**: NOAA Global Monitoring Division, "General Solar Position Calculations"
  (https://gml.noaa.gov/grad/solcalc/solareqns.PDF, fetched): "decl = 0.006918 – 0.399912cos(γ) +
  0.070257sin(γ) – 0.006758cos(2γ) + 0.000907sin(2γ) – 0.002697cos(3γ) + 0.00148sin (3γ)", γ the fractional
  year. The azimuth along the sun's path is the same document's spherical triangle.
- **Sunrise on the ridge**: where the sun's upper limb (0.27 degrees above its centre) first clears the ridge
  (`sky::rising`). From the terrace: 68.0 degrees at the June solstice, 92.0 at the equinoxes, 116.6 at the
  December solstice, about 24 degrees either side of east, as the brief said.
- **The walk and the standstill**: computed, and the same as any horizon calendar shows. Science News,
  "Peru's Sunny View" (https://www.sciencenews.org/article/perus-sunny-view, fetched), on Chankillo's thirteen
  towers: "From the western site, an observer could mark the progression of sunrises as they move north to
  south for half the year and then back again during the other half. The gaps between towers near the center
  of the array correspond to 10-sunrise intervals, while the gaps between the outermost towers correspond to
  longer periods." The museum card's science label links there.
- **The six spans**: the year cut into twelve equal months from the June solstice (a twelfth of the tropical
  year each), the seven stones at the sunrise points of those dates. The spans by the solstices come out
  narrow, those by the equinoxes wide.
- **Drawn larger than true**: heights are drawn 1.5 times taller than azimuths (the ridge's relief, the
  sun's climb), and the sun's disc is about ten times its true size; the sunrise point is computed true and
  drawn where the drawn sun clears the drawn ridge. A day lasts eight seconds and the calendar moves eleven days
  each night (`days.rs`): invented pacing.

## The weather

- **Seasons** (Wikipedia, "Seasons of Ethiopia", fetched): "Bega is the dry season"; "Bega consists of mostly
  hot days and cool nights. Frost arrives every morning accompanied over most the Ethiopian Highlands areas";
  "Belg is a short rainy season in most parts of Ethiopia. From March to May, rainfall is highly variable";
  "Kiremt is the rainy season when 85% to 95% of food crops are produced." The months differ by source (the
  National Meteorology Agency's bulletins give Bega October to January, Belg February to May, Kiremt June to
  September); the toy uses those.
- **Hail** in the long rains near Lalibela: Addis Standard via allAfrica, "Relentless Hail and Rain in Wag
  Hemra Zone, Amhara Region Claim Lives, Devastate Vast Farmland" (5 September 2025, fetched): "Days of heavy
  hail and rain in the Wag Hemra Zone of the Amhara Regional State have left at least one person dead and
  destroyed more than 849 hectares of crops". Wag Hemra borders Lasta, Lalibela's district. The toy's clouds hold
  hail in July to September, about half the time: invented odds.
- **Drawn**: the clouds' doors (a cloud is a store that opens; from the old text, never named), how much rain
  and hail falls, the gusts.

## The look: Larry Jordan's collage animation

Fetched from Canyon Cinema, the cooperative Jordan co-founded and his distributor:

- The filmmaker's page (https://canyoncinema.com/catalog/filmmaker/?i=170): "a number of fanciful, filmic
  animations made from collaged cut outs of Victorian engravings"; "In the late 1950s Jess Introduced Jordan to
  the collage novels of Max Ernest. These works inspired Jordan to begin making collages from cutout engravings";
  "Film writer P. Adams Sitney has Distinguished Jordan's films from the contemporaneous animations of Harry
  Smith in their use of static engraved backdrop"; "Sophie's Place (1983- 87) in which 129,600 single framed
  images envelop the mosque of Saint Sophia in Istanbul."
- *Sophie's Place* (https://canyoncinema.com/catalog/film/?i=1296): "Full hand-painted cut-out animation.
  Totally unplanned, unrehearsed development of scenes under the camera". The museum card's animation label
  links here.
- *Hamfat Asar* (1965): "A moving single picture. ... I sat quietly without moving, looking at the background
  until the pieces began to move without my inventing things for them to do."
- *Moonlight Sonata* (1979): "I have kept the backgrounds in soft greens and blues. Only the cosmic tumbler,
  whose enigma is emphasized by his red color, breaks this pattern"; "in this film only very simple movements
  were permitted."
- *Duo Concertantes* (1964): "Steel engravings form a surrealistic dream world"; "old Gustave Dore drawings".
- Doniphan Blair, "Jordan's Animated Journeys" (Canyon Cinema, 2010): "To provide a richer feel, Jordan animates
  at one frame per move, as opposed to two or three"; on *The Rime of the Ancient Mariner*, "Also with
  cut-outs? Yeah, Doré illustrations"; "I started buying books of engravings."
- BAMPFA, *Sophie's Place* (https://bampfa.org/event/sophies-place), quoting Fred Camper: "static engravings
  of Saint Sophia, of castles, of trees and flowers, serve as settings for a spectacular variety of foreground
  objects that dance across the frame."
- Light Cone lists both *Our Lady of the Sphere* (1969) and *Sophie's Place* as 16 mm colour with sound.

How the toy follows it (`cut.rs`, `scene.rs`, `engrave.wgsl`, `camera.rs`, `print.wgsl`):
- a still engraved backdrop (the sky, ruled in level lines as a steel engraving's sky was), laid once;
- every other thing a piece cut from an engraving with scissors (an edge of short straight cuts, the same from
  frame to frame), lying on the backdrop with a small shadow from the stand's lamps, moved a little for every
  frame at 24 frames a second, one frame a move;
- the engraving itself made the engraver's way, tone from line width alone at an even spacing, crossed in the
  deep shade (the shader draws the lines; no picture is scanned or filtered), and a watercolour wash painted
  over it by hand, uneven and pooling, in soft blues and greens with the sun the one red;
- shot on 16 mm colour reversal: the stock's curve and saturated dyes, grain, the frame weaving in the gate, a
  little flicker, dust (dark on reversal), a scratch now and then through the emulsion (green); night is a
  blue filter over the lamps, as day-for-night was shot.
- **Invented**: the engravings themselves (Jordan cut his from nineteenth-century books; these pages are
  drawn by the shader in that manner, not copied from any plate), the colours, the stones and clouds as
  pieces. No Ethiopian church painting is imitated.

## The sound

- **The begena** (Wikipedia, fetched): "a ten-stringed box-lyre instrument from Ethiopia, and is the sole
  melodic instrument devoted only to the zema, the spiritual part of Ethiopian music"; "The instrument's name is
  derived from bägänä, 'to buzz, pluck, play'"; "one method of tuning the begena is to tune each pair of strings
  to one of the pitches in a pentatonic scale"; "During Lent, the instrument is often heard on the radio and
  around churches". The Horniman Museum's begena (https://www.horniman.ac.uk/object/M5.5.65/6, fetched): "6
  heavy gut strings, but there are tops and tails for 4 more"; "The soundboard is of leather". The museum card's
  sound label links there.
- **The scale**: Wikipedia, "Music of Ethiopia" (fetched): "The music of the Ethiopian Highlands uses a
  fundamental modal system called qenet, of which there are four main modes: tezeta, bati, ambassel, and
  anchihoy"; "When played on traditional instruments, these modes are generally not tempered". The toy's five
  notes (on G2, 0, 2.08, 3.86, 7.04 and 8.9 semitones, and the octave) are a major-pentatonic shape a few cents
  off temperament: invented, not a transcription of any qenet.
- **The period voice**: Jordan's tracks, from Canyon Cinema's notes: *The Visible Compendium* (1991), "the
  soundtrack ... goes off in a number of directions: strange sounds, some recognizable, others not. Some music.
  No voices, no silence. This is intentional"; *Duo Concertantes*' sonata found on the radio; Satie for
  *Gymnopedies* and *Moonlight Sonata*. So: one optical 16 mm track (`toy_kit::voice::optical::Track`, its highs
  cut at 6.5 kHz, hiss and dust crackle), no voices, never silent.
- **Built** (`sound.rs`), all synthesised, nothing recorded: plucked gut strings (Karplus and Strong's loop)
  buzzing against a hard clip for the leather; the wind (pink noise through drifting bands, in gusts); rain;
  hail as three plate modes of a tin roof rung by a click, or a thud on the ground; thunder; crickets at night.
  Each dawn plucks the note of the span the sun rises in; a stone passed strikes its note and the octave; a
  finger dragging the year makes the strings sing in the wind as loud as the sunrise point moves.
- **Left out on purpose**: the kebero drum and chanted mezmur, which are the church's liturgy; the toy does not
  imitate them.

## Data licence

AWS Terrain Tiles: the Mapzen terrain tiles' attribution (SRTM, NASA, USGS and others; see the registry's
"Terrain Tiles" entry). The ridge's numbers are derived from them.
