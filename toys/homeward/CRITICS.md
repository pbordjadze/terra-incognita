# Homeward: the critics' log

Each round a fresh critic, given only the brief, the evidence (a film with sound, stills) and the
verdicts above it.

## Round 1

Verdict: ship no. Lovely and calm (salt polygons over the painted grid, the ant scurrying at once; the
no-compass switch is funny), but no payoff: a close guess's line lies over the ant's and vanishes, no
cross, no ant arriving, no sound for the result; never more than one player's mark in any still; the
wander is ~11 s of watching; the run's hiss reads as static.
Fixes asked: make the run land (the ant reaching the nest on screen, closeness in the world, a sound for
it); every guess its own mark round the nest, a scoreboard in the sand; a shorter wander; the pencil's
point obvious; more frame-at-a-time craft (stepped motion, the set shifting between frames). Words:
"each sign" unclear, ~55 words against ~40.
Code review: the compass's stillness counted before the aim engaged, so a slow turn committed ~4° off.

## Round 2

Verdict: close. The run lands, the board works, players' guesses differ. Weakest: a near-perfect guess
merged into the nest's mark, so the best throw looked like no mark, and nothing said who won.
Fixes asked: the best guess a mark beside the nest and the winner shown in the sand; the wander cut to
about 4 s or aiming during it; the ant stepped at a visibly lower rate; the rings' sizes scratched; a
dash above each museum label (a missing glyph?). Sound: a constant broadband hiss read as static. Words
~60 against ~40.
Playtest (touch-only bots): the sound never answered a touch, and a middle tap drew nothing.
Done: every touch answers at once (pencil set down and plucked from the ant's first step, a knock on the
table while it runs); the pencil can be pointed during a ~4 s wander; an untouched round's ghost shrugs
well off and keeps nothing; a guess near the hole set beside it with a tick; a paper flag by the
nearest guess, taken only by a nearer one, with a longer roll; ring sizes scratched; the ant on fours;
the projector's gate and the drums' skins low-passed; the rules cut to 41 words. The dash is the check's
drawn sheet (every toy's doors show it), not this toy's.

## Round 3

Verdict: ship no, close: "Shorten the wander, show the words, and it's a yes." Beautiful at once (a field
notebook: salt crust on graph paper, pencilled rings, the run landing on them); the goal reads after one
round; three players leave three marks and the winner reads in the sand. Still about 9 s of watching before
the run (4 to 6 asked), and cold nothing said the pencil was yours or that you point it home; the rules
still showed no words (the check's still lacked the frame's sheet).
Fixes asked: the wander about 5 s, or aiming during it; the rules page shown with its words; polish: the
winning mark beside the hole, not on it; a small miss's stroke lighter than a wide one's.
Done: left alone about 5.5 s before the run (tested over 79 seeds: the walk out faster, the fly found
sooner, the ant out and biting quicker, the ghost's shrug in 2.4 s); a way pointed during the walk, the
finger lifted, is taken 0.7 s after the fly; the finger that calls the next ant points nothing in its
round; the ant goes straight to the fly once near it (one seed circled it for seconds); the winning mark
set clear of the hole; the miss's thread as heavy as the miss; the rules (43 words) say "Point your pencil
home", and the rules still is drawn with the frame's sheet (`tools/kit/shell_text.py`).

Done after round 3: the critic loop is closed after three rounds; its last verdict's two blockers (the
wander's length, the rules' words) are fixed and measured, and the rest asked was polish.
