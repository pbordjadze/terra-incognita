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
  ring). Each crossing is drawn as a spark
  with the air it heated rising over it: invented, as a picture of the reckoning.
- **Who is here.** Each whale a person swims has its mark, the same on every phone: its rings, its calls'
  fronts and the wave standing round its whale are drawn by its seat (the first broken, the second doubled,
  the third beaded); the sea's own whales are plain. A friend's whale, once within 256 km, is drawn ringed
  in its mark. Every call starts as a spark at its whale's head. While friends are here, each friend's
  whale also stands cut out at the lens's rim in its seat's own place, sparking at its head and its edge
  flaring each time they call, its crack going out in their mark: a friend coming slides theirs in and it
  sparks; a friend leaving goes back to the sea, their rings turn plain, and theirs sparks and slides out.
  All invented, to show who is who.
- **The found whale.** Where a crossing is lit, the whale that answered stands cut out at the foot of the
  column, as big as yours and seen from above as yours is, its edge flaring when it calls, turned the way
  that whale now heads: invented, as the reckoning's answer.

## The style: R. W. Wood, *The Photography of Sound Waves* (Madison, 1899–1900)

The toy was first drawn after Berthold Bartosch's *L'Idée* (1932), whose style another toy already had; it
was redrawn on December 30, 2026 by the process below, which no other toy claims (painting-company's
`terra-toy-claims.md` and `docs/voices.md`, Dec 30, 2026). Fetched on December 30, 2026.

R. W. Wood, "The Photography of Sound Waves", *Popular Science Monthly* 57 (August 1900), pp. 354–364,
<https://en.wikisource.org/wiki/Popular_Science_Monthly/Volume_57/August_1900/The_Photography_of_Sound_Waves>
(its pages read in Wikisource's transcription): "by means of an optical contrivance due to the German
physicist Toepler, we can secure a means of illumination so sensitive that the warm air rising from a
person's hand appears like dense black smoke."; "we can use the electric spark as the source of light, and
dispense with the photographic shutter."; "the time of the exposure is, under these conditions, only about
one fifty-thousandth of a second"; "The sound photographed in each case is the crack of an electric spark,
which is illuminated and photographed by the light of a second spark, occurring a brief instant later. In
front of a large lens (a telescope objective, for example) two brass balls are mounted, between which the
'sound spark.' as I shall call it, passes."; "The spark, on jumping between the balls, charges a Leyden jar,
which instantly discharges itself between two wires placed behind the lens, producing the illuminating
spark. This second spark can be made to lag behind the first just long enough to catch the sound wave";
"The photographs show in every case the circle of the lens filled up with the light of the illuminating
spark, the brass balls (in line) and the rods that support them, and the sound wave, which appears in the
simplest case as a circle of light and shade surrounding the balls."; "the interval between the sound spark
and the illuminating spark having been progressively increased."; "Prisms and lenses of collodion filled
with carbonic acid and hydrogen gas have been made, and their action on the wave surface photographed.";
and of his film: "it occurred to me that a very vivid idea of how these curious wave surfaces are produced
could be obtained by preparing a complete series in proper order on a kinetoscope film, and then projecting
them in succession on the screen."; "Three complete sets of drawings, to the number of about one hundred
each, were prepared"; "These films I exhibited before the Royal Society in February last". The same paper
in *Nature* (August 9, 1900), <https://zenodo.org/record/1429398>: "The Photography of Sound-Waves and the
Demonstration of the Evolutions of Reflected Wave Fronts with the Cinematograph". Wikipedia, *Robert W.
Wood*, <https://en.wikipedia.org/wiki/R._W._Wood>: "His main contributions were photographing sound waves
and investigating high-power ultrasonics."; "He therefore resolved to photograph the sound waves given off
by an electric spark as an analogy to light waves." Wikipedia, *Schlieren photography*,
<https://en.wikipedia.org/wiki/Schlieren_photography>: "Rays that are not deflected by the object proceed to
their focal point, where they are blocked by a knife edge."; deflected rays "have a chance of passing the
knife edge without being blocked", giving "a set of lighter and darker patches corresponding to positive
and negative fluid density gradients."; "The conventional schlieren imaging system was developed in 1864 by
the German physicist August Toepler."; without a knife edge, a shadowgraph "measures the second derivative
of density."

**As built.** Each exposure is one spark's photograph, made in two steps, as the bench made it. First the
test field is laid out (`scene.wgsl`): not a picture but what stands before the lens, four quantities at
every point: what is opaque, what gives its own light, and the air's density. The sea itself is still
water and bends no light, so it shows only as the plate's grey (an earlier build modelled its depths as a
tank of heavy gas, and its slopes read as an embossed relief: dropped); the coasts, the ships and the
whales are cut sheet metal, opaque, as his brass balls and rods were, the coast one sharp edge cut back
raggedly toward the chart's far side. Every sound wave is a thin shell
of compressed air with thinner air behind it: the rings, a call's front, and the zones where the channel
brings it back up (the traced rays' top rows). Then the bench makes the picture (`print.wgsl`): the slope
of each density is taken at every point and the knife edge lets past light bent its way and cuts light bent
the other (`LEFT` is the share of the spark's image it leaves: about half, so the ground is the mid-grey of
his plates and a wave stands out lighter on one side and darker on the other), with the shadowgraph's thin seam from a
camera focused a little off the field; what is opaque is black, its edge picked out by the light it
diffracts past the knife; sparks shine by themselves; outside the lens's circle no light comes, and its rim
shows a thin bright ring. No line in the picture is drawn as a line: each is a density's slope seen by the
knife. Then the plate: an exposure too short for anything to blur, the dry plate's curve, grain new every
exposure, the spark a shade brighter or dimmer each time (held to ±1.5 %), and the plates printed in order
on film and projected (Wood's "complete series in proper order on a kinetoscope film"), weaving a little in
the gate, with dust. The field is laid out at half the screen's pixels, 24 exposures a second.

Invented: the tilted view (Wood's field stood flat before the lens); the model sea itself (he made prisms
and lenses of gas, never a chart); the moon's place taken by a brass ball crossing the field's top as
the winter goes; a spark point in the field's top for each winter met; where rings cross, a spark jumping
and the air it heated rising over it in a wavering column (his "warm air rising from a person's hand
appears like dense black smoke"), the found whale standing at its foot; each call a spark at its whale's head (his sound
was a spark's crack); and, while friends are here, each friend's whale cut out at the lens's rim in the
seat's own place, slid in as a friend comes and out as they go, sparking as they call, its crack going out
as a wave in their mark. Wood photographed in air; the toy's waves are in water, and the "air" of the field is the sea's.

## The sound: the lecture hall's siren, resonators and fork

What was heard when Wood showed his films to the Royal Society was not found. The toy is heard on the
acoustics apparatus of the lecture halls of his day, the instruments a physics audience knew. Wikipedia,
*Siren (alarm)*, <https://en.wikipedia.org/wiki/Siren_(alarm)>: "In 1819, an improved siren was developed
and named by" Charles Cagniard de la Tour; "De la Tour's siren consisted of two perforated disks that were
mounted coaxially at the outlet of a pneumatic tube."; "The rotating disk periodically interrupted the flow
of air through the fixed disk, producing a tone."; "The pitch of the siren's sound is a function of the
speed of the rotor and the number of holes in the stator." Wikipedia, *Helmholtz resonance*,
<https://en.wikipedia.org/wiki/Helmholtz_resonance>: "Helmholtz described in his 1863 book *On the
Sensations of Tone* an apparatus able to pick out specific frequencies from a complex sound"; "A set of
varied size resonators was sold to be used as discrete acoustic filters".

**As built** (`sound.rs`): each call is a siren's disc let run down, puff by puff: the open area of a hole
passing the jet rises and falls once a hole (a raised cosine), with the jet's hiss while it is open. The
whales' 20 Hz is below a phone's speaker, so it is played four octaves up (368 falling to 288 Hz), its
length kept: a choice, as recordings of fin whales are usually sped up to be heard. Your own call and the
sea's whales' are a disc with wide holes, round and full; a friend's has narrow holes and turns unevenly (a
flutter at the disc's own turning rate), reedier and rougher, and is kept nearer and drier, so a friend's
answer is told from the sea's whale's at once. Each seat has its own pitch (a third, a sixth and a second
apart). A far call comes as several arrivals spread over a fraction of a second (longer the further it
came; the real spread at these ranges is a few seconds of real time, a few hundredths of the toy's clock,
so it is drawn out to be heard), each louder than the one before, the last cut off sharp, after Ewing and
Worzel's "sharply defined end"; the further it came, the more of it goes into twelve brass resonators
tuned to the 4th to 15th overtones of D2 (the tuning is invented), which ring with it. A wait measured, a
touch, and a friend coming or going are a tuning fork struck and held to the resonators. Ships are a
toothed wheel ticking against a card at a propeller's rate (Savart's wheel, not sourced here), over the
air's low rumble.
