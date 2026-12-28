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
