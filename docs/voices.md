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
| The Bottle | McCay, The Sinking of the Lusitania (1918) | silent; at the Strand the theatre orchestra played "Nearer, My God, to Thee" (The Moving Picture World) | a 1918 hall's photoplayer: its roll playing a barcarolle by itself, the tune read off the heights of the sea's bottles, flute pipes holding its chord with the waves' cycle, a pentatonic piano note for each mark drawn on the note, bells for the glass, the bass drum and the effects' water pulled for the splash, a run up the keys as a friend's bottle's track draws itself |
| The Barrel Post | whaling logbook stamps, carved in wood, bone or ivory and pressed (Murdock, the Nassau, 1852) | silent: a page of a log | the log's own world, made live: the block's knock through desk and book, the ink's tack as it lifts, the pad, the cask, a ship's bell striking the bay's real half hours in the watch's pairs, the surf on the shingle |
| Cairn | Hill & Adamson, the calotype (Edinburgh, 1843–48) | none: silent prints | the period's instrument of wind, an Aeolian harp: ten strings on one note, each a cent or so out, whose overtones and swell follow the summit's gusts, and granite knocking on granite: the contact's crack, the block's ring and the low thud of its weight, lower and heavier for a bigger stone |
| La Quebrada | Mier, Los cinco cabritos (AVA, 1936), two-colour Cinecolor | not found | a small band of 1936's Mexican cinema on an optical track: a son in six-eight on vihuela and guitarrón, a snare's roll while the diver waits, a slide whistle down the drop, two trumpets' diana for white water, a wood block and jaw harp for the shallows, the surf and the crowd |
| Tigerfish | African Film Productions, The Artist's Dream (Johannesburg, 1916) | silent; the bioscope's live music not documented | a concertina in the bioscope playing a vastrap of its own, the hunt driving it: a run up the buttons a leap, a chord squeezed hard a catch, a reed starved of air a miss, two grace notes a swallow drinking, the effects man's gravel tray and bucket the splashes, through the hall's echo |
| Flamingos | Larkin, Walking (1968) | David Fraser, Pat Patterson and Christopher Nutter's music, melancholic then upbeat, on the print's optical track | the optical track (highs soft past about 7 kHz, grain hiss): the flock's nasal honks on a buzzing reed, sloshing feet, a plucked string on each stride |
| Kerguelen | Rouxel and Dejoux, Les Shadoks (1968), on the Animographe | Robert Cohen-Solal's musique concrète at the GRM, a flute by Jean Cohen-Solal | quarter-inch tape of 1968: the current a tape loop, the bloom's bloops into a tape echo, the eddies a struck glass on the phonogène, a tap a flute's note and a plop |
| Brooks Falls | Gratz, Mona Lisa Descending a Staircase (1992) | scored (its instrument not named in the sources) | six-operator FM, as independent scores of its time were often made: a log-drum pluck for each leap, a bell for a fish over the lip, a hollow knock for a bear's catch, over the falls' roar |
| The Home of the Blizzard | Harry Julius, Cartoons of the Moment (1915–16): chalk on a blackboard, card cut-outs and cotton wool shot a frame at a time | silent; heard in the picture house | a theatre wind machine (a slatted drum under canvas) with a moan and a howl climbing with the wind, a pianist in the pit, a wood block for a fall |
| Hustai | Zandraa, Two Friends (1963) | Mongol Kino's score (not heard) | a morin khuur on a 1960s optical track: the stallion's string and the mares', a slow line while they graze, his gallop bowed when the wolves come; hooves, nickers, snorts, his squeal and strike, the wolves' yips and howl |
| Taymyr | Khodataev and Brumberg, The Samoyed Boy (1928) | silent; a 1931 sound version scored by Leonid Polovinkin | the herd on a 1931 optical track: knee clicks, grunts at the calls' measured pitches, lapping and splashes, no score |
| Perito Moreno | Luis Bras, Bongo Rock (1969): needle and inks straight on 16 mm film | a pencil knocked on a table (Toc, toc, toc..., 1965), sound worked on the track itself | a pencil's knocks for the creaking ice, the dammed arm a tone drawn on the track a semitone a metre, the outflow the track's own noise, all through a 16 mm optical track |
| The Neck | Hirschfeld-Mack, Reflektorische Farbenlichtspiele (Weimar, 1922–23) | his own music for the plays, scores in Melbourne's collection; "organ", the instrument not named | a small pipe organ in a hall: flute, principal, reed and stopped pedal of a few sine partials each, the chiff, a tremulant, the bellows' wind; each lamp holds its notes while it burns, the birds land, cry and call on its keys, the torch is a held chord |
| Abu Simbel | the Frenkel brothers, Mish-Mish Effendi (Cairo, 1936) | their own synchronization, with sections of American soundtracks spliced in | the period's takht: a plucked qanun in maqam Hijaz for each god the sun wakes and each tap, a nay, the festival's darbuka through the rock, on `voice::optical` |
| Stick Chart | PSSC, Sound Waves in Air (1961) | its 16 mm optical track: the lab's audio oscillator and loudspeakers, the presenter speaking | the ripple tank's own lab: the generator's motor and its bar slapping once a swell, each shell's probe sounding a tuning-fork oscillator as the water rises, on `voice::optical` |
| Lençóis | Latini Filho, Sinfonia Amazônica (1953) | records of existing pieces and a choro (*Jabuti*, Altamiro Carrilho's flute), the drawings timed to them on an acoustic gramophone | a choro band played by the lagoon (flute, cavaquinho, a guitar's bass, pandeiro, a bassoon for the traíra), off a worn 78 onto the optical track |
| Iguaçu | Nakashima, Piconzé (1972) | a score by Damiano Cozzella and Décio Pignatari (not heard) | a Paraguayan harp plucked with the nails, a string for each swift through the water, over the falls' roar, on a 35 mm optical track |
| St Helena | Russell and Purrington, Grand Panorama of a Whaling Voyage 'Round the World (1848) | a moving panorama's hall: a narrator and music (instrument not recorded), sound effects | a square piano at the stage's side vamping in G, a sea machine of rolled peas, splashes and gulps by hand, the spools' ratchet |
| Sifakas | Anschütz, the Schnellseher (1887) | silent | a Symphonion's comb (Leipzig, 1885 on): each landing plucks a tooth, each sifaka its own figure, over the coil, the sparks and the disc's hum |
| Argan | Rivière's shadow theatre at the Chat Noir, La Marche à l'étoile (1890) | live: the cabaret's piano (Satie was its pianist 1887–90) and voices behind the screen | a cabaret's out-of-tune upright played by the goats: each leap a note higher up the tree, a bite a staccato, a spat stone a grace note, a bleat a voice from behind the screen |
| Erebus | Stenhouse, The Frog, the Dog and the Devil (1986) | Steve Robinson's score (not heard here) | the region's sampler of its years, the Fairlight CMI (Sydney, 1979): eight 8-bit voices each pitched by its own clock, the vents' breath looping, a glassy note for each layer of rime, a fallen tower's crack and boom |
