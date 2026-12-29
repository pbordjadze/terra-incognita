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
