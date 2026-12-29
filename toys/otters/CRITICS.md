# Otters: critics' log

Each round a fresh critic judges the toy from full-size frames and films only (not the code), with the verdicts
before it. Under each verdict, what the maker changed.

## Round 1

Ready: the evidence is the start film (left alone, 10 s), a duel film (a touch starts the match; the near half
knocking two a second, the far half hammering faster, the near one reaching across), and stills (the two at it
by themselves, the count-in on the buoys, a reach across).

**Verdict (round 1): ship no.** Lovely, real Cinecolor, funny; the steal arm is the best moment. But too often
half empty: in about a quarter of the frames an otter (sometimes both) has dived into a dark blob; and the win
doesn't read (one small orange shell fills; the winner's paws over its head look like dismay). Fixes, ranked:
1. shorter dives, the head or a clear silhouette showing under water, never both under at once;
2. the win a big in-style moment (holds up the shell, a ComiColor bounce), score marks bigger and nearer each
   otter;
3. the count-in's rings centred on the otters or between the heads, not on the side buoys;
4. the empty shells piling beside each otter look like a second score: make them the score or fade them;
5. don't fire the start ring after an otter is already moving.

What the maker changed (round 2):
1. A dive is half a second (was 0.85), drawn as the otter seen through the water: the same shape face down,
   paler toward the water's blue and outlined in deep blue, with surface highlights and bubbles, the splash
   at its head as it comes up. A washing otter rolls on until the other is up, so the two are never under at
   once.
2. A round's winner comes up whatever it was at, holds its opened shell up to the camera in both paws, grins
   with its eyes squeezed shut and bounces on the band's beat (squash on landing, stretch as it springs); the
   loser frowns, paws folded. The round's result stands 3 s (was 1.6). The match's winner bounces higher in a
   slowly turning burst of painted rays (no flash). The score is three big clam shells in a column beside each
   otter (was small marks at the screen's edges), painted in the player's dye colour, the newest popping in.
   Each player's stone is washed with the same colour.
3. The count-in's rings are centred between the two heads, the newest swelling on its bell; the buoys only bob.
4. The eaten shells no longer pile up: the empty halves sink and fade beside the otter in a second and a half.
5. The go is a splash out sideways from between the heads, drawn on the go's own frame, and the otters
   playing themselves wait 0.45 s after it before their first blow.
A new plan (`win.json`, the tide switched off so rounds are short) plays a match to its end: win.mp4.

## Round 2

**Verdict (round 2): ship no, but close.** The dives are the right length, but the grey see-through otter reads
as greyed out or a ghost, and the rolling otter's sideways sliver reads as a log; the win mostly fixed, but the
match win's rays lie over the score shells and run off the screen; the count-in fixed. Weakest: nothing says
where to touch or what a swipe does, and stealing is found only by accident. Fixes, ranked:
1. a dive with more blue over the otter (water lines across it), less grey;
2. the rays behind and clear of the score column, inside the screen;
3. in the first round show the steal once, a reach players can see;
4. each player's shells bolder against the water.
Words: "More shells when the tide turns wins" is muddled. The pitch still is round 1's.

The thread's playtest of all ten duels (bots) found here: an idle thumb won half its rounds against the toy's
side (a half left alone went back to playing itself), the far seat won every mash-against-mash round (it began
each round with a cracked shell), and no random thumb ever beat the toy's side.

What the maker changed (round 3):
1. Under water the otter is mostly the water's own deeper blue, a hint of the coat in it, outlined in the
   channel's deep blue, with five long painted highlights running right across it and out past it. A roll is
   never edge on: the body narrows only a little and flips from belly to back between drawings, with white
   churn either side.
2. The match's rays come from behind the winner and each stops short of the score's column, the bank and the
   middle, so the burst stays in its own open water; the shells are drawn over them.
3. The white glove of the period's cartoon characters shows each half what to do: knocking on the stone two a
   second before the match, through the count-in, on a half no one has played yet and on a player's half gone
   quiet; and in the first two rounds, until that player has done it once, sweeping across to the other's shell
   while it is being eaten, a dashed trail behind it. The otter playing the toy's side reaches once, plainly,
   in the first round, the first time the other has a shell open.
4. Every score shell has a heavy ink edge; a won one is solid in its player's colour with ribs and a lit rim,
   an empty one a faint place ringed in the player's colour. The far player's colour is now the print's
   cream (the blue-green sank into the water and a won shell read as empty).
Words: "Tap your half to knock, then tap to eat. Swipe toward the middle to grab the shell your neighbour is
eating. When the tide turns, whoever ate more wins the round."
Playtest: a half a finger has played stays the player's until the match ends (back to the show 20 s after
the win); a half never touched is the toy's easy side; both otters start each round level; which otter steps
first is a coin each frame; level shells at the turn go to slack water, the next shell eaten winning (after
8 s, the shell furthest along). `bots.rs` plays whole matches with idle, mash, sensible and flailing thumbs.
New plan `alone.json`: one person against the toy's side, the steal shown and the glove.
