# Ringing: critics' log

Each round a fresh critic judges the toy from full-size frames and films only (not the code), with the
verdicts before it. Under each verdict, what the maker changed.

## Round 1

Evidence ready (December 28, 2026): `start.mp4` (the band ringing alone, 24 s), stills of the opening, three
people playing on an iPad (fingers drawn), the switch turning the band off, and one person taking and giving
back the treble. No critic has judged it yet: the maker could not start one. Before the round, the maker's own
pass changed: the rose made larger, sallies and ropes fatter to read, the band's sleeves shortened, a dado
round the walls' foot, the clock's marks, knuckled fists, gold leaf falling as a petal is gilded.

Verdict (round 1, ship: no): a striking chamber seen from below, a real paper-craft look, but nothing visibly
happens (the sallies bob a few pixels), and you can't read whose turn it is or the score. Fixes, ranked: (1)
a clear cue for the next pull, and the rope's real travel large on screen; (2) show the row, each bell's
place as it strikes, so the swaps are seen; (3) claim a rope on first touch and mark it in that player's
colour, the unclaimed ropes plainly the band's; (4) a score per player in the world in their colour, and
the touch's end a moment with the result big; (5) the blob hands matter least. Also: rules() and switches()
looked empty (they were not: both were written in lib.rs; the rules now name the rose and the disc).

What the maker changed for round 2:
1. The cue: a card disc at each ringer's hands swells to an inked ring as the rope's moment comes (in the
   ringer's colour on a taken rope, small plain card on the band's). The rope now rushes through its travel
   in 0.8 s after each pull and waits at the balance, so the strikes visibly run round the circle in the
   row's order, the sallies going from the hands up to the beams and back.
2. The row: the rose's eight petals are the eight places, clockwise from the top (the lead marked with a
   pin). Each fills as its place is struck, with the striking bell's number lettered on it and its rope's
   colour, and is knocked askew when struck out of time; the next row empties them again, so the swaps are
   seen petal by petal.
3. Claims: a finger's first touch on a rope takes it for as long as the toy is open: its sally turns to that
   rope's own colour (eight watercolour colours, so neighbours never match), with a disc of it at the hands
   and its card by the rope. The band's ropes keep the tower's red, white and blue sallies and their ringers.
4. Scores: each ringer's good blows this touch are five-barred gates in their colour on a card pinned by
   their rope, upright for them, kept on screen. The table's score is the garland round the rose, an arc
   gilded for each touch held in a row (eight finish it). When the bells are stood: the rose and every card
   come up big for three seconds, the new arc gilds with gold leaf falling and the best striker's card is
   gilt-edged; a touch struck badly dulls the rose, its gold comes off, and the match starts again. A touch
   the band rang alone goes straight into the next.
5. The match is now the kit's `toy_kit::rounds::Match` (`Play::Together`), one seat joined per rope taken.
