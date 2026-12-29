# Reindeer: critics

No fresh critic could be started: this build's session had no tool to spawn another agent. The maker judged
the evidence itself, as harshly as it could, from the stills and the films only. The evidence was
`pitch.png`, `start.mp4`, `lead.mp4` and four stills in the puzzle batch's evidence folder. It followed the
batch's critic prompt. Fresh critics are still owed: the first one Paul's side can run should take round 2.

## Round 1 · 2026-12-28 · build b7d49faa · critic: the maker, self-judged (no subagent available)

**First impression.** A real blackboard: chalked fells, Kvaløya's shore and beach, the dashes of a running
sound. On the near shore the herd is drawn in quick chalk outlines, antlers and all, with two herders behind
it. A boat with the lead is already out in the water.

**The good.**
- The file swims across in a V behind the boat. Each animal is a hump and a lyre of antlers, which reads as
  reindeer even very small.
- On a hard go the long diagonal file, bent by the tide, is the picture of the game.
- The flicker, weave and ghosting of the chalk look like a 1913 print, not a filter.

**The weakest thing.** The figures are small against the 600 m sound. The boat is a chalk blob with its
herder, and you have to know it is a boat.

**Fixes, ranked.**
1. Draw the boat larger and plainer. Taken in part: it is larger, with its beam astern and a thwart.
2. Get the herd into the water quicker on the first go. It still crowds at the edge for about 8 s while the
   lead waits. Open.
3. The dragged boat moves less than the finger expects on a gentle go. Open.
4. The middle of the screen is empty water for long stretches. Open: it is the sound's real width.
5. Done this round: the print's scratch was too bright, and is now fainter.

**Earlier points.** There were none before this round.

**Sound.** By measurement only (it can't be heard here):
- the start plan is near -17 LUFS and the led go about -15.5;
- the band sits between 300 Hz and 2 kHz, as a horn would cut it;
- the bell's taps show as peaks.

**Couldn't judge.** The sound by ear, the touch on a phone, and the platform's sheets (they are drawn by the
frame, not in the stills).

**Is it fun as a game?** Mostly.
- The first go wins itself, with no input needed, 11 times out of 12.
- On later goes a good lead wins about twice as often as leaving the herd alone: 9 against 4 of 18 in
  `tests/sim.rs`.
- A loss shows as it happens: the file bends down the coast, the swept animals walk back, and the board is
  wiped.
- What is thin: there is only one real skill, holding the boat up into the current. The bell's effect is subtle.

**Ship as is?** No, until a fresh critic has seen it.

**No-context reader.** Not run, because no agent could be spawned. It is owed with round 2.

## Fresh round 1 · 2026-12-28 · build 727bc17a · critic: fresh, from the evidence only

**Verdict (ship: no).** First impression: a real chalk-on-blackboard look; reindeer bunch and stream into the
water; swimmers as Y-shaped antlers read well; after that mostly empty black water. Weakest: the boat, a tiny
blob (a "4" or a person) that doesn't read as a boat you drag. Both films look the same (boat straight up, the
column follows); the tide pushing anyone sideways never shows, so steering against it never shows. Halvorsen's
process is a sketch that grows stroke by stroke, but the drawing is finished from frame one and only jitters.
Fixes ranked: 1 a recognisable boat with a rower and the rope to the doe; 2 visible tide, stragglers clearly
carried past the landing; 3 the lightning-sketch build, the opening and newcomers drawn line by line; 4 the
"IIII" tally is unexplained: say what it counts in the world or drop it; 5 a one-pixel bright vertical line
at x≈310. Game: no landing marked, no visible goal, no visible way to lose; stragglers walking back doesn't
look like failing. Words: rules ~70 words; "balks at the edge if the lead goes too far": what edge?; the
switch "Balk at the edge" opaque; demo "Tap to ring." ring what; the museum's "the horn hears only the herd
and the water" too clever.

**What the polish changed.**
1. The boat is drawn side on, at least a tenth of a phone's width: a crescent hull with its transom and strake,
   the outboard, the herder at the tiller, the bell on its post at the bow, and the rope sagging to the doe.
2. The tide: the water's strokes run with the current, long and bright where it is quick, each flicked back at
   its end; the first go's tide is stronger (0.22 of the swimmers' speed, from 0.16) so it shows from the
   start. A swimmer the tide will carry past the landing trails a dotted track as it happens. The board is
   centred a little down-current, so the swept ones are seen coming ashore on the rocks.
3. The goal: the landing's beach is a broad pale hatched patch between two big boulders, its water line pressed
   hard; the rest of Kvaløya's shore is lighter crags.
4. The build: every go, the opening too, is chalked in stroke by stroke over 2.6 s, and each figure (herders,
   boat, the lead, then the herd one by one) is drawn in line by line as it comes.
5. The tally is gone: the herds already brought over graze on Kvaløya's pasture, three for each.
6. The scratch is gone from the print.
7. The endings: a win is a lightning sketch's flourish, one doe chalked large on the fell above the landing,
   the herder standing to wave, the bell rung three times and the herd grunting. A loss to the tide shows every
   swept animal's whole track, the herder bowed, the bell struck twice low and held, the water rising.
8. Words: rules 52 words in three lines, the question with "The rules are above." at the end; switches "Follow
   the one ahead", "Keep together", "Wait at the water's edge", "The tide carries them"; demo "Drag the boat
   across. Tap to ring the bell."; the sound label says plainly that the toy holds no joik.
9. Evidence: `start.mp4` is a whole harder go led by a finger, up into the tide, to a win and its flourish
   (`tools/toys/reindeer/evidence.sh`); stills of steering into the tide, the win, carried past and lost.

**Still open.** The figures are still small against the sound's width; the flourish doe is a quick sketch,
not a careful one; the Milled loss (the herd turning back) has no flourish of its own beyond the bowed herder
and the low bell; the sound is judged by measurement only.

## Fresh round 2 · 2026-12-29 · build 89c30898 · critic: fresh, from the evidence only

**Verdict (ship: no).** Fixed since round 1: the boat, the visible tide, the landing, the stroke-by-stroke
build, and the tally. Weakest: a dead stretch from about 70 to 95 s while the file's tail trickles ashore
with nothing to do. The win's flourish doe is a stiff stick-and-box, cruder than the herd.
Fixes ranked:
1. Cut the dead tail: once the outcome is decided, speed up or end the go.
2. A visible clock: how long the tide allows, or that it is turning.
3. Draw the flourish doe as carefully as the swimmers.
4. A loss that differs from a win at a glance (now only the dotted tracks tell).
5. Frame the board closer on the water, so the empty near pasture doesn't fill the lower third.
The 8–10 s crowd at the edge at the start came back. Words: rules about 58 words, cut to 40; the demo could
open with what it is. Playtest: the drag and the hold took 0.4 s to show (it must be within 0.2 s). A blind
reader saw the boat as flying above the herd.

**What the polish changed.**
1. The tail: once nothing can change the outcome (too many already swept, or too few still swimming to be),
   the go runs four times faster. Once the lead is ashore and only the bell is left, it runs three times
   faster (`Sim::hurry`). The film's harder go now ends at about 65 s, not 100.
2. The clock: a notched sea mark with a broom stands in the shallows by the landing. Each go begins with
   the current at 0.6 of its run, building to 1.2 over 90 s. The water falls down the pole notch by notch
   and its wake lengthens. The dashes and the tide's sound grow with it. It is invented, and `SOURCES.md`
   says so. A good lead still wins about twice as often as none: 8 against 3 of 18 harder goes. The first
   go left alone came over 12 of 12 times.
3. The endings: the cloth clears a space above the landing and one large drawing is chalked into it
   (`flourish.rs`). A win shows a doe drawn with care: her contour, mane, joints, hooves, antlers and the
   white of her rump. A loss to the tide shows a breaking wave carrying three heads. A herd turned back
   shows the ring of the mill.
4. The framing: the near shore is at 0.82 of the height (it was 0.67) and the water fills half the board.
   The herd gathers close by the water with some already willing, so the first go in within the first
   seconds and all are in by about 10 s (it was 15–20).
5. The touch: any touch draws chalk rings at once, plus a dot and a small splash. It shows within 0.1 s in
   the headless check. A held finger draws the boat's dotted course to it.
6. The boat: a hard water line runs through its hull, with lapping either side and its broken reflection
   under it. The keel line is faint.
7. Words: the demo is "Reindeer swimming the sound. Drag the boat across." The rules are 36 words: "Each spring
   Sámi herders swim reindeer to Kvaløya, one doe roped behind a boat." / "Drag the boat. Tap to ring its
   bell." / "The rest follow; the tide carries them. The rules are above: what if you switch one off?"
8. Evidence: `start.mp4` (80 s) is a whole harder go to a win and its doe, then the next go chalked in.
   The stills show the tide, the win, swimmers carried past, and the loss's wave.

**Self-judged after the changes** (no critic could be spawned, so this is the maker's own view).
- The tail now takes about 10 s and moves fast.
- Win and loss differ at a glance.
- The sea mark is small at phone size but readable.

**Still open.**
- The crossing itself is about 45 s with one skill (holding up into the tide).
- The mill's ring is drawn above Kvaløya, though the herd mills on the mainland.
- The wave's heads are rough.
- The lower fifth is still a quiet pasture with the two herders.
- The sound is judged by measurement only: the start plan is -16.7 LUFS with a true peak of -6.7 dBFS.
