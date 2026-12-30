# Erebus: critics' log

Each round a fresh critic judges the toy from full-size frames and films only (not the code), with the
verdicts before it. Under each verdict, what the maker changed. The builder cannot start critics itself:
the batch's thread runs them and sends the verdicts back.

## Round 1 (Dec 3)

Verdict: not ready to ship. The idea and the motion work, and the summit flares in the first second. But
the look read as a depth-of-field blur over shapes made of circles, not Stenhouse's hard-edged backlit
mattes. The caves read as glowing pods floating under the ice, the bottom third was an empty band, the
steam looked like grey marbles, and a falling tower seemed to shrink into spray. The peak was at -0.2 dB.

Ranked fixes: (1) every layer crisp cut card, lit from behind, glowing only at its rims and thin parts;
(2) caves as hollows in one ice mass, with no orange bars; (3) fill the bottom third; (4) steam as soft
vapour; (5) make a fall a visible topple or break.

What the maker did:
1. Every piece is now opaque cut card, sharp to the lens, with light only along its rims (the sun's side
   gold, the sky's side cold) and through the thin roofs of the caves. The bokeh is gone. The sky is
   drawn as one band a stroke, so no seams run down it. The summit's gullies stop short of its skyline.
2. The caves are hollows cut in the ice the towers stand on. Each has a domed roof in lobes, hoarfrost
   hanging from it, and a throat up to its tower. The orange bars are now a warm floor with the vent's
   mouth glowing on it.
3. The cut goes on down through the ice into the volcano's rock, where a dyke of magma rises and splits
   into the vents' cracks. The magma lies at the foot of the frame.
4. The steam is drawn as feathered strands pulled out along the way it moves, lit gold toward the sun.
5. A falling tower tips over from its base, snaps into chunks that tumble and skitter on the snow, and
   lies there as lit pieces until the drift covers them.
Sound: a peak limiter at -4 dBFS. The start film now peaks at -3.4 dB, with a mean of -21.3 dB.
Layers are closer in shade, so a tower reads as one piece of ice rather than a stack of plates.

## Round 2 (Dec 28)

Verdict: not ready to ship, but close; the caves are what's left. A dark volcano lit from behind by a low
sun, the summit flaring in the first second; three blue towers breathing steam; the magma vein below; the
burst is the best part (a tower tips over rigidly, then breaks into chunks). Weakest: each cave read as a
black jellyfish or mushroom cap hanging under its tower on a stick, not a hollow in the ice, and when four
vents crowded (the hold film) the domes overlapped like bubbles; the towers stood in a near-symmetric row,
so the scene felt staged. The credit (Bob Stenhouse, *The Frog, the Dog and the Devil*, 1986) to keep,
every mention agreeing.

Ranked fixes: (1) cut the caves into one ice mass: shared walls, the tower's foot opening straight into the
roof, no post; (2) vary where the towers stand and how they lean; (3) make each tower one piece of ice,
not stacked slats; (4) drop or soften the sky's long thin arcs; (5) fewer falls: about four in 24 s made a
slow process a demolition loop. Also: what GPU memory the toy holds once it is left.

What the maker did:
1. The caves are one hollow: wherever any vent's heat reaches, the ice is cut away, so caves that meet run
   into one hall, and where two vaults meet the ice between them hangs down as their shared wall. Each
   vault is broad and flattened, its crown a third of a metre under the snow, and over its vent it rises
   in one curve straight into the hole under the tower's foot, as wide as the tower's inside: no throat, no
   post. The floor rises to meet the roof at the ends, so a cave ends rounded, not in a skirt's point. The
   inside is the dark of the far ice wall, warmer by each vent, not black; the hoarfrost is a short fine
   fringe on the roof, not hanging strands.
2. The towers stand where a field puts them, not in a row: a squat one and a young one close together
   under the sun, their caves one hall, and a tall one apart. Each leans its own way (3 to 10 degrees,
   wandering as it grows, a little more downwind) and goes over the way it leans. Five farther towers stand
   out on the plateau, small, unevenly spaced, each with a thread of steam, so the three near ones are part
   of a field. The towers are a little narrower, so neighbours crowd less.
3. Each tower is one card: one shade for the whole column (lighter toward the top, the new rime paling over
   its last nine layers), its sides run smooth from layer to layer instead of a round end at each, and its
   lit rim, thin-wall glow and cold rim run along the whole height. The ledge line on every layer is gone;
   two faint flutes run down the face instead. A pale vertical bar that stood off each leaning tower (its
   glow, drawn straight up from the foot) now follows the wall.
4. The sky's thin cloud arcs are gone.
5. The towers grow at three-fifths the speed (a layer about a second), so left alone one tower falls early
   in the opening film and one or two in 24 s (a test holds it to that on three seeds).
GPU once left: `tests/left.rs` opens the toy at 1179 x 2556, plays and draws it, lets it go and reads the
GPU's live bytes: 12.0 MB before (the target), 35.1 MB open (23 MB of it the float negative), 12.0 MB once
left. It keeps nothing, and no static holds any of its state.

## Round 3 (Dec 30)

Verdict: ship: yes; Paul could show it without a caveat. Weakest: the ice caves still read as a flat black
slab hanging under the snow with a dotted orange bottom edge (a tabletop's or lily pad's underside, not a
hollow lit inside the ice); under the tall tower, still a separate black dome on a short neck.

Ranked fixes: (1) give the caves inner light, the ice's blue glowing through the thin roof and the vents'
warm light on the walls, so the hollow reads as space; soften or drop the dotted orange floor rim;
(2) under a held finger, new towers came up evenly in a row (four same-height towers shoulder to shoulder
at 13.5 s): a new vent should push its neighbours apart or come up shorter; (3) the mountain's diagonal
gully strokes read as scratchy lines over the card: fewer and quieter; (4) the fallen chunks looked like
blue pills with white bars: make them read as ice. Also the hold film peaked at -2.6 dB, over the
-4 dBFS target.

What the maker did:
1. The hollow is shaded down its height, still cut card, a band at a time so the shading stays inside
   the cut: the ice's blue glowing down from the roof (most where the roof is thin) into the far wall's
   dark, and each vent's warm light thrown across the floor and up the walls near it, fading into the
   hall. The dotted orange floor rim is gone; the roof's pale edge is now opaque card, so it runs on
   without beads. The roof flares more gently up into each tower's foot, so the hollow under the tall
   tower is a bell in the ice, not a dome on a neck.
2. A vent that opens crowded among towers gets less of the heat: it builds slower (to about a third of
   the rate at the hold film's gap) and goes over shorter, and the towers within 4 m of it lean away from
   it as they grow on. At 13.5 s the held finger's tower stands about half as tall as its neighbours.
3. The gullies are about half as many, nearer the rock's shade, and run straighter.
4. A fallen chunk is a block of broken ice: five corners, straight cut edges, faceted, the facet turned
   up toward the sun pale with a lit edge. The pill and its white bars are gone.
Sound: the limiter's ceiling is down to -5.5 dBFS, so the films peak under -4 dB after encoding.

This was the last round: the critic said ship, and the loop closes here.
