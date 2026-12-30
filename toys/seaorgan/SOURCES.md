# The Sea Organ: sources

Every page below was fetched on December 28, 2026. Quotations are the pages' own words; what is the
toy's own invention is said under each heading.

## The real thing

**The organ.** Ivan Stamać, the organ's acoustician and composer, on its design and tuning (Nikola Bašić's
pages at Croatian World Network, https://www.croatia.org/crown/articles/9359/1/Nikola-Basic-author-of-the-Zadar-Sea-Organ.html):

- "The 35 organ pipes are built subterraneanly, into tunnels attached to the flank of a central service
  channel."
- "Each organ pipe is blown by a column of air, pushed in turn by a column of wave-moved water."
- "It was decided to adopt stopped flue pipes (pipes with mouths labiums and with tuning stoppers)."
  (Chosen over reed pipes, the paper says, for their rounder timbre and for standing the sea better.)
- "The 7 successive groups of pipes are alternately tuned to two musically cognate chords of the diatonic
  major scale." "D, G, d, g, h (odd sections) and C, G, c, e, a (even sections)." The order is g – c6 – g –
  c6 – g – c6 – g, north-west to south-east.
- "The pipes' sound emanates to the surroundings through appertures in the vertical planes of the
  uppermost stairs."
- The promenade is 70 m long in seven sections; the south-east one has eight steps, the deepest under the
  mean sea level, and each section one fewer, to two in the north-west one. No more than five or six pipes
  can be heard at one spot, and some pipes occasionally overblow.
- The pipes were made by Goran Ježina of Murter; the organ builder Tomislav Faullend Heferer designed them.

Public Space (the European Prize for Urban Public Space, joint winner 2006,
https://www.publicspace.org/works/-/project/d078-morske-orgulje): "The steps are made up of seven
parallel flights, each one ten metres wide"; "A series of polyethylene tubes of different diameters run
along the inside surface of each flight of steps"; finished in 2005.

Wikipedia (https://en.wikipedia.org/wiki/Sea_organ): "The device was made by the architect Nikola Bašić
as part of the project to redesign the new city coast", opened "on 15 April 2005"; "Concealed under these
steps … is a system of polyethylene tubes and a resonating cavity."

Nino Krvavica, Igor Ružić and Nevenka Ožanić, "Integrated computational model for Sea Organ simulation",
*Građevinar* 4/2018 (https://hrcak.srce.hr/file/296497, fetched December 29, 2026): "the water movement then
pushes the air into the acoustical pipe and out through the labium, which finally produces a sound of a
predefined frequency. The sound is released through special openings into the surrounding area"; "All
tones correspond to the frequencies ranging from 60 to 250 Hz". This confirms the octaves above (C2 is 65 Hz,
h is 247 Hz).

Built from it: seven flights, five pipes each, the two chords in that order and those octaves (Helmholtz's
letters: C is C2, 65.4 Hz; c is C3; h is the German B), the step counts two to eight, the 35 openings in
the top step's face, the overblowing. Equal temperament is assumed: the paper does not say.

**Invented:** how much the openings lift the partials over the fundamentals (a small opening radiates
higher notes better; the amount, and the band 160 Hz to 1.4 kHz, are the toy's), the sizes, speeds and frequency of the swells and the chop, each tube's threshold, the ferry
timetable (ferries and their wakes do cross the Zadar channel; how often here is made up), and the finger:
a finger's push reaches the tubes at once, which no swell does. The town behind is Zadar's skyline drawn
loosely (the bell tower of St Anastasia's cathedral, the round church of St Donatus, roofs and pines), not
a survey; the moon is rising full in the east as it does at sunset at full moon.

## The look

**Surogat** (*Ersatz*, *The Substitute*), Dušan Vukotić, Zagreb Film, 1961.

- Zagreb Film's page (https://zagrebfilm.hr/filmovi/surogat/): a tourist on a seaside beach inflates a
  whole campsite of plastic, plastic substitutes for everything; director and animator Dušan Vukotić,
  screenplay Rudolf Sremec, music Tomica Simović, set design Zvonimir Lončarić, camera Zlatko Sačer; 35 mm
  colour; 9 minutes 36 seconds.
- Filmski leksikon (http://film.lzmk.hr/clanak.aspx?id=1805): direction, design and animation by
  Vukotić, backgrounds by Lončarić, sound by Mladen Prebil; the saxophonist Ozren Depolo voiced the main
  character; the film best shows the Zagreb school's traits, stylisation as its creative principle; the first
  non-American winner of the Oscar for an animated short.
- Midhat Ajanović, *Little man at the turn of the worlds*
  (https://www.diva-portal.org/smash/get/diva2:1169446/FULLTEXT01.pdf): of Vukotić's *Cowboy Jimmy*, "the
  animation was even more 'reduced', almost 'paralyzed'", "His characters were two-dimensional
  geometrical symbols that, united with the background, resonated the most important aspirations of modern
  art. Furthermore, Vukotić was much influenced by Paul Klee." The studios worked as "an effective team
  where the roles were strictly divided between the head animator, cartoonist, in betweener, director, art
  director, colourist, copier, cameraman and other specialist jobs."
- Animation Obsessive, "Don't Call It 'Limited' Animation"
  (https://animationobsessive.substack.com/p/dont-call-it-limited-animation), quoting Ronald Holloway:
  "Some films took an unbelievable eight cels to make, without losing any of the expressive movement",
  "By limiting the drawings the characters were freed from realistic movement and given a characteristic
  life of their own", and the manifesto: "To animate: to give life and soul to a design, not through the
  copying but through the transformation of reality."
- Wikipedia, Zagreb school (https://en.wikipedia.org/wiki/Zagreb_school_of_animated_films): Joško
  Marušić on its "commitment to stylization, in contrast with the Disney-style canon of realistic
  animation".

Built from it, the long way, as the studio's jobs divided the work:

- **The background** (Lončarić's job): painted once, in flat gouache fields with the brush's drag and the
  paper's tooth, the same in every frame (`scene.wgsl`: `sky`, `town`, `steps`, `gouache`). Geometric:
  the town is blocks, a drum and a dome, a tower of arches, pines as discs on sticks; the sky in flat
  bands with painted, not ruled, edges.
- **The cels** (the animator's and the colourist's): flat opaque colour, no outline: the water, its swells
  cut with teeth, the foam, the ferry, the shapes of the sound, the gulls and the three listeners
  (`cels.rs`, `scene.wgsl`). Each drawing carries its own specks of dust.
- **Reduced animation**: a new drawing only when something must move and never more than eight a second
  (each held for three frames of 24; four a second with Reduce Motion), the water at each flight drawn at
  a few set heights, the swells slid between drawings as cels slide, the listeners in two poses (looking
  ahead, or toward the loudest flight), the gulls' wings in two. A touch starts a new drawing at once.
- **The sound made visible**: Klee's signs for the five pipes of a flight (a disc, a ring, a bar, a dot, a
  small ring) rising out of the openings in the chord's colour, warm for G, cool for C.
- **The camera** (Sačer's): the rostrum's 35 mm colour negative and print: the gate's weave, grain new
  every frame, the lamp's slight flicker, a warm print with lifted blacks, the lens's corners
  (`camera.wgsl`).

**Invented:** the composition and palette are the toy's own; nothing of *Surogat*'s characters or
drawings is copied. The listeners are three cut-paper figures, not its tourist.

## The sound

The instrument is the real one, modelled (`organ.rs`), heard as a 1961 Zagreb Film print would carry it
(`sound.rs`).

- **Each pipe** is a stopped flue pipe: a quarter-wave air column (a delay line of half the period, fed
  back inverted through the mouth's loss: its resonances are the odd harmonics, the stopped pipe's round
  tone, a Q of about 38), driven by the jet at the labium: turbulent breath first, then the jet locking to
  the pipe over some ten periods (the lower the pipe, the slower it speaks), a little sharp as the wind
  rises, overblowing to the twelfth (the third harmonic) past a push and coming back only well under it, as
  the paper says some pipes occasionally do. Falling water draws air back in: a breath without a note.
- **The wind** each pipe gets is the rate the water rises in its tube (`sea.rs`), past a threshold that
  differs tube to tube: so the sea's own swells play soft arpeggios as they roll along the front, and a
  ferry's wake plays the flights one after another.
- **The cavity** under the steps (Wikipedia's "resonating cavity"): Schroeder's reverberator, four combs
  and two all-passes, the highs dying first, each side its own lengths.
- **The sea**: its wash (pink noise, filtered, as loud as the sea is moving) and the slap of a rising swell
  at each flight; a gull's falling cries now and then; a ferry's horn, two reeds a fifth apart.
- **The period track**: 35 mm optical sound as Mladen Prebil's would have been in 1961: the low end rolled
  off below about 55 Hz, the highs gone past about 7 kHz, the grain's hiss, a soft limit (`voice::optical`).
- **Never ugly**: every pipe of a flight is in its chord, and neighbouring flights' chords share G and are
  both in C major's scale, so any finger anywhere plays a consonance. A slow limiter holds the whole organ
  under a level however many pipes sound, and the open sea's pipes duck under a finger's.

**Attested:** the tuning, the pipe type, the overblowing, the cavity. **Drawn:** the pipes' scale and
voicing (their Q, how fast they speak, their breath), the cavity's size, the gull, the horn.

## Living tradition

The Sea Organ is a public work of architecture on a public promenade, free and always open; nothing here
is sacred or restricted. Credited: Nikola Bašić (architect), Ivan Stamać (acoustician and composer of its
tuning), Goran Ježina and Tomislav Faullend Heferer (the pipes).
