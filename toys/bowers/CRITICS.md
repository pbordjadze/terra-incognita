# Bowers: critics

Each round a fresh critic, given only the brief, the evidence (stills, the film with sound, the words) and
the earlier verdicts, judges what it sees (painting-company `process/critic.md`).

## Before round 1 (December 28, 2026)

The maker's own evidence only (no critic could be run from the builder's session): `start.mp4` with sound,
stills of a raid, a theft and the female's visit, and the switch "Only blue counts" turned off. Ready for
critic round 1.

## Round 1 (critic, December 28, 2026): ship no

Lovely dappled ground and clear two halves, but the birds and objects are flat, thick-outlined clip-art
over a photo-like ground: stickers on a photo, not Gross's painted cel over live bush. The males are dark
blobs whose pose falls apart in flight; the score marks aren't visible. Fixes, ranked: 1, readable score
marks in style by each court, always visible, and the female's choice a larger, held moment; 2, paint the
birds properly: satin-blue sheen, lilac eye, pale bill, a readable flying shape, a painterly cel edge; 3,
objects easier to tell apart (blue items lost in the leaf noise; the yellow straws and white shells read
as stray UI); 4, "your bird" obvious in each half (a tint, the bird at its bower at rest); 5, the moss and
grass tufts at both edges look like loading artefacts: remove them or give them meaning. pitch.png and
raid.png look almost the same.

What round 2 changed:
1. The score is flagging tape on a stake beside each bower, in the player's colour: a loop for each
   round still to win, a long streamer tied for each won, unrolling on the beat she lands. Her choice
   holds 4.4 s: she flies onto the chosen court beside him, he displays with a blue feather held up, and
   the camera's iris closes down round that court (further, and darker, for the match's winner).
2. The birds are rebuilt from a model sheet: masses painted in shadow tone, body colour and gloss, a catch
   of light, the field guide's violet eye and pale bill; a self-coloured line, thin on top and heavier
   under, traced anew each drawing; flight as four key drawings with fanned primaries. The camera now
   photographs plate and cels together, so both share the print's colour and grain.
3. The blue things are larger and painted with tone and highlight in one cel blue; the yellow leaf is a
   leaf and the shell a banded snail shell.
4. Each male wears his player's colour as big leg bands, with a ring of it round him; before anyone plays a
   second ring spreads from each, saying hold here.
5. The moss at the ends is gone (and the faint tallies along the edges with it).

Round 2's evidence: `start.mp4` with sound, stills of the floor at the first second, a raid, a chase, her
choice, and the match won (the new plan `won.json`, restored at two rounds to one). Gates on the
toy's own target: every plan plays, flashes ok, chaos ok (seeds 1, 2, 3, and deep), listen ok (48 and 44.1
kHz). Ready for critic round 2.

## Round 2 (critic, December 29, 2026): ship no, close

The score and her iris moment are fixed; the objects mostly; "your bird" is fixed, but the leg bands read
as orange and pink feet; the moss is gone. The birds are still flat cels with heavy dark outlines over a
photographic ground: stickers. The weakest part is the courts, flat beige pancakes with dash marks, the
biggest and least painted area. Fixes, ranked: 1, paint the courts as cel art (tone, a shadow under the
edge, sticks and straw); 2, something moves in the first second (a rosella drops a feather, a male already
flying out): the film's first two seconds barely move; 3, soften the birds' outlines into a self-coloured
cel edge so they sit in the light; 4, the won marks should look like tape, with a knot and a fluttering
tail, not UI bars; 5, thin out the evenly scattered loot so it looks like a forest floor.

The playtest of the same build (bots, December 28): mirrored play drew at the timer, and no random thumb
ever beat the toy's side; an untouched seat played itself as well as the toy did.

What round 3 changed:
1. The courts are painted as cels (`court.rs`): the shadow the mat casts, its shade tone, its body tone
   shifted toward the light so the shade shows only on the side away from the sun, soft pools of sun, then
   two hundred straw stems one by one with their own shade, twigs, stems straying over a lumpy rim. No drawn
   edge round the mat.
2. The first second: a rosella pair is already crossing (larger, slower) and one lets a feather go at half
   a second; the near male is already flying out after something blue.
3. The birds' (and the things') lines are a soft self-coloured edge: a hair on the lit side, a little more
   underneath, deep blue for the male, olive for the female, crimson for the rosella, never near-black.
4. The tape is a flat ribbon knotted twice round the stake, its short end out, twisting as it flutters, its
   cut end forked; a round still to win is a short tag hanging limp. The bands sit high on the shank over
   a metal band, above feet with toes.
5. The floor is thinner and clumped: two berries under the fruiting tree, one feather, one cap or flower,
   a leaf and a shell, mirrored between the halves and different each round.
Playtest: a seat a finger has played stays its player's all match (a lifted thumb leaves the bird home to
guard); an untouched seat is a weaker bird; level at the bell she waits up to eight seconds for a lead
(a rosella drops a feather over the very middle), then goes by everything on the courts, then a coin.
`tests/bots.rs` holds it to bots over forty floors each way round.

Round 3's evidence: `start.mp4` with sound, stills of the first second, a raid, her choice, and the match
won. This was the last critic round.
