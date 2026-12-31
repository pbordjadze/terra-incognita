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

## Round 2

Verdict (round 2, ship: no, from stills and films only): a warm paper-cut ringing chamber seen from below; the
swelling disc that becomes an inked ring is the best new thing, and a group gets "pull when your disc swells"
in ten seconds. Weakest: losing looks like winning (gold flecks fall and a gilt card comes up big, as when the
bells stand), and a dull brown rose is too quiet to say "you lost". Fixes, ranked: (1) a lost touch
unmistakable, a different motion, colour and sound, no gold; (2) the rose larger, most of all on the phone,
and the swap shown as two petals trading; (3) the score cards off the hands and ropes; (4) the rope's travel
bigger and slower near the balance; (5) a petal struck wrong more dramatic than askew. The critic couldn't tell
which artist's process the look follows, and party.mp4 had no sound. The playtest bots found no round ever
ended untouched (a touch the band rang alone restarted without a result) and rounds of 52 s.

What the maker changed for round 3:
1. A lost touch: no gold falls and nothing comes up big. Every rope jerks at once (the touch fires out), the
   garland goes to soot as its gold peels, the petals turn slate grey-blue and come off one by one, tumbling
   down into the chamber, nearer and larger; the bells are rung down muffled, tenor first, under the bassoon's
   low line sagging to its bottom. A held touch keeps the gold, the bigger rose and cards, and the gilt card.
2. The rose is a fifth of the iPad's short side and a quarter of the phone's in radius (it was under half
   that), its petals laid between the ropes as the screen shows them, the garland breaking where the ropes
   come through. Two bells that trade places swing across to each other's petal as they strike, and an inked
   arrow with a head at each end joins the pair on the garland for the rest of the row.
3. Each ringer's card is stuck with a lump of Blu-Tack to the wall beside their rope, in the gap before the
   next rope clockwise, sized to fit it: never over the hands, the ropes or the disc.
4. The rope rises a third further (1.3 m) and takes up to 1.3 s over its travel, on a curve that lingers at
   both ends, so it hangs at the balance before the next pull.
5. A blow out of its time tears its petal across, knocks it out of the rose turned grey side up, and splashes
   a blot of ink.
6. The style: kept as SOURCES.md has it (cut card, watercolour, inked edges, pins, placed twelve times a
   second and shot on 16 mm), and the cut-outs now visibly held with Blu-Tack as Smallfilms' were. A critic
   judging stills alone can't be told whose process it is; the museum card names it.
7. The game: a touch is now two rows of rounds, the plain hunt, a row of rounds and stand (about 39 s). A
   touch with fewer than six blows by hand is the band's: it ends as a draw and the next begins, so a round
   always ends by itself and an idle table never holds one. A blow a hand drops counts as struck badly, good
   striking is within 0.12 s, and half good holds. Playtest (seeds 1, 2): idle draws every round, mash,
   tapper, holder, swiper and flail lose every touch, rounds 39 s; `tower.rs`' test holds a touch struck
   within a tenth of a second either side and loses one tapped half a second early or one blow in three.
8. Evidence: `party.mp4` (three ringers, colours, tallies, the touch held, with sound), `lost.mp4` (the same
   three careless: torn petals, then the touch lost, with sound), r3 stills on iPad and phone.

## Round 3

Verdict (round 3, ship: yes, as is; only polish left): the lost touch now reads as a loss, the larger rose
and its swaps read on both screens. Polish, ranked: (1) when petals swing or tear their numbers pile on each
other ("4" on "2" on the phone, "8" on "2" in the party film); (2) on iPad a tally card covers petal 5 at the
rose's edge; (3) on a claimed rope the player's disc floats with no hand near it; (4) after a loss, hold the
empty, sooty rose a beat longer before it fills; (5) on the phone, check every ringer's card fits on screen.

What the maker changed in the final pass:
1. A petal swinging across draws its number smaller and steps it aside as it goes, the one coming up the
   row outside and the one going down inside, so the two pass rather than cross; the swinging petals go on
   last, over the places they pass. A torn petal's number is smaller and is knocked askew no further than
   half the gap to its neighbour, and every number is kept within its own place's share of the ring, where
   the phone's ropes crowd the top and bottom petals together.
2. A ringer's card is moved out, where it must be, to clear the rose at its widest (popped or torn petals,
   and the garland), and in from the screen's edges so it is wholly on the screen, big or not.
3. The player's disc is pinned with a brass pin, and while the sally is up off the hands it is tied to it
   by an inked cord with a second pin where the cord meets the sally.
4. After a lost touch the empty, sooty rose stands 6.5 s before the band starts again (it was 4.5 s), and
   the fallen petals stay off until the next touch strikes its own, instead of the lost row popping back.
5. A new plan, `phone.json`, plays the party on a phone (its taps the party's own, inert there): every card
   is on the screen and off the petals, also when shown big.
6. Evidence: `final-*` stills (iPad: three, hunting, gilded, careless, lost, emptied; phone: final-phone,
   final-phone-gilded), `party.mp4` and `lost.mp4` with sound (lost now runs to 48 s, through the hold);
   the round-1 `start.mp4` and the r3 stills removed.

Closed after 3 rounds (the cap); the last critic said ship.
