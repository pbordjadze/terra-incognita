# Basilisk: critics

The maker's own reading first, from the film only; the thread's fresh critics follow, one round each.

## Round 0, the maker's own (Dec 28, 2026), from start.mp4's first full-size render

Watched as a critic would, the film only. What works: it opens with the lizard already running, the
slap-and-pocket under each foot reads, the egret's stab at the start says why it runs, the go ends in a
pull-back that shows the whole run as a line of foam and petals with the flag at the furthest, and the
marimba answers every tap. What is weakest:

1. **The opening frame was an empty bank** (a bug: the opening's clock shift missed the go's start, so the
   camera waited on the bank while the lizard ran out of shot for the first seconds). Fixed: the lizard is
   in the first frame.
2. **The picture is a thin strip**: half the glass is bare paper with leaves, the lizard a third of the
   width. Fixed once: the camera closer (0.40 m across, from 0.46) and the water a little lower, so the
   puppet is larger and the bed's pebbles come into the frame and show its speed.

Still open, for the critics: the run's pose cycle is the same at every speed; the sweet step's answer is a
bigger splash and a yellow petal, no more; the wide shot leaves much empty blue.

## Round 1, a fresh critic (Dec 28, 2026): ship no

The verdict: warm cut paper and a pleasant lizard, but the game can't be seen. The lizard runs in place
at the left edge, tail cut, with no far bank; an on-time step and a sloppy one leave the same splash; the
two feet look alike; the distance appears only in a sudden cut to a wide shot whose lizard and flag are
a few pixels (and whose bed, bank and deep band read as stray shapes). The top 45% is empty paper; it
moves like smooth vector, not stop motion; three lines of words clunky; a hiss under the sound.

Fixed, weakest first:
1. **The crossing in view the whole time** (`strip.rs`): a panel of cream card in an ink border hung on
   two threads in the empty sky, a comic strip's panel, with the creek bank to bank, a stake a metre,
   the lizard's own card riding it, the trail in its steps' colours (yellow sweet, white full, grey a
   slap alone, dark a foot caught) and the red flag at the furthest, dropped in when a go passes it.
2. **The hit lands** (`hits.rs`, `lib.rs`): the puppet moves on twos and a step is shot the frame it
   lands; a sweet step's exposure is held three frames (five on every fifth in a row) and throws a
   star of yellow card petals in an ink edge with the splash's white crown, bigger as the streak
   grows, and its own sound at once (a drop's rising plip over the bar). A full step leaves a ring, a
   slap alone a flat grey spray and a dry knock. A miss is comic: the caught foot is held down behind,
   the body pitches, the eye goes wide and drops of sweat fly, dark rings swirl in, and the mallets
   land on a sour pair under the glug.
3. **Timing readable on the water**: the pocket's rim shows gold at its widest, the cue for the next
   foot; the feet are painted orange (left) and lime (right), and the rules say so.
4. **The wide shot gone**: the crane now eases back 1.7× over the sinking, the trail and the world's
   flag (smaller); the creek has its earth under a shallower bed, so no stray band or half-disc.
   The camera is closer (0.36 m) and centred on the puppet.
5. **Words**: the rules' first line, the flag's line ("marks your furthest run"), a line on the feet
   and the gold rim, the place's label (no brochure). "The rules are above." is the last line.
6. **Sound**: the optical track's hiss cut to under a third, its top lowered.

Left: the tail still leaves the frame at the left when the body leans (it is long and the camera
close; a smaller puppet would cost the lizard's size, which the critic also asked for). Sweet steps
in a row make a star on nearly every frame in the scripted go; a player who is less even sees fewer.

## Round 2, a fresh critic (Dec 29, 2026): ship no

The verdict: round 1's fixes landed (the far bank and progress on the strip, the two feet's colours, the
gold rim, the sinking miss, no jump cut, the words). Weakest now: the sweet step's starburst, a jagged
black-edged POW, the most generic-mobile-game mark in the piece, not paper puppetry, and it covered the
feet and the pocket the rules are about. Then: the main scene doesn't travel (the crossing happens only on
the strip, a panel stuck to the screen); the empty top ~37% of sky, boxed by the strip's threads; still
smooth vector, not twos with replacement jitter; a small lizard on the strip; "that step is sweet" jargon,
the guide line near brochure, "Small and light" doesn't say what it changes; the bed still hisses.

Fixed, weakest first:
1. **The hit, in cut paper** (`hits.rs`): the star is gone; a sweet step throws up the splash's crown in
   white card, no ink edge: a pale back wall and a fan of white fingers with their drops, open in the
   middle so the foot and its pocket stay in sight, held for the three frames (five on every fifth in a
   row, half as big again), then falling back as the drops fly; a yellow petal is tossed out of it and
   lands as the trail's mark (a handful on every fifth).
2. **The scene travels** (`set.rs` `along`, `far`): a stake stands in the creek every metre with its count
   cut as a tally on a white card (the strip's stakes), leaves of card float on the surface, and over the
   last 3.5 m the far bank's trees come in from the right before the bank itself arrives.
3. **The frame filled**: the strip hangs at the very top on short threads, a forest of tall card trees
   fills the sky behind the far scallops, the water sits a little lower and the bed a little higher.
4. **Replacement jitter** (`set.rs` `Hand::piece`): every piece is cut a hair differently each exposure
   (±3.5% of its length, capped at a few pixels, and its width), on top of the hand's nudge (now 1.3 pt).
5. **The strip's lizard 1.7× bigger**, its trail's marks 1.3×.
6. **Words**: "the water stands up in a crown" for the gold rim's step; the strip line names the stakes;
   the place's label drops the guide; the switch is "Young and light enough".
7. **Sound**: two more poles at 4.2 kHz before the optical track and a third of the grain: above 10 kHz
   the film's audio is −59 dB (was −42), the whole mix −19.
8. start.json now shows a go ending and the next tap starting a new go from the bank (34 s).

Left: the tail still leaves the frame at the left; the far bank comes in only on a run that gets past
6.5 m, so the scripted go (which sinks earlier) doesn't show it (a perfect run does, checked by a scratch
plan).

## Round 3, a fresh critic (Dec 30, 2026): ship yes after one must-fix (the last round)

The verdict: round 2's fixes landed (the cut-paper crown in place of the star, the scene travelling with
its tallied stakes, the red flag, the misses reading, the words). Must: the lower 40% of every frame,
empty water over mud, is dead space; and the playtest bots (mash, steady tapper, holder, swiper) all
ended a go within about a second at a median 0.1 m: too harsh for a newcomer. Polish: the air pocket a
white pill; an orange-yellow chip in the splash read as a stray foot; the far bank shown near the end;
the hiss bed's top; "Young and light enough" doesn't say what it changes; the strip hung like a pinned
panel over empty sky.

Fixed, the musts first:
1. **A first go carries** (`run.rs`): over the first 2.5 m (`GRACE`) the weight comes on from about half,
   the pocket's window is wider (0.62 s at the bank, tightening to 0.22 s at the far one) and a foot
   tapped twice is taken for the other, so one thumb on one spot still runs; past it the rules are the
   old ones. A slap alone gives a fifth of a stroke's lift, so a mash carries the forgiving metres and
   then runs out. A foot caught now costs support and the streak, not the go: the next foot strokes in
   full (before, one late step made the next a slap and sank a newcomer). Tests: a steady three taps a
   second, alternating, crosses; eight a second on one spot and three a second on one spot both pass
   2 m and then sink before 4; one late step in a good run is survived. A scratch run of random-side
   taps at 0.3 to 0.5 s carried a median 2.7 m over about 12 s (was 0.1 m and 1 s).
2. **The water is alive** (`deep.rs`): a school of fish of silver card flicks through the middle water,
   and an American crocodile (the park's rivers have them; SOURCES) lies on the bed, keeping pace under
   and behind the lizard; when the lizard goes under, it rises behind it, jaws open, snaps them shut on
   the water the tail has just left and sinks back: the miss is a near miss, not a meal.
3. Polish: the pocket is a curved cavity, narrow at its neck, swelling down and back, closing from the
   neck (its gold rim the same shape); the sweet step tosses a round gold drop with a glint instead of a
   sliver; the far bank's trees come in over the last 5 m (was 3.5); the creek's bed under two poles at
   500 Hz; the switch is "Light enough for the water".
4. The scripted go now runs past 5 m and sinks at 25 s, then a tap starts the next from the bank; the
   film and four stills (hit, pocket, sink, restart) are re-rendered at half size.

Left: the strip still hangs on its threads (it is the crossing's map and the score; the sky between it
and the trees is now a narrow band, not the ~30% it was). The tail still leaves the frame at the left.
The crocodile's snap has no sound of its own (the sound answers the player's steps; a bigger mix change
on the last round was not worth the risk). This is the third round: done.
