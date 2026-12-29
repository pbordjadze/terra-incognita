# Stick Chart: critic rounds

Each round judged from the evidence only (the films and stills of every plan), newest last. No fresh
critic could be started from inside this build (it had no way to start another agent), so each round is
the maker's own look, made as coldly as it could be, and says so; a fresh critic is still owed.

## Round 1 · 2026-12-03 ET · build 82f668e0 · critic: the maker (no fresh agent available)
First: a grey ripple tank seen from above, bright crest lines with dark shadows beside them, two pale
cowries, white dotted rays with chevrons bending round the upper shell; reads as a PSSC film of a
tank at once | Weakest: the water near the shells is a busy honeycomb, the islands throwing so much back
that the crossing in the lee is lost among it | Change: let the reef take some of what an island throws
back, so the lee's crossing is the pattern that stands out | Couldn't judge: the feel of a finger, the
sound on a phone's speaker, whether the cowries read as shells at phone size | Ship: no
Also: a drag to turn the swell showed nothing for about 2.5 s after the finger left; a lifted shell left
a square ripple where it stood.
Maker's answer: taken. A thin lossy ring at each shell's reef edge swallows part of the reflection; the
new heading is run up faster (a turn shows in about 2 s, never at the cost of a dropped frame); a lifted
shell's water is smoothed out over a few cells; the lamp hangs lower, so the paper darkens off to the
corners as a point lamp's does. · Conductor: continue

## Round 2 · 2026-12-03 ET · build 8bb0ccf2 · critic: the maker (no fresh agent available)
First: the same tank, the crests now a little broader; the rays run in from the top and part round
the upper shell, one crossing the other in its lee | Weakest: the field still reads as one even egg-crate
from edge to edge, so the lee's lattice is not yet a place of its own; a thin bright bar sits on the
upstream edge of a shell where the meniscus meets the steep water | Change: clean parallel crests
upstream and to the sides, the crossing only behind the islands | Couldn't judge: the feel of a finger,
the phone's speaker, the chaos gate's frame times (the machine was shared with many builds; its timings
moved in steps of 4 ms from frame to frame) | Ship: no
Also: frame cost was found in the update, not the toy's own work (a step of the water about 0.1 ms; a
frame's update 0.16 ms typical), the long frames being the machine's.
Maker's answer: taken in part. The reef rim swallows more of the reflection (0.07 a step at the reef's
edge, from 0.025): the crests upstream come out straighter and the lee's lattice stands as a wedge
behind each island. The bright bar is left as the lamp's own (the water does stand steep there). ·
Conductor: continue

## Round 3 · 2026-12-03 ET · build da19f5a4 · critic: the maker (no fresh agent available)
First: the ripple tank from above, the crests straighter upstream now, the two rays parting round the
upper shell and crossing in a wedge of lattice behind it; after a drag the swell comes from the
west-north-west and the lattices swing round behind each shell to the east | Weakest: a thin bright
arc and a dark notch at each shell's upstream edge, where the water stands steepest against the
reef | Change: polish only (soften that edge) | Couldn't judge: the feel of a finger, the phone's speaker,
the frame times on a phone (the chaos gate passed on a shared machine: 1-in-100 frame 5.6 ms, the
median seed) | Ship: yes, for the coordinator's look
Maker's answer: left. The arc is the lamp's honest picture of water standing up against the reef, and
the round turned up only polish. · Conductor: done, three rounds (the cap). A fresh critic is still owed;
the feel of a finger and the sound on a phone's speaker are unjudged.

## Fresh round 1 · 2026-12-03 ET · build 519679ae · critic: a fresh agent, from the evidence only
First: shimmering silver water moving at once, two speckled shells, the dotted rays curling round the
upper shell for the first seconds (the film's best moment), then a grey grid like cobblestones in which
the swell's heading is lost | Weakest: the open sea is already a checkerboard of crossed waves, so the
lee's crossing is nothing special; mid-grey and soft where a projected ripple tank is dark with hard bright
lines | Change, ranked: one clean train of parallel crests in the open sea, the crossing only behind the
shells; a dark field with thin sharp bright crests; the notches; the rays back after each touch or turn,
not once only; a dark band down the left edge | Earlier open point: the upstream arc and notch still
show, worse: hard black blobs with white rims, flickering | Sound: one low thump every 1.1 s at about
−19 dB, unchanged by a drag; a clock, not a sea | Works: a dragged shell's curved wake rings |
Couldn't judge: the feel of a finger, a phone's frame rate and speaker, a new shell being set down |
Ship: no
Maker's answer: taken. The scatter was measured against a bare tank (`tests/tank.rs`,
`what_a_shell_scatters`): upstream of a shell 0.39 rms of a unit swell, the reef's lossy rim throwing
back more than it took. The rim is gone; away from the shoals the water is drawn gently back to the bare
swell, least in a wedge behind each island (upstream 0.14 now), so the crests run straight and cross only
in the lee; the edges make the swell the grid carries, so they throw nothing back. The paper is dark with
the crests bright and thin; the heaped water by a shell bends the light a little less, a fold's light is
held smoothly, and the light is a pixel or two soft, so the flat slabs at the shells' edges are gone
(a little sawtooth is left in the brightest folds right against a shell). The rays run round each shell
in turn whenever the last have faded and the water is left alone. The bar's stroke is as hard as the
sea running out of the far side, and a dragged shell washes. No band down the left edge was found in the
columns' mean light. · Conductor: continue (round 2 owed)

## Fresh round 2 · 2026-12-28 ET · build 150ac9b3 · critic: a fresh agent, from the evidence only
First: a big step up: dark paper, thin bright crests straight across the open sea, the cowries breaking
the swell into a lattice behind them, the crossing in the lee now the thing you notice; reads as a
ripple-tank film | Weakest: the lee lattice is square rounded-off cells, like waffle tiles, with jagged
bright edges; at 1:1 sawtooth in the bright folds and a hairy tuft at each shell's upstream rim; after a
turn white comb-like streaks hang under the upper shell; up close a computer simulation, not a lamp
through water | Change, ranked: the sawtooth and hairy streaks in the brightest folds by the shells
(worst after a turn); the lattice softened into curved caustic lines, not square cells; the sound to
follow the sea (between touches a metronome, one low thump every ~1.1 s); the rules' "Navigators felt…
knew" to the present tense, a living practice; optional, the two shells a little different | Words:
"shell = island" said only on the museum card while the rules say "atoll"; the sound card's "an
oscillator at a tuning fork's pitch" fussy; "nit in kōt" to be checked against its paper | Keep: the
1-in-100 frame clearly under its 8 ms budget (it was 7.65 ms under load) | Ship: no, close
Maker's answer: taken, all of it. The sawtooth was the paper's: half the screen's pixels, so a fold of
light (a sliver of triangles thinner than a pixel) was caught as beads and steps. The paper is now the
screen's own size in one channel (the same memory as before), the surface between the cells a smooth
cubic spline with two rays each way through each cell, a fold's light held to some four and a half times
the even light, and the edges softened by a 3×3 binomial over the paper's pixels: the folds' edges are
smooth curves at 1:1. The hairy tuft and the streaks were the water's cliff at the shell's edge (a shell's
cells hold no water) and a sea heaped or crossed to twice the swell overfocusing: a shell's cells now hold
the water round them for the lamp, and the lamp bends a sea that runs higher than the bare swell most of
the way back to the swell's own bend (over a wavelength, never crest by crest: squashing each crest's top
ringed it into the very cells). The waffle was the arms crossing square: the shoal's water is two thirds
deep over its top, not half (the speed falls to about 0.8 of the deep, not 0.7), so the arms cross at a
slant in curved lines, and the rays cross in the lee as they should; upstream scatter unchanged (0.13 of
a unit swell, `what_a_shell_scatters`). The sound: the water is now its main voice, a slow-surging wash
rising with how high the sea runs, and the swell lapping on each shell's weather side, each shell in its
own colour and out of step; the bar's stroke is a soft dip and the probes' tones are quiet (the level now
swells some 5 dB with the sea, not 12 dB with a knock). Words: the rules say "Marshallese navigators feel
that crossing and know land is near" and "Each shell is an island, as on a stick chart"; the sound card
"Here the swell laps at each shell, and a quiet tone behind it rises with each crest"; "nit in kōt" is the
paper's own spelling (checked in its PDF). The opening's shells differ more in size (0.72 and 0.56 of a
wavelength) and each cowrie takes its own tone. Frames: a turn's new tank is a copy of the old with its
swell laid in by products of row and column turns, not a sine a cell (a new tank and its settling 7.8 ms
→ 2.0 ms; a turn 0.8 ms), and a shell's outline is worked out once a shell, not once a cell; warming
slices are 16 steps, not 18. Chaos on this machine ran at a load of 17–20 on 4 cores and read 10.3 ms
for the 1-in-100 (a timing of the machine's; see the hand-back). · Conductor: continue (round 3 owed)
