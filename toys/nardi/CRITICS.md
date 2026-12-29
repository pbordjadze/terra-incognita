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
