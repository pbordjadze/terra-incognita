# Skyglow: sources

What is real, what is drawn, and why it sounds as it does. The toy loads three files of its own, built by
`python3 tools/toys/skyglow/build.py` (its docstring is their layout): `data/skyglow.json` (the eye, the night,
the stars, the town's lamps and main roads), `data/land.png` (the ground as seen from the eye) and
`data/sky.png` (the Milky Way).

## The place

- **Flagstaff, Arizona.** Its first lighting ordinance, of April 15, 1958 (Ordinance 400), banned advertising
  searchlights, asked for by Lowell Observatory; a 1972 ordinance began asking for shielded fixtures; and on
  October 24, 2001 it was named the world's first International Dark Sky City.
- **Where the eye stands:** the fire lookout on the summit of Mount Elden (2,830 m by the elevation tiles), on
  the town's northeast edge, some 700 m over it; the eye is at the lookout's cab, 12 m over the summit, and
  looks south-southwest (azimuth 205°) down over the town, 4 to 10 km off. On a summer night the Milky Way's
  core stands low over the town from there: the picture the toy is about. (An earlier sketch looked north from
  a rise south of town to the San Francisco Peaks, with the winter Milky Way over them; that sky is the faint
  part of the band, and no rise south of town stands high enough to see the town spread out.)
- **The ground:** AWS Terrain Tiles (Terrarium encoding, zoom 12; Mapzen, from SRTM, USGS NED and others),
  ray-cast from the eye through the Earth's curvature and refraction (k = 0.13) to the skyline and to where
  each pixel meets the ground.
- **The town's lights and roads:** © OpenStreetMap contributors (ODbL), via the Overpass API: streets by
  class (a lamp every so many metres for each class), buildings (windows), sports pitches (floods) and car
  parks (lot lamps); the motorways, trunks and primaries for the cars. Each lamp's height above the ground is
  the terrain's; whether the eye sees it is a line of sight over the terrain.
- **The stars:** the Hipparcos Catalogue (ESA 1997, SP-1200), as HEASARC's `hipparcos` table: positions, V
  magnitudes and B−V colours of the 18,757 stars to V 7.2 that rise there (the catalogue is complete to about
  7.3; a dark-adapted eye at a dark site sees to about 6.5–7). They are placed by the night's sidereal time
  (Meeus, *Astronomical Algorithms*, ch. 12), midnight of July 14, 2026, MST, near new moon, when the core of
  the Milky Way stands in the south-southwest over the town, and they turn with the sky in real time.
- **The Milky Way:** NASA's *Deep Star Maps 2020* (NASA/Goddard Space Flight Center Scientific Visualization
  Studio, SVS 4851; Gaia DR2: ESA/Gaia/DPAC), the 4k celestial map, read from its EXR at 0.12° a texel, softened
  along right ascension near the pole, stored log-encoded.

## The physics

- **How a lamp lights the sky.** Each lamp's lumens (estimates: a street light 6,000 lm, a window 250, a sports
  flood 60,000, a lot lamp 15,000) go up directly where the fixture is unshielded (the share by kind, 4–15%)
  and up after bouncing off the ground everywhere (an albedo of 0.12 bare, 0.8 under snow). Light that goes
  up near the horizon does most harm, so the direct share counts three times the reflected.
- **Scattering into a glow.** The glow at each direction is the sum over the town's blocks of their upward
  light, falling off with distance as Walker's law, D^−2.5 (Walker 1977, PASP 89, 405), spread over the sky
  near each block's direction and in a dome over town. Its level is set so the sky over town reads 19.2
  mag/arcsec² with the town as mapped and its old bare lamps lit: a suburb's sky, a reading, not a measurement
  (Flagstaff's own, shielded and amber, is usually quoted near 20–21.5).
- **The natural sky:** 2 × 10⁻⁴ cd/m² at the zenith (21.83 mag/arcsec²), brighter toward the horizon; air
  mass by Kasten & Young (1989); extinction 0.17 magnitudes per air mass.
- **What the eye sees.** The faintest star seen against a sky of a given brightness, and the faintest
  extended light, follow Crumey, A. (2014), Human contrast threshold and astronomical visibility, *MNRAS* 442,
  2600–2619: μ = −2.5 log B + 12.58 (B in cd/m²); a naked-eye limit by its piecewise fit with a field factor
  F = 1 (his experienced observer; 2 is his typical one). The Milky Way shows only as far as it stands above the
  large-target threshold of the sky behind it, coming in softly above it (my reading of how it fades: no edge),
  so toward the horizon it fades only as the air dims it and the sky there brightens.
- **Amber against white.** Low-pressure sodium (or narrow-band amber LED) makes the least skyglow for its
  lumens, high-pressure sodium about 2.4 times as much, a 4100 K white LED about 6.4 times, mostly because the
  dark-adapted eye is more sensitive to blue (Luginbuhl, C. B. et al. 2014, *Journal of Quantitative
  Spectroscopy and Radiative Transfer* 139, 21–26; Aubé, M. et al. 2013, *PLoS ONE* 8(7), e67798). Flagstaff
  long lit its streets with low-pressure sodium for that reason. The toy's white light glows 1.4 to 6.4 times as much, as dark
  as the eye has become.
- **Clouds and snow.** Near a city, clouds throw its light back down and brighten the night many times over
  (Kyba, C. C. M. et al. 2011, *PLoS ONE* 6(3), e17307); snow does more, and both together most: Jechow, A. &
  Hölker, F. (2019), Snowglow, *Journal of Imaging* 5(8), 69, measured 188 times the clear, snowless sky's
  brightness with snow and clouds at their site, 33 with snow alone. The toy's deck sits 1.1 km over the town,
  lit from below; snow raises the ground's albedo to 0.8.
- **The eyes' adaptation:** the eye brightens in half a second and darkens far more slowly. Real dark
  adaptation takes 20 to 40 minutes; the toy compresses it to seconds (a time constant of 4.5 s), so the
  stars come back while you watch.
- **The lamps:** low-pressure sodium strikes pink (the neon starter gas) and warms to amber over minutes; the
  toy over about 2.6 seconds.

## The style: Anthony McCall, *Line Describing a Cone* (New York, 1973)

Attested (Tate Papers no. 8, 2007, on McCall's film; MACBA's and the Whitney Museum's collection notes):
a 16 mm black-and-white silent film of about 30 minutes; it was made on an animation stand, a white line drawn
by turning a semicircle of white gouache, inked with a ruling-pen compass, frame by frame out from under a
mask, so that over the film a dot grows into a line, a curve, and a whole circle on the wall. In the room,
the beam is the work: the projector's light passing through dust or cigarette smoke (later, a haze machine)
makes a hollow cone you stand inside and walk through. The projector runs in the room, audible, its image
trembling slightly. It was shown in New York's artist-run film spaces (the Millennium Film Workshop, the
Collective for Living Cinema, Artists Space); MACBA dates its first showing to Fylkingen, Stockholm, August 30,
1973.

How the toy does it the long way:

- **Each lamp a projector.** Each square of town is a projector: its lamp (the town's lumens), its gate (a
  24 frames-a-second weave of the beam, the claw pulling each frame down), and its lens (the beam's spread).
  The film in the gate is McCall's: a line drawing a circle; a lamp switched on draws its cone from a line
  round to the full circle over 2.4 seconds; switched off, the line unwinds.
- **The beam as a volume in haze.** The beam is a cone mesh, drawn only as far round as the line has drawn
  it. Each pixel's light is how much air the eye's ray crosses inside the cone (thickest at the cone's grazing
  edges, which is why McCall's cones read as lines and planes) times the haze's density there (falling off
  with height, curling and drifting in the wind) times the scattering's phase (Henyey–Greenstein, forward,
  g = 0.55), over the distance squared. Unshielded fixtures throw their cones up into the air; shielded ones
  throw nothing up, and their light reaches the sky only off the ground, as glow.
- **The room.** The night is the black room. The glow (above) is the room's haze lit by the spill, the stars are
  pinholes behind it, and the Milky Way shows only as far as the eye can make it out through the glow.
- **What is drawn rather than real:** the band of sky just over the horizon is drawn twice as tall as the rest,
  and the ground below it opened out; the eye adapts to the lit town in view as well as to the sky (a town spread
  below, its bare lamps glaring, holds the eye near 0.08 cd/m², a limit near V 4.5, and an eye so adapted loses
  faint extended light below 5% of what it is adapted to, so the lit sky shows no Milky Way: my reading, not a
  measurement); the Milky Way's
  unresolved stars glitter as a grain fixed to the sky, one speck a twelfth of a degree, placed at random, over
  the map's smooth light; once the eye is dark, the land shows by a starlight and airglow drawn to be seen
  (a little above what a dark-adapted eye makes of it), and a square put out keeps one lamp in four as a porch
  light; eleven of the town's squares in view start with old unshielded fixtures, so the cones show from the
  start (four from the first frame, the rest drawing in one after another); each cone's line traces its circle where the beam meets the top of the haze, as McCall's meets the
  far wall (the haze has no such sharp ceiling); lumens are estimates by kind; the glow is a calibrated
  model, not a radiative transfer.

## The sound: the projector in the room, and the city's 60-cycle drone

- **The 16 mm projector.** McCall's film is silent; what you hear in the room is the projector. At 24 frames a
  second the claw clicks each frame down through the gate; a three-bladed shutter interrupts the light 72
  times a second (so the flicker is above what the eye sees), and the fan's air is chopped with it; the motor
  whines and spins up when it starts. In the toy each beam being drawn is a projector running, as loud as its
  lines are long, from where it is; a lamp switched on starts one with a clack.
- **The town's hum, as La Monte Young heard it.** Young (in New York from 1960) described the "60 cycle per
  second drone" of step-down transformers on telephone poles as one of his drones' sources; his and Marian
  Zazeela's Dream House (from 1966, in their Church Street loft) held sine-wave drones tuned to whole-number
  ratios, and one of his pieces is *The Romantic Symmetry (over a 60 cycle base)*. Zazeela's lights for it
  were coloured, amber and blue among them. So the town's lights sound as sine partials over 60 Hz (the 2nd,
  3rd, 4th, 7th, 9th, 12th, 14th and 21st harmonics, just-intoned), each a distance band of the town, as loud
  as the glow it throws up; white lights add the high, sour 31st and 37th harmonics of their drivers.
- **The stars.** Each star the eye regains rings a pure sine on the same series, a brighter star a lower
  partial, panned where it is.
- **Cars and snow:** tyres hiss for a car near enough to hear, and falling snow is a soft noise.

The sound is synthesised in the toy (no recordings), fixed-capacity, with no allocation on the audio thread,
and kept quiet (about −30 to −34 LUFS), a projector heard across a dark room.

## Museum card

This is the toy's `fn museum`, for when the kit's museum card (`toy_kit::info::Exhibit`) is on `main`. Every
link below was fetched on November 30, 2026:

- the Whitney's record of the film (2001.248: 16 mm, black-and-white, silent, 30 minutes, with a fog machine);
- the DOI of Jechow & Hölker's paper, which resolves to the journal (MDPI's *Journal of Imaging*); its
  abstract, read through Crossref, gives the factors of 188 and 33;
- the MELA Foundation, which keeps the Dream House at 275 Church Street.

```rust
    fn museum(&self) -> Vec<toy_kit::info::Exhibit> {
        use toy_kit::info::Exhibit;
        vec![
            Exhibit::look(
                "Line Describing a Cone",
                "Anthony McCall, New York, 1973",
                "A 16 mm film of one white line drawing a circle, thrown through haze until the beam is a hollow cone.",
            )
            .see("See it at the Whitney", "https://whitney.org/collection/works/15286"),
            Exhibit::real(
                "Skyglow, and snow and cloud throwing it back",
                "Andreas Jechow and Franz Hölker, Berlin, 2019",
                "Snow and clouds together made a suburb's night sky 188 times brighter at the zenith.",
            )
            .see("Read the study", "https://doi.org/10.3390/jimaging5080069"),
            Exhibit::sound(
                "The Dream House",
                "La Monte Young and Marian Zazeela, New York, from 1966",
                "Sine-wave drones tuned to whole-number ratios, heard from the city's 60-cycle hum.",
            )
            .see("Visit the MELA Foundation", "https://www.melafoundation.org/"),
        ]
    }
```

Wired in on November 30, 2026, with a place label: the Flagstaff Dark Skies Coalition ("Flagstaff's 2001 designation as
the world's first International Dark Sky City") and Lowell Observatory's stargazing through its telescopes, both
fetched that day.
