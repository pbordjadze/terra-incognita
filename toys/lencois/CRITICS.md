# Lençóis: critics' log

Each round a fresh critic judges the toy from full-size frames and films only (not the code), with the
verdicts before it. Under each verdict, what the maker changed.

The builder could not start critic agents of its own; the batch's thread runs the rounds from the evidence
in the project files (`toy-batch-ten/lencois/`) and logs them here.

## Round 1 (run by the thread)

Verdict: it moves from the first second, but it read as a tidy grey diagram whose period look came from an
overlay. Five fixes, ranked: the process, not a filter (varied, boiling ink; hand-painted washes; clouds
each their own; no fixed scratch); the story played out (dry sand and eggs first, fleas hatching as the
water reaches them, the traíra asleep till later); values pushed (white dunes, black lagoons, mid-grey sky);
the cutaway (no flat line at the water's level, the clay drawn under the lagoon); no empty band at the foot.

Changed: the pen inks a long line in several overlapping strokes, each pressed and lifted, of its own weight,
falling differently on every drawing; water, wet sand, sky, sand and clay are laid in rows of brush strokes
fixed in the world, each a little lighter or darker, the water darker with depth (no stepped bands); each
cloud has its own number of puffs, height, breadth and lean; the print's scratch and splices are gone, the
dust rarer, the grain lighter. The year opens in January on a dry hollow with the eggs in the sand and the
traíra asleep in the clay (eye shut, breathing, a bubble rising once there is water over it); it wakes only
when the lagoon is three units deep. The paints were re-chosen for the stock: near-white dunes, near-black
water, a mid-grey sky. The profile was redrawn so both near dunes stand tall either side of the lagoon, the
river's channel narrow between the saddle and the right dune; the nearest far row runs down behind them;
the clay is a bed under the dunes that dips under the hollow as its lining, and the screen's foot is in it.
The drying lagoon's mud now cracks into curling plates in the dry season. New plans: `year.json` (the whole
year, a frame every quarter second) and a 30 s `start.json`. The wet sand round the lagoon is laid in three glazes, palest and widest first, so it fades into the dry sand
with no one edge; the clouds' puffs are filled and outlined finely enough that their outlines show no steps.

Round 2's evidence: `toy-batch-ten/lencois/r2/` (the start film, the year's time-lapse, the pitch and four stills).

## Round 2 (run by the thread)

Verdict: strong graphic punch (near-white dunes, black lagoon, grey sky, rain from the first frame; the lagoon
fills; wide-eyed fleas), but not ready: it doesn't read as Lençóis, and the dune field never comes alive. The
geometry was a diagram of a funnel (tall needle dunes, a spike in the middle, a V-shaped well on the right),
not a wide rolling white sea; the clouds compass circles. Weakest: the far field's black ovals looked pasted
on and stayed the same all year, so the place's phenomenon, thousands of pools rising together, didn't
happen. Fixes ranked: the far pools fill and dry with the season, shaped by the dunes; dunes broad and low,
the lagoon a wide shallow sheet, no needle or funnel pocket; the ink live from drawing to drawing and the
clouds by hand; vary the eggs (one sprite strung like rivets); the artefacts (lighter stepped columns beside
the lagoon, fine horizontal streaks on the dunes like video banding, the clay-off cracks like a glitch, the
foot a heavy dark strip). Words: the artist's name everywhere the same; the colour drawings and the twelve
years checked against SOURCES.md, what isn't sourced cut.

Changed: the dune field is rows of broad, low dunes standing apart (`field.rs`), and its pools are cels drawn
each drawing: each lies in a dip of the crest in front, its far shore the water's level, filling from the
lowest floors first, spreading along its dip and brimming into the next, following the near lagoon a little
behind, and leaving darker wet sand as it falls that dries back through the dry season; by December the
field is dry. The near hollow is a broad low dune, a wide flat floor and a low saddle, the river a broad
channel running off the screen's edge; the clay is lighter and only a band at the foot. The pen's hand
wanders about twice as far, so each drawing's line differs; each cloud puff is drawn round by hand, never a
circle, its belly flat. Each egg has its own size, length, lie and shade, one or two eggs showing, lying in
drifts at different depths. The artefacts had two causes, both fixed: the brush premultiplied its paint and
the painter did again, so every half-opaque stroke printed darker than its paint (the streaks and the stepped
columns); and a wash's strokes overhung their shape's level edges. The wet sand is one glaze that fades to
the dry sand with no edge; a fill's edge is traced so a slope shows no steps; the sky is one sheet (its seam
showed). The clay-off cracks wander, fork and thin as they go down, each its own. Words: the name agrees
everywhere (Anélio Latini Filho, `lib.rs`, `SOURCES.md`, `docs/voices.md`); "the original drawings were in
color" and "Twelve years after collection, ephippia ... still yield abundant specimens" are both quoted in
`SOURCES.md`; the eggs' label now says what the paper says (mud gathered from the pools, wetted twelve years
later), the sound's exhibit is "Jabuti" as the sources name it (not "Chorinho Jabuti"), the six years are
"nearly six", and the place's subtitle is the sources' own (white dunes and rain lagoons in Maranhão) instead
of an unsourced "east of São Luís".

Round 3's evidence: `toy-batch-ten/lencois/r3/` (the same set: the start film, the year's time-lapse, the
pitch and four stills; the films 1080 wide).

## Round 3 (run by the thread)

Verdict: now it is the place and it is happening; the far pools filling row by row is the best thing here.
Ship: no, but only just; with fixes 1-2 (small), yes. Fixes ranked: (1) smooth the stair-stepped light lining
edge where the lagoon meets the clay; (2) keep each cloud's grey belly inside its puffs (a flat grey ellipse
poked out like a pasted disc); (3) give the far ridges' lines and shadow strokes the near line's slight boil;
(4) vary the far pools' shores (all one black half-moon) or glaze wet sand around them; (5) words: the rules
said "fish swim in" from rivers, but the star is a traíra waking from the clay; "Maranhão, Brazil" appeared in
both the place label's title and subtitle; check the composer credit against SOURCES.md.

Changed: (1) had two causes, both fixed: the wet sand's glaze ran a little into the clay and its strokes'
round ends left teeth along the clay's top, so the clay's top is now laid again over the wet sand (its paint
and its line, inked anew each drawing); and under the water the glaze stopped short of the floor, leaving a
pale stepped strip of dry sand under the lagoon, so it now reaches the floor. (2) The belly ellipse is gone:
each puff is grey and its white laid over its top, so the grey lies inside the puffs' outline. (3) The far
crests' lines are cels now, inked each drawing where no nearer dune stands in front, so they boil as the near
line does; the lee shadow strokes stay painted once (as cels they would paint over the nearer rows). (4) Each
far pool has wet sand at its shore, its own breadth and wavering, above the water or, where the water reaches
the far crest, as a strip under the crest, so the pools' tops are no longer one flat line; a row's wet sand is
laid before its water so no pool's sand lies over its neighbour's. (5) The rules now say "A traíra sleeps out
the dry months buried in the mud and wakes when the water comes back. At the height of the rains, the river
brings small fish in." (the Wikipedia line on the wolf fish in SOURCES.md); the place label is "Lençóis
Maranhenses, Brazil" over "A national park of white dunes and rain lagoons in Maranhão"; "Elio Latini" is
SOURCES.md's (Guerrini: *Jabuti* by Elio Latini, Anélio's brother), unchanged.

Closed: this was the third round (the loop's limit). Final evidence: `toy-batch-ten/lencois/final/`.
