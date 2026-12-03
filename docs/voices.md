# Period voices: each toy's sound in its style's own means

Each styled toy's sound is still made live from its simulation (no recordings), but voiced the way its
style's sound was made: with the film's own sound technique where it had one, and with its year's
instrument where the film was silent. The shared pieces are `toy_kit::voice` (`docs/kit.md`); each
toy's SOURCES.md says what is attested and what is drawn.

As specific and strange as the pictures: the machine's real limits and artefacts are kept, not smoothed
away, and a touch is heard at once, so tapping a toy is playing its era's instrument. Every toy on the
globe has one (`toys/README.md`; `tools/toys/voices_check.py` holds to it).

## The instruments

### Six-operator FM, 1983 (`toy_kit::voice::fm`)

Attested (K. Shirriff, "Reverse-engineering the Yamaha DX7 synthesizer's sound chip",
https://www.righto.com/2021/12/yamaha-dx7-chip-reverse-engineering.html): "The Yamaha DX7 digital
synthesizer (1983)"; "16 simultaneous notes, with 6 operators (oscillators) for each note"; it
"implements 32 different ways of combining these oscillators"; on feedback, "the previous two feedback
values are averaged to provide stability", and "An algorithm can only have one self-feedback loop";
its sine and exponential come from lookup tables in ROM, as `voice::sine`'s table does here.
The instrument has no filter (https://en.wikipedia.org/wiki/DX7, secondary).

Our reading, not from those pages: the three algorithms' wiring (1, 5 and 32, from the instrument's
algorithm chart as commonly drawn), the four-stage envelope given as times rather than the DX7's rates,
the mod wheel as one scale on every modulator, and stereo placement (as on a mixing desk; the
instrument's own outputs are not described in the sources). Its converter and exact sample rate are
not modelled.

### The optical track and what was drawn or swung onto it (`toy_kit::voice::optical`)

A film's sound read as light beside its picture, mono: `Track` (its highs cut off and the grain's
hiss: both our reading, not measured from a print), `Pendulum` (a damped tone that a push sets
swinging: the Whitneys' instrument, whose mechanism the sources do not detail) and `Drawn` (one cycle
drawn by hand, read without smoothing: cards and ornaments).

### MUSIC's unit generators, Bell Labs from 1957 (`toy_kit::voice::music`)

Attested: Mathews joined Bell Labs in 1955 and composed "music on the IBM 704 mainframe computer"
there, a "17-second composition" in 1957 (CHM); "MUSIC V was a software system for the digital
synthesis of sound and music" (CHM blog); a computer-made Bell Labs film score "was rejected for being
too pure, too perfect" (of MUSIC V in the 1970s). Our reading, from MUSIC's general design rather than
a fetched page: the unit generators (`Osc` reading a stored function `Table` without interpolation, an
oscillator run once as an envelope, `Rand`'s random values joined by lines) and the tables' length.

### The voltage-controlled modular (`toy_kit::voice::analog`)

Attested: the Image Processor was designed module by module from the Moog (Sandin, Eigenwelt); its
performances had Bob Snyder on a "sound keyboard" and, in 1976, "an analog EMU synthesizer". Our
reading: the modules' circuits (a polyBLEP oscillator, a four-pole ladder with tanh stages, a
sample-and-hold of uniform noise).

## The toys

| Toy | Style | The style's sound | Voice |
| --- | --- | --- | --- |
| Murmuration | Kawaguchi, Growth (1983) | silent ("Color/Silent", SIGGRAPH archive) | its year's instrument: six-operator FM |
| Throats | Whitney, Permutations (1968) | optical sound, a musician (Balachandra), instrument unknown | the Whitneys' pendulum sound (1943–44), on `voice::optical` |
| Magnet Marsh | Sinden, Force, Mass and Motion (1965) | none found | its lab's computer music: MUSIC's unit generators, on `voice::music` |
| The Delta | Sandin, the Image Processor (1973) | performed live beside a synthesizer (Snyder; EMU in 1976) | a Moog-style modular patch, on `voice::analog` |
| Shimmering | Cuba, Calculated Movements (1985) | two electronic scores for odd and even episodes (Simon, Wetherwax, Harris), instruments unknown | its year's two means in turn, FM and modular, on `voice::fm` and `voice::analog` |
| Red Crabs | none | | the place's own sounds, drawn from the walk |
| Elkmont | McLaren, Blinkity Blank (1955) | Blackburn's jazz and (Wikipedia) McLaren's scratched track | McLaren's drawn and scratched marks, on `voice::optical` |
| Catatumbo | Bute, Abstronic (1952) | Copland's Hoe-Down and Gillis's Ranch House Party; her figures "produced by audio stimuli" | the beam's own inputs heard: the deck's Lissajous pairs and each bolt's channel as X–Y, over the storm |
| Mosquito Bay | Fischinger, the Lumigraph (1950) | none of its own: played to LP records | Fischinger's Ornament Sound (1932): four parallel tracks of cut templates, redrawn a frame at a time, on `voice::optical` |
| Bubblers | Patel, Bead Game (1977) | J.P. Ghosh's tabla | a modal tabla playing teentaal's theka, as much of it as the crabs are busy; a footstep a DHA with the heel's bend |
| Hoh | Bartosch, L'Idée (1932; scored 1934) | Honegger's score with an ondes Martenot | an ondes line on the ring, following the young trees' race, through the Palme's strings and the Métallique's gong |
| The Quake | Rutt/Etra Scan Processor (1973) | the Vasulkas' sound from the same signals as the image | the lines' deflecting voltage as a VCO's pitch, energy-gated static, the raster's buzz; a held tear a climbing pulse, on `voice::analog` |
| Bats | Alexeieff and Parker, Night on Bald Mountain (1933) | an HMV record: the LSO under Coates, Rimsky-Korsakov's Mussorgsky | a synthesised orchestra (strings the column, brass the dive, winds the swerves) through a 78 rpm disc's band, wow and crackle |
| Huddle | Konstantinov's team, Kitty (1968) | none (wordless; one "Meow") | Moscow's ANS by period and place (an invention): the huddle read as a plate under a sweeping line, 72 steps an octave |
| Pando | Csuri and Shaffer, Hummingbird (1967) | silent (catalogues, unverified) | near silence: only the plotter, its camera advancing a frame and its tube's deflection coils whining as the beam draws each line, as often as the wind gusts |
| The Wave | Knowlton, BEFLIX (1963) | the 1963 film's not found (unverified: a summary says silent); the Poem Fields' music added after, one a computer's "ascending and descending tones" | MUSIC IV's lab and year: Shepard's endlessly climbing scale, a semitone a section as the crest comes round; Knowlton's endless speed-up as the crowd's clapping; the roar a random generator, on `voice::music` |
| Frost | Foldès, Metadata (1971) | Blackburn and Clavier (NFB), instruments unknown | an early-70s studio's oscillators and ladder, played as the film was drawn: taken at each key drawing, slid between them |
| The Silver Dragon | Te Wei, Little Tadpoles Looking for Mama (1960) | Wu Yingju's score, instruments unknown | a folk ensemble playing the storm: the drum's quickening roll the roar, the zither's tremolo the breaking, the great gong when it reaches the wall beside us, the dizi the crowd's waiting; a dragged moon plucks a string a day |
| Meander | Leaf, Sand, or Peter and the Wolf (1969) | not found (Prokofiev's? unconfirmed) | the sand's grains on the glass as the finger pushes them, and the fable's convention of a voice for each thing: the river a reed, a cut the horns |
| The Scramble | the Computer Technique Group's plotter drawings (1968) | none known (Computer Movie No. 2 "sound", undescribed) | its machine's music, the IBM 7090's: Xenakis's stochastic masses as MUSIC computed them, each way's crossers glissandi rising or falling at their e-step density, a jam pizzicati, the kerbs low points, the guidance tones while the walk is lit; a tap a cluster, your steps wood, on voice::music |
| The Sardine Run | Reiniger, The Adventures of Prince Achmed (1926) | silent; Zeller's score played live by his Volksbühne orchestra, effects cued from film stills pasted in the score, a glockenspiel | a pit orchestra in the hall cueing the bait ball: muted strings the ball's fright, flute the whistles, clarinet a charge, cloth timpani each gannet, basses the shark; a finger in the sky strikes the glockenspiel, one in the water holds a clarinet note |
| The Monarchs | Back, The Man Who Planted Trees (1987) | Normand Roger's score with Denis L. Chartrand, sparse, "se fond avec le bruit du vent", concrete sounds carrying the story (footsteps, insects, little bells); instruments unknown | the grove's concrete sound (the wings' patter, the wind in the firs) with a sparse reed on its year's instrument, six-operator FM, more notes as more fly, sunk under a gust; a finger laying the sun plays the scale under it, a bell with the first note |
| The Lights | Wilfred, Lumia (1919–1964) | silent by design ("Projected silently") | the machine behind the wall: the reflector motors' beating whine, the lamp's filament buzz rising with the rheostat, mercury switches, the colour record's ratchet; a touch strikes a reflector strip; at a storm's height the aurora's reported crackle |
| Saltstraumen | Giersz, Koń (1967) | not found | the Polish Radio Experimental Studio's kit (from 1957): the race as filtered noise, the strongest whirlpools as generator tones keyed to their spin, deep eyes as pulse gulps, a landing eider a slowed cymbal, all through tape and echo, the capstan slowing at slack |
| Tisza Blooming | Cohl, Fantasmagorie (1908) | silent, shown with live accompaniment | a 1908 cinema's pianist on a tired upright, improvising to the swarm: a grace note a fly leaving the water, the swarm's density the tremolo, a fish a bass sforzando, the dying a falling cadence; the projector's clatter |
| Morning Glory | Gardner's clouds, Grumman (1984–85) | none (research footage) | the glider's electric audio variometer: silent in still air, chopped beeps rising with the climb, a groan in sink; the canopy's air, the two-stroke when low, a panel knock each touch |
| Singing Ice | Marey, chronophotography on one fixed plate (1882–90) | none (stills and early film) | Edison's tinfoil phonograph of the same years: horn resonances, a dent limit that flattens loud sounds, crank wobble, hiss, the foil's seam each turn; knocks fall in pitch by the flexural-gravity dispersion of metre-thick ice |
| The Brocken Spectre | Robertson, Fantasmagorie (1798) | the shows' own: Franklin's glass armonica, thunder and rain machines | the armonica's bowls following the giant's size and arms, a tam-tam at its largest, a rain cylinder while the carriage rolls, a wind drum, footsteps |
| Calving | Zeman, Vynález zkázy (1958) | Zdeněk Liška's score | in the manner of Liška's studio (not his score): spinet plucks, ring-modulated glides for cracks, filtered-noise thunder following the roll, knocks, valve chuffs, an organ fifth, through a tape stage |
| Uyuni | Blinn and Newell, reflection mapping (Utah, 1976) | silent stills | its decade's digital synthesis, MUSIC V's way at 20 kHz: truncating 512-sample tables, RAN noise, 12-bit output, a 7 kHz smoothing filter; stored functions read from the painted sky's rows |
| The Neck | Hirschfeld-Mack, Reflektorische Farbenlichtspiele (Weimar, 1922–23) | his own music for the plays, scores in Melbourne's collection; "organ", the instrument not named | a small pipe organ in a hall: flute, principal, reed and stopped pedal of a few sine partials each, the chiff, a tremulant, the bellows' wind; each lamp holds its notes while it burns, the birds land, cry and call on its keys, the torch is a held chord |
