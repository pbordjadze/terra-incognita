# Giraffes: critic rounds

Each round a fresh critic, given the brief, the evidence (screenshots, the film) and the earlier verdicts, never
the code. Done after three rounds, or two rounds running of only polish.

## The maker's own passes before round 1 (Dec 28, 2026)

From its own renders, not a critic's: the bulls were drawn too big and cut by the board's edges (scaled to the
seat); the middle was empty sky (a sun in Tingatinga's manner where the necks meet, rows of dots on the sky's
seams); a head that crossed the other's neck stayed behind it and never struck again (held on its own side);
two necks pressed together stayed pinned, and the opening stood still for a second (it opens mid-swing, a
pressed bull parts); the head was a flat paddle (skull, muzzle, ossicone stalks and knobs, ear); a lean
swung the head off the board (held to it); braced and unbraced legs looked alike (wide and together).

Ready for critic round 1.

## Round 1 (Dec 28, 2026): ship no

Reads as two-player at once and is pretty, but more children's book than Tingatinga: real Tingatinga is crowded
and flat (dense patterns, leaves, birds, animals filling the frame), here a big empty blue gradient. The clash is
a tangle where it matters: the heads overlap at the sun, and it can't be told whose is whose or who hit whom; the
heads look like boomerangs (no ossicones, no ears). Fixes ranked: (1) each hit reads: the struck head recoils
clearly, a squash or burst, each bull's colour and outline distinct where the necks cross; (2) the heads redrawn as
giraffe heads with ossicones, ears, a heavy skull; (3) the middle band filled with Tingatinga's layered pattern;
(4) the round's win reads: the losing bull walks away as the rules promise, the score's rings bigger and nearer;
(5) a strong end-of-match moment. Words: the card says 1968, the museum 1968–72.

What the maker did for round 2:

1. Two coats: the near bull yellow with brown patches, the far one cream with indigo, so the necks can be told
   apart where they cross. A blow knocks the struck head back on its neck (a spring) and swings the neck back
   harder, and shuts its eye (a black lid's line) for a beat; a good blow opens a star of eight petals in the
   striker's coat at the neck it lands on, behind the heads so both stay clear; the birds on the boughs jump.
2. The head redrawn: a heavy round skull, a narrower muzzle tapering to the nose, the jaw's line, the brow's
   middle lump (larger on a heavy skull), two thick ossicone stalks with black knobs standing up from the crown,
   a long ear laid back behind them (pink inside), an outlined eye, nostril and mouth.
3. The sky one flat tin with sparse dots, crowded: boughs from each acacia and from the board's sides carrying
   leaves laid one by one (black line, green or teal, lime vein), two birds perched in each half, the bush along
   the horizon, black grass blades; the sun smaller and the window's reflection fainter.
4. The round's loser turns and walks off at twice the pace, its head hung, and the round's pause is longer
   (2.4 s) so it is seen going; the winner stands tall, neck upright, and its grass flowers. The score is three
   medallions on the grass in front of each bull's front legs, about 29 pt across, filled in that bull's coat;
   the new one swells past full and settles and throws a ring of dots.
5. The match won: the loser walks off and stays gone, the birds of both halves fly up and circle the winner's
   head, two rows of flowers open in its grass, the sun's ring of dots turns to its coat, the horns' cadence.
6. Before a match and while it counts in, each half shows a ring of its bull's coloured dots where the thumb
   goes, turning slowly. Words: the museum now says 1968, as the card does. A plan of a whole match the
   bulls fight alone (`plans/won.json`) shows the match's end.

Ready for critic round 2.

## Round 2 (Dec 28, 2026): no, close

The heads, the crowded middle and the round won are fixed; the hits mostly. Weakest: the top bull's head often
swings past the right edge, out of sight (in the still of the cue and about 4 of the start film's 18 seconds).
Fixes ranked: (1) both heads fully on the board; (2) each landed blow marked on the struck bull, in style (dots
or rings building to three); (3) the hit an impact: a smaller, sharper burst at the contact point, not a big
daisy over the head; (4) one more beat at the match's end; (5) the thumb rings nearer each player's edge, freeing
the middle. Words: "toward the other bull" is vague when they face across the phone; bracing is named but not
how; "three good blows" can't be checked until blows show. Sound: the music never pauses, even between rounds.

The bot playtest (Dec 28) found: an idle thumb won 80% against the toy's side and 31-0 against a flailing one
(the seat it left played itself); the toy's two sides 4-1 to the bottom; mirrored play drawing at the timer.

What the maker did for round 3:

1. Heads on the board: the head's whole drawing (ear and skull behind the ossicones, the muzzle in front) is held
   on the board however the bull leans or staggers; the withers stand far enough in that a lean still reads.
2. Blows on the struck bull: three white rings with a black edge on each bull's flank, each filled with a red
   dot as a blow lands (a weak blow fills part of one); three and it walks away.
3. The hit: a small sharp star of eight spikes at the point where the ossicones land (a good blow's larger, its
   heart red), gone in a quarter of a second, and a small ring of cream dots; the big daisy is gone.
4. The match's end: after the loser has walked off, the winner's three medallions swell again one by one, each
   with a chord a step higher and the drum, the last held; a touch can't start another match until it is done.
5. The thumb's ring sits low in each half, beside the bull's front legs.
6. Words: "Your giraffe is on your left. Slide left to lean back, then swipe right to swing at the other's
   neck"; "Stand still to brace"; "Each blow paints a red dot on the bull it hits; three and it walks away".
7. Sound: the band's vamp rests between rounds and once the match is won (the turnaround and horns alone), and
   the necks' guitar runs only play while the fight is on.
8. The playtest: a seat a finger has played stays that player's to the match's end (a lifted thumb leaves the
   bull standing); a seat no one has played fights as a beginner would. Real rules that cost a hammering thumb:
   a neck held out tires and sags back, a swing at nothing is carried over (open, unbraced), a bull mid-swing
   isn't braced, a lean dodges only when fresh (held, it is a wind-up, open), a neck springing back lands no
   blow. At 30 s the less hurt bull wins the round, then the one that pushed more, then the next blow. The two
   seats take turns being looked at first. `tests/bots.rs` holds it over many seeds.
9. The hit's star is laid over the bulls where they touch (white spikes, the striker's dark tin or, for a good
   blow, red at its heart), so it is seen on the struck neck rather than hidden behind the heads.

Bots (12 seeds, 150 s each; rounds won): sensible v toy 58-9, toy v sensible 15-50, sensible v mash 65-0,
v idle 164-0, v flail 97-1, v demo-swiper 54-45; demo-swiper v toy 95-21; flail v toy 10-43, toy v flail 42-11;
mash v toy 0-48; idle v toy 0-62; idle v flail 0-48; same thumb both seats (36 seeds): sensible 104-105, flail
68-78, mash 72-72; no draws; longest round 30 s. Gates: plans, chaos (3 seeds), listen, flashes, clippy and the
web build pass. Last critic round: this is what would go to the owner.

## Round 3: ship no, but close

Weakest: the heads clashed right over the sun, and the near bull is the sun's yellow, so who hit whom was lost
for seconds at a time. Then: the blow marks on the flank and the score's medallions were six alike circles; no
hit's star was caught in stills taken four times a second; the turning ring of dots for the thumb read as
decoration; the won plan ended at two rounds all, so no match was ever seen won.

What the maker did after round 3 (no fourth critic round; this goes to the owner):

1. The sun sits low in the near bull's sky, on its player's right, under the lowest a head can swing and clear of
   the neck leant that way, worked out from the seat's size (`Game::sun`): the heads meet against blue on a
   phone, in landscape and on iPad.
2. The blows taken are three tall lozenges standing on their points down the flank, white with a black edge,
   filling red; the score stays round. The rules say "a red diamond".
3. A hit is a larger eight-pointed star with straight sharp points, a second star of the striker's tin (red for
   a good blow) turned between them and a yellow heart; it springs open and holds about half a second, its dots
   thrown wider, and the struck bull's neck shudders back (drawn only: the fight and the bots are unchanged).
   Seen in consecutive quarter-second stills of `plans/duel.json`.
4. The thumb's place is a thumbprint, its ridges whorled in black on the bull's coat, pressed every 1.4 s and
   throwing a ring of the bull's dots outward.
5. `plans/won.json` plays on to the match's end: the third round's last blow, the loser walking off, the birds
   round the winner, its medallions swelling again.

Gates: clippy, the bot tests, chaos (3 seeds) and flashes on every plan pass.
