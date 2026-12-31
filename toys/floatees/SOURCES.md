# Floatees: sources

What is measured, what is drawn, and what is invented. Every page quoted here was fetched (December 28, 2026).

## The real thing

- **C. Ebbesmeyer and W. J. Ingraham (1994), "Pacific toy spill fuels ocean current pathways research",
  *Eos* 75(37), 425–432, doi:10.1029/94EO01056** (abstract at https://marineinfo.org/id/publication/356622):
  "While a container vessel was crossing the North Pacific Ocean along the great circle route from Hong Kong to
  Tacoma, Wash., severe storm conditions were encountered near the International Date Line on January 10,1992.
  At 44.7°N, 178.1°E, twelve 12.2-m containers were washed overboard, one of which held about 29,000 plastic
  bathtub toy animals"; "Ten months after the spill, plastic toys began showing up on beaches near Sitka,
  Alaska." The spill's place (`drift::SPILL`) and the opening's autumn of 1992 come from here.
- **Wikipedia, "Friendly Floatees spill"** (https://en.wikipedia.org/wiki/Friendly_Floatees_spill; secondary):
  "One of these containers held 28,800 Floatees", "red beavers, green frogs, blue turtles and yellow ducks";
  "The first discovery consisted of ten toys found by a beachcomber near Sitka, Alaska on 16 November 1992";
  "Unlike many bath toys, Friendly Floatees have no holes in them so they do not take on water"; "Bleached by
  sun and seawater, the ducks and beavers had faded to white", while "the turtles and frogs had kept their
  original colors". So the toy has 28,800 (7,200 of each kind: the even split is ours), none sinks, and the
  ducks and beavers whiten over the years (how fast is ours: most of the way in about three years).

Wrong in the brief: nothing found; the position and date are as the brief gave them. The Eos abstract says
"about 29,000"; the toy keeps the manufacturer's 28,800 that the secondary sources give.

## The sea

- **The month's currents:** the NOAA Global Drifter Program's climatology (Laurindo, Mariano and Lumpkin 2017,
  CC BY 4.0), the globe's own `Globe/ocean/OceanCurrents.png` (tools/ocean/build.py), read bilinearly and
  blended between months.
- **The month's wind:** the NCEP/NCAR Reanalysis 1 long-term monthly means of the 10 m wind, 1991–2020 (NOAA
  PSL, `uwnd.10m.mon.ltm.1991-2020.nc` and `vwnd...`; Kalnay et al. 1996; public domain), on a two-degree
  grid (`data/wind.bin`, tools/toys/floatees/build.py).
- **The coast and the sea floor:** the globe's `geo.png` and `terrain.png` (Natural Earth, GEBCO), halved
  (`data/sea.png`).

Invented, and tuned by eye and by the record:
- A floatee rides high, so it moves with the water plus 1.5% of the wind (`sea::LEEWAY`). Tuned so the first
  toys reach the coast by Sitka about ten months after the spill (a test run of the same model, by hand, put
  the first there on day 291 of 311). The real toys' drift was modelled with OSCURS from daily winds; this uses
  monthly means.
- The eddies' scatter: a random walk at 1,800 m²/s, a typical open-ocean figure, not measured here.
- Each toy's pace is the drift times 1 ± 0.4 (uniform), its brightness 1 ± 0.35: the particle system's mean
  and variance, chosen for the look.
- A toy that reaches the coast stays there 35% of the time and is turned back otherwise. One that stays is
  carried up to 260 km along the beach first (so a coast holds a line of toys, not a pile), lies there 110 ±
  80 days, and is then lifted off again by the surf. Beached floating things do refloat on high tides and
  storms; how long these lay is not measured anywhere found. It keeps the sea alive: left alone, from the
  autumn of 1992 to the next storm, 40–50% of the toys are afloat (`drift::tests::stays_alive`).
- Where the beach gathers more than three toys into one 0.15° stretch, they share three toys' light, and now
  and then one glints: drawn so, not measured.
- A person's toy goes into the sea only when they tap; until then they have none.
- After three years (about one circuit of the subpolar gyre, which the toys took about three years to go
  round, by the secondary sources on Ebbesmeyer's later work) the storm comes again: the old toys fade out
  over the last 45 days and all 28,800 go into the sea again at the spill, so that there are always 1992 toys
  at sea. There was one spill.
- A month passes every four seconds.
- The 1992 toys gather round a person's toy that passes near (at most ten, for 20 to 70 days); people's toys
  that come within 30 km of each other stay together. Both are ours, for play: floating things do raft
  together in eddies and on fronts, but no source here measures it for these toys.

## The look: the Genesis Demo's particle systems

- **W. T. Reeves (1983), "Particle Systems—A Technique for Modeling a Class of Fuzzy Objects", *ACM
  Transactions on Graphics* 2(2), 91–108** (Lucasfilm Ltd, San Rafael; fetched from
  https://www.cs.princeton.edu/courses/archive/spr15/cos426/papers/Reeves83.pdf; SIGGRAPH's record at
  https://history.siggraph.org/learning/particle-systems-a-technique-for-modeling-a-class-of-fuzzy-objects-by-reeves/).
  Followed as written:
  - "particles are generated into the system, move and change form within the system, and die from the
    system"; each attribute given "by providing its mean value and its maximum variance" (`drift.rs`,
    `sparks.rs`: `mv`, `Burst`).
  - "all stochastic decisions concerning a particle are performed when it is generated. After that, its motion
    is deterministic. If stochastic elements were to be used to perturb the dynamics of a particle (e.g., to
    simulate turbulence) ... it would probably be better to use a more deterministic and reproducible random
    number generator": the eddies' walk is a hash of the particle and the step, so every phone runs the same.
  - "each particle can be displayed as a point light source", "Each particle adds a bit of light to the pixels
    that it covers. A particle behind another particle is not obscured but rather adds more light", "the
    rendering algorithm clamps the individual red, green, and blue intensities at the maximum intensity value of
    the frame buffer instead of letting them wrap around", "no sorting of the particles is needed": additive
    blending into the 8-bit frame, which clamps; where the toys crowd, their four colours sum to a warm cream (the kinds' colours are softened from pure
    yellow, blue, green and red: ours).
  - "Three-dimensional positions are calculated for a particle at the beginning of a frame and about halfway
    through the frame, and an antialiased straight line is drawn between the corresponding screen coordinate
    positions": each toy's streak. Ours: the sea's toys move a pixel a frame, so the streak is held open a
    quarter of a second (six frames) back along the current under the toy (`scene::shutter`), brightest at its
    head; the eddies' random walk is left out of the streak, or it scribbles.
  - The Genesis explosions: "The generation shape was a circle on the surface of the planet ... particles,
    generated at random positions within the circle, flew upward away from the planet's surface", within "the
    system's ejection angle", "the gravity parameter pulled them back down to the planet's surface", killed
    "when their lifetime expired ... or if they happened to fall below the surface": every splash, wake and the
    storm (`sparks.rs`). The fire's cooling ("The green and blue components dropped off quickly, and the red
    followed at a slower rate") colours the storm's burst only.
  - The hierarchy: "a particle system in which the particles are themselves particle systems": each person's
    toy is a parent that keeps a wake going.
  - The wall of fire: "a two-level hierarchy of particle systems. The top-level system was centered at the
    impact point", its particles "themselves particle systems" that "formed expanding concentric rings on the
    surface of the planet"; "The number of new particle systems generated in each ring was based on the
    circumference of the ring and a controlling density parameter. New particle systems were spaced randomly
    around the ring"; "By varying the starting times of the particle systems, the effect of an expanding wall of
    fire was produced." A drop sends out exactly this, in the toy's colour: five rings (two, fainter, for
    another's), each a ring of small splashes started as the wall reaches it (`Sparks::rings`).
  - Generation shapes: the paper's systems are born on a shape (a sphere, a circle on the surface, a
    rectangle). Ours: each person's toy is a system whose shape is the toy's own side view, a duck, turtle, frog
    or beaver drawn by hand as a simple outline (invented, not traced from the real toys), traced in light by particles running round it
    (`shapes.rs`); mine with fourteen runners and a strong light under it, others' smaller, dimmer and still.
  - Compositing "stars, background fires, planet, and foreground fires", and "Tom Duff added an additional
    strong local light source above the center of the rings of fire when he rendered the planet's surface":
    the stars and the planet first, a local light on the sea under each person's toy, then the particles.
- Ours: the planet itself. Genesis's was Loren Carpenter's fractal terrain, not described in the paper; this
  one is the real Earth from the globe's data, Phong-lit by a key light, with a thin atmosphere at the limb.

## The sound: the Audio Signal Processor

- **Stanford CCRMA, Music 220A homework, "Recreating the Original Deep Note"**
  (https://ccrma.stanford.edu/courses/220a-fall-2015/homework/1/hw1-thx.pdf): "Created by Andy Moorer ... in
  1982", "a great example of additive synthesis. It was created using around 30 different oscillators (the
  original waveform used was a digitized cello tone), which are tuned and modulated to different random
  frequencies in the first portion of the sound (beginning in the range 200-400 Hz)."
- **Wikipedia, "Audio Signal Processor"** (secondary): "a large-scale digital signal processor developed by
  James A. Moorer" at Lucasfilm's The Droid Works; "Sounds processed by the ASP were used in the THX logo's Deep
  Note." **Wikipedia, "Deep Note"** (secondary): "30 voices", "starting in a narrow range, 200 to 400 Hz".

Attested: thirty voices; a rich, cello-like stored wave; pitches wandering at random in 200–400 Hz; a program
that sets every voice in turn. Ours: the wave's harmonics (not a recording: a sum of fourteen harmonics with a
bowed string's fall-off), the way the voices follow the toys (each is a thirtieth of the spill, wandering while
they are adrift and settling onto an A major pentatonic chord as they come ashore, over years, never the logo's
swell), the struck notes (six partials each, none above 5 kHz, for a landing, a bob, a meeting), the splash
(noise through two low-pass poles under 1.8 kHz and a falling plop; another's at an eighth of mine), the storm
(low filtered noise), the one-pole filter on the voices' bus and the limiter. The ASP's own word length, rate and architecture are not
modelled.

## The shared sea

Everyone with the toy open shares one sea (`world.rs` says the messages). Nothing is kept; no names; a person
shows only as their toy. Until the frame's world line is on this branch the toy runs on `world::Alone`; the
crowd harness (`floatees-crowd`, tools/toys/floatees/crowd.sh) plays it with simulated strangers.
