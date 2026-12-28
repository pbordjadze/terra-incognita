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
