# Oware: critic rounds

Each round a fresh critic judges the evidence (shots, films with sound, the words) without the code, with the
earlier verdicts before it. The maker logs each verdict here and what was done about it.

## Round 0 (the maker's own look, December 29, 2026)

No critic yet: this builder could not start one. Evidence made: `start.mp4` with sound and stills, the plans'
shots. Ready for critic round 1.

## Round 1 (critic, December 29, 2026)

Verdict: handsome, calm adinkra cloth that reads as real printing, two rows of six read as mancala at once;
but the board a thin strip (about 20% of the screen), seeds specks, whose turn only tiny diamonds, the film
barely changing, sowing and captures too small and quiet, no ending moment, "Tap the toy's square" a riddle,
the guitar not clearly musical. Ship: no ("zoom in, the game's in the middle").

What was done:
1. The board fills the phone: houses are long panels a square wide and 2.6 deep (the rows and band about
   38% of a phone's height, with the stores 66%), seeds about twice as big; the stores sit right behind
   the houses toward each player's edge, their 5×5 places turned to their owner. Checked at 390×844,
   iPad portrait and landscape.
2. The turn is printed into the cloth: the mover's half (lines, symbols, house rings, seeds, store) with a
   fresh dip, the waiting half faded, passing across in a third of a second.
3. Sowing big: the handful is held up over the houses, printed large with its shadow's dent, gliding house
   to house; a seed falls from it into each, its dye spreading. A held house shows its seeds up in the hand.
4. Captures: the taken seeds fly over the cloth to the captor's store and land with a stamp's dent and a
   thud and strum; the store counts only what has landed.
5. The end: the winner's half is printed over with adinkrahene, square by square out from their store,
   their 25 in a framed store; the loser's half fades (`plans/end.json`, restored near an end).
6. Strength: the toy's player is a figure seated on an Asante stool with one to three mate masie over its
   head (tapping it adds one, freshly wet); a person's seat is the stool alone. The rules line says so.
7. Sound: seeds fall an eighth note apart and each plays the next note of a tune in thirds over the thumb's
   alternating bass, a bar a move round I–IV–I–V; the guitar louder against the board.

## Round 2 (critic, December 30, 2026)

Verdict: now clearly a mancala board you'd want to touch (tall comb-ruled houses, fat stamped beans, the
seated figure reads as the toy; handsome). Fixed: board size, seeds, sowing. Partly: whose turn (the darker
half legible only once you know it), captures (no beat), the ending (both stores nearly full: who won is a
guess). Not fixed: the "wisdom knots" riddle. Weakest: turn and result rest on ink weight alone. Sound peaks
at 0 dB. Ship: no, close.

What was done:
1. Whose turn is a figure: each side has one on its stool, printed upright for whoever looks at it (each
   person their own; one person both; the toy alone, the phone's way up). The side to move sits up, a
   third larger, freshly dipped, one hand raised high with a seed in it; the waiting one sits back, small
   and pale. A person's figure has no crown, the toy's its mate masie.
2. The win: the winner's figure stands, both hands up, the loser's sinks small and pale; each side's count
   is printed across its emptied houses in carved numerals, the winner's big and dark (25), the other's
   small and pale; the seeds left on the board fade; the loser's store fades while the winner's is framed.
3. A capture's beat: the taken houses' seeds lift together, ringed, larger with their shadows falling
   away, held half a second (`RISE`), then fly; the lift is heard as a handful off the wood and the bar's
   chord struck and held.
4. The words: the rules say what the figures are ("The figure with a hand up is to move. The crowned one
   is the toy: tap it to play harder, one to three marks."), "The rules are above." on the plain line of
   how to sit down; the switches renamed plainly (Skip the house you emptied, Take a run of houses, Never
   take every seed, Give seeds to an empty side).
5. The stores' empty places are printed as seeds' outlines, so the panels read as 25 places to fill.
6. Sound: a soft knee into a ceiling at 0.83 (−1.6 dBFS); peaks measured under −1.5.

## Round 3 (critic, December 30, 2026)

Verdict: passed. Polish asked: the master peak at about −3 dBFS, and the end's counts in the stores instead
of over the houses.

What was done (polish only; the loop is closed here, as round 3 passed):
1. The counts at the end are printed in each side's store, the winner's large and dark filling its depth, the
   other's small and pale, over the store's seeds faded back (the loser's furthest), instead of across the
   houses. `plans/end.json`'s film and still refreshed.
2. Sound: the ceiling lowered to 0.708 with the gain into it scaled to match, so the knee is the same curve;
   peaks measured at −3.0 dBFS (listen: 0.706 at most; the end plan's mix −3.0 dBFS, −16 LUFS).

Gates on the toy's own target: `cargo test -p oware` (43 passed), chaos seeds 1–3 and `--deep` ok, listen at
48 and 44.1 kHz ok, flashes ok on every plan (at most 0.5 a second).
