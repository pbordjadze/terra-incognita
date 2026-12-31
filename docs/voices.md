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
| Moonbow | Thuillier's workshop, the hand-coloured Voyage dans la Lune (1902) | silent, played to a hall's pianist | a 1902 screening's upright: each band of colour floods in as the next note of "Au clair de la lune", a held finger the sustain pedal |
| Victoria | Disney's Ink and Paint, Flowers and Trees (1932) | Lewis and Churchill's score on Powers Cinephone (variable density) | a small studio orchestra Mickey-Mousing every petal, beetle and frog, through an early optical track's band, hiss and sprocket hum |
| Grunion Run | Kentridge, Felix in Exile (1994) | Philip Miller's string trio | a bowed cello under the sea, a plucked pentatonic note for each female that lays, the charcoal's scratch and the eraser's rub |
| Hatchlings | Schwizgebel, paint on cels (1992) | a piano or a quartet chosen first, foley for weight | a felted piano's note for each hatchling that reaches the water, a quartet's open fifth under the night, a brush's heel for each flipper |
| Strokkur | Ōfuji, Kujira (1952) | an orchestra and effects on one optical track | odaiko for each bubble collapsing, its rim for the trap's knocks, a quickening roll and the noh flute's shriek, on a 1952 mono optical track |
| Flytraps | F. Percy Smith's time-lapse nature films (1910) | none: the hall's pianist and drummer | the hall's piano and trap drummer, from 1910's Film Index rack: wood block, snare, sand blocks, crash cymbal, chime, bird whistle, slapstick |
| Sky Lanterns | Toraku, utsushi-e (1803) | the shows' live shamisen, narration and effects | a shamisen buzzing on its sawari in miyako-bushi, hyoshigi, the big drum's dorodoro, the noh flute, a slide's clack |
| Acqua Alta | Reynaud, the Théâtre Optique (1892) | Gaston Paulin's music for the shows (scores not found) | a barcarolle of our own on a hall piano, turning minor as the water rises, a melodrama's tremolo in the sirocco |
| Water Bears | Lye, Tusalava (1929) | Jack Ellitt's two-piano score, lost; one piano played | one cinema piano playing a part meant for two, octatonic, each bear's feet its notes |
| Waitomo | Belson and Jacobs, Vortex (1957) | Jacobs's musique concrète whirled round the planetarium's speakers | one tape program spun round a ring of twelve speakers by a lever, varispeed tape, a catch a thread played backwards |
| Light Pillars | Moholy-Nagy, the Light Prop (1930) | none of its own | Berlin 1930's Trautonium: the three brightest pillars three Trautoniums, the wind's lean bending their notes, the boats' 50 Hz generators far off |
| Dark Sky | McCall, Line Describing a Cone (1973) | silent: the projector in the room | each beam a 16 mm projector running, over the town's 60-cycle drone as La Monte Young heard it, a sine for each star regained |
| Batumi | Mudzhiri and Gudiashvili, Argonauts (1936) | music by Shalva Azmaiparashvili on the film's track (sound: Dolenko, Lomidze) | Gurian and Adjaran three-voice song with krimanchuli ("twisted falsetto"), three formant voices in the measured tuning |
| Ararat | Sahakyants, Wow, a Talking Fish! (1983) | Robert Amirkhanyan's score (a pop and rock band, as far as the sources say) | a duduk over its dum drone, and a filter opening in the manner of the period's Polivoks |
| Lökbatan | Azfilm's technical animation (1933) | Lok-Batan silent; Oil Symphony's not established | the mugham trio (tar, kamancha, naghara) in Shur, on a variable-area track that clips flat |
| The Shaking Minarets | Ahmadieh, Molla Nasreddin (1957) | not found | Radio Tehran's Golha years: each tower's turn a santur's mezrab stroke in Avaz-e Esfahan, the timber belts' creak, on a 16 mm optical track |
| Pāhoehoe | Harry Smith's batiked films (1947) | a bebop record (Gillespie) or a live jazz band | a late-1940s 78: congas and a brushed snare as the crust chills, the record's band, wow and crackle |
| Jellyfish Lake | Muybridge, the zoopraxiscope (1880) | silent | a disc music box (Symphonion, 1885 on) and the projector's tick and whirr |
| Naneghat | Norstein, Hedgehog in the Fog (1975) | Mikhail Meyerovich's orchestral score | Murzin's ANS (Moscow, 1937–57): each updraft a band of scratched lines on the glass score, 72 steps an octave |
| Leafcutters | Wan Guchan, Pigsy Eats Watermelon (1958) | in Chinese opera's style, its effects on opera percussion | Chinese opera's percussion: the woodblock keeps the beat, the bangu for a fly driven off, a suona phrase |
| Schumann | Atari, Asteroids (1979): a vector monitor's beam | the arcade's discrete sound circuits | lightning's own radio: sferics' clicks and tweeks' falling whistles, as heard on natural-radio recordings, with the cavity's 7.8 Hz hum as a pulse |
| The Floods | Alassane, La Mort de Gandji (1965) | not found (the film's soundtrack is undocumented in the sources fetched) | a 1965 mono optical track on `voice::optical`: an upturned calabash struck with each boat stroke, a goje's line drawn as a wave and read off the track, rain as scratches cracking past the slit, frogs in pulse trains, the river as the track's own filtered noise |
| Paradise | Marek, Light of the Darkness (1952) | silent (AGSA: "all silent") | a 1950s field recorder at the court's edge (the Nagra II's pattern, 1953): footfalls, the skirt's rush, the spatules ticking, wingbeats, through a valve's overload, clockwork wow and flutter and tape hiss |
| The Gates | Jordan, Sophie's Place (1986) | Jordan's own collage soundtracks | a begena, Ethiopia's ten-stringed box-lyre that buzzes, tuned to a pentatonic a few cents off temperament, plucked as the sun steps through each gate |
| Atacama | Cristiani, Peludópolis (1931) | on Vitaphone discs; its songs are lost | a 33⅓ disc's narrow band, hiss and wow, with the Baile Chino's flutes beating (the sonido rajado) as each flower opens, and a drum for the rain |
| The Aral Sea | Khitruk, Story of a Crime (1962) | an optical track | on `voice::optical`: Karakalpakstan's bowed two-string kobyz for the Large Aral, a plucked dombra figure for the Small, the rivers as noise where they still reach the sea, a wooden knock for a gate shut |
| Ijen | Brakhage, The Dante Quartet (1987) | silent | the projector's claw and shutter, and the paint over the strip's edge read as a sound track: the fire's roar, the jets' hiss, sulfur crackling as it cools |
| Uluṟu | Petty, Leisure (1976) | Michael Carlos's score | a Moog modular patch on `voice::analog` through a 16 mm optical track: rain through the ladder filter, the falls as pink noise, thunder swept down, three frogs |
| Fakarava | Man Ray, Le Retour à la raison (1923) | silent | Russolo's intonarumori, Paris 1921: the thunder box for the groupers' boom, the howler as they rise, the crackler for the spawn, a hisser for the sharks, the gurgler for the tide |
| Lighthouses | Laguionie, La Demoiselle et le violoncelliste (1965) | Lalo's Cello Concerto (Premiers Plans) | a solo cello in D minor: each light's flashes plucked as they show, a ship home bowed; the fog horns' reeds in their patterns, over the sea |
| Tides | Miailhe, Hammam (1991): animated pastel, and her way of drawing on glass lit from below, part wiped and drawn again for each image | in her Au premier dimanche d'août (2000), the sounds of real village balls under Denis Colin's clarinet | the bay's own sounds made from the flood (wind, the sea's edge, footfalls dry and wet, the sand's gulp) under a clarinet answering each lead, a friend's a lower one; the Mount's bell for each walker across |
| Pteroptyx | Payut Ngaokrachang, Amazing Incidents (1955): hand-drawn cels on discarded X-ray film, 16 mm | silent | a Thai piphat ensemble by period and place (an invention): your tap a ranat ek bar in octaves over a low bar with a closed ching stroke, a friend's a khong wong gong with an open one (a run of gongs as one comes, two falling as one goes), each tree flashing together a lower bar, the ching struck on the river's beat once it agrees and louder once it is one, in seven equal steps to the octave |
| The Wrens | Eggeling, Symphonie Diagonale (1924) | silent | the theremin of its years (Termen, 1920), one for each part: the pitch hand gliding through every phrase and scooping to its first note, vibrato on a held note, the hall's projector fluttering at 24 frames; a friend heard coming (a rising call on their part) and going (falling); a song closed on both parts, its cycles counted out in short notes |
| Silbo | Moreno and Blay, Garbancito de la Mancha (1945): cels over a painted ground, on Dufaycolor | Jacinto Guerrero and Joaquín Bisbe's score (instruments not found) | the whistles themselves, live from the lines, dull and echoing from across the ravine, a pit guitar strummed for each message understood, the goats' bells, all off a 1940s optical track |
| Túngara | Edgerton, multiflash photographs (Quicker'n a Wink, 1940) | not described in the pages found (narrated by Pete Smith) | its years' speaking machine, the Voder (1939): each frog's whine the buzz under a falling pedal through the keys of its harmonics, each chuck a stop key, the bat's wings, the foam and the rain the hiss; under them a cricket, a katydid and drips from the leaves on machines of their own, quiet |
| Sofar | Wood, The Photography of Sound Waves (1900): spark photographs by Toepler's lens and knife edge, run as a film | none found (shown to the Royal Society, February 1900) | the lecture hall's apparatus: each fin whale's call a siren's disc running down four octaves up (a friend's narrow-holed and fluttering), far calls arriving as the channel's several paths with a sharp end, into Helmholtz resonators; a tuning fork for a wait, a touch, a friend come or gone; ships a toothed wheel ticking |
| Spawning | Bill Ham, the light paintings at the Avalon Ballroom (1966) | Light Sound Dimension (1967): Ham with Fred Marshall's bass and Jerry Granelli's drums, experimental jazz improvised to the light | a bass and a drummer: each colony letting go plucks a Karplus–Strong string at its own note, a finger's touch a mallet stroke on a cymbal's bell and its hold a roll, a friend's touch a higher bell, each egg fertilised a ping of the ride's bell and two colonies' bloom both their notes, a fish's bite the rim, brushes swishing a snare (more in the dark), the bass walking softly from the first light, the twilight bowed on its open E, the moon a bowed harmonic, a friend leaving their note falling a fifth |
| The Honeyguide | Klaybow Films, Bimbo's Books (Cape Town, 1985–87): clay on clay | musical songs (Tully McCully, David Kramer); instruments not found | the hunt's own calls, chatter, bees and axe, made live; its turns struck on six-operator FM, the year's instrument |
| The Muskoxen | Caprino, A Doll's Dream (En dukkedrøm, 1950): puppets strung to a keyboard, moved before the running camera | not found (the film's instruments come alive in a dream) | a Hardanger fiddle whose understrings ring in sympathy (the herd, your ox), an accordion for a friend (the keyboard was played like one), a musical saw for the pack's return, the studio's foley |
| Chasqui | Mario Acha, El mito de Inkarri (1977): Guaman Poma's drawings as photographic collages moved on acetates for stop motion, black and white | Manongo Mujica's score (percussion; not heard) | a percussionist's reading of the relay, with the road's instruments (an invention): your footfalls on a small drum, a friend's on a deeper one, the road's runners' on wood; each runner's conch its own pitch in Chavín's 272–340 Hz, so two together beat; the words passed on as a quena phrase, a sour note for each changed word; breath, wind and the bridge's ropes |
| The Line | Daguerre and Bouton, the Diorama (Paris, 1822): one calico painted on both faces, day on the front and night on the back, lit from before and behind through coloured screens | not found in the sources | a serinette, eastern France's bird organ of ten small pipes: each signal finished two of its notes, so a signal copied right sounds as it did at the station before; a friend's on a lower, breathier stop; the arms' wooden notches, the beam's iron bosses, the wind on the hill |
| Carousel | Bergdahl, Kapten Grogg skall fiska (1921): pen-and-ink drawings and cut-outs over a background shot in its own pass, printed black and white at 18 frames a second | silent (the surviving Grogg print "Mute") | a Swedish harmonium in the hall: a stop for each person's orca (eight-foot, four-foot, tremulant, sixteen-foot), the pod's on the softest; a call a quick run on its stop, a slap the low keys struck together with the key bed's knock, the treadled bellows breathing faster and the held fifth swelling as the ball tightens, every stop out in the boil |
| The Weavers | Alpha Film Studio's drawtoons (South Africa, from 1947): pencilled, rubbed back, inked a section at a time under the camera | not found (animated commercials) | kwela of the 1950s: a pennywhistle for each weaver (yours, each friend's in its own register, the colony's small and high), a plucked guitar's swung vamp on I–I–IV–V, heard off an optical track |
| Seine | Ocelot, Kirikou et la Sorcière (1998): décors drawn in line and coloured flat by hand, forests of leaves drawn one by one after Rousseau, cels in a strict clear line coloured flat, people in profile after Egyptian painting | its score's kora, Youssou N'Dour's end song | the Anlo haul song (a caller, the lines answering on the pull in formant voices), a stick on a canoe's edge, the whistle, and the film's kora as plucked strings round a delay line: a run up when a friend takes a rope, down when one goes, a note for every basin filled |
| Barn Raising | Heyl, the Phasmatrope (Philadelphia, 1870): posed wet-plate photographs on thin glass, a ratchet wheel in a lantern | a 40-piece orchestra played the waltz (Inquirer, 2026) | the wheel's ratchet click a plate, and the raising's own voices instead of an orchestra: the master carpenter's call, each crew's answering "ho" in its own pitch, pikes, mallets on oak pegs, the frame's creak and slip, hooves for a friend coming or going, the dinner bell |
