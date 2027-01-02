# Erebus: sources

Erebus (a working title) is the fumarole fields high on Mount Erebus, Ross Island, Antarctica: the
volcano's warm gas melting caves in the ice and its steam freezing into hollow towers over them, with the
summit's lava lake behind. No data files: everything is painted from code. Every source below was fetched
on December 3, 2026; quotes are as fetched.

## The real thing

- **The towers.** G. Holdsworth and F. C. Ugolini, "Fumarolic ice towers on Mount Erebus, Ross Island,
  Antarctica", *Journal of Glaciology* 5 (42), 878–879, 1965
  (https://www.cambridge.org/core/product/84E2CB5FB87115E72E284ACD58595E45/core-reader): "The ice towers
  are clearly formed by the condensation of the fumarolic vapors." "The towers vary in size but they are
  commonly 6 to 10 m. high and 3 or 4 m. or more in diameter." "some towers have a roughly circular
  aperture in the crest."
- **Towers and caves together.** Science Learning Hub, "Mount Erebus – extreme habitats" (University of
  Waikato, https://www.sciencelearn.org.nz/image_maps/mount-erebus-extreme-habitats): "These large
  structures build up when volcanic gases and steam rise from the fumaroles … condense in the cold air and
  deposit layers of ice." "The chimneys get taller with each layer of ice." "They often have ice caves at
  their base." "The hot gases and heat melt the ice, forming open spaces and passageways." "The caves are
  dark – light cannot get through the thick ice. However, light does filter in through cave mouths or where
  the ice cover is thin." "The caves are often warm – reaching temperatures up to 25°C." "Inside the main
  crater, the temperatures range from -20°C in summer to -50°C in winter."
- **Hoarfrost in the caves.** NASA JPL, "Descent into a frozen underworld"
  (https://www.jpl.nasa.gov/news/descent-into-a-frozen-underworld/): the caves "are filled with forests of
  hoarfrost" "and cathedral-like ice ceilings"; "These towers form over caves as gases escape and freeze in
  the open air."
- **They fall.** Smithsonian Magazine, "Antarctica Erupts"
  (https://www.smithsonianmag.com/travel/antarctica-erupts-140405968/): the towers form "around steaming
  vents", "growing up to 60 feet before collapsing"; the caves "grow or shrink depending on how much heat
  the volcano emits"; a lava lake burst "each time ejecting 50 or so lava bombs."
- **The lava lake and its bursts.** Wikipedia, "Mount Erebus" (summit 3,792 m; a persistent phonolite lava
  lake "since at least the early 1970s"; activity "mostly Strombolian"; McMurdo Station and Scott Base about
  35 km away). A. Gerst, M. Hort, R. C. Aster, J. B. Johnson and P. R. Kyle, "The First Second of Volcanic
  Eruptions from the Erebus Volcano Lava Lake, Antarctica", *JGR Solid Earth* 118 (7), 3318–3340, 2013
  (doi:10.1002/jgrb.50234): bubble bursts "up to 40 m in diameter", the lake's surface bulging before it
  bursts. The lake's glow, temperature and gas pulse with a period of about ten minutes (Oppenheimer et al.
  2009, as cited by Peters et al. 2014: "5–18 min").

**What is drawn, not measured.** The towers' growth is sped up: a tower grows several metres a minute
(months in the real thing; the time is not measured here). The heights at which towers fall are drawn
between 7 and 10 m. The caves' size following their vent's strength, neighbouring caves running into one
hall, each tower leaning its own way (a little more downwind) and going over the way it leans, the towers
narrowing toward the crest, the farther towers out on the plateau, the wear of a tower whose steam stops freezing, the lake's bursts every half
minute or so (the real lake bursts far less often), its glow breathing every 47 s (really about ten
minutes), and the hot rock at the bottom of the cut are the toy's. A cut-away through the ice under the
towers is a diagram's view: nobody sees the caves and towers at once. The low sun is the summer midnight
sun of the field season.

## The look: Bob Stenhouse's multiple exposures

Bob Stenhouse, *The Frog, the Dog and the Devil* (National Film Unit, Wellington, 1986; Oscar-nominated
1987). NZ On Screen, profile of Bob Stenhouse (https://www.nzonscreen.com/profile/bob-stenhouse): "NFU
animated shorts were individual projects and Stenhouse completed everything himself, bar the sound-mix —
from creating all the artwork, to operating the camera. Each individual frame of animation required
co-ordinating multiple images, sometimes meaning as many as 35 'passes' through the camera. … Stenhouse used
a complex process of multiple exposures and background mattes, some of which helped give the film its
distinctive glow. A single error meant re-doing days of work." The same profile lists him as an animator
on the National Film Unit's Antarctic documentary *The Big Ice* (1984;
https://www.nzonscreen.com/videos/the-big-ice-6-1983/). Flicks, "The story of the lone Kiwi animator who
took on Pixar at the Oscars" (https://flicks.co.nz/features/the-story-of-the-lone-kiwi-animator-who-took-on-pixar-at-the-oscars)
quotes the same and names "the 35mm animation camera". The Annecy festival's 1987 index gives the technique
as drawing on cels in colour.

**As built.** Every frame is a stack of passes onto one frame of negative (`brush.rs`, `camera.rs`): the
sky, the sun, the summit, its plume and bombs, the plateau, the cut through the ice and rock, the caves,
the steam, the towers and their fallen pieces, and last the brightest artwork again through diffusion
(`figures.rs::diffusion`). Each piece of artwork is shot as light added to the negative, through a black
matte that holds out what an earlier pass laid where it stands (the matte drawn first, then the light). The
float negative sums the passes, so where they overlap the light piles up; the develop pass (`develop.wgsl`)
gives each dye layer a toe and a shoulder, so piled-up light rolls into a glow, and adds grain new each
frame, the gate's weave, the lamp's flicker and rare dust. Each pass sits on the pegs a hair differently
(under half a point), as a cel does when it is changed. The backgrounds are the same painting every frame;
the figures are painted anew for each drawing, twelve drawings a second, each shot for two frames.

**Invented.** How Stenhouse painted his artwork (cels in colour, by the Annecy index; nothing fetched
says what paints or lights he used), his frame rate, his diffusion, and his film stocks are not documented in
what was fetched: the brushed strokes, the twelve drawings a second, the diffusion pass and the stock's
curves are the toy's. The making-of clip at the end of the film on NZ On Screen was not watched.

## The sound: the Fairlight CMI

Fairlight CMI (Fairlight Instruments, Sydney, 1979). Wikipedia, "Fairlight CMI"
(https://en.wikipedia.org/wiki/Fairlight_CMI): based on the Qasar M8 "developed by Tony Furse of Creative
Strategies in Sydney, Australia"; Series I sample memory 16 kB, its rate variable "between 24 kHz and 8 kHz";
the Series II (1982) raised the top rate to 32 kHz with the same memory, still 8 bits. Out of Phase, "Qasar"
(https://www.outofphase.fr/en/qasar-en/): "8 x 20 cm square channel cards = 8 voices of polyphony." The
Computer History Museum holds a Series II system unit (catalog 102642918,
https://www.computerhistory.org/collections/catalog/102642918), "made between 1982 and 1985", with "twelve 3-pin
male DIN connectors for sound output."

**As built** (`sound.rs`): eight voices; each sample 16 kB of 8-bit values made in code when the toy opens
(a breath of band-passed noise, a struck ice bar's inharmonic partials, a low swept boom made at 8 kHz so it
lasts, a cracking burst through two ringing bands); each voice reads its sample at its own rate with no
smoothing between values, so a sample pitched down gets coarse and aliased. Two voices loop the breath: the
vents' gas (louder and higher with all the vents' strength) and the wind (the same breath pitched far
down). Every layer of rime that freezes onto a tower strikes the ice note on a pentatonic scale, higher as
the tower grows; a fallen tower cracks and booms; a burst in the lava lake is the boom pitched down. An
output low-pass at 11 kHz stands for the instrument's output filter.

**Invented.** That each voice is pitched by its own sample clock is this toy's reading of the variable
rate (not attested in what was fetched); the output filter's corner; the samples themselves; the scale.
The film's own score (by Steve Robinson, per NZ On Screen's credits) is not followed: it was not heard.
No source fetched says *The Frog, the Dog and the Devil* or the National Film Unit used a Fairlight; it is
the period's and the region's instrument.
