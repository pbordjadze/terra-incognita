# The Ringing Rocks: sources

Ringing Rocks County Park, Ringing Rocks Road, Upper Black Eddy, Bridgeton Township, Bucks County,
Pennsylvania (about 40.56 N, 75.13 W). Every page below was fetched on December 28–29, 2026; quotations are
verbatim. What is drawn or invented rather than measured is said under each heading.

## The real thing

**The field and the park.** Bucks County's park page (https://buckscounty.gov/1166/Ringing-Rocks-Park):
"128 acres", "Ringing Rocks Road / Upper Black Eddy, PA 18972", and "during the winter, trails are not
maintained and may be icy." Visit Bucks County
(https://www.visitbuckscounty.com/things-to-do/outdoor-recreation/ringing-rocks-park/): "The seven-acre
boulder field in Ringing Rocks Park is one of the largest in the world", "To make the rocks ring, you'll
need to bring your own hammer", "just an easy five-minute hike from the boulder field to Bucks County's
largest waterfall, High Falls" (its 123 acres is the older figure; the county's is used).

**Which ring, and why.** Wikipedia, *Ringing rocks* (https://en.wikipedia.org/wiki/Ringing_rocks) and
*Ringing Rocks County Park*: the rocks are olivine diabase of the Newark-series sills, about 200 million
years old; usually less than a third of a field's boulders are "live". Richard Faas (Lafayette College,
1965) found that struck rocks give tones "at frequencies lower than the human ear can hear" and that "An
audible sound is only produced because these tones interact with each other", but he "did not identify the
specific physical mechanism"; a 1960s Rutgers test sawed live and dead boulders into slices, and the live
slices expanded within a day (stress locked in the stone); iron content is often suggested and is "not a
primary factor". Edgar T. Wherry put it down to the diabase's texture and to the rocks being supported by
other rocks. WITF, "The science and mystery of Pennsylvania's ringing rocks" (Feb 4, 2026,
https://www.witf.org/2026/02/04/the-science-and-mystery-of-pennsylvanias-ringing-rocks/): geologist Brett
McLaurin (Commonwealth University), "It rings because it's free to move", like a church bell; boulders
wedged tightly between others can't vibrate; "no single explanation accounts for every ringing rock"; "If
you're going to hit rocks with a hammer, wear eye protection."

**Ott's concert.** Wikipedia, *Ringing Rocks County Park*: at the Buckwampun Historical Society's third
meeting, June 1890, Dr. John J. Ott of Pleasant Valley played boulders from Stony Garden (a field nearby on
Haycock Mountain) with a steel hammer, with a brass band; he "changed the rocks' tones by slightly chipping
them"; the tunes included "Home Sweet Home" and his own "Sounds from the Ringing Rocks".

**As built** (`field.rs`, `modes.rs`, `sound.rs`): about 1,850 boulders, 1 to 2.8 m across, a third
(34%) free to ring. Each is a squashed ellipsoid cut by seven joint planes: a block split along its joints
and rounded by the weather (invented as a shape; diabase does weather so). A rock's pitch is the lowest
mode of a free elastic sphere of its volume, x = ω a / c_s = 2.5011 (torsional, l = 2), from Lamb's two
frequency equations (H. Lamb, "On the Vibrations of an Elastic Sphere", 1882,
https://zenodo.org/records/2423349/files/article.pdf), solved by `tools/toys/ringingrocks/lamb.py`, which
reproduces the textbook T2 = 2.501 and S2 = 2.640 at Poisson's ratio 0.25. c_s = 2.9 km/s and ν = 0.29:
chosen between the Karoo dolerite cores (Vp 5105, Vs 2718 m/s, 2.95 g/cm³, a borehole
study on core.ac.uk whose PDF refused this session's fetch: from a search summary, not quoted) and Birch's diabase, which
Christensen (1968) gives as faster than basalt at pressure; open microcracks near the surface slow a rock,
so the lower end. The ringers' pitches come out 1.07 to 2.84 kHz. "Chipped in tune" (a switch, after Ott's chisel) raises each ringer, as
chipping only can, to the next note of a major pentatonic on D: the scale is invented (Ott's tunes are not
recorded; "Home Sweet Home" is not pentatonic). "Free to ring" off makes every rock act wedged (its modes
choked in about 15 ms), as McLaurin says. The man in the bowler is invented, after Ott; he plays phrases
of his own over the ringers within his reach. Faas's sub-audible tones are not modelled as such: what you
hear is the rock's audible modes.

## The look: the Dickson Experimental Sound Film (1894–95)

Wikipedia, *The Dickson Experimental Sound Film*
(https://en.wikipedia.org/wiki/The_Dickson_Experimental_Sound_Film): made in late 1894 or early 1895 at
Edison's "Black Maria" studio in New Jersey; William Dickson directed and plays the violin, William Heise shot
it; Dickson plays into a recording horn to an off-camera wax cylinder; the melody is the barcarolle from
Planquette's *Les Cloches de Corneville*; 40 frames a second (Murch, Dickson's 1895 book; Loughney says 46);
about 17 seconds; "a 35mm nitrate print"; restored and synchronised by Walter Murch (2000). Wikipedia,
*Kinetoscope* (https://en.wikipedia.org/wiki/Kinetoscope): viewed "through a peephole atop the cabinet"; "An
electric lamp below the film shone up through it, through a magnifying lens"; a spinning shutter gave each
frame a brief flash; the film an "endless loop"; "1 3/8 inches wide, with frames 1 inch by 3/4 inch and four
perforations on each side"; stock from Eastman, then Blair from April 1893; the Black Maria's roof flipped up
for the sun and the building turned on a track; the Kinetophone (1895) added a cylinder phonograph with
earphone tubes, unsynchronised. Wikipedia, *Orthochromasia* (https://en.wikipedia.org/wiki/Orthochromasia):
"earlier emulsions that were sensitive only to blue (and ultraviolet) light".

**As built.** `photo.rs` casts the field ray by ray in full sun (a ray a pixel at two fifths of the screen,
one lens's softness in `develop.wgsl`) and records only its blue: the sky white, the woods' leaves near
black, a rusty rind darker than the stone, and the shadows, lit by the blue sky, brighter than the eye
sees them. What moves is painted over it each frame (`overlay.rs`), all in the film's greys: the man's dark
coat black, his face darker than life. `film.wgsl` is the loop through the peephole: grain new every
frame, 40 frames a second (the screen holds each frame for one or two of its own, a judder the
Kinetoscope's continuous run never had), a toe and shoulder, the lamp's warm light through the silver,
dust that prints white and comes round again on the same frame every loop of 800 frames (a 50 ft band at
16 frames a foot), worn scratches, the gate's unsteadiness, the lens's fall-off, and the splice crossing
once a loop. The recording horn stands in the top corner as Dickson's stood in his frame. Invented: the
camera's place (the Kinetograph never went to Bucks County), the shiver of a struck ringer (a ring is far
too small to see; the picture shows which rock sings), the pale bruises a steel hammer leaves on ringers.
The shutter's flash is not reproduced (it would flicker the screen).

**The stone, as the film saw it** (`skin.rs`, round 2). Each boulder's skin is a height field over its
rounded block, lit, never painted: a rough surface at every scale with its relief falling as the scale to
the 0.8 (the exponent is chosen, in the range measured for weathered rock fractures, not taken from a
source fetched here), hackly creases, weathering pits most on the tops, spall scars, and cracks as
wandering grooves; the sun's way along the face is walked so a pit's lip or a ledge shades what lies
under it; the light on it is diffuse as a rough surface's (M. Oren and S. K. Nayar, "Generalization of
Lambert's Reflectance Model", SIGGRAPH 1994; the slope spread 0.4 rad is chosen). Its tones are the blue
each material gives back, from what is known of them rather than measured: the iron-stained rind dark, a
fresh spall's grey paler, the yellow-green and brown foliose lichens dark, the grey crust lichens a
little pale, moss near black. Which lichens grow at the park was not looked up this round; the kinds
named in the code are common on Pennsylvania boulders but unverified here. Halation and grain in
`film.wgsl` are worked from the film's own sizes (a nitrate base about 0.13 mm thick, a 3/4 in frame,
silver clumps of 12 to 20 microns): the base thickness and clump size are typical figures, not sourced.

## The sound

**The rocks.** A boulder is modelled as a free elastic body (`sound.rs`): its eight lowest Lamb modes at
their ratios to its pitch (1, 1.058, 1.403, 1.545, 1.573, 1.947, 1.991, 2.015), each mode's 2l + 1 lines
split by the rock's departure from a sphere (up to about 5%), up to three lines a mode, so they beat. A
mode's share of a strike follows its pattern over the surface at the point struck (a pattern a mode,
invented as |cos|^l about an axis of its own). The hammer is a half-sine contact of Hertzian length: steel
on stone about 0.13 ms, a wooden mallet 1.1 ms, shorter as the velocity to the minus one fifth, so a harder
blow is brighter; each mode is weighted by that pulse's spectrum. Ringers decay over a second or so, higher
modes faster (invented law, τ = 1.5 s (1000 Hz / f)^0.85); wedged rocks in 12–22 ms, with a knock of
filtered noise in their body. The steel head chinks at 5.6 and 8.2 kHz. A fresh strike ducks the others by
18%; at most sixteen sound at once, the quietest giving way. A hand held on a rock damps it in 50 ms.

**The place.** Wind in the woods (pink-ish noise, gusting), High Falls through the trees (low band of
noise), a wood thrush's phrase every 8–17 s, its last note a trill in two voices as its syrinx sings
(invented as a sketch, not a transcription), and other visitors' hammers up the field now and then.

**The record.** All of it as an 1890s cylinder would carry it (Wikipedia, *Phonograph cylinder*,
https://en.wikipedia.org/wiki/Phonograph_cylinder: "early cylinder recordings were usually cut at a speed of
120 rpm"; "all cylinders sold needed to be recorded live on the softer brown wax"): three horn
resonances (640 Hz, 1.5 kHz, 3.1 kHz, invented values in the range of a long conical recording horn), the
band 170 Hz to about 5.6 kHz, the mandrel's wow at 120 turns a minute and a faster flutter, the cutting
stylus's soft limit, the wax's hiss and a rare crackle; mono, as a cylinder is. UCSB's Cylinder Audio
Archive (https://cylinders.library.ucsb.edu/) holds thousands to hear.
