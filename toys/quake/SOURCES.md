# The Quake: sources

What is real and what is drawn. The toy loads two files of its own, built by
`python3 tools/toys/quake/build.py` (its docstring is their layout): `data/la.png`, the Los Angeles basin's
ground, lights and shaking on one sheet, and `data/quake.json`, the sequence and the alert.

## Real

- **The earthquake.** M 5.0 (Mw 5.01), 5 km SW of Manhattan Beach, California, under Santa Monica Bay,
  2026-11-28 17:30:29.73 UTC (9:30 AM PT), 33.857° N 118.460° W, 12.8 km deep. USGS ANSS ComCat event
  `ci41581136` (https://earthquake.usgs.gov/earthquakes/eventpage/ci41581136), reviewed by the Southern
  California Seismic Network (Caltech/USGS). Its moment tensors show reverse (thrust) faulting, the crust
  squeezed roughly north–south. USGS PAGER and its ground-failure models rated damage, landslides and
  liquefaction unlikely (green).
- **The aftershocks.** The day's events of M 3.4 and up within 25 km (ComCat, fetched November 28): eight,
  from M 3.42 to M 4.50 (the 4.5 at 11:41 AM PT), at their own places and depths, in the order they came.
  A shake brings the next; left alone they come round every nine seconds, not at their real hours.
- **How hard each place shook.** "Did You Feel It?" (USGS): 26,916 reports, aggregated by USGS into 1 km
  cells (`dyfi_geo_1km.geojson`) with a community intensity each. The build weights each cell by its
  responses (up to 30), smooths over 2.5 km, and where few answered leans on the median intensity
  reported at that hypocentral distance (USGS's binned medians, `dyfi_plot_atten.json`). Intensity becomes
  peak ground velocity by Worden, C. B., Gerstenberger, M. C., Rhoades, D. A. & Wald, D. J. (2012),
  Probabilistic relationships between ground-motion parameters and Modified Mercalli intensity in
  California, *BSSA* 102(1), 204–221 (MMI = 3.78 + 1.47 log PGV below MMI 4.56, 2.89 + 3.16 log PGV
  above). Each place's lines swing in proportion to that velocity.
- **Soft ground** (the first switch). With it off, every place takes the median reported at its distance,
  so all that is left is distance; on, the places that shook more than their distance would say (mostly
  on the basin's young sediments and near the coast) swing more, and ring longer. That soft sediments
  amplify and prolong shaking is long established for the Los Angeles basin (e.g. Olsen, K. B. (2000),
  Site amplification in the Los Angeles basin from three-dimensional modeling of ground motion, *BSSA*
  90(6B), S77–S94).
- **Two waves.** P (compressional) and S (shear) leave the focus together and part with distance: about
  6 km/s and 3.5 km/s in southern California's upper crust, which puts the S wave about 8 km behind for
  each second between them (the old rule of thumb for judging a quake's distance from the gap). The P
  wave is drawn a third as strong and quicker; S carries the shaking.
- **The alert** (the third switch). ShakeAlert was activated; its reviewed message was issued at
  17:30:34.5 UTC, 4.8 s after the quake began, and distributed through Wireless Emergency Alerts
  (USGS's shake-alert product for the event, `ew1795887030`). The region that lights is that message's
  first estimate of where shaking of MMI 3.5 and up would reach; the lights within it stand for the
  phones.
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
  read on a phone), the colorizer's four colours, the lift's depth, the swing drawn as velocity to the 0.6
  power (so far places and small aftershocks still show), the waves' shapes (a 1.1 Hz S pulse dying over
  1.6 s, longer on soft ground in proportion to its amplification, up to 2.5 times, and up to 1.8 s late there,
  as slow sediments delay it; the ground's own share of the swing drawn whole while distance's is eased by the 0.6
  power, so that where the ground amplified the shaking shows; a 2.6 Hz P pulse
  at a third the strength), the crust's slight unevenness in the wavefronts, an aftershock's shaking as
  the mainshock's pattern scaled by 10^(0.8 ΔM), the sound (a filtered rumble as strong as the shaking
  where you stand, two soft notes for the alert), and the white disc keyed in where a finger stands.
