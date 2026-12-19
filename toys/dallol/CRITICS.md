# Dallol: critic log

No fresh critic could be spawned from the builder's session (it has no way to start a helper), so these
are the maker's own notes from the rendered evidence (every plan played at full size, the start filmed
with its sound). The thread runs the fresh critics.

## Maker's notes · 2026-12-03 · build backlog-dallol

First: a Spectrum screen centred on black, a dawn sky in dithered bands (black, blue, magenta, red,
yellow), a salt caravan walking the horizon past the sun, a brown dome with a bright skin of green,
yellow and white, three white chimneys, the border striping blue each time the beeper plays.

Fixed while building:
- chimneys first grew as green bushes (salt falling out of every falling drop); now the walls rise
  with the brine at the pipe's top, and falling brine hardly drops its salt;
- the whole dome rusted to one brown within a minute; buried salt now stops rusting (its oxygen
  only comes from the air), and the old strata are dark bands, so the live skin stands out;
- a held spring dried up at its head instead of boiling; held, it never dries, and at the boil it
  jets for a second, its drops plotted in ink so they clash with the sky's cells;
- the guide climbed pillars; he stops at a chimney or anything taller than a terrace step;
- the loading drew over the old screen and looked like nothing; LOAD now clears to white paper
  first, so the SCREEN$ arrives in black on white in the interleaved order, then its colours.

Left open (for the critics):
- the picture is a 4:3 screen on a tall phone: about a third of the glass, the rest border; the
  border is honest but mostly black when nothing plays;
- at phone scale the springs' small motions (bubbles, brine running) are a few pixels; the chimneys,
  caravan, geyser and colour changes carry it;
- "Salt falls out as it cools" off shows only slowly (the chimneys stop rising, brine runs off);
- no one has heard the beeper on a phone.

## Round 1 · 2026-12-03 05:43 ET · build 02f137fb · critic (fresh, from the thread)

First: the Spectrum picture in the middle third of a black phone; the dithered dawn and the caravan read at
once; solid blue below the horizon reads as sea; the dome a stepped brown dither pyramid, its colours thin
strips on top that barely move; with almost every beep, blue/black stripes strobe across most of the phone.
Sound reads authentic. | Weakest: the beeper-driven border on a tall phone reads as a glitch; the loading
still (flat grey, faint shapes) reads as a crash; the phenomenon too small, the blue ground says ocean. |
Change: the colour terraces as the picture, the ground pale salt; full-screen stripes for loading only, a
quiet steady border between; loading as a Spectrum loading (stripes, the bitmap's thirds, then colours);
consider using more of the tall phone. | Couldn't judge: touch feel; the geyser (a small green spray);
clash/FLASH in motion; whether colours age. | Ship: no

Maker's answer: taken.
- Border: black and still except while the tape loads; the beeper no longer stripes it.
- The picture fills the glass's width (a whole number of pixels a pixel only when that loses under a
  tenth), so the border is the calm black above and below.
- The section starts higher (horizon 48, sky six rows) so the dome is two thirds of the picture; its
  buried terraces show in layers of the colours they had (mostly yellow, green bands, each layer's top
  rusted orange), more even terrace steps holding pools 5 px deep, green near the top to yellow lower,
  behind red rims; no brown core.
- The ground round the dome is the pale salt plain (white paper, yellow ridge dashes), no blue anywhere
  below the horizon; spray over it turns green so it still shows.
- Loading: the cleared screen shows "Program: dallol" / "Bytes: dallol" in the toy's own letters, a shorter
  pilot, the stripes, the bitmap arriving a third at a time, then the colours.
- Geyser: half again as many drops, faster (it now climbs into the sky), drawn two pixels long.

## Round 2 · 2026-12-03 06:16 ET · build 4f8d87a1 · critic (fresh, from the thread)

First: border strobing, sea-blue ground and the loading are fixed; it reads as a real Spectrum done properly,
sky and caravan still lovely. | Weakest (not polish): it doesn't look like Dallol: a bright yellow symmetric
triangular hill with green zig-zag contour stripes, a striped pyramid or cake; no orange or brown band; the
chimneys tiny stubs on the skyline; the geyser a faint green puff; nothing visibly happens in the first
second. | Change: lay the field out flat and wide from a low angle; broad terrace steps with pools that fill
and run; colours ageing outward white to brown, bright fresh and dim rusted; a tap's brine visibly spreading
and changing colour; the held geyser a tall white-and-green plume with a hiss; one spring going on its own
from the first second, building; chimneys large enough to read; compose for the tall glass (or a border
that belongs to the scene). | Couldn't judge: sound; the guide walking; a tap opening a spring; FLASH. |
Ship: no

Maker's answer: taken; the field is rebuilt rather than retuned (the side section could not show pools from
above).
- The field is now a grid of cells (salt height, brine depth, their ages) seen from a low angle (`view.rs`),
  drawn column by column near to far: a low wide dome on the plain, terraces stepping down with rimmed
  pools, brine running from the springs from pool to pool, salt laid where it evaporates and where it runs
  thin and hot over a lip.
- Colours age outward: white and green pools at the top, yellow, then orange and red rims at the foot,
  brown as it ages on; tops bright, the faces turned from the sky (risers, chimney flanks) not bright.
- One spring has just opened at the start and runs strong for its first seconds, its egg-shaped chimney
  rising; chimneys are seven cells across and up to nine units high.
- The held geyser is a plume of 2×2 drops up into the sky, white rising (green over the pale plain),
  green falling, with the existing noise burst.
- The border is still and split by raster line: blue lines thinning into black above (the night going
  on), red lines over black below (the old salt), stripes only while loading. The picture stays 256×192.
- The guide walks the field in two dimensions where the finger drags (seen moving in the walk plan); a
  tap opens a spring where it lands (seen in the open plan).

## Round 3 · 2026-12-03 06:45 ET · build d21b2645 · critic (fresh, from the thread)

Good: still a real Spectrum; dawn sky and caravan the best part; sound from the first second; the geyser a
tall green column. The loading still (a flat black-and-white crust of rimmed shapes) reads more like Dallol
than the colour field: a clue. | Weakest (the subject, not polish): the field is a domed lozenge on a pale
plain (a jelly mould, a pizza), not a low pan of pools; inside, dithered attribute cells make blocky
green/yellow/red mush with no single pool, rim or chimney to pick out; in 12 s only the caravan and a sparkle
move; the picture is a middle-third band. | Change: camera down and in, the salt flat filling the lower
screen edge to edge, no dome silhouette, horizon high; discrete pools, one solid colour each, white salt rims,
chimneys distinct white/yellow cones, colours stepping outward green/white → yellow → orange → red → brown;
something visibly forming in the first second near the camera; fill the tall phone. | Ship: no

The thread's call: the subject still isn't met after three rounds, so the cap is lifted once (as Batumi's
was): one more build, then a fourth critic.

Maker's answer: taken.
- The screen is 256×512 (the display file's layout carried on for eight blocks of 64 lines; said in
  SOURCES.md), as tall as the glass, sides cropped by up to a twentieth; the border shows only as a thin
  band, if at all.
- The camera is down and close: the horizon at row 136, the pan of pools from the bottom edge to the pale
  plain under it, edge to edge; past the grid's far edge the same terraces run on unchanged (`land::ground`).
- Pools are a scatter of points with white rims where two meet (a bent Voronoi pattern). Each pool is one
  solid colour, its brine's mean age, with no dither anywhere in the field: green by the springs, then yellow,
  ochre (yellow without BRIGHT), red and brown (red without BRIGHT). The Spectrum has no orange.
- Rims stand above both pools they part, and the grid's edges meet the terraces beyond, so pools hold.
- Chimneys are steeper and taller (up to 10 units), white with grey flanks away from the sun, yellow when
  old. They read as white pillars, more than as cones.
- A spring opens near the camera in a dry pool at the start and fills it green within the first second,
  its chimney rising beside it.
- The geyser's plume is narrower: a column.

## Round 4 · 2026-12-03 · build bb846e47 · critic (fresh, from the thread)

"The strongest round so far": close and presentable. Fixed: a field of separate pools to the horizon in
perspective; fills the phone; a real Spectrum dawn with stars, sun and caravan; action by 0.3 s (a spring
opens and spreads green, a geyser of specks); the beeper busy, then sparse. | Weakest (the phenomenon):
colour ageing reads as random patches, a paint-by-numbers jigsaw of yellow, olive and red with no new versus
old; red beside fresh springs and in the foreground; the far field a solid red band; no rims (flat polygons
with white cracks), no terrace steps, no chimneys visible; the grey band under the horizon dead. | Change:
age radial round each spring, a green/white core with a small white chimney, rings stepping out yellow,
ochre, red, brown, dead edges far from any spring; each pool's edge a one-cell white lip, lighter on its
near side, so terraces read as steps; a tap visibly starts a ring cycle that ages outward; the field up to
the caravan's feet, or distant chimneys and old mounds in the grey band.

The thread's call: after this fix Dallol is done, with no further critic.

Maker's answer: taken.
- Colour is radial. Each pool's colour comes from its distance to the nearest spring whose brine has
  reached it: green core, then yellow, ochre, red. A spring's reach grows at 2 cells a second, so a tap's
  rings spread out over about ten seconds.
- Beyond the red ring a pool is dead: mostly brown (red without BRIGHT), some ochre, a few black. Dry
  crusts follow the same rings in the salt's colours.
- Rims are 0.8 units high (was 0.45), white lips over grey risers facing you. Pools step down 0.045 a cell
  away from the middle, so the terraces read as steps.
- The field runs almost to the horizon: the pale band is now about 17 rows under the caravan, not about
  55. Old yellow mounds stand in one pool in twelve far from the springs.
- Dead chimneys are old and yellow. The springs' chimneys are white with grey shade; they still read
  more as pillars than as cones.
- The near spring opens 2 s into its life, so its core is already green at the start.
