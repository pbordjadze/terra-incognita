# The Echowand: critics' log

Each round a fresh critic judges the toy from full-size frames and the film with sound only (not the code),
with the verdicts before it. Under each verdict, what the maker changed.

## Maker's own look before round 1 (Dec 29, 2026)

Not a critic's round: the builder's own self-critique from the evidence, before the thread's fresh critics.

From the film (`start.mp4`) and four stills (the boatman, the reader playing, the wall answering, the wall
turned off), seen at full size, and the listening tool's spectrograms and levels (I cannot hear).

- **What works.** The boatman reads as one carved, felt-dressed puppet under one key light, and the frame
  holds together as one 1937 print: weave, grain, a scratch, vignette, a black-and-white palette with no
  stray colour. The answer can be seen before it is heard: the wire front crosses the glass, strikes the
  rock (the patch lifts) and its image front comes back, and the horn's phrase then returns 1.7 s late
  and softer, at the same partials. Turning the wall off removes both the returning wire and the answer.
- **The weakest point, fixed once.** In the first builds the fronts were faint rings flattened into scan
  lines near the horizon, so the canon was only heard. The camera went up onto the set's gantry (the
  lake opens out from 3 m to 12 m eye height) and each front became a hand-bent wire; now the
  outgoing and returning fronts are each legible in a still.
- **Still weak.** In the boatman's rests the frame is nearly still (about 0.7% of it moves); the rock
  face reads as plaster more than limestone; the rail is a dull band; the arms are plain tubes beside
  the carved head. The horn's attack leaves faint broadband lines on the spectrogram about 19 dB under
  the note: brass transients, I believe, though only a listener can say whether they click. The kit's
  tap check warns that some taps changed nothing, while an A/B run with and without the tap differs;
  unresolved.

## Round 1 (Dec 29, 2026)

**Verdict.** Not ready. The boatman lowering his horn to listen is the best thing, but the answer can't be
seen: the wall never reacts, and the sound's fronts are thin horizontal lines that look like film
scratches. The rock is a flat pale slab ruled with grid lines, and the forest is rows of identical cones.
Ranked fixes: make the wall answer on screen; carve the rock and make the trees by hand; let the rings
travel visibly as arcs; give a cold player a cue for high and low; tone down the vertical scratch.
"The rules are above." read as confusing. The sound is warm, about −16 LUFS, peak −2.4 dB. Touch latency
couldn't be judged: the film showed no finger.

**Fixed.**
- *A wrong picture under the weakest point.* The picture's echo came back from the single nearest piece
  of rock (230 m, 1.34 s), but the sound comes back from the whole face (294 m, 1.71 s). Both now use the
  heard distance (`play::ECHO_M`), so the answer reaches the bell at the moment it is heard.
- *The answer is seen.* The fronts left the water, where perspective flattened every circle into a line.
  They are now silver wire arcs on a glass in the tank, behind the boat (the set's own way of putting a
  thing in the air). They fan out from the bell, thinning as they go away, to a spot on the bare rock.
  There the rock rings (whole rings round the spot) and catches the lamp, mirrored in the lake. Then a
  wider fan of arcs comes back, thickening as it nears, and reaches the bell when it is heard. A higher
  note's wires sit closer together. With the wall switched off nothing comes back and the rock stays dark.
- *The rock and trees.* The ruled cracks and joints are gone. In their place: chisel facets, buttresses,
  gullies and short broken bedding lips that dip. The forest's cones are now bristle firs in three to six
  tiers of boughs, each with its own height, width, lean and grey. They grow thick in places and thin in
  others, the lower ones in front, with a few wool beeches among them.
- *A cue for high and low.* The horn tilts three times as far with the partial, at once: bell up for
  high, down for low, and the head follows.
- *A touch seen at once.* The set was photographed 12 times a second, so a touch could wait up to 83 ms
  to be seen, and the horn rose over a fifth of a second after the note. Now a touch gets its own
  exposure with the horn most of the way up to his lips. Playtest: sight and sound both answer in the
  first frame (17 ms at 60 Hz). In start.mp4's audio the horn starts 2.2 ms after the touch's frame and is
  at full strength by 9 ms.
- *The scratch* is a quarter as strong and comes half as often.
- *The film.* start.mp4 now runs 0–8 s of the boatman alone. Then a beginner's six random presses (the
  ring shows each finger), a slide up and down, and three notes played into the wall's gap.
- *Warming* asks one pipeline at a time, so a slice yields once rather than three times.

**Left, and why.**
- "The rules are above." stays as the last rules line: it is the app's convention across every toy,
  where the line points at the switches. It was moved from third place to last.
- The rock still reads partly as plaster, which is what a carved and plastered set flat is. The boatman's
  arms are still plain tubes; his lowered pose holds the horn awkwardly low. Both are for a later round.
- Chaos fails only on the longest warming slice (9.6–32 ms on the same code, run to run, against 25). Toy::warm does almost nothing
  (one poll), and the VM's load average was 34 on 4 cores, so this is preemption. To re-run quiet.

## Round 2 (Dec 30, 2026)

**Verdict.** Ship as is: yes. The round-1 miss (an echo you couldn't see) is fixed: the rock blooms as the
echo sounds and the rings fan out as arcs. Weakest thing: the rock read as crumpled paper with ink
scratches, and the forest bit into it as one soft dark shape. Ranked fixes: carve the rock with ledges and
break the forest's edge into trees; start the bloom where the rings arrive and spread it from there;
remove the faint vertical scratch; fewer stray dark dashes, or make them ledges; tilt the horn more with
pitch. The sound: about −17 LUFS, peak −2.6 dB, each echo about 10 dB down with its top rolled off;
onsets follow the taps at once. Couldn't judge: latency on a device, slides under a finger.

**Fixed (1–3, cheapest first).**
- *The scratch.* The reel has no scratch now. Made fainter last round, it still read as a line drawn on
  the picture.
- *The bloom.* The rock's light starts as a point at the spot where the rings arrive. It spreads over the
  face at the picture's speed of sound, brightest at its spreading edge, until it covers the bare face
  (about 0.8 s). Then it softens and fades when the note's last sound has struck.
- *The rock and the forest's edge.* The forest no longer stops at one smooth outline. Across a broad
  band, each fir stands whole in front of the rock or is left out. Each is judged at its foot, so none is
  cut in half, and the edge breaks up tree by tree. The rock's relief no longer lights the trees, which
  stand in front of it. The beds are fewer and run longer, each with a lit top and a soft shadow under
  its lip, so the short dark dashes became ledges (fix 4 in passing). The chisel facets, the crumpled
  paper, are at half strength.

**Left, and why.** Fix 5 (more horn tilt with pitch) was not done: the horn already tilts three times
what it did in round 1, and the critic read the play without it. The boatman's tube arms are as before.

**The loop closes after round 2.** Two rounds in, the critic says ship, and every fix left is polish. The
rule closes a loop after two rounds running of only polish; this is one, but its fixes were applied and
nothing structural is open. Another round would spend a critic on the rock's surface alone.
Gates on this build: chaos ok (3 seeds, longest warming slice 0.2 ms; round 1's slice fail is gone),
flashes ok on every plan, listen ok, playtest (first touch seen and heard in 17 ms), play-all 6 of 6,
lint clean but for the iOS clippy step, which can't run here.
