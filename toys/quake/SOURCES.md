# The Quake: sources

What is real and what is drawn. The toy loads two files of its own, built by
`python3 tools/toys/quake/build.py` (its docstring is their layout): `data/la.png`, the Los Angeles basin's
ground, lights and November 28's shaking on one sheet, and `data/quake.json`, the great quakes and the
alert's delay.

## Real

- **A quake is a fault tearing, and its size is how far it tears.** A held finger starts a tear that runs both
  ways along its fault at 2.8 km/s (a typical rupture speed, about 0.8 of the S wave's); its magnitude is the
  length torn by Wells, D. L. & Coppersmith, K. J. (1994), New empirical relationships among magnitude, rupture
  length, rupture width, rupture area, and surface displacement, *BSSA* 84(4), 974–1002: M = 4.38 + 1.49 log10
  L for subsurface rupture length, all slip types (as OpenQuake's `scalerel/wc1994.py`,
  `get_median_mag_from_rld`, holds it). So about a second's tear is a magnitude 5, five seconds a 6, twenty a
  7; the toy stops at 7.5. A known quake's tear runs for the length that magnitude gives, by the same line.
- **How hard a place shakes.** The median peak ground velocity for the magnitude and the distance from the
  tear's trace: Boore, D. M., Stewart, J. P., Seyhan, E. & Atkinson, G. M. (2014), NGA-West2 equations for
  predicting PGA, PGV, and 5% damped PSA for shallow crustal earthquakes, *Earthquake Spectra* 30(3),
  1057–1085, for PGV, style of faulting unspecified, California, on rock (Vs30 760 m/s); the coefficients as
  OpenQuake's `gsim/boore_2014.py` holds them. Scaled by 1.32, the geometric mean over 5–70 km of how far the
  November 28 reports' distance median (below) sat above it: the basin's typical ground. A place feels the
  tear as it was when the waves reaching it left, so a growing quake's shaking grows as it comes, and lasts as
  long as the tear ran.
- **The basin's great quakes** (left alone, in turn), from USGS ANSS ComCat by event id: Northridge, 1994
  (M 6.7, `ci3144585`), Long Beach, 1933 (M 6.4, `ci3359741`), Whittier Narrows, 1987 (M 5.9, `ci731691`), San
  Fernando, 1971 (M 6.6, `ci3347678`), and the M 5.0 under Santa Monica Bay, 9:30 AM PT, November 28, 2026
  (`ci41581136`), at their epicentres and depths.
- **Aftershocks** follow Reasenberg, P. A. & Jones, L. M. (1989), Earthquake hazard after a mainshock in
  California, *Science* 243, 1173–1176, with their generic California sequence (a = −1.67, b = 0.91, p = 1.08,
  c = 0.05 days; as quoted in Jones & Reasenberg, USGS Open-File Report 96-266): the first day's expected
  number above a floor 2.5 below the mainshock (and no less than M 3), each at a time drawn from the Omori
  decay, a size from Gutenberg–Richter, a place along the tear. A shake brings the next now, or, with none
  left, one about 1.2 below the mainshock (Båth's law). A real hour passes in a second.
- **The ground** (the first switch). How much harder or softer than its distance alone each place shook is
  what people reported of the M 5.0 of November 28, 2026: "Did You Feel It?" (USGS), 26,916 reports, aggregated
  by USGS into 1 km cells (`dyfi_geo_1km.geojson`) with a community intensity each. The build weights each cell
  by its responses (up to 30), smooths over 2.5 km, and where few answered leans on the median intensity
  reported at that hypocentral distance (USGS's binned medians, `dyfi_plot_atten.json`). Intensity becomes
  peak ground velocity by Worden, C. B., Gerstenberger, M. C., Rhoades, D. A. & Wald, D. J. (2012),
  Probabilistic relationships between ground-motion parameters and Modified Mercalli intensity in
  California, *BSSA* 102(1), 204–221 (MMI = 3.78 + 1.47 log PGV below MMI 4.56, 2.89 + 3.16 log PGV
  above). The ratio of the reported to the distance median is the ground's factor for every quake.
- **Soft ground** (the first switch). With it off, every place takes the median for its distance, so all that
  is left is distance; on, the places that shook more than their distance would say (mostly
  on the basin's young sediments and near the coast) swing more, and ring longer. That soft sediments
  amplify and prolong shaking is long established for the Los Angeles basin (e.g. Olsen, K. B. (2000),
  Site amplification in the Los Angeles basin from three-dimensional modeling of ground motion, *BSSA*
  90(6B), S77–S94).
- **Two waves.** P (compressional) and S (shear) leave the tear together and part with distance: about
  6 km/s and 3.5 km/s in southern California's upper crust, which puts the S wave about 8 km behind for
  each second between them (the old rule of thumb for judging a quake's distance from the gap). The P
  wave is drawn a third as strong and quicker; S carries the shaking.
- **The alert** (the third switch). ShakeAlert's message for November 28 was issued 4.8 s after the quake
  began (USGS's shake-alert product for that event, `ew1795887030`); every quake's alert goes out that long
  after it begins. It goes to phones (as MyShake sends it) for a quake estimated at M 4.5 or more, where
  intensity III or more is forecast: here, where the median (above) from the magnitude torn so far, from the
  epicentre, reaches 0.295 cm/s (intensity III by Worden 2012). The lights there stand for the phones. Near
  the tear, the shaking comes before the alert, as it does.
- **The ground and the lights.** Heights from the AWS Terrain Tiles (Terrarium encoding, zoom 10;
  SRTM, NED and others, compiled by Mapzen; AWS Open Data registry). Lights from NASA's VIIRS Black Marble
  (2016) through NASA GIBS (https://gibs.earthdata.nasa.gov), public domain.

## Drawn

- **In the style of the Rutt/Etra Scan Processor** (Steve Rutt and Bill Etra, Rutt Electrophysics, New
  York, 1973), as the Vasulkas used it. The process, from *Eigenwelt der Apparatewelt: Pioneers of
  Electronic Art* (Ars Electronica, 1992, pp. 136–139, vasulka.org/Kitchen/PDF_Eigenwelt/pdf/136-139.pdf)
  and Rutt Electrophysics' *Video Synthesizer System* manual (1974, vasulka.org/archive/Artists5/Rutt-E/
  VidSynthSyst.pdf): the scan processor "intercept[s] the sweep signals of a black and white video monitor
  and modulate[s] these signals with analog control voltages"; in the "Vasulka Effect" "the input video
  brightness connects to the vertical position control. This causes the brighter parts of the video to
  'pull' the raster lines upward", so "the raster forms a three dimensional contour map where video
  brightness determines elevation"; waveforms from its oscillators are summed into the same chain; the
  display "cannot" go to tape directly and is "rescanned by a standard TV camera"; "the synthesizer
  processes video signals in monochrome. After being rescanned, however, these images may be colored"
  in a colorizer; and the uncompensated tube dims where the beam moves fast. `scan.rs` and `scan.wgsl`
  follow those stages: the input camera's signal (the ground's height and the lights) lifts each line and
  sets its beam's brightness; the quake is summed into the vertical chain as the oscillators' waves
  were; the tube's lines are traces of light, none hiding another, thinner and dimmer where steep; the
  phosphor and the rescan camera's lag keep a little of each frame; the rescan camera adds its halo, its
  own 525-line raster and grain; a colorizer keys four levels to colours.
- **Invented:** the number of lines (one every 6.5 points, far fewer than the RE-4's 525 or 945, so they
  read on a phone), the colorizer's four colours, the lift's depth, the swing drawn as velocity over 7.4 cm/s
  (November 28's strongest) to the 0.6 power, and past that eased again by its logarithm up to 6.5 line
  spacings (so far places and small aftershocks still show, and a great quake still fits the tube), the waves'
  shapes (an S pulse at 1.1 Hz for a magnitude 5, slower by 10^(−0.25 ΔM) for bigger quakes, as their corner
  frequencies fall, holding while the tear runs and dying over 1.6 s after, longer on soft ground in proportion
  to its amplification, up to 2.5 times, and up to 1.8 s late there, as slow sediments delay it; the ground's own
  share of the swing drawn whole while distance's is eased by the 0.6 power; a P pulse at 2.4 times the S's
  frequency at a third the strength), every tear running both ways from its focus (real ones often run one
  way), the strikes the great quakes tear along (rough: Northridge 122°, Long Beach 320° along the
  Newport–Inglewood fault, Whittier Narrows 280°, San Fernando and November 28 290°) and the one a finger's
  tear takes (300°, the basin's west-northwest grain) at 10 km deep, the crust's slight unevenness in the
  wavefronts, the tears keyed in as bright seams, the great quakes' aftershocks (generic sequences, not their
  real ones), the sound's every number (below), and the white disc keyed in where a finger stands.

## The sound: the scan processor's signals, heard

- The Vasulkas, who worked the Rutt/Etra Scan Processor ("Produced in 1974 by Steven Rutt and William
  Etra. An analog device using a programmable deflection system of the cathode ray tube to reshape standard
  television frames"; their list dates it 1974, the rest of this account 1973), on their own tapes: "In a great majority of our tapes, we have used sounds generated by
  video images or images conceived from the sound spectrum. Tools used in this process were standard audio
  synthesizing instruments, voltage controlled oscillators and other frequency generated circuits"; on *Telc*
  (1974), "The identical image signal is connected to the vertical deflection system of the scan processor,
  translating the energy of the image into a vertical position of scan lines" (the Vasulkas' tapes in
  distribution, vasulka.org/archive/Vasulkas3/GnrlTapesAndToolsLists/TapesInDistribution.pdf). On
  *Noisefields* (1974, not made on the Scan Processor): "The energy content of the video modulates the sound"
  (same list; EAI: "a rich static sound that is modulated by the energy content of the video",
  eai.org/titles/noisefields).
- Here (`src/sound.rs`) one voltage does both: the ground's swing where you stand, which deflects the scan
  lines, is a sawtooth oscillator's pitch (up and down with the lines), through a four-pole filter opened by
  the shaking's energy, with a noise static gated by that energy; under it the raster's field-rate buzz
  (59.94 Hz), louder as the shaking grows. A finger held on the fault is a narrow pulse oscillator heard at
  once, climbing an octave each whole magnitude the tear passes, and each whole magnitude a slip of the
  picture's vertical hold (the buzz jumps up and comes back). The alert: two plain tones.
- **Drawn, not sourced:** every pitch, range, filter setting and loudness; the buzz and the slip; treating
  the swing as the oscillator's control voltage. The Vasulkas' own patches were not found and their tapes
  were not heard.
