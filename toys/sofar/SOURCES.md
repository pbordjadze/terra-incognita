# Sofar: sources

Fin whales in the deep North Atlantic off Bermuda, far apart, finding each other by the waits of their calls
through the deep sound channel. Every page below was fetched on December 28, 2026; quotes are as fetched.

## The real thing

**The sound channel.** DOSITS (Discovery of Sound in the Sea, University of Rhode Island),
<https://dosits.org/science/movement/sofar-channel/sound-speed-minimum/>: "Sound speed near the surface
decreases with increasing depth due to decreasing temperature." "Where temperature is nearly constant, the
pressure of the water has the largest effect on sound speed." "There is a minimum in sound speed at a depth of
roughly 1000 m in mid-latitudes." "As the depth increases, the water temperature gets colder and colder until it
reaches a nearly constant value of about 2°C".
<https://dosits.org/science/movement/sofar-channel/sound-travel-in-the-sofar-channel/>: "Sound is focused in the
sound channel because the sound waves are continually bent, or refracted, towards the region of lower sound
speed." A near-surface source makes convergence zones "every 50-60 km away from it." "Sound loses energy
whenever it hits the ocean surface or seafloor." "Low-frequency sounds lose very little energy to absorption".
Wikipedia, *SOFAR channel*, <https://en.wikipedia.org/wiki/SOFAR_channel>: "At both Perth and Bermuda the sound
channel axis occurs at a depth of around 1,200 m"; a long-range signal has "a signature of multiple pulses
climaxing in a sharply defined end."

**Its discovery and the wait as a distance.** DOSITS, *History of the SOFAR channel*,
<https://dosits.org/science/movement/sofar-channel/history-of-the-sofar-channel/>: "Maurice Ewing and J. Worzel,
departed Woods Hole, Massachusetts, aboard the research vessel R/V Saluda"; "A deep receiving hydrophone was hung
from R/V Saluda."; "A second ship dropped 4-pound explosive charges set to explode deep in the ocean" "at
distances up to 900 miles"; "A single explosive source is heard as a number of separate arrivals"; "the end of
the sound channel transmission was so sharp that it was impossible for the most unskilled observer to miss it.";
"survivors of a downed aircraft or sinking ship could drop a small explosive charge" and "The arrival times of
the signal at a number of widely spaced listening stations ashore" "would then be used to compute the position
of the life raft".

**Fin whales' calls.** Wikipedia, *Fin whale*, <https://en.wikipedia.org/wiki/Fin_whale> (read through a
summariser, so paraphrased): only males make the long, loud, low sounds; most are downswept pulses between 16
and 40 Hz, each 1 to 2 s, in patterned sequences repeated in bouts; source levels 160 to 186 dB re 1 µPa at 1 m;
detected hundreds of miles away; rising ocean noise may have slowed the population's recovery; travelling dives
around 100 m; sustained speeds of 37 to 41 km/h. Watkins, Tyack, Moore and Bird, "The 20-Hz signals of finback
whales (*Balaenoptera physalus*)", *J. Acoust. Soc. Am.* 82(6), 1901–1912 (1987): its abstract could not be
fetched (the publisher and two mirrors refused); a search engine's summary of it gave one-second pulses falling
from about 23 to 18 Hz, up to 186 dB, 7 to 26 s apart, and bouts in the Bermuda SOFAR Station's drum records
mostly in winter. The toy's call (a second, 23 down to 18 Hz) rests on that summary and on Wikipedia's ranges.
The Woods Hole Data Library's catalogue of the station's records, <https://www.dla.whoi.edu/taxonomy/term/808>:
"SOFAR station was closing so they took paper records which were analyzed for Finback whale signals"; "Bermuda
SOFAR Station", "drum roll recordings", "Finback whale". NOAA Fisheries, *Fin whale*,
<https://www.fisheries.noaa.gov/species/fin-whale>: "Fin whales are fast swimmers"; "Human-made underwater
noise negatively affects whale populations, interrupting their normal behavior".

**What the brief had wrong.** It said fin whales' calls "carry thousands of km". The fetched sources say
"hundreds of miles" (Wikipedia) and that Payne and Webb (1971) argued for far longer ranges on theory
(their paper's own pages were not fetched). The toy's whales start 480 to 980 km apart and are heard to about
1,100 km with today's ships, to the chart's edge without them: within what the sources hold, with the ships'
noise level a tuned number (below).

**The place.** NOAA Fisheries, *Fin whale* (above), fetched again on December 28, 2026: "Fin whales are
typically found in deep, offshore waters of all major oceans, primarily in temperate to polar latitudes."; "Fin
whales travel in the open seas, away from the coast, so they are difficult to track."; and, paraphrased because
the fetching tool would not quote the whole sentence, acoustic recordings from passive-listening hydrophone
arrays show a southward "flow pattern" in the fall from the Labrador-Newfoundland region, past Bermuda, and into
the West Indies. The museum's place card rests on that sentence. (An earlier card quoted Bermuda's
whale-watching advisory, which is about humpbacks, not fin whales: dropped.)

### What is measured and what is drawn

- **The chart** is the globe's own: depth from `Globe/terrain.png` (GEBCO, through NASA) and the coast from
  `Globe/geo.png` (Natural Earth), resampled onto an azimuthal equidistant chart round Bermuda by
  `tools/toys/sofar/sea.py` (`data/sea.bin`). Distances from the island are true.
- **The speed profile** is a smooth fit, not a measured cast: temperature falling from 20 °C toward 2 °C with
  an e-fold of 0.8 km, at 4 m/s a degree, and pressure adding 17 m/s a kilometre. Its least speed is 1,491 m/s
  at 1.3 km, near the sources' "roughly 1000 m" and "around 1,200 m".
- **The rays** are traced through it (72, from 14° up to 14° down, from 50 m), reflecting off the surface
  (keeping 92 % of their power, an invented figure) and the floor at 5.2 km (keeping 35 %, invented). The
  level near the surface at each range is cylindrical spreading past the first kilometre times the rays' share
  there, smoothed over 120 km. The noise a call must rise over (86 dB with ships, 78 without, 8 more within
  120 km of a ship) is tuned so the channel carries about 1,100 km with ships: invented to make the game, kept
  inside the sources' "hundreds of miles".
- **The switches** change the profile: without the cold, the speed only grows with depth and every ray bends up
  into the surface's bounces; without the pressure, it only falls and every ray dives into the floor. Both are
  what the physics gives, but neither water exists off Bermuda.
- **The clock** runs at two minutes a second: sound covers 180 km of the chart a second, true to 1.5 km/s.
  The whales swim 9 km a second of that clock (270 km/h), about seven times a fin whale's sustained speed, so a
  winter's search fits in two and a half minutes: invented.
- **The answers.** A whale that hears a call answers after 1.5 s, every time: an invented courtesy that makes
  the wait a distance. Real fin whales' answering is not documented in the sources fetched.
- **The ships** are on four lanes (New York to the Caribbean and to Europe, the coast to Gibraltar, the Florida
  Strait to the Channel), three a lane, at 20 knots; the lanes are drawn by eye, not from traffic data.
- **The sea's own whale** heads for where it last heard a call, at a third of a whale's top speed here, and
  calls every 14 to 22 s while searching.
- **The crossings** (`marks.rs`). Two rings of one whale's answers, from two places, cross at two points; the
  answerer was at one of them when it answered (as the stations' arrival times placed a raft's charge). A
  third ring from a third place chooses: the point it passes within 40 km of is lit full, the other dimmed.
  Rings that miss each other by under 40 km are taken to touch (a whale that swims between answers moves its
  ring). Each crossing is drawn as a pinhole of light
  with a shaft standing over it: invented, as a picture of the reckoning.
- **Who is here.** Each whale a person swims has its mark, the same on every phone: its rings, its calls'
  fronts and the ring of light round its card are drawn by its seat (the first dashed, the second doubled,
  the third dotted); the sea's own whales are plain. A friend's whale, once within 256 km, is drawn lit
  round in its mark. While friends are here, each person's whale is a bulb under the table, a pool of light
  under the glass in its seat's own place: a friend coming switches theirs on with a swell; a friend
  leaving goes back to the sea, their rings turn plain, and their bulb dies down. All invented, to show
  who is who.
- **The found whale.** Where a crossing is lit, the card of the whale that answered stands over it, lit
  round by the pinhole's light, turned the way that whale now heads: invented, as the reckoning's answer.

## The style: Berthold Bartosch, *L'Idée* (Paris, 1932)

Wikipedia, *The Idea (1932 film)*, <https://en.wikipedia.org/wiki/The_Idea_(1932_film)>: "Production took years
in a space over the Théâtre du Vieux-Colombier."; "The film required 45,000 frames of up to four levels of
animation each" on "layers of glass plate."; "Bartosch combined drawings with hinged cardboard cutout
characters."; "up to eighteen camera superimpositions"; "blurring back-lit images with soap"; "the room was lit
only with a few 100-watt bulbs."; Bartosch "spent two years animating the film, initially in collaboration with
Masereel."; it is a black-and-white film; Honegger's score, in the sound version of 1934, used an ondes Martenot,
"one of the first instances of electronic music being used in film."

**As built.** The table is drawn as a plate of glass over a lamp (`look.rs`, `scene.wgsl`): the chart,
seen from above and behind the whale, cut in sheets a kilometre of depth each so the lamp shines through more of
them over the shallows, a faint leak of light round every sheet's cut edge; land, the ships and the whales
opaque card that stops the light (the whale's flukes hinged at the tail stock, as Bartosch hinged his card
figures); rings and calls light let through, bloomed by soap smeared in long strokes. A call's front runs out
over the chart followed by the zones where the channel brings it back up near the surface, read from the
traced rays' top rows: every 50 to 60 km while the channel holds, gone within a few hundred km when a switch
breaks it. The table is kept near black, as most of *L'Idée*'s frames are, so what light there is (the rings,
the crossings' shafts, the moon, the coasts' leaking edges) stands out; the chart fades into the dark under
the sky's card, one soft band of the lamp's glow over both, so no cut edge of it is seen. Each exposure (24 a
second) is drawn at half the screen's pixels, as a lens took the table, and printed full size on
black-and-white stock: its curve, its grain, its weave in the gate, the bulbs' flicker (held to ±1.5 %), dust
(`print.wgsl`). The bulbs under the table for the friends here follow the film's "few 100-watt bulbs".
Invented: the tilted view (Bartosch's plates were stacked flat before the camera, not tilted), the moon that
crosses the sky as the winter goes, and a pinhole star in the sky for each winter met.

Not claimed by any other toy (painting-company's `terra-toy-claims.md` and `docs/voices.md`, Dec 28, 2026).

## The sound: the ondes Martenot

Wikipedia, *Ondes Martenot*, <https://en.wikipedia.org/wiki/Ondes_Martenot>: "The ondes Martenot was invented in
1928 by the French inventor Maurice Martenot."; tones "generated by oscillator circuits using vacuum tubes";
"Sliding the ring along a wire produces "theremin-like" tones."; "the keys produce vibrato when moved from side to
side."; later models generate "sine, peak-limited triangle, square, pulse, and full-wave rectified sine waves" and
pink noise; volume "controlled with a touch sensitive glass "lozenge""; the palme speaker "has a resonance chamber
laced with strings tuned to all 12 semitones of an octave."

**As built** (`sound.rs`): each call is the ring slid down the wire, a sine with a fifth of the peak-limited
triangle, the key's slight vibrato, the lozenge pressed and let go. The whales' 20 Hz is below a phone's speaker, so
it is played four octaves up (368 falling to 288 Hz), its length kept: a choice, as recordings of fin whales are
usually sped up to be heard. Your own call goes through the principal speaker, dry. Each seat has its own pitch (a third, a
sixth and a second apart). A friend's call is in another of the instrument's waves, the full-wave rectified
sine with a narrow pulse (reedier), with a wider, quicker vibrato (the key rocked further), and kept nearer
and drier than the sea's, so a friend's answer is told from the sea's whale's at once; the sea's whales keep
the sine. A wait measured, and a friend coming or
going, are a soft stroke across the palme's strings alone. A far call comes as several
arrivals spread over a fraction of a second (longer the further it came; the real spread at these ranges is a few
seconds of real time, a few hundredths of the toy's clock, so it is drawn out to be heard), each louder than the
one before, the last cut off sharp, after Ewing and Worzel's "sharply defined end"; the further it came, the more
of it goes through the palme's twelve sympathetic strings (D4 up an octave). Ships are the instrument's pink noise,
low-passed and beating at a propeller's rate. What Honegger actually wrote for the film was not heard or read:
the toy follows the instrument, not the score.
