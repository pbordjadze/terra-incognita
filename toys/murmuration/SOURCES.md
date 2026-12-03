# Murmuration: sources

What is measured, what is drawn, and where each comes from. No data file is bundled: the sky and the
flock are worked out from the constants and rules below (src/sun.rs, src/sky.rs, src/flock.rs).

## The place and the hour (measured)

- **Ham Wall, Somerset Levels** (51.153° N, 2.787° W), an RSPB reserve whose reed beds hold a winter
  starling roost. The toy shows the dusk of the device's own date there (UTC day), from 24 minutes
  before sunset to 28 after, at one and a half times the real pace, then rests.
- **The sun's position**: NOAA Global Monitoring Laboratory's Solar Calculator formulas (public
  domain, after J. Meeus, *Astronomical Algorithms*, 1991). Sunset is the moment the upper limb meets
  the horizon (−0.833°, refraction included).

## The sky (measured constants, drawn method)

- Single scattering on a spherical Earth (so its shadow rises in the east), with Rayleigh, Mie and
  ozone coefficients as in E. Bruneton, *Precomputed Atmospheric Scattering: a New Implementation*
  (2017, BSD licence; constants after Bucholtz 1995, Penndorf 1957 and the US Standard Atmosphere's
  ozone profile). Code written here; nothing copied.
- Drawn: the further bounces taken as one more scattering of the sky's mean light; the sun's light
  white above the air; the eye's adaptation (an exposure that follows the sky only partly, and a
  white balance a little toward the dusk's warm light); the skyline of hedges, trees and low hills.

## The flock (measured rules, drawn weights)

- Each bird heeds its seven nearest neighbours by rank, not distance: M. Ballerini et al., "Interaction
  ruling animal collective behavior depends on topological rather than metric distance", *PNAS* 105
  (2008) 1232–1237. They photographed the flocks in stereo from the roof of Palazzo Massimo, in Rome.
- Cruise speed about 10 m/s, turning by banking, stronger cohesion at the flock's edge, and attraction
  to the roost: the StarDisplay model, H. Hildenbrandt, C. Carere & C. K. Hemelrijk, "Self-organized
  aerial displays of thousands of starlings: a model", *Behavioral Ecology* 21 (2010) 1349–1359.
  Simplified here: the weights, the noise and the flock's size (4,000 birds) are drawn.
- The wings lie in the plane the bird banks in, so birds turning together show more wing and darken,
  which is how the dark bands that cross a murmuration are seen (A. Procaccini et al., "Propagating
  waves in starling murmurations", *Animal Behaviour* 82 (2011) 759–765).
- Drawn: the agitation waves' starts (every 3 to 8 s a patch of birds 9 m across startles into a sharp
  banked turn; the wave that crosses the flock is alignment's own), each bird's roll and glide pose,
  the land seen from the air (fields of varied tone, a faint sheen of water toward the
  horizon, its reflection weighted by Fresnel's law for water), the reed bed the watcher stands in (stems and plumes in three layers, swaying), far birds
  drawn a little fuller so a distant flock reads dark as the eye sees it, the starling's silhouette (wingspan 0.38 m, drawn a third larger so a flock reads on a phone),
  its wingbeat (about 10 Hz, in bouts with glides), the roost's slow wander, and that your bird counts
  four times in its neighbours' reckoning, and that the birds within 45 m of you feel your lean
  (fading with distance), so a lean bends the flock round you.

## The sound (its year's instrument, `src/wind.rs`)

Growth (1983) was silent: the SIGGRAPH archive lists it "Color/Silent"
(https://history.siggraph.org/?p=18349), and no source found names a composer for the later Growth
films. So the voice is not the film's but its year's: six-operator FM in the manner of Yamaha's DX7
(1983), on `toy_kit::voice::fm` (its facts and our readings in `docs/voices.md`). Nothing ties
Kawaguchi to the DX7. Played by the simulation, no recording used: the whole flock a held open fifth on
A whose loudness is the flock's nearness and whose brightness (every modulator's index, the mod wheel)
is how many birds are round the eye, placed where the flock is; each bird passing close one breathy
note of A pentatonic, placed where it passes; your bird's wingbeat a wooden pluck at the top of each
stroke. Drawn: the patches, the notes and how the simulation plays them.

## The Growth look (drawn, `src/growth.rs`)

A restyle in the manner of Yoichiro Kawaguchi's Growth films (1983–85), built from his own account of
the method: Y. Kawaguchi, "Organic surface generation with the morphogenesis model", Ars Electronica
1986 (meta-balls and meta-ellipsoids melted into one surface, the GROWTH recursion's growth ratios,
step and joints, per-part surface attributes, colour from a reflected texture-mapped ball). The ball
here is the real dusk from the sky table above, in bands; the flock is the same simulation.
