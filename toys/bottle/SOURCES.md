# The Bottle: sources

What is real and what is drawn. Every page below was fetched on December 28, 2026, and the words in quotes are
copied from it. The Bottle loads nothing of its own: the month's currents and the coast are the globe's
(`manifest.json`).

## Real

- **The currents.** The NOAA Global Drifter Program's monthly climatology of near-surface currents, as
  `tools/ocean/build.py` builds it into `Globe/ocean/OceanCurrents.png` (its docstring is the source and the
  layout). `src/drift.rs` reads it with its own sampler: half-degree cells, bilinear, each month's mean put at
  mid-month and blended between months by the date, a step every three hours by the midpoint rule. A bottle
  thrown today goes where that month's water went on average; the toy's own tests hold it to the Gulf Stream
  off Hatteras (between 30 and 150 km a day, north-east) and the Sargasso's stillness (under 10 km a day).
- **The eddies.** Colin de Verdière, A. (1983). Lagrangian eddy statistics from surface drifters in the
  eastern North Atlantic. *Journal of Marine Research* 41(3)
  (https://elischolar.library.yale.edu/journal_of_marine_research/1687, abstract): "16 surface drifters were
  seeded regularly in an area about 100 km in diameter"; the diffusivities "are 2.3 10 7 cm 2 /s and 1.7 10 7
  cm 2 /s in the zonal and meridional direction respectively"; "the Lagrangian integral time scales are as
  short as 2 days". Here each bottle's eddy velocity is a random walk with memory (an Ornstein-Uhlenbeck
  process) of 0.11 m/s and two days, about 2,100 m²/s, the same everywhere; that it is the same everywhere is
  ours (the Gulf Stream's eddies are stronger). It is seeded by the throw's place and minute, so every phone
  that opens a link works out the same path.
- **No wind.** Albert I, Prince of Monaco (1892). A new chart of the currents of the north Atlantic.
  *Scottish Geographical Magazine* 8(10), 528–531 (https://zenodo.org/records/2180009, the article's PDF):
  his floats "were all weighted in a manner to prevent any part of their bulk emerging from the water and
  catching the wind". The toy's bottles are the same: only the water carries them.
- **Albert's floats.** The same paper: "In 1885, as a preliminary trial, 169 floats were launched at
  intervals along a line 170 miles long, in the direction of N. 14° W., from a point situated 110 miles NW.
  from Corvo"; in 1886 "510 floats were launched at intervals along a line nearly on the meridian of 17° 40'
  west of Greenwich"; in 1887 "931 floats of thick glass, covered with copper, with an intermediate coat of
  pitch, were launched along a line extending from the Azores to the Grand Banks of Newfoundland", and then "a
  little group of floats"; "227 were sent back to me"; they were found at the "Azores, 37 ; Madeira, 6 ;
  Canaries, 21 ; Iceland, 3 ; Norway, 22 ; British Islands, 29 ; France (West), 36 ; Spain (North), 14; Africa
  (West), 7 ; Antilles, 2 3 ; Central America, 1 ; Bermuda, 4 ; open sea, 3 ; various, 5". He threw them
  from his yacht *Hirondelle*. The toy's own bottles are thrown on his 1887 line (from the Azores to the
  Grand Banks), and the note in them is a sketch of a schooner.
- **The coast.** The globe's (`Globe/geo.png`, Natural Earth's coast as a distance field): a three-hour step
  that ends on land ends at the shore, found by halving the step.
- **The place.** Cape Hatteras (https://en.wikipedia.org/wiki/Cape_Hatteras): "The treacherous waters off
  the coast of the Outer Banks are known as the Graveyard of the Atlantic"; its lighthouse "is the tallest
  lighthouse in the United States". The National Park Service's page is https://www.nps.gov/caha/index.htm.
  The Gulf Stream leaves the coast there, which is why a bottle thrown there goes far.

## Drawn

- The bottles thrown by the toy itself: one every 36 days from January 1, 2026, along Albert I's 1887 line
  (Hatteras is left to the reader), kept a year (about ten afloat); they are there so the sea is not empty the first time, drawn greyer than a
  reader's, and never smaller than a bottle reads at the horizon, their wakes a faint line.
- The longest a drift is worked out: three years (1,096 days). A bottle that reaches the chart's edge
  (100° W to 20° E, 5° S to 80° N) stops there.
- The futures shown when you throw: five other seeds of the same eddies, fifty-six days on.
- The pace of everything on screen; the camera over the Gulf of Mexico looking north-east; the card, the
  cork, the iris, the camera's truck in on a found bottle's journey.

## The look: Winsor McCay, *The Sinking of the Lusitania* (1918)

What is attested of how it was made (https://en.wikipedia.org/wiki/The_Sinking_of_the_Lusitania and
https://en.wikipedia.org/wiki/Winsor_McCay):

- "McCay and his assistants spent twenty-two months making the film." It "was the first film McCay made
  using the new, more efficient cel technology"; he drew "on sheets of cellulose acetate (or "cels") with
  white and black India ink", and "McCay drew with Higgins black drawing ink, Gillott No. 290 pens".
- "The cels used were thicker than those that later became industry standard, and had a "tooth", or rough
  surface, that could hold pencil, wash, and crayon, as well as ink lines. The amount of rendering caused the
  cels to buckle, which made it difficult to keep them aligned for photographing; Fitzsimmons addressed this
  problem using a modified loose-leaf binder."
- Adams "took care of layering the cels in proper sequence for shooting. Fitzsimmons was responsible for a
  sequence of waves, sixteen frames to be cycled over McCay's drawings." McCay took the cels "to Vitagraph
  Studios to be photographed".
- Intertitles boast "of the 25,000 drawings needed to complete the film"; Bill Mikulak notes "that at 25,000
  frames at 16 frames per second would make the film 26 minutes long, not 12".
- The critics' reading: "the white sheets of sky and sea, vast voids".
- The film itself (https://archive.org/details/silent-the-sinking-of-the-lusitania, its 600×480 MP4, studied
  frame by frame on December 29, 2026): an intertitle reads "The first work done was the moving sea." The sea
  is no pattern of scallops: it is a loose net of long, thin pen lines laid across the water in two slanting
  families that cross at a shallow angle (at 2:50 and 5:18, under the ship), each line wandering, darker and
  lighter by turns, broken in places, flattening toward a level horizon. Close views are insets: a picture
  framed with a pale mat and a drawn rule, mounted on a grey board (the lifeboats at 5:28 to 5:36). The ship is
  a dark silhouette with its details picked out in white. The sky a grey wash with crayon streaks; the
  intertitles white on black cards with ragged edges; the print grainy, with thin pale scratches that run down
  part of the frame for a few frames each and wander (all through 6:10 to 8:20).

How the toy does it (`src/stage.rs`, `paint.wgsl`, `waves.wgsl`, `camera.wgsl`, `ink.rs`, `pen.rs`, `dip.rs`,
`closeup.rs`), the same steps in order:

- **The held background**, painted once on its own sheet: the sky's flat grey wash, the sea's pale wash, the
  land a dark wash with a ragged edge. The sky's clouds are on the cel instead, in pen (`sky.rs`): banks of long
  level strokes broken where the pen lifted, closer together toward the horizon, inked again each drawing; the
  horizon is ruled in pen in a few overlapping pulls, in the close view and on the chart alike.
- **The moving sea, first**: sixteen drawings of the waves made once, before anything else moves: the film's
  net of wandering pen lines in two slanting families over the real sea and its real coast, crowding toward the
  horizon; through the cycle each line rolls along itself and sways, and each drawing has its own small
  unsteadiness of the hand, so the lines boil a little from drawing to drawing; cycled over the background, one
  after the other, for as long as the toy is open.
- **The cels**: black and white ink on a clear sheet for the bottles (dark glass, a white glint), their tracks
  and the splashes, and the bottle waiting off Hatteras, riding the swell up and over from the first drawing, rocking out of time
  with it, rings of the water it stirs going out round it in pen; a second sheet for the note's ink.
- **The note** is a sheet of paper unrolled over the sea, its edge torn, the two creases of the roll across
  it, its fibres and a foxed spot, its shadow on the water; its marks inked as a pointed dip pen lays them
  (`src/dip.rs`), worked out from the marks' points alone: the nib spreading when the hand pulls it toward
  itself or goes slowly and closing to a hairline pushed away or run fast, a blot where it lands only when
  it rests there wet (a fresh dip, set down still, pulled toward the hand; a nib already moving comes in on a
  hairline), a flick or a blunt pooled end where it lifts; a load of ink the line drinks, so a long stroke greys, goes
  scratchy and splits into the tines' two rails before the penman dips again; the ink pooled darker where the
  hand slowed or turned, soaking a little into the paper's fibres where it was wet; the bottle at its foot
  drawn in outline and hatched, the rolled note seen through the glass. The friend's bottle in the close view
  carries the same marks, by the same pen, wrapped round its rolled note.
- **The find** is staged in the world, with no panel: an iris opens on the sea itself, close and filling the
  frame (its own held sky, a flat wash with banks of cloud in long level pen strokes, and the same net of pen lines as the chart's sea seen from just above the water),
  and on the cel the friend's bottle drawn by hand, nothing in it a fill but the paper: the dark glass in
  line and solid black (the shadow and the rim laid in black with ragged inner edges, broken hatching that
  follows the glass round, a second layer crossing it), the light left as bare paper where the hatching
  stops, the rolled note seen through the glass with the friend's marks on it and its string, the cork
  stippled; it rides the crest of rows of swells drawn again for each of sixteen drawings (the faces in shade
  in short pen strokes, white ink where the crests break), the water's line inked across the glass and the
  glass under it drawn on lighter and broken, the sea's lines showing through. The iris closes on it and opens on the chart, the stand's camera
  trucked in on the journey: its track drawn as a pen draws a track on a chart, a line ticked every seventh day
  from a ringed cross where it was thrown, a ring round the bottle where it is today, and beside it the days
  and the distance lettered by hand with the marks' own dip pen, no two letters alike; then the camera trucks back out to the whole sea.
- **Every line by hand**: the marks, the tracks, the crests and the lettering are curves through their points
  (centripetal Catmull-Rom), their weight swelling and tapering, and each is inked again for every drawing a
  little off where the last one put it, so the lines boil as lines inked anew on every cel do.
- **The camera** shoots them in order, on twos at 16 frames a second, onto a black-and-white stock: grain,
  flicker, the gate's weave and a darker edge. Not the print's scratches or dust: a thin pale line held for
  frames on the land's black reads as a seam in the picture rather than as wear, and a fleck on the flat sky
  as a stray pixel, so they are left out. Reduce
  Motion stills the weave and the flicker.

Invented, not from those pages: shooting on twos (the sources give 16 frames a second, not how many frames a
drawing held), the net's exact spacing and slant, the swells' shape, the sky's clouds in pen rather than
crayon and where their banks lie, the glint cut on the waiting bottle, the close view's length (five and a half seconds), the iris (a silent-film device; the frames of the
Lusitania studied here show none), the camera's truck in on the chart, the lettering's hand, the hatching of the
glass, the pen's swell, taper and boil (how hard a right hand pulls and pushes, how much a load holds, when
the penman dips again), the strength of the grain,
weave, and the note as a sheet the reader draws on.

## The sound: the photoplayer

The film was silent, played to the hall's music: at the Strand in Manhattan in 1918, *The Moving Picture
World* "noted the emotional impact of the accompanying musical selections: as the Lusitania slipped beneath
the waves on screen, the theatre orchestra played the emotive hymn "Nearer, My God, to Thee.""
(https://www.huffpost.com/entry/the-sinking-of-the-lusita_b_7235570). Many smaller halls of 1918 had a
photoplayer instead (https://en.wikipedia.org/wiki/Photoplayer): "Like a player piano, the photoplayer played
music automatically by reading piano rolls … but the photoplayer could hold two rolls"; "Common sound effects
included gunshots, bells and drums, which were generated by pulling chains called "cow-tails""; "Approximately
8,000 to 10,000 photoplayers were produced during the boom era of silent films, between 1910 and 1928."

Here (`src/sound.rs`, `src/roll.rs`): its roll plays by itself, as a photoplayer's did under a film: a
barcarolle in six-eight (the boat song's rocking time), the left hand's bass on the first and fourth eighths
and the chord broken between, and a tune over it read off the sea, each note the height on the screen of the
next of the sea's bottles in turn, so the tune changes as they drift; it plays softer while a note is out. Its
flute pipes hold the roll's chord, swelling with the waves' cycle; its piano plays a
note of D minor pentatonic for every mark drawn on the note (higher on the paper, higher up the keys) and
again as an uncorked note's marks draw themselves; its bells for the glass (and as a friend's bottle comes up
in the close view), its bass drum and a short wash of the effects' water for the splash, a left hand's tremolo while the years
are worked again. The chords, the scale and the voicing are ours; the instrument's pipes and strings are
modelled simply (a few partials each), not from a recording.
