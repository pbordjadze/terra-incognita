# Nardi: critic rounds

Each round a fresh critic, given only the brief, the evidence and the verdicts before it
(`tools/toys/evidence.sh nardi <dir>`), newest last.

## Round 1 (Dec 29, 2026 ET): Ship: No

The critic: reads as backgammon at once; the feast at both ends the loveliest thing; long nardi set up
right. Weakest: whose turn it is can't be told (dice land anywhere); the cups look like stray checkers;
the points too long, a dead black band in the middle; dark checkers sink into the black; the rails clean
digital wood beside the brushed points. The demo's ghost took the seat and restarted the game; dice
shadows heavy. "Flick the dice into the box" names a box not drawn; "Opposite ways round" cryptic. How a
game ends couldn't be judged.

Fixed:
1. The turn: each side's dice are thrown and tumble only in its own tray (its half of the middle, its
   left), and the lamp swings over the side to move, its points, tray and feast warm, the other end in the
   room's dusk (`cloth.wgsl` p1; `play.rs` `light`). Both sides lit while they throw for who starts.
2. The cups are three wine horns (kantsi), silver-mouthed, as many with wine in them as the toy plays hard,
   in the feast of the side the toy plays (`feast.rs`), none when two people play.
3. The layout (`table.rs`): points 5.2 to 5.9 checkers deep, each player's field between the rows with a
   wooden dice tray drawn in it and a strip of wood parting the two; what height is left goes to the feasts.
   Fills a 390×844 phone across and an iPad (still 4).
4. Dark checkers walnut brown with a lighter sweep, standing off the black.
5. The rails, the hinge's edges, the tray and the parting strip laid in long brush runs that narrow and
   fray as the points do (`rail_run`).
6. A game's end: the lamp goes to the winner and its count is chalked big across its tray, a stroke a
   point (two for a mars), the doli struck again for a mars, and held three seconds before the checkers are
   gathered and the box slammed (`end.rs`, `art::paint_count`). `plans/end.json` restores a game two turns
   from a mars and plays it out (still 3); the kept game comes from the ignored test `near_a_mars`.
7. The demo's ghost finger (ids from 1<<48) takes no seat: it throws the dice on the toy's own game.
8. Dice shadows half as dark and nearer.
9. Words: the demo "Flick the dice across your half. Slide a checker to a marked point."; the switch
   "Short nardi (off: long)"; the rules say the mars, what the switch does, the horns, how to sit.

## Round 2 (Dec 29, 2026 ET): Ship: No

The critic: reads as backgammon at once, better than round 1; the Pirosmani supra at both ends gives a
real sense of place; the dark checkers fixed; strength as wine horns; the rails streakier. But the points
still smooth, like vector cones. Weakest: the middle still a dead black band with two empty framed boxes,
the points still too long; whose turn still only which box the dice land in, and in still 1 the dice sat
on the bar between the boxes; no visible lamp over the mover. The chalked mars a few tiny ticks. The horns
only on the far side. "Off, short nardi turns long: one way round, nothing hit" cryptic; "as hard as its
full wine horns" needs the horns to visibly fill.

Fixed:
1. The middle: each player's field floored in boards of a honey wood, laid in long brush runs with a seam
   of black between boards and grain dragged along them (`art::paint_floor`); the points 4.3 to 4.6
   checkers deep (a pile of five stands a little past the tip, as on a real board), the fields at most 3.7,
   the rest to the feasts (`table.rs`).
2. The mover: the lamp now swings low over the mover's whole end, its points, tray and supra warm and
   bright, the other end in a cool dusk at about a third of the light (`cloth.wgsl`: a half-table pool
   by how far the lamp leans, `p1.w`), and it swings in about a tenth of a second. The dice are
   gathered and set down in the thrower's tray at once, never slid over the hinge (`play.rs` `within`;
   test `the_dice_rest_inside_their_own_tray` on a phone and an iPad both ways up). The bar landing was
   the dice sliding between the trays while the turn passed.
3. The ending: the dice are taken up and the count chalked big across the winner's tray, a long stroke a
   point (two for a mars) and a line struck under them, over a smear of dark so it stands on the boards;
   the running tally's strokes larger (`art::paint_count`, `paint_tally`).
4. The points: six long strokes of a flat brush side by side from the base, each from its own loading
   (one runs dry early and leaves a streak of black, now and then a darker mix), a thin stroke carried to
   the tip, a lighter loading down one side and a dark one down the other (`art::paint_point`).
5. The horns stand at every end the toy plays (both while it plays itself, the one across from a person,
   none for two people), larger, and a full one shows its wine to the brim with a drop run down its side.
6. Words: "Short nardi off is long nardi: all start on one point, both run one way, no hitting." and
   "Touch your end to sit; the toy plays the other, harder the more wine in its horns (touch them). A
   friend sits by touching the far dice." (85 words.)

## Round 3 (Dec 30, 2026 ET): Ship: No, only for the words

The critic: the picture and the play ship; the words don't. "Short nardi off is long nardi" reads as a
riddle, and the switch "Short nardi (off: long)" with it.

Fixed:
1. The rules' third line as a plain sentence: "Turn off Short nardi for long nardi: all start on one
   point, both run the same way, no hitting. The rules are above." The first line shortened to keep the
   rules at 85 words ("move a checker by each die, doubles four times"); the last says the horns as
   "harder the fuller its wine horns (touch them)".
2. The switch: "Short nardi (or long)".

The critic loop is closed: three rounds, and round 3 asked only for words, now plain.
