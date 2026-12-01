# Morning Glory: sources

What is real and what is drawn. The toy loads no data of its own: the cloud, the ground and the flight
are computed from the numbers below. Every page quoted was fetched on November 30, 2026.

## Real (measured or reported)

- **The place and the season.** Burketown, Queensland, on the Albert River near the southern Gulf of
  Carpentaria. R. K. Smith's project page, *The Morning Glory and related phenomena*
  (https://www.meteo.physik.uni-muenchen.de/~roger/AustralianProjects/TheMorningGlory/TheMorningGlory.html):
  the clouds occur "from early September to about mid-November", "early in the morning"; three passed
  Burketown in the 1979 expedition, "at 0546 LST on 29 September, at 0700 LST on 3 October and at 0935
  LST on 4 October". Gliding Australia ("Riding the Morning Glory",
  https://www.magazine.glidingaustralia.org/features/riding-the-morning-glory): "usually from late
  September to mid-October", rolling in "before dawn".
- **Size and speed.** Smith: "typically 1 or 2 km in width, 1 km deep, and may be 100 km or more long,
  with cloud bases often no more than 100 or 200 m high"; they "move rapidly across the sky at speeds of
  10-15 m s-1, the most usual direction being toward the southwest"; one "followed by car over 35 km and
  its speed measured at 11 m s-1". Wikipedia (*Morning Glory cloud*): "up to 1,000 kilometres" long;
  "sometimes there are up to ten consecutive roll clouds". The toy: 12 m/s toward the southwest; base
  160 m; each roll about 1.7 km across and 1.1 km deep; four rolls.
- **Why.** Smith: northeasterly events form when "the east coast sea breeze crosses the peninsula and
  encounters the sea breeze from the west coast", in "a moderate (5 m s-1) easterly synoptic flow"; the
  disturbance is an undular bore "propagating on a stable layer of air in the lowest half to-one
  kilometre"; "upward motion at the leading edge and downward motion at the rear" (time-lapse).
  Constantin & Johnson, *Atmospheric undular bores*, Math. Ann. 2023
  (https://pmc.ncbi.nlm.nih.gov/articles/PMC10960918): "the vertical velocity component in an
  atmospheric undular bore often exceeds 2 m/s".
- **The train's spacing.** Smith: "A second wave of the bore with a further jump in pressure occurred
  about 15 min later." At about 10 m/s that is about 9 km between rolls (our arithmetic), used here.
- **Gliders.** Gliding Australia: "The gliders launch from Burketown's airstrip"; "we usually had to
  motor out over the Gulf to contact the wave" (motor gliders: Grob 109, Stemme, DG 1001M are named);
  "fine flights along lines of smooth, silky lift"; "the wave arrives overhead, rolling and boiling
  backwards".
- **The audio variometer.** Wikipedia (*Variometer*): "Typically the audio tone increases in frequency
  as the variometer shows a higher rate of climb", "decreases in frequency towards a deep groan as the
  variometer shows a faster rate of descent"; "the tone is often chopped and the rate of chopping may be
  increased as the climb rate increases"; "during a descent the tone is not chopped"; "typically silent
  in still air"; electric varios "use thermistors sensitive to airflow"; MacCready urged an audio vario
  in 1954; Ball's wrist variometer is of the 1980s.
- **The sun.** Dawn at Burketown in early October: the sun rising a little north of east (bearing 84°,
  4° up; our reckoning for 17.7° S, not fetched).

## The model (`wave.rs`)

Each roll is a solitary wave of the cool layer, its displacement `a sech²((u − u_k)/L)` moving at `C`,
so the air rises at `2 C a / L · sech² s · tanh s` ahead of each crest and sinks behind it, fading to
nothing at the top of a 1.9 km waveguide. With `a` = 420 m and `L` = 1.2 km the leading face rises at
about 3 m/s ("often exceeds 2 m/s"). The undular bore's leading wave is its largest: the rolls behind
are 0.8, 0.62 and 0.48 of it. The glider (a motor glider) sinks about 0.6 m/s at 25 m/s in still air,
more when fast or banked; flown along the face crabbed into the wave, it holds station and climbs; low
down, its engine runs (2.6 m/s of climb) until it is high again.

**The switches.** *Damp air makes cloud*: off, the cloud evaporates and the wave passes invisible,
the glider still riding its lift and the vario still singing it. *More waves follow the first*: off, one
roll. *Air rolls through the cloud*: off, the roll's air stops turning.

## Drawn (invented or ours)

- The shape of each roll from four ellipsoid lobes (a body, a crown over the rising front, a low leading
  arc, a ragged back) and their sizes; the jitter between them.
- **The spin is quickened fourteen times** (`SPIN_GAIN`): at the real rate (3 m/s over a 500 m radius,
  a turn in about 20 minutes) a minute would not show it; quickened, the texture climbs the front, rolls
  over the top and sinks down the back in about 80 s a turn.
- **Inside the cloud, a whiteout**: the eye's depth inside the leading roll's lobes fades everything
  toward one flat white (never wholly: the glider, the nearer ellipsoids' edges and the ground stay
  faintly in view), and an ellipsoid the eye is inside is drawn as a thin veil, as the period's image
  generators drew flight in cloud, rather than rendering the inside of a volume. Left alone in cloud,
  the pilot takes the stick back after 1.5 s, turns steeply out of the roll's front and dives clear; the
  roll overtakes a glider flown along or into it, so the way out is ahead of it.
- The coast line, drawn nearer than it is (15 to 18 km northeast, so that it shows on the skyline), the saltpans and mudflats before it with their tidal creeks,
  the saltpan patches among the grass round Burketown, the ground's colours and polygons, the sky plane's clouds; the glider's polar; the
  pilot who flies when no finger does; the chase camera, 46 m behind the glider along its path and a little above
  it, looking past it at the roll far along its way and pitched down so the horizon sits 3/8 of the way
  down, never going nearer the roll's middle than 1020 m (so it stays out of the cloud and watches the
  glider fly into it); the ground's triangles 450 m a side near and 1.8 km far (two levels of detail), and
  the flats' own creeks; the glider's day-glo orange wingtips (as gliders of the period were
  marked) and its thinnest parts drawn at least two raster pixels thick at any distance.

## The look: Geoffrey Y. Gardner's textured quadrics, done his way

Sources fetched:
- G. Y. Gardner, "Simulation of Natural Scenes Using Textured Quadric Surfaces", *Computer Graphics*
  18(3), SIGGRAPH '84, reprinted in Grumman Aerospace, *Computer and Image* (1984), Computer History
  Museum (https://tcm.computerhistory.org/CHMfiles/Grumman%20Aerospace,%20Computer%20and%20Image,%201984.pdf).
  Attested there: "a mathematical texturing function which modulates surface shading and translucence";
  the function (his Eq. 15) is a product of two sums of sines, one in X and one in Y, with "phase shift
  functions to avoid a tartan-like regularity"; "Natural-looking texture patterns can be generated using
  from 3 to 7 sine waves whose frequencies increase by a factor of approximately 2 and whose amplitudes
  decrease by a factor of approximately one half the square root of 2"; translucence by "treating
  locally dark texture regions on an object's surface as though they were holes", "softened by varying
  the translucence linearly as the texture function crosses the threshold"; the limb curve lets him
  "vary the threshold ... to increase translucence ... near the object boundary"; "ellipsoids are
  efficient for modeling trees, rocks, and clouds"; clusters "positioned at a fixed altitude above the
  ground plane, a capability useful in modeling clouds"; antialiasing "by testing sine wave frequencies
  and dropping those that exceed the image sampling frequency"; "Image resolution is 480 scan lines by
  640 pixels by 24 bits", on "a Data General Eclipse S/250".
- US Patent 4,677,576, *Non-edge computer image generation system* (Berlin, Gardner, Gelman,
  Gershowitz; Grumman), https://patents.google.com/patent/US4677576A/en and its PDF. Attested: the
  texture function `T = Σ Cxi sin(ωxi x + Pxi) × Σ Cyi sin(ωyi y + Pyi)`, the phase shifts `Pxi` depending
  on y and z and `Pyi` on x and z; "the product of sums format ... yields more natural looking patterns
  than does a sum of products"; a translucence limit "which varies in proportion to the distance from
  the ... object boundary", `r(h, v)` "from 0 at the object boundary (limb curve) to 1 at the object
  center"; "may also be used to model ... clouds"; the image plane divided into subframes, each object
  bounded to the subframes it falls on; translucent objects ranked, the ones behind added through them;
  a ground plane and "a sky plane ... an artifice for modeling sky color and cloud texture"; and its
  Table C, the Fortran and assembly listing, whose `TEXTURE` routine computes each term's phase from the
  previous term's sine in the other coordinate plus a sine in z, drops a term past a cutoff frequency,
  and sums `CX(I)·SIN(...)` in x and in y; and the sky's `TRN = TEXT(3,2)·(SXT − TEXT(1,2))` threshold
  with its translucence buffer `TR(LX) = TR(LX)·TRN`.
- The 1985 paper, G. Y. Gardner, "Visual Simulation of Clouds", *Computer Graphics* 19(3), 297–304,
  could not be fetched (its copies' hosts refused or were down). Its translucence formula is quoted from
  P. Elinas & W. Stuerzlinger, "Real-time rendering of 3D clouds"
  (https://vvise.iat.sfu.ca/user/data/papers/clouds.pdf), which reviews it: `α = 1 − (It − T1 − (T2 −
  T1)(1 − g(x, z)))/D`, "T1 is the threshold at the center of the ellipse", "T2 is the threshold at the
  boundary", g "normalized to 1 at the center of the ellipse and is 0 at the boundary", "D is the range
  of texture function values across which translucence varies from 0 to 1"; Gardner's clouds as
  "multiple 3D ellipsoids", "each cloud ellipsoid has an irregular texture and is partially transparent".

How the toy follows them (`cloud.rs`, `scene.rs`, `gardner.wgsl`): the clouds are ellipsoids only,
laid as clusters along each wave's crest with random perturbation, coarser far off; on the CPU each
ellipsoid's image is bounded, the ellipsoids ranked nearest first and each 32-pixel subframe given its
list; on the GPU every pixel's ray meets each listed quadric exactly; at the point it meets, the
patent's texture routine (seven terms at most, frequencies doubling, weights × 0.707, phases from the
other sum's previous sine and a sine in z, terms past the raster's Nyquist limit dropped) gives T; T
modulates the shading (a weighted average with the Lambert-and-ambient shading, by the object's texture
weight) and the translucence by the 1985 formula with g from the limb curve; what is left shows through
to the next, as the translucence buffer did, and last the sky plane (its own textured threshold) or the
ground plane. The raster is 480 pixels across the shorter side (his 480 scan lines, turned for a phone)
and is shown unsmoothed. Each cloud ellipsoid's texture has at most five terms, its first wave a kilometre long: a few broad
mottles to an ellipsoid, and its limb a smooth oval the threshold erodes only near its rim. The cloud's
texture is laid on the roll's own coordinates (along it, round it,
out from its axis), so the spin is a slide of the texture round the roll; the arc round closes on three of
the first term's waves, so it has no seam.

Our reading: the offset that sets the texture's contrast (the patent's 0–5 "offset factor"), the y
frequencies' ratio (0.87), the phase weights (0.9, 0.6) and the texture drawn out 2.5 times along the
roll (seen end on, it would otherwise streak), which the patent derives from TEXT inputs not
given; a z phase frequency for each term (the patent gives one common one); the thresholds and texture
weights; the limb always clear (the opacity times a smooth step of g, so no ellipsoid shows an edge);
the light graded with the surface's facing (white-gold from the sky above, dark from the ground below,
the low sun's gold wrapped round); the haze; the sky as one smooth ramp under the sky plane, and the sun a
flat disc; the ground's triangles (a period image generator's terrain, not Gardner's quadric
ground plane); the glider's six ellipsoids (the 1984 brochure speaks of aircraft among his objects, not
how they were built).

## The sound: an electric audio variometer (`sound.rs`)

All synthesized live from the flight, no recordings: the variometer as attested above (silent from
−1.3 to +0.25 m/s, chopped above it, its pitch 640 Hz + 240 Hz per m/s and its chops 1.6 + 2.1 per second
per m/s; unchopped below, falling toward 160 Hz), a square from the kit's modular oscillator through a
small speaker's resonance at 2.9 kHz (our reading of a piezo); the air over the canopy (pink noise,
louder and brighter with airspeed, gusting in cloud, leaning with the bank); a two-stroke's 94 Hz
pulses through its muffler when the engine runs; and a finger's knock on the panel, which the vario
answers with a chirp (our invention, after the habit of tapping an instrument). Every touch is heard:
a touch or a switch knocks the panel; a drag moves the stick, whose control cables click and creak in
their pulleys as fast as the bank changes (two resonances of the fuselage's tubes, 1.15 and 2.48 kHz, our
invention); and in cloud the turn and slip indicator's electric gyro whines up over a few seconds and
runs down slowly in clear air (our reading: the gyro instrument a glider needs to fly blind in cloud).
Left untouched for 20 s, the vario's volume is turned down to a quarter, as a pilot on a long soar
turns the knob down; any touch turns it back up.
