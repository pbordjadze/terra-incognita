# Kungu: critics

No fresh critic could be spawned from the builder's session (it has no tool to start another agent), so the
thread runs the critic rounds. Below are the builder's own notes from the renders, for that critic to read
after forming its own verdict, not before.

## Builder's notes (Dec 3, 2026), from the half-size and full-size renders

- Reads at first sight: a row of smoke-like columns over a lake, a woman with a basket on a pole in the
  shallows, a hearth and a mat of cakes. The columns are pen work (streaks along the flies' way, cross-hatch
  where thick, a broken outline), and the background boils because it is re-inked on every drawing.
- Gestures show within a second: a drag carries the basket and takes a bite out of the near column, a cake
  is added to the mat about once a sweep; a shake leans every column; the "Swarm in columns" switch turns
  them to haze in about five seconds; "Hatch together" thins them in five to ten; "Wind" stands them up.
- Left alone she sweeps by herself every eleven seconds, so the opening isn't only columns.
- Open: the far columns all look alike in width and lean; the harvester is drawn from behind and stiff
  (a McCay figure would have more weight); the sand under the hearth and mat is a large plain stipple; the
  near column and the far ones overlap at the horizon, so which is near reads from darkness only. The sound
  has only been judged by levels (about -16 to -18 LUFS; a touch, a sweep and a gust each lift it), never
  by ear.

## Round 1 (fresh critic, from the stills and film; the thread ran it)

Verdict: ship no.
- First seen: the columns already rising and leaning like smoke, the boil of re-scribbled hatching, the
  rice-paper page attractive at once. Then the harvester, a stiff geometric totem (wedge torso, square
  shoulders) of which only the pole moves; then the octagonal sun, which reads computer-drawn; then the frame
  number and crosses, and the round button.
- Weakest: the line is a uniform hairline vector stroke and the figures are clip-art geometry, so it reads as
  a filter of McCay, not McCay; the swarms carry the period, the harvester, sun, pot and mat don't.
- Change: draw the harvester and the sun in McCay's own hand, a pen line with weight and swell, and a body
  that leans, braces and follows through as the basket sweeps.
- Couldn't judge: the sound; the feel under a finger; the new moon isn't legible (a daytime sun: would dusk
  fit the research better?); whether the number and crosses read as period or as chrome (leans chrome).

What changed for round 2:
- The pen: every contour is now one movement of the nib through a smooth curve (`Pen::flow`), landing thin,
  swelling through its middle and lifting thin, with a fuller nib; rounds are one pen movement round, not
  polygons.
- The harvester is redrawn (`figure.rs`): seen from behind facing the lake, her gomesi's pointed sleeves, sash
  knotted at the hip, wrap; a body on springs that leans into the sweep and overshoots when it stops, the
  skirt swinging a beat behind, arms bent at the elbow on the pole. The basket goes where her pole can take
  it (3.6 m) and catches there, not at the fingertip.
- The sun is gone: it is evening, the sun down behind the viewer, the sky over the lake darkening from the
  top, ruled as McCay darkened skies. (The waxing moon a few days old sets in the west, behind the viewer,
  so it isn't drawn; the new moon stays in the rules' text.)
- The pot, stones, cakes and mat are lumpy hand rounds in the same pen; a canoe is pulled up on the sand
  (the empty stretch); the near column has its reflection on the water, so it reads as in front.
- The registration crosses and the number are smaller, thinner and in half-strength ink, guides for the
  camera rather than marks for the audience. (The round button is the frame's info mark, not the toy's.)
- The far columns differ now: each its own width, lean and churn; eight columns.

## Round 2 (fresh critic, from the stills and film; the thread ran it)

- Best: the columns lean, thicken and boil; swept, they bend into arches; a gust scatters them.
- Weakest: the harvester is still a rig. Her torso, skirt and head were the same in every frame across
  32 s; only her forearms and pole moved. Dots at the elbow and pole joint made her a jointed diagram,
  and her striped round head read as clip art. The crosses and the frame number still read as chrome.
  Smaller computer tells: evenly spaced hairline wave dashes, and a ruled sky.
- Change: redraw her whole body every frame as a pose drawing: she leans into the sweep, her weight
  shifts, her shoulders turn, and her skirt and head trail and settle. No joint dots, and a real head.
  Drop the crosses and number, or keep one small inked number. Vary the waves and the sky by hand.
- Also: some columns made letter shapes (an H, an A, a ring). She was read as "he".
- Couldn't judge: the sound, or the feel under a finger.

What changed for round 3:
- Her whole body is redrawn on every sheet from a pose (`figure.rs`):
  - Springs move her weight, lean, hips, shoulder turn, head and skirt. Each spring has its own speed
    and damping, so they lag one another: she leans in, her shoulders follow the basket, her head looks
    after it, and her skirt and sash ends trail behind and settle. Standing, her weight shifts slowly.
  - Each side of her is one stroke, from the sleeve through the waist and hips down to the gathered hem.
  - She wears the gomesi's raised, pointed sleeves, a high sash knotted at the hip with its ends
    swinging, and folds falling from the sash.
  - Her arms are limbs with two edges, full at the upper arm and slight at the wrist, closed by a fist.
    There are no joint dots.
  - Her head is a skull and nape under a tall headscarf. Its bulk is uneven, its folds are gathered
    into a knot, and the knot's two ends stand up. As she turns, her cheek and ear show.
- The registration crosses and the number are gone.
- The sky's ruling and the water's dashes are now set down by hand. Each pass has its own spacing,
  slope and pressure, and each dash is a curved stroke with a tremor (`Pen::flow` now jitters its
  points). Near the shore, crests come in all sizes, some leaning and a few gone over twice.
- Fewer letter shapes:
  - A new far column rises apart from the standing ones on screen, never within 7% of the view's width.
  - The basket's wake bends a column half as much.
  - A column's head spreads in tatters, a little downwind, so it doesn't close into a ring or a bar.
  - What's left open: a swept column can still bend into an arch for a moment, the effect the critic
    liked best.
- Warming now stops each slice after about 8 ms of work (`toy_kit::work_clock`). The chaos gate had
  failed one seed on this loaded machine.

## Round 3 (fresh critic, from the stills and film; the thread ran it). The last round.

- First seen, strong: there is action in the first second; the columns are real McCay smoke and shimmer.
  A sweep cuts a column in half and the top drifts off as its own cloud, the best moment. The gust reads
  at once, the beach reads as a real place, and the growing mat of cakes is a catch count drawn into
  the scene. Fixed since round 2: the crosses and number, the joint dots and the ball head; the gomesi
  and headwrap read.
- Weakest (not yet polish): on a hard sweep she tipped over in one piece, like a cardboard cutout
  pivoting at the ankles. Her hem lifted off the water at an angle and her torso didn't bend; only her
  arms and the pole moved.
- Change: make the sweep a body movement, not a tilt. Feet and hem stay planted, hips and torso bend
  and twist toward the stroke, the whole figure leans a few degrees at most, and the arms carry the
  pole. Keep the basket on screen at rest: the opening frame showed a pole running off the left edge
  with nothing on its end.
- Polish, if cheap: the reflection under the dark column was a ladder of evenly spaced ticks, and the
  sky's top band was still ruled lines. Cut-off column pieces sometimes curled into S, C and n shapes.

What changed:
- She bends instead of tipping:
  - Her hips sit over her feet and tip about 3° at most.
  - The bend comes above them, a little at the pelvis and the rest through the waist and shoulders.
  - Her shoulders twist toward the stroke, the stroke's side dropping.
  - Her hem lies level on the water and her skirt swings only a little.
- The basket's aim is held on the sheet, so the pole never runs off the page with its basket.
- The reflection is scribbled by hand: strokes of every length, off-centre, tilted and bowed, some in
  two pieces, with uneven gaps. The sky's top band now breaks everywhere, not only lower down.
- Puffs the basket's wake tears loose are left free of their column's pull for a few seconds. The air
  slows them, so a cut piece hangs and thins as its own cloud instead of curling back into a letter or
  streaking into a bar.

The call: done. This was the third round, and the thread closes the critic rounds here. Nothing the
round-3 critic named is left undone. A far column's head can still bend over for a moment.
