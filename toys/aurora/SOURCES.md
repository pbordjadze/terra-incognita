# The Lights: sources

The aurora borealis over Yellowknife, Northwest Territories, seen from the shore of Great Slave Lake,
looking magnetic north, through one substorm after another, played on Thomas Wilfred's Lumia.

Nothing is fetched at run time and the toy loads no data files. The sky, the instrument and the shore are
made by code from the numbers below. Quotations are from pages fetched while the toy was built (Nov 30, 2026).
Anything not quoted is our reading, and says so.

## The place

- **Yellowknife, 62.45° N, 114.37° W** (`PLACE`), on the north shore of Great Slave Lake. AuroraMAX, the
  Canadian Space Agency's aurora camera, is there. The agency's 2009 announcement says that "Yellowknife
  has long been the greatest aurora viewing destination in the world"
  (https://www.canada.ca/en/news/archive/2009/02/auroramax-new-project-puts-northern-lights-online.html).
- **Under the auroral zone.** Auroras are most common in a zone "centred on 67° north and south"
  (Wikipedia, *Aurora*, https://en.wikipedia.org/wiki/Aurora). Yellowknife's geomagnetic latitude is 68.5°.
  That figure is computed from IGRF-14's 2025 dipole terms (g10 −29350.0, g11 −1410.3, h11 4545.5 nT,
  giving a dipole pole at 80.8° N, 72.8° W). The result is in the zone.
- **The field's dip: 80.2°, declination 15.3° E** at Yellowknife on Nov 30, 2026, from the IGRF model
  (`ppigrf` 2.1.0, at 0.2 km altitude). A field line therefore leans 1 km south for every 5.8 km it climbs
  (`view::cot_dip`), and the magnetic zenith is 9.8° south of overhead. The watcher faces magnetic north
  (15° east of true north). Our reading: the sky is drawn in magnetic coordinates, so the curtains run
  magnetic east–west.
- **Looking:** an equidistant fisheye, the angle from the view's middle proportional to the distance on
  the screen, as all-sky cameras see (`view.rs`). The horizon sits 78% of the way down the middle of the
  screen and the magnetic zenith 10% down. The Earth's curve drops far aurora toward the horizon. These
  are drawn choices.
- **The shore, the lake and the spruce** are drawn, not measured: a cut card of black spruce on the far
  shore, and the bay's open water holding the sky upside down, rippled. Great Slave Lake is open in
  autumn, so this is an autumn night. Its freeze-up date was not checked.

## The aurora's rules

- **Arcs and curtains run magnetic east–west and are thin.** From the Geophysical Institute, University
  of Alaska Fairbanks (https://www.gi.alaska.edu/alaska-science-forum/auroral-arcs-and-bands):
  - "Those long arches that extend roughly east-west (actually magnetic east-west) from horizon to
    horizon are called arcs."
  - "Arcs and bands are thin ribbons set on edge parallel to the ground."
  - "The lower edge is typically 80 to 120 km (50 to 75 miles) above the earth"
  - "The ray structure often seen in arcs and bands marks out the orientation of the magnetic field"
  - "Though the rays appear to converge upward, they are, in reality, essentially parallel shafts of
    light."
  - "If rayed aurora is directly overhead, the point to which the rays appear to converge is the
    magnetic zenith."
- **The corona** is "Rays or other forms overhead converging to a point to form an auroral crown or
  corona". A rayed band with long rays "may show kinks and folds and resemble a curtain or drapery waving
  in the sky" (WMO International Cloud Atlas, https://cloudatlas.wmo.int/en/polar-aurora-forms.html).
  In the toy every ray is the field line through its foot, drawn in perspective, so the rays meet at the
  magnetic zenith because they are parallel (`score.rs`).
- **Colour by height.**
  - Canadian Space Agency (https://www.asc-csa.gc.ca/eng/astronomy/northern-lights/colours-of-northern-lights.asp):
    green "is produced when charged particles collide with oxygen molecules at altitudes of 100 to
    300 km"; "Occasionally, the lower edge of an aurora will have a pink or dark red fringe … which is
    produced by nitrogen molecules at altitudes of around 100 km"; "The bright pink fringe on the lower
    edge of the aurora occurs when electrons strike nitrogen in the atmosphere."
  - Wikipedia: "At its highest altitudes, excited atomic oxygen emits at 630 nm (red)."
  - WMO: "At an altitude of about 150 km, single oxygen atoms produce a diffuse red glow."
  - Our reading, as painted on the colour record (`forms.wgsl` `record`): green from the lower border,
    fading between 170 and 240 km; red rising from 165 to 225 km; in a storm the lower border lowered
    from 106 to 92 km (harder electrons reach lower), with a nitrogen-pink hem about 10 km below the
    green. The sources disagree on the red's height (150 km at WMO, 200 km or more elsewhere). We put
    it above 200.
- **The substorm.** UCL's lecture notes, *Space Plasma and Magnetospheric Physics*, Section 11
  (https://www.mssl.ucl.ac.uk/~cjo/STMP/Lecture_28_30/Space_Plasma_and_Magnetospheric_Physics_Section_11.pdf):
  - "Growth Phase (southward IMF, energy storage phase)", "Duration ~ 1 hour", on the ground "Polar cap
    expands equatorward; Fading auroral features."
  - "Expansion Phase (explosive energy release phase)", "Duration 30-60 minutes", on the ground
    "Equatorward auroral arc brightens", "Poleward expansion of pre-midnight auroral surge"; "aurorae
    brighten and expand poleward and westward".
  - "Recovery Phase": "Auroral bulge fades and contracts"; the "Cycle repeats on average 3-4 times per
    day".
  - "We know reconnection occurs preferentially for southward IMF".
  - Wikipedia (*Substorm*): at onset the aurora "suddenly breaks into many different forms".
- **Pulsating aurora** blinks "typically with periods of 2–20 seconds" (Wikipedia, *Aurora*). The toy's
  patches keep real periods of 3 to 12 seconds.
- **The reported sound.** The crackling noise "begins about 70 m (230 ft) above Earth's surface"
  (Wikipedia, *Aurora*, reporting Laine's measurements).

### What is sped up, and by how much

| Stage | In the sky | In the toy | Faster by |
| --- | --- | --- | --- |
| Growth: the tail loads, the arc drifts equatorward from 230 km north to 25 km north | about an hour | about 7 s left alone (the tail is never let empty); 2.4 s after a gust | about 500×; a gust far more |
| Onset: the arc brightens and breaks into beads | a few minutes | 2.2 s | about 100× |
| Expansion: curtains thrown poleward, a surge rolling west | 30–60 min | 12 s | about 200× |
| Recovery: curtains fade, patches pulse | an hour or two | 9 s | about 600× |
| Pulsating patches' blinking | 2–20 s | 2–8 s | not sped up |

A swipe up is a gust of solar wind with its field turned south, which loads the tail at once and sets an
onset 2.4 s later. That compression is the toy's, and it is far past any real one.

### What is drawn rather than measured (`sky.rs`)

- Each curtain is a line of points on the ground beneath its lower border. Each point is carried by the
  flow (point vortices) and drawn back to the curtain's rest latitude, and the curve slowly smooths. This is
  our model of the folds, not a plasma simulation.
- The westward travelling surge's head is a strong vortex moving west and a little poleward along the
  arc, and it rolls the curtain into the surge's fold. Its speed and strength are drawn.
- A finger is a vortex that follows it and turns as hard as it moves. This is drawn, after the way shear
  in the flow folds and curls real curtains.
- The beads at onset, the number and spacing of the curtains thrown poleward, and the size and placement
  of the pulsating patches are all drawn.
- A tap brightens a curtain as a bead running along it both ways, or, in an empty sky, sets off a short rayed
  band. This is drawn.
- The switches:
  - "Rays along the field", off: the field no longer guides the light, so the rays go and the light
    stands straight up the screen. This is not a physical alternative. It shows what the field does.
  - "Substorms", off: only a quiet arc drifts, with no loading and no onsets.

## The style: Thomas Wilfred's Lumia, the long way

Wilfred (1889–1968, born in Denmark, worked in New York) built instruments to play light. He called the
instruments the Clavilux and the art "lumia". Attested, from fetched pages:

- **How the light was made.** Yale University Art Gallery press release, Feb 17, 2017
  (https://artgallery.yale.edu/sites/default/files/pr/pdf/lumia_pressrelease_final.pdf): "the projection
  machines invented by Wilfred employ a technique akin to painting with the rays of a lightbulb. The beam
  that originates from this source first passes through a rotating, transparent disc with hand-painted
  color, known as a 'color record,' and is then transmitted onto the mirrored surfaces of moving
  structures. After wending through this virtual obstacle course, the refracted and reflected light
  ultimately reaches the back of a flat screen".
- **The aurora, from the start.** The same release says the compositions "call to mind the aurora
  borealis as it shimmers across the night sky", and quotes Edward Alden Jewell in the *New York Times*,
  1939: "a dance of comets and galaxies with the boreal aurora as backdrop, and, beyond that, the velvet
  blackness of infinite, universal space."
- **The Smithsonian's wall labels** (*Lumia: Thomas Wilfred and the Art of Light*, 2017,
  https://s3.amazonaws.com/assets.saam.media/files/documents/2017-10/lumia_wall_text_0.pdf):
  - The Clavilux: "Projected silently, light constantly changes in palette and pattern"; "The keyboard
    controlled a system of pulleys and motors that moved lenses, color filters, and rotating lightbulbs".
  - The Clavilux Junior, Unit #86 (1930): "Rays from a light bulb inside the lower cabinet travel through
    a cone lined with reflective material and are projected on the screen (a piece of concave
    illustration board)".
  - *Elliptical Prelude and Chalice* (1928): "a bulb transmits light through two rotating discs,
    hand-painted by Wilfred in brilliant colors and abstract patterns. The light then travels through a
    set of dimpled, reflective cones".
  - *Untitled, Op. 161* (1965): "three internal sets of aluminum reflectors—two of which are positioned at
    the same height but turn at slightly different speeds—concentrate light at the center of the
    composition", with "a hand-painted color record".
  - *Tranquil Study, Op. 92* (1935): "begins with a celestial apparition—a comet or faint aurora—crossing
    a low horizon above a purplish-blue sea", the forms disappearing "behind a 'distant promontory,' as
    Wilfred called it". So a horizon and dark water have precedent in Wilfred's own work.
  - Wilfred: "Here light is the artist's sole medium of expression. He must mould it by optical means,
    almost as a sculptor models clay."
  - Lumia Suite: "Lumia Suite, Op. 158, 1963–64. Projectors, reflector unit, electrical and lighting
    elements, and a projection screen", commissioned by the Museum of Modern Art.
  - His scores: "keyboard notations", which he "read like musical scores".
- **Lumia Suite's parts.** Yale News, Mar 10, 2017
  (https://news.yale.edu/2017/03/10/installation-once-enchanted-moma-guests-resurrected-yale-s-lumia-exhibit):
  "a horizontal projector with a record made of pieces of colored glass", "a vertical projector with a
  color rotor, a two-tiered reflector tower composed of 18 sheets of aluminum", and "300-watt and 1,000-
  watt bulbs"; Wilfred compared "the actuator's role to that of a conductor of a symphony". In
  Wilfred's words: "wisps and ribbons of multi-colored light continuously and silently thread, bend, and
  unspool".
- **The restoration.** Getty, *Keep It Moving?*, Snow, "Conserving Thomas Wilfred's Lumia Suite"
  (https://www.getty.edu/publications/keepitmoving/case-studies/4-snow/):
  - Wilfred's device "created shapes of colored light by means of reflectors, diaphragms, and stained-glass
    disks"; "the shapes moved silently across the screen".
  - The parts included "two ultramarine flood lamps, lamp control unit, and the actuator", "the hazardous
    asbestos wiring and mercury switches", a "potentiometer", "a 1,000W beacon bulb", and "a
    'Colorwall 30' rear projection screen".

### How the toy builds the instrument (`lumia.rs`, `forms.wgsl`, `screen.wgsl`, `score.rs`)

1. **The score** (`score.rs`). Wilfred played from keyboard notations, so each frame the substorm writes
   the instrument's settings. For each curtain it sets one strip's bend, which decides where its lip throws
   the lower border; its twist, the line along which its light fans up the field line; and its diaphragm,
   station by station. It also sets each patch's cone and shutter, the colour record's turn and the lamp's
   rheostat.
2. **The reflector strips** (`forms.wgsl`). Each curtain is one bent aluminium strip, cut into 376 × 18
   cells.
   - Each cell's light lands where the strip's slope sends it, and its brightness on the screen is the light
     it caught divided by the area it lands on. This is a caustic drawn the light-sheet way: where cells
     crowd, the light piles up.
   - A strip's cross-section is a lip, curved so its light folds back on itself at the curtain's foot. That
     makes a fold caustic: a bright, sharp lower border with the light thinning upward, which is also the
     shape of a real curtain's light.
   - Hammered dimples along the strip push the light sideways by the same amount at every height. That
     bunches it into rays along the field.
   - Two shafts carry the strips and turn at slightly different speeds (1 : 1.09), so the rays walk along
     the curtains and beat, after Op. 161's two sets of reflectors.
   - A pulsating patch is a dimpled cone, as in the Luminar's, its light spread round a centre.
   - Our reading: the strips' shape is given by where they send light (their slopes) rather than by a
     modelled 3D surface. In the small-angle mirror law (a point lands at its place plus twice the screen's
     distance times the surface's slope) the two are the same.
   - The dimples, the lip, the cell counts, the shafts' ratio and the 1-pixel growth of thin triangles
     (so a ray thinner than a pixel is not lost between pixels) are ours.
3. **The colour record**: hand-painted bands by height (green, red above, a pink hem in storms), turned by
   the storm (the stormy hem fades in and out) and by the switches.
4. **The lamp**: a tungsten lamp on a rheostat (the "lamp control unit" and "potentiometer"). It goes up
   with the storm and bursts at onset. A dimmed tungsten filament burns redder, so the screen warms as the
   lamp goes down. That is filament physics, applied as a tint; the amounts are ours.
5. **The screen** (`screen.wgsl`): a frosted rear screen, seen from the front.
   - Every point of light spreads into a near halo and a wide faint one, done as a gaussian at a quarter and
     at an eighth of the screen's size. The weights are ours.
   - The ultramarine flood lamp (attested in Lumia Suite) lights the bottom of the screen faintly.
   - The glass has a grain of its own.
   - Below are the spruce cut card and the lake's rippled mirror. These are ours, after *Tranquil Study*'s
     horizon, sea and promontory.

## The sound: the machine behind the wall (`sound.rs`)

Lumia was silent by Wilfred's wish ("Projected silently"; "the shapes moved silently across the screen").
Setting the aurora to music would go against the style, and a recording of the real aurora would be
faint and contested. The judgement call: what is heard is the instrument working in its room, every part
driven by the sky.

- Two shafts' gear whine, 9% apart, faster in a storm. A gust spins the motors up.
- The motors' and lamp's 60-cycle hum, Canada's mains frequency. The filament's 120-cycle buzz swells as
  the rheostat goes up.
- The actuator's mercury switches (attested in Lumia Suite): a wet click with a glass ring, at every
  change of stage and every tap.
- The colour record's ratchet at onset.
- A finger bending a strip: a friction squeal, as hard as it is pushed.
- The patches' shutters: a soft tick each time one opens.
- At the height of a storm, faint and irregular, the crackle people report under strong aurora. It is the
  one sound from the sky rather than the machine, and it is kept faint because the reports are contested.

The circuits (sines, filtered noise, the half-wave buzz) and every pitch and level are our reading. We
found no recording or description of the instruments' own noise. That a visitor could hear the machine is
an assumption: Lumia Suite's motor stood "behind the wall" (*Washington Examiner*, Tending to the Lost
Light of Thomas Wilfred's Lumia).
