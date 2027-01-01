# Stick Chart: sources

A working title. Everything the toy shows is made by code at run time; it bundles no data, picture or
recording. Every page below was fetched on December 3, 2026; quotations are verbatim.

## The real thing

**Genz, J., J. Aucan, M. Merrifield, B. Finney, K. Joel and A. Kelen (2009). Wave navigation in the
Marshall Islands: comparing indigenous and Western scientific knowledge of the ocean. *Oceanography*
22(2): 234–245.** https://tos.org/oceanography/article/wave-navigation-in-the-marshall-islands-comparing-indigenous-and-western-sc
(the PDF: https://tos.org/oceanography/assets/docs/22-2_genz.pdf)

- "The easterly trade wind swell wraps around an atoll and crosses in the direct lee, creating a confused
  sea state called nit in kōt. The navigators envision how the easterly trade wind swell bifurcates around
  the atoll, such that the southern component flows northward and the northern component flows
  southward." The toy's lee crossing.
- "nit in kōt refers to a confused sea state by evoking the image of a cage used traditionally to capture
  birds." "Literally meaning a 'pit for bird fighting,' … The horizontal and vertical intersecting bars of
  the cage represent the crossing of waves from multiple directions."
- "The bending of crests is due primarily to wave refraction over the sloping sides of the island. Model
  tests with and without wave diffraction show little difference in the simulated lee wave field, except in
  a small zone in the immediate shadow of the island." Why the toy's islands bend the swell by a shoal (a
  slower, shallower ring round the shell) rather than by the shell's edge alone.
- "Superposition of the incoming trade wind swell and reflected wave energy produces distinctive wave
  patterns to the east of an atoll. The farthest extent of this reflected wave energy is called jur in okme
  directly east of an atoll". The toy's "Islands throw it back" rule.
- "This lee wave crossing pattern alerts the navigator of an atoll located upwind." and "about 30 km away
  from land, he detected this nit in kōt eastward of the island." (Captain Korent Joel.)
- "an east swell with a 10-sec period" (the SWAN model's swell); the ASTER image "shows how an east swell
  bifurcates northward and southward around Mejit Island".
- The stick charts: "Scholars initially interpreted these models as 'stick charts,' believing they showed
  the positions of islands, sailing courses, and sea conditions … Later studies, however, showed that they
  were not nautical charts or instruments, but rather teaching devices that depicted the direction of
  predominant swells, the bending of swells and their intersections, and the resulting sea conditions
  (Winkler, 1898)." The navigators made the wapepe "by weaving the mid-ribs of coconut palms … or thin
  sections of the aerial roots of pandanus … into a latticework of lines and curves."
- The crossing of opposing swells "creates nodes of intersection called booj ('knots')".

**Cynthia Smith, "The Unique Seafaring Charts of the Marshall Islands", *Worlds Revealed*, Library of
Congress, November 17, 2021.** https://blogs.loc.gov/maps/2021/11/the-unique-seafaring-charts-of-the-marshall-islands/
- The charts were "made from coconut midribs and seashells." "The curved sticks represented ocean swells
  and the straight sticks represented the currents and waves around the islands." "The seashells
  represented the locations of the islands." The Library's three charts "were made during the 1920s in
  Majuro, the capital of the Marshall Islands."

**Wikipedia, "Marshall Islands stick chart"** (https://en.wikipedia.org/wiki/Marshall_Islands_stick_chart):
"Island locations were represented by shells tied to the framework, or by the lashed junction of two or
more sticks"; the three kinds, "mattang, meddo (or medo), and rebbelib (or rebbelith)". Background only.

**Wikipedia, "Alele Museum"** (https://en.wikipedia.org/wiki/Alele_Museum), the museum label's link: a
"Marshallese navigational chart on display at Alele Museum"; the stick chart "a Marshallese nautical tool
used to memorise wave patterns".

### What the brief had that the research changed

- The brief called the lee crossing *bōt*. Genz et al. (2009), working with a living navigator, call the
  crossing in an island's lee *nit in kōt* and the knots where opposing swells cross between islands *booj*.
  No fetched source used *bōt*; the toy's text names *nit in kōt*.
- Genz et al. attribute the lee crossing mostly to refraction over the atoll's sloping sides, not to
  diffraction round the island: so a shell here sits on a shoal, and the shoal does the bending.

### What is drawn, not measured

- The tank is not to scale. A real trade swell of 10 s is about 150 m long in deep water, and an atoll
  is kilometres across; here an island's shoal is some five wavelengths wide so the bending shows on a
  phone. The swell's period in the tank is 1.1 s.
- The shoal is a smooth dome (water two thirds as deep over its top), so its speed falls to about 0.8 of the deep
  water's; a steeper one traps the rays in circles round the island, which real atolls' narrow slopes do not.
- One swell, from one direction at a time. The navigators name four (east, west, north, south); the toy
  keeps the dominant east swell only, which the finger turns.
- The opening: two shells, the upstream one standing for Arno and the one in its lee for Majuro (Majuro
  lies west of Arno, downstream of the trade swell; Genz et al. measured round both). Their places and the
  tank's turn are drawn, not mapped.

## The look

**The Physical Science Study Committee's films (Educational Services Inc., Watertown, Massachusetts,
1959–61).** "The films are produced by Educational Services Incorporated of Watertown, Mass., a nonprofit
organization." (*Physics Today*, "PSSC films available", October 1, 1961:
https://physicstoday.aip.org/news/pssc-films-available.)

The model is the ripple-tank footage in ***Sound Waves in Air*** (PSSC, 1961; Richard H. Bolt), watched at
the Internet Archive (https://archive.org/details/SoundWavesInAir: "Educational Services Inc.; Physical
Science Study Committee", 1961, 34:54). Its tank is filmed from above: a light grey paper, the crests as
soft bright lines each with a darker shadow beside it, the obstacles as dark shapes; white dotted lines
with a chevron arrowhead are animated over the footage to show the rays bending.

How a ripple tank makes its picture (Wikipedia, "Ripple tank", https://en.wikipedia.org/wiki/Ripple_tank):
it is "usually illuminated from above, so that the light shines through the water"; "The ripples on the
water show up as shadows on the screen underneath the tank"; a glass sheet makes the water "shallower over
the glass than elsewhere" and "The speed of a wave in water depends on the depth", which is how tanks
showed refraction. Art Noxon's 1975 thesis (https://www.acousticsciences.com/newsletter/the-ripple-tank/):
"Light is passed through a glass bottomed pan and is refracted by the sloping water surfaces of the
ripple wave leaving a shadow directly above on the viewing screen."

Done the long way:
- The water is a wave simulation (`tank.rs`): the linear shallow-water wave equation on a grid, its speed
  from its depth; a shell is a wall the faces pass nothing through; the swell is made, and scattered waves
  swallowed, in a relaxation zone outside the picture. Away from the shoals the water is drawn gently
  back toward the bare swell, so what an island throws out fades within a few swells' run (in a real
  tank the water's own drag damps short waves so; here the swell itself is kept up), least in the wedge
  behind each island, where the crossing runs on.
- The light is the lamp's, refracted (`lamp.wgsl`): four rays through every cell of the surface (the
  surface between the cells a smooth cubic spline), each landing on the paper shifted by the surface's
  slope, its light spread over the area its patch now covers (the Jacobian of where the rays land) and
  summed where rays overlap, so crests focus bright lines and caustic folds as a real tank's do. Where
  the sea runs higher than the bare swell (heaped against a shell, crossed in a lee) it bends the light
  less than its height alone would, so it does not overfocus into slabs. Glass domes under the water bend the light a little too. The lamp is a small
  bulb: the paper falls off away from under it, and each edge of light is a pixel or two soft.
- The camera (`screen.wgsl`): the paper printed in neutral black-and-white, never quite black or white;
  grain new every frame; the frame weaving in the gate and the shutter flickering; 24 frames a second (12
  with Reduce Motion).
- The rays (`chart.rs`) are traced through the same depth by Snell's law and drawn in white dots that
  run out with a chevron at their head, as the film's were. They stand in for the curved sticks.

Invented: the open water's drawing back to the bare swell (above), the cowrie shells (the PSSC tanks held blocks and barriers; a shell on a glass dome is ours), the
shells' gloss and mottle, the exact grey of the paper and the grain.

## The sound

Period: the PSSC films' own studio sound, an optical 16 mm track. *Sound Waves in Air* shows an audio
oscillator with a large dial, horn loudspeakers and a sound-level meter on a stand on a studio floor
(watched; the archive's description: "Professor Richard H. Bolt discusses sound wave phenomena, how sound
travels, and how it is reflected.").

Attested (seen in the film): the instruments, an audio oscillator and loudspeakers. The oscillators' 256 Hz
is the C of scientific pitch, chosen as a school lab's tuning fork; no fetched source checks it.

Drawn (ours):
- the water: a low wash of noise under everything, surging slowly and brighter as the sea runs higher, and
  at each shell the swell lapping on its weather side (a breath of band-limited noise as each crest meets
  it, each shell in its own colour), so the shells lap out of step;
- the generator: a mains motor's faint hum, straining higher when the finger turns it, and its bar's soft
  dip into the water once a swell (the swell's rhythm), harder when the sea running out of the far side
  of the tank stands high, softer where an island's lee has calmed it;
- a shell dragged through the water: a wash of noise rising with its speed;
- the probes: each shell has an oscillator at 256 Hz or a just ratio above it (320, 384, 512, 640, 768)
  that sounds quietly while the water stands high just behind the shell, so the swell is heard pulsing
  past each island and stuttering in a crossing lee;
- a shell set down clicks and plops; one lifted drips;
- all mono through `toy_kit::voice::optical::Track` (the highs cut near 5 kHz, the grain's hiss).

Marshallese music is not used: no fetched source tied a sound of the navigators' to this teaching, and
the film's lab is the style's own voice.
