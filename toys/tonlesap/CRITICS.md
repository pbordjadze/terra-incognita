# Tonlé Sap: critics

The first notes are the maker's own (the building session could not start a critic). From round 1 on, a
fresh critic judged the stills and the start film only, not the code.

## Maker's notes (December 3, 2026)

Seen and fixed while building:
- The first composition (a near bank with one house filling the plate) did not read; now a house's
  platform looks across the water at a village on the far bank.
- The grain read as noise without colour; now each grain has a sharp taking filter and a viewing dye,
  40% of the light spreads over its neighbours, and the grains are smaller.
- The resting exposure smeared everything; it is now 0.45 s at rest and lengthens to 5 s on a still hold.
- The lower water was empty; rafts now crowd nearer the camera.

Left open:
- The houses and palms are schematic up close: a plate held at arm's length reads, a zoomed still less so.
- During a hold while the months move, the smear runs diagonally as the level and the light move together.
- At slack water (early June, early October) the river is nearly still and the water can look empty.
- The plate depends on how often it is drawn (an exposure is a share of the time since the last draw), so
  the headless tap check calls the toy nondeterministic and its taps "may have done nothing": warnings only.
- The grains are enlarged on purpose (real ones were a hundredth of a millimetre); a critic may want them
  finer, or coarser.
- No fresh reader checked the text either.

## Round 1 (December 3, 2026): fresh critic, from the stills and the start film

Verdict, in short:
- The first seconds work: a torn-edged plate, stilt houses, palms, sampans, green rafts smeared as they pass.
- By 2–5 s the rafts leave and the water empties to flat khaki; by about 5 s it is a still picture of mud.
- The whole frame, sky too, is under even fine RGB noise, and beneath it blocky low-poly forms (box
  houses, spiky-ball palms on square trunks, square posts): a cheap 3D scene under a noise filter, not an
  Autochrome.
- Weakest, the plate's look: real Autochromes show clumped red-orange, green and violet grains and a warm,
  glowing palette with soft but solid forms; here the grain is uniform static and the palette murky. The
  monsoon and hold stills are mostly brown blur. The no-monsoon still is the best.
- Change: make it look like a real Autochrome; forms legible, not low-poly; the long exposure blurring only
  what moves; the flood season a rich picture; something always flowing in view.
- Nothing says which way is upstream, so the reversal can't be read.
- Couldn't judge the sound (its mean was about -22 dB: check loudness near -16 LUFS) or the gestures.
- Frame cost of 147 ms median on lavapipe is high: compare with an existing toy the same way, and keep the
  grain pass cheap.

What changed:
- Grains: each dye has its own slow field of where it gathered, so one colour clumps a few grains across;
  70% of a grain's light spreads to its neighbours, so the clumps, not single grains, are what reads.
  Viewing dyes more saturated, the scene's colours lifted 1.85 times, the sky bluer and its monsoon
  clouds lit white on top.
- Forms: coconut palms with curved, tapering, ringed trunks and arching fronds; tree crowns lit on top and
  dark beneath, with a rounded canopy edge; round, shaded stilts darker where the floods soaked them.
- Water: far more mirror than silt (the sky, the bank and the houses reflected), single plants of water
  hyacinth scattered everywhere and riding the current, and rafts that never wait out of sight: they come
  back just past the edge, each keeping to its own band of distance so the near water stays full, and only
  where the plate shows water (the water falling had left them below the plate's foot: that was the empty
  river).
- Long exposure: while the shutter is held the year all but waits, so the plate smears what the current
  carries, not the season's rise; the stilts and the sitting man stay sharp.
- Which way: a gap in the trees downstream shows the palace's spire on the horizon toward Phnom Penh, the
  mooring poles cut wakes that trail downstream, and the rules' answer names the spire.
- Sound: loudness raised about 1.7 dB; the start plan is now -16.1 LUFS integrated.
- Frame cost: the emulsion is worked once a light pixel for the three dyes (`develop.wgsl`) and the
  screen-sized pass only looks it up. Benched against two existing toys on the same box (`src/bin/bench.rs`):
  Tonlé Sap 96 and 111 ms median, Uyuni 133 and 138, Mosquito Bay 140 and 145.

Left open for round 2: the slicks still read as fine horizontal dashes in the far water; the palms' fronds
are a little combed; the wakes are faint at a slow current.

## Round 2 (December 3, 2026): fresh critic, from the stills and the start film

Verdict, in short:
- Better: the palette (lavender sky, real greens, lilac-beige water), motion from the first second, and the
  flood read from the stilts: the dry still against the flooded one is the best thing in the toy.
- Softened but back: still a low-poly scene under colour (blocky jungle edge, cardboard houses, flat
  fronds), and the grain one fine even speckle over the whole frame: the clumps don't resolve at a phone's
  size. Make the clumping visible at that size, with dark gaps, and uneven across the plate.
- Weakest: you can't see the river turn. The water is a flat sheet with no current lines to follow; rafts
  sit or slide a little. The hold still and the late frames are a brown-green smear. The two banded poles
  running the full height look pinned to the screen: remove or move them.
- Change: make the current visible with a direction (streaks of rafts and foam, sampans riding it, one
  way in the flood months and the other after October); a long hold should record the flow as directional
  streaks with the houses sharp; the film should include the October turn.
- Couldn't judge the sound, tap or drag. Ship: no.

What changed:
- The poles are gone, and their wakes with them.
- The current: everything afloat is shown drifting 1.6 times the water's speed, so rafts and
  single plants cross the plate in seconds; lines of foam and chaff ride it; the sampans row only gently
  and are carried. All of it goes left in the flood months and right after the turn.
- The film: the toy now opens on September 9, so the start film turns about six seconds in and drains for
  ten.
- Grain: 1.3 pt grains, each dye gathered in clumps several grains across, the mix poorer in some places
  than others, darker lampblack gaps, 60% spread; brighter overall to make up for the lampblack.
- Forms: each house shows its shaded side wall and the roof's hip over it, toward the middle of the view;
  a paler second line of trees behind breaks the jungle's edge.
- The hold: its longest exposure is now 3 s, so what the current carries draws out into streaks without
  washing the water out; smaller rafts near the camera.

Left open (the last round before the call): in a still the streaks show the flow's line but not plainly
its direction (the film does); the houses are still simple boxes up close; the grain at a phone's size is
now heavy, a choice to make clumps visible.

## Round 3 (December 3, 2026): fresh critic, from the stills and the start film

Verdict, in short:
- Fixed: the poles; the grain is coloured orange, green and violet; the turn is in the film (the stilts
  lengthen as the water drops, the green drifts left, then streaks back). Dry against flood is still the
  best thing.
- Weakest, structural: the turn reads as "the plants moved", not "the river reversed", to anyone not told.
  The picture still hides the place: the grain the same everywhere (the sky pure speckle), low-poly forms
  (three identical huts, checkered fronds, a cut-out tree line), the near raft in the first frame reads as
  an out-of-focus bush covering the lower third, the hold frame still a smear, and three black specks at
  the same pixels in every frame read as dirt on the phone's glass.
- Change: many small hyacinth rafts and a sampan in the middle distance, all drifting one way, slowing,
  stopping and going back at the turn, with streaks that have a sharp head and a fading tail; the
  no-monsoon frame's clarity for the default view; grain finer in smooth bright areas, clumpy in the middle
  tones; huts and palms each their own; no near-field bush.

The call: the phenomenon still isn't legible, so the thread lifted the three-round cap once: one more
build, then a fourth critic.

What changed:
- Rafts: small (0.35–0.8 of the old size scale), kept to the middle distance (12–58 m), each with a pale
  spike of flowers, the brightest thing on the water, so a moving raft leaves a streak with its head bright
  and its tail fading; nothing afloat comes near enough to fill the plate's foot. Fewer, smaller single
  plants; calmer water (less ripple, fainter slicks and foam) and crisper reflections.
- Grain: in the bright, smooth parts the light spread over a grain's neighbours rises toward 88% and the
  lampblack gaps lighten, so the sky is fine and the middle tones keep their clumps.
- The dust specks are gone.
- Houses: four sizes and floor heights, and four roofs: a thatch hip, a woven palm gable end facing the
  river, a tin lean-to, and a tall thatch with a veranda roof below. Palms: each its own number of fronds,
  droop and lean, a frond broken and hanging on some, leaflets slanting back and ragged instead of a comb.

Left open: the reversal is still shown only by what drifts (no arrow or label, by design); the tree line
is still a flat band behind the houses.

## Round 4 (December 3, 2026): fresh critic, from the stills and the start film

Verdict: not yet. The turn still doesn't read: the rafts leave, the water sits empty from about 5 to 8 s,
then green blobs arrive, which looks like "plants left, others arrived". The strongest cue is the water
dropping and the stilts lengthening. The flower heads don't show as streaks, even at full size. Ranked
fixes: keep a raft on screen through the turn; small bright violet-white flower points that streak with a
sharp head; make the water level the headline with a wet high-water band on the stilts, and a cue to which
way the lake lies; monsoon frames closer to the dry one (deeper greens, violet sky and shadows, more
contrast, less beige fog); a hold that keeps the houses sharp; lit crowns to break the flat tree line.

What changed in the last build:
- Through the turn: when the current is weak a raft just gone past the edge is kept (it comes back past
  the same houses once the river turns) and a new one comes in already inside the plate; a simulation of
  the start film keeps thirteen or more rafts in view at every second through the turn. Rafts come nearer
  (7–45 m), still small.
- Each flower is a small point far brighter than the leaves, so the plate draws a streak with its head
  sharp and bright and its tail fading.
- The stilts (and the bank's mud) are soaked dark below the year's high-water mark, with a pale scum
  line at the mark: as the lake drains, the dark band stands above the falling water. The rules' answer now
  says the backward river runs left, away from the palace spire, and to watch the stilts.
- Monsoon colour: less haze, a more violet sky, a steeper emulsion curve for contrast; lit tops on the
  far tree line.
- The hold already keeps the houses sharp: the year waits while it is held.

Called after 4 rounds; the owner judges. Left open: whether the turn reads to someone not told, and the
lower water near the plate's foot is sparse in the flood months.
