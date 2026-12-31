# The Sea Organ: critics' log

Each round a fresh critic judges the toy from full-size frames and films only (not the code), with the
verdicts before it. Under each verdict, what the maker changed.

## The maker's own look, before round 1 (Dec 29, 2026)

Judged from the start film, the taps, drag and hold plans' stills and the start plan's spectrogram.

- Weakest point: the sound was much stronger than the picture's answer to it. The steps took a quarter of
  the screen as plain pink stone, and the shapes of the sound were small and few. Fixed once: the sea now
  starts higher (the steps a fifth of the screen), and the shapes rising from the openings are larger and
  come faster with the wind.
- Earlier, from the spectrogram: four-second silences between swells; the open sea now has a small chop
  at each flight, out of step, so the organ breathes all the while and the swells and wakes stand out.
- Earlier: a finger's swell drawn as one thick lens read as a boat; now three crests like the sea's,
  running in to the steps, and the water heaps up the steps under the finger.
- Open: the finger's crests still read a little like dishes stacked; the pipes' tone is mellow on a phone
  speaker (the tuning is two octaves low, as the source gives it, so the phone hears the odd harmonics);
  the wakes' diagonals can cross into hatching when a set comes in.

Ready for critic round 1.

## Round 1 (Dec 29, 2026)

**Verdict.** A finished-looking Zagreb-cel postcard, sounding from the first quarter-second, but not to
ship: the weakest thing was the sound. Under 150 Hz carried the clip and the pipes' partials sat 20–35 dB
under it; on a phone's speaker the organ would be faint, on headphones it was surf. Fixes, ranked: the
pipes 15–20 dB over the surf, the chord first heard; a touch in the deep water visibly raising a swell that
travels to the steps; swells with a crest that rolls in, not white ropes; each shape of the sound pinned
to its flight's opening; a visible touch in the film. Words: "G, then C with an A, in turn" muddled; cut
"The rules are above." Couldn't judge latency, a drag's feel, phone playback, a ferry, skill against random.

**What the maker changed.**
- The sound, first. Split into stems (`examples/stems.rs`, read with `listen.py --bands`), the low end
  was the pipes' own fundamentals, not surf: the organ really is tuned 60–250 Hz (Krvavica, Ružić and
  Ožanić's paper, now in SOURCES.md), and a stopped pipe's partials are weak. So the openings in the top
  step now radiate as small openings do, their partials better than their fundamentals (a lift from 160 Hz
  to 1.4 kHz), the jet is driven harder, and the wash and slaps are 3 dB lower: the organ is some 20 dB
  over the sea from 300 Hz to 1.5 kHz (it was 10), the tuning unchanged.
- A finger sends a swell in from where it touches: an arc that widens as it runs and plays its flight
  again as it arrives (a held finger sends one about every second); the chord still answers at once.
  The scene had read distance out to sea on a different curve from the touch, so the finger's heap sat
  below the finger: one curve now.
- The swells: nearly parallel to the shore as refracted swells come, bowed, their faces in two flat
  tones, standing taller near the steps, foam teeth of uneven height only where they break, the ends
  smooth; the opening's swells lean as the wake does, so it is no longer a hatching.
- Each shape of the sound puffs out of its own pipe's opening and stays over it as it fades.
- The opening film shows fingers (the kit's rings): a tap far out at 6 s whose arc runs in, a beginner's
  seven taps anywhere from 8.6 s, a drag along the steps at 13.2 s, two fingers held from 17.6 s.
- The rules: "G major, then C major with an added A, by turns", and "the swell you raise runs in and
  plays the flight it reaches".

**Left, and why.** "The rules are above." stays as the closing rules line: it is the app's convention
for the sheet (the switches are shown above it), and reads in place, not out of context. A ferry is still
rare in the first minute (its timetable is the sea's; one opens the toy as a wake). Phone-speaker playback
is measured, not heard.

**Measured.** Touch to sound in the start plan's audio: the breath starts 16 ms after the tap's frame
(+4 dB), the chord fully in by about 64 ms as the jet locks (a low pipe takes ten periods to speak, as a
real one does). The playtest: every touch answers in the first frame (17 ms), in sight and in sound.

**Gates, after the round.** Lint clean but for the iOS clippy step this machine can't run; chaos (seeds
1–3, 30 s: frames 0.02 ms typical, 1.1 ms slowest), listen (peak 0.66, no subnormals, no heap on the audio
thread), flashes (at most 1 a second, limit 3) and play-all (7 plans) pass. The film for round 2 is the
start plan's own frames with the fingers' rings drawn and its sound (−15 LUFS), so each touch is seen
where it lands.

Ready for critic round 2.

## Round 2 (Dec 30, 2026)

**Verdict.** Nearly ready to ship. Round 1's fixes had landed: a touch raises a white arc that runs in to
its flight, the swells crest and climb the steps, each shape of the sound sits on its own flight, and the
sound was fixed (the pipes' partials level with the surf, consonant, −15 LUFS). Weakest thing: the lower
40% was flat dark water with orange dashes, and at about 16.5–17.5 s the sea went calm and the sound
dropped some 20 dB, reading as a dropout. Fixes, ranked: never fall silent (a low swell always reaching a
flight); life in the deep water (moon glitter a finger breaks, a ferry more often); the shaft and arc on
the pipe's onset, kept tight; the far swells bent toward the steps sooner, not diagonal ribbons; a mark
where a touch lands in its first frame, on the phone and not only in the film. Words: "The rules are
above." was the third line of four; move it last. Couldn't judge latency under a real finger, phone
playback, a ferry, skill against random.

**What the maker changed.**
- The calm, first: a ground swell, long and low, rises against each third of the front in turn (a third
  of its 4.8 s period apart, so one third is always rising, each place wandering along its third), and
  where it rises a pipe breathes at least that much, under the short swells' rise and draw. A new tool,
  `examples/calm.rs`, runs the open sea three minutes untouched: the longest stretch with every pipe
  under a whisper went from 1.3 s to none. The start film's sound now holds between −14 and −23 dB a
  second throughout.
- The deep water: the moon's path glitters in a column under it, wider toward you, its dashes changing
  places drawing by drawing; where a finger heaps the water they scatter, wider and fewer. The first
  ferry crosses at 12 s (it was 34 s) and then every 30–50 s, so one is in the film.
- The far swells: a long crest's far parts now lag behind its near ones, so a wake or a swell is steep
  out at sea and comes round nearly along the shore as it arrives; an open sea's swell also bows most far
  out. Where a crest reaches the steps, and so what it plays, is unchanged.
- A touch: a white ring is flung out where the finger lands, in the drawing it lands in (the first
  frame), and widens and goes in half a second; the arc follows it in.
- "The rules are above." is the last rules line again.

**Left, and why.** Fix 3 is already as asked: the chord answers the touch at once and plays again as the
arc's crest reaches the steps (the water's rise is fastest as the crest meets them, which is when the
pipe speaks), and the bloom follows by a beat, which the critic called right. Phone-speaker playback is
still measured, not heard. Skill against random is in the film (the drag and the holds against the
beginner's taps) but not measured.

**Measured.** The playtest: every touch answers in the first frame (17 ms), in sight and in sound (taps
0.32 and 0.57, drag 0.74, hold 0.94 over a baseline of none). In the start plan's sound the organ is never
silent now, so a tap's onset can't be cut out against quiet: the beginner's first tap (8.6 s) is +2–4 dB
in the 8 ms window after its frame.

**Gates, after the round.** Lint clean but for the iOS clippy step this machine can't run; chaos (seeds
1–3, 30 s: frames 0.02 ms typical, 0.1 ms slowest, opening 4–7 ms), listen (peak 0.65, no subnormals, no
heap on the audio thread), flashes (none over a quarter of the view) and play-all (7 plans) pass. The film
for round 3 is the start plan's frames with the fingers drawn and its sound: the attract (a ferry's wake
playing the flights) to 6 s, a tap far out, a beginner's seven taps anywhere from 8.6 s, a drag along the
steps from 13.2 s, a ferry from 12 s, two fingers held from 17.6 s.

Ready for critic round 3.
