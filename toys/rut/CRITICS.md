# The Rut: critics' log

Each round a fresh critic judges the toy from full-size frames and films only (not the code), with the
verdicts before it. Under each verdict, what the maker changed.

## Before round 1 (the maker's own evidence)

The maker can't start a critic itself; the thread runs round 1 on the evidence in the project's files
(`duels/rut/`: start.mp4 with sound and stills of the roar, the walk, the lock and a won round).

## Round 1 (ship: no)

Judged from start.mp4, duel.mp4, lock.mp4 and the stills. Too dark (mean brightness 36/255) and blurred: the
pastel chain of mixes comes out as murk with grain, not McLaren's glowing chalk. The stags look like orange
sausages with white twig crowns (no legs, head, neck mane). The lock with antlers in an X reads; the breath
clouds are the best moment; the count's 1-2-3 dots are good. Fixes, ranked: (1) lift the whole image a lot,
to a dusk-lit pastel ground, the heather a glowing magenta; (2) stags with a body: head and muzzle, a thick
dark neck mane, shoulders and legs, a shadow, antlers about twice as thick with tines readable at phone
size; (3) the hinds that keep score: a hind's head and ears drawn, and it walks to the winner's side;
(4) the win is too quiet: the winner roars with a big breath cloud, the loser's retreat longer and seen;
(5) the push: in the lock film the touch rings drift with no visible effect. Words: "Push toward the middle"
is vague. The museum: A Phantasy's score is Maurice Blackburn's and Synchromy is a separate film; fix any
wrong claim. pitch.png and roar.png were the same file.

**What the maker changed (round 2):**

1. *Too dark, blurred, murk.* Two causes in the code, not the style: every chalk mark was premultiplied
   twice (its colour multiplied by its strength squared), and the camera averaged three samples displaced by
   several pixels (a blur). Both fixed; the card is now a mid-tone dusk violet-grey (pastel on toned paper),
   the palette lifted, the heather a glowing magenta, the far side of the glen cool rather than black, the
   grain halved. Mean brightness went from 36 to about 118 of 255.
2. *Stags with a body.* The deer are now drawn as seen from the hill beside the glen, a little from the
   side (`deer.rs`, one skeleton for stag and hind): four legs that walk, the barrel lit along the back and
   dark at the belly, the swollen neck with its mane hanging, the head with ears, eye, dark muzzle and an
   open mouth in a roar, and a long violet shadow in profile on the ground. Antlers about twice as thick,
   six tines each, the far antler in shade; they lie back in a roar and swing forward to lock.
3. *Hinds.* A won round's hind walks in from the side of the glen to the winner's bed and lies down, head
   up, big ears; the beds are ringed in the player's chalk; the match's winner's hinds stand and face it.
4. *A louder win.* The winner roars at once with a great breath cloud (bigger still for the match's
   winner, again and again); the loser turns tail and trots, then gallops off at a slant so it is seen
   going, and the result stands 2.8 s; the stags walk back to their stands during the count-in.
5. *The push.* Every tap or slide in the lock shoves at once (the lock gives toward the rival), turf flies
   from the shover's hind hooves, and the pushed stag's hooves plough two furrows as it goes back.
- *Which one is mine / your side:* each player has one chalk (gold at the bottom, sky blue at the top)
  glowing round their stag, ringing their hinds' beds, and as a ring under their thumb while their stag
  still plays itself.
- *Words:* the rules' last line now says how to shove ("tap fast or slide toward the other stag").
- *Museum:* the Synchromy label claimed it was A Phantasy's score; it is a separate, later film (1971).
  The label now says so, as do the toy's header and SOURCES.md (A Phantasy's score is Maurice Blackburn's).
- *pitch.png and roar.png* are now different stills.

## Round 2 (ship: no)

Pretty now, the dark fixed, the bodies fixed, the push visible. The weakest thing: both stags are drawn side
on with their legs pointing at the left edge, so for two players holding the phone at its ends nobody sees
a deer standing up. Fixes, ranked: (1) draw the deer for the seats, each stag upright for its own player (or
a true top-down view that suits a table with two ends); (2) the lock left alone sits nearly still for about
ten seconds with almost no sound: it must strain and grunt by itself; (3) the hind needs a readable head,
ears and legs at phone size; (4) the loser's flight should be a recognisable gallop, not a tangle; (5) the
empty beds read as interface slots: lighter, chalkier ovals. "Slide toward the other stag" is still
ambiguous. Sound: the lock nearly silent; add clatter. And a bot playtest: a thumb mashing eight taps a
second won 19-0 against the toy's stag in 1.8 s rounds, two taps a second 16-0, and flail against flail
went 13-4 to the bottom seat: stamina must really cost a hammering thumb, and the sides must be even.

**What the maker changed (round 3):**

1. *Each stag upright for its own player.* Every deer is now drawn through its own player's camera
   (`deer.rs`): from behind and a little to the side, as from where that player sits, so their stag stands
   on its legs with its rump toward them and its neck, head and antlers rising toward the rival, its flank
   showing. Each player sees the other's stag upside down, as the other sees their own. The two are set
   over so that, each turned for its player, they meet head to head in the middle, and their breath, turf
   and furrows are seen through the same camera. Hinds are drawn for their own player too.
2. *The lock strains by itself.* The lock is now heaves: each one lurches the antlers, flings turf, and
   sounds a grunt from the stag's reed and a clatter of hard cards; the ground gives a little under them so
   the lock sways; the one pushed back loses footing faster the further it goes, so a lead runs away and a
   lock left alone ends in a few seconds; the whole lock groans under it.
3. *The hind.* Bigger, big ears rimmed dark and pale inside, dark nose and eye, the legs folded under her
   as she lies side on to her player; standing for the match's winner.
4. *The gallop.* A gallop is drawn on its four clear poses (fore and hind legs in pairs, a knee folding as
   it lifts) with a gallop's long stride, so the chain of mixes no longer blurs it into a tangle; the loser
   turns and gallops across the glen side on, slower, so it is seen going.
5. *The beds.* Pale pressed grass rubbed in with a light chalk, only touched with the player's colour.
- *Words.* No more sliding: "Tap to roar, and again as it ends; sooner, he chokes. Locked, tap to heave, a
  beat apart; hammer, and he slips." The demo: "Roar again each time your roar ends."
- *The playtest.* A roar now takes a whole breath: a tap before it is out chokes it (a broken cough, no
  credit, no breath), and a heave too soon after the last slips (gives ground). A seat a finger has played
  stays its player's until the match ends (or 20 s untouched between rounds); a seat never played is the
  toy's side and plays half-heartedly. At the lock's time the leader wins. `tests/bots.rs` proves it.

## Round 3 (ship: no, but close)

Fix 1 would get it shown without a caveat: the stags don't stand out from the ground (heather blobs,
streaks, glows and stags all at one brightness, busy from a distance; the deer flat cut-outs with stick
legs, only the ground in pastel). Then: the hinds read as sausages with one tube ear; the loser leaves off
the top-left in about half a second; the touch rings and colour glows look like interface; no plan's shots
show the match being won; the fourth rules line is clipped and hard to follow cold.

**What the maker changed (after round 3):**

1. *The stags stand out.* The floor's streaks, tufts and lights are fewer and softer and its chalk sunk
   toward the card; each deer is built up in layers of pastel (dark underlay, hatched coat, broken lights on
   the sunlit back and flank, dots of the lightest), its legs hanging from a haunch and shoulder, thicker.
2. *The hind.* A neck drawn apart from the body (dark along its back, pale throat), a dark contour under the
   head, and two leaf-shaped ears splayed in a V.
3. *The loser's run.* It trots a little to its player's right, then wheels and gallops side on across the
   whole glen, seen for about two seconds.
4. *Interface marks.* The thumb's ring is a patch of the player's chalk scumbled into the ground; the glow
   round each animal is strokes of that chalk in the ground; an empty bed is a faint smudge with a few stems.
5. *A won match.* `plans/match.json`: three rounds outroared, the third hind walks in, the hinds stand and
   the winner roars its biggest.
6. *Words.* "Tap to roar. Wait for each roar to finish before tapping again, or he chokes. Locked, tap to
   heave twice a second; faster, he slips."
