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
