# Taiko: critics' log

Each round a fresh critic judges the toy from full-size frames and films only (not the code), with the
verdicts before it. Under each verdict, what the maker changed.

## The maker's own look, before round 1 (Dec 29, 2026)

Not a critic: the builder's self-critique from the start film, its stills and the sound's spectrogram, so the
first critic can see what was already known.

- **Seen:** a cream washi page, the shime at the top facing the far player, Ogi's hills, sea and a tub boat
  in a band across the middle, the lesson's row of eight cells read from the right, the ō-daiko filling the
  bottom half with its two rows of tacks and the player's two bachi. The ji's rings run on the shime every
  eighth; the call prints its figures black as it sounds; a clean answer leaves the figures black and stamps a
  red seal.
- **Weakest:** the figures in the row are small (about 45 points) and closer to stick figures than to
  Hokusai's brush; the big drum's head is a large empty disc between strokes; the middle band's seigaiha is
  busy next to the plain drums.
- **Heard (spectrogram, loudness, onsets):** the ō-daiko's (0,1) pair at 125/141 Hz beat at 16 Hz, which
  read as flutter at first: the heads-apart mode now sounds at a third. A long 1.1 kHz line after a rim
  stroke turned out to be inaudible (about -45 dB); the room's combs now have a low-pass in their loop. A
  scripted tap's onset is in the same 1 ms as the tap in the check's audio (the check renders after each
  frame; on a device the next audio block). About -16 LUFS on the start plan.
- **Fixed once:** a stroke a little early for the answer's first slot was wiped when the answer bar began
  (so the plan's perfect answers all failed); the answer's slate is now cleared when its bar is planned.
- **Open:** whether the row reads as "play these back" to someone cold; whether the ji is too busy under the
  call; the figure drawing.
- **Gates (own target, Dec 29):** plans 6/6 with the tap check (0 touches did nothing); chaos seeds 1–3 ok
  (update 0.03 ms 1 in 100, GPU flat at 23.6 MB, heap +0.5 MB); listen ok (blocks 45–60 µs typical, at most
  411 µs of 5333, no heap, no subnormals, also moved to 44.1 kHz); flashes 0 a second on every plan. The
  playtest's tap and drag answered in 17 ms with sound; its hold (on the shime's rim) reads 333 ms, though a
  plan of that hold shows the bachi, the rim's arc and the force lines in the next frame (60 fps).

## Round 1 (Dec 29, 2026): not shippable; the process isn't Hokusai's yet

**Verdict:** calm, well composed, clearly a call-and-answer lesson, but it reads as clean vector line art.
Weakest: the process (one line weight, flat grey screens, eight identical figures; no key-block wobble,
no sumi pooling, no registered colour block); the shime drawn as big as the ō-daiko, so who keeps time is
lost. Ranked: print it (varied line, a second block off register, grain, poses per stroke); make plain which
drum is yours (a small roped shime); show the rim as a place to strike; move the seals off the chrome button;
a pine, not a palm. Words: "The rules are above." read as a placeholder; rule 4 and the switch names ("Two
heads", "Dry hide") mean nothing cold. Couldn't judge: timbre, latency under a finger, a miss, two players.

**Fixed:**
- The print (weakest first). Key-block lines and rings are cut as from a brush drawing: weight swelling and
  thinning along each, a slight waver, fuller ends; the press pools sumi at a line's edge and thins it inside
  a broad black; each tint slips 1.2–2.6 points off the key block, a new way each bar (one fixed slip under
  Reduce Motion); the cherry block's grain is plainer in the flats. The hides are printed in the flesh block,
  the ō-daiko's rim in the grey, so two blocks are seen off register over large areas.
- Poses: each figure strikes its own way (hands alternate; a don leans in, the other arm flung up; a ka
  stands, the other arm low); each cell numbered 一 to 八 and its kuchi shōga cut under it (ドン, カ).
- The shime is under half the ō-daiko's width, roped, on its stand.
- The rim is a place to strike: a wide keyaki band with カ cut at both shoulders, ドン on the head; a touch
  is ka from 0.93 of the head's radius out (was 0.78, inside the drawn head, a hidden mismatch); a ka's ring
  and the bachi land on the rim's wood; a finger's stroke moves the bachi on its side.
- The seals are stamped in a line over the page's row (right), the blots for wrong answers at its left.
- A black pine (crooked trunk, dark tiers of needles) for the palm.
- Switch names: "The far head rings too", "A dry day".
- The film: start.json is now worked out against the lesson (`examples/start_plan.rs`): 7 s alone, then a
  beginner's taps anywhere in the count, a late first answer with two strokes none asked for (the second
  pressed dead: the bachi now stays on the head 0.6 s, as the sound is muted) and the rest missed (a blot),
  then clean answers, the phrase growing to four strokes with two seals. Each touch is drawn on the film in
  blue (`tools/toys/taiko/fingers.py`). Stills: alone, first-touch, dead-stroke, grown.

**Left, and why:**
- "The rules are above." stays as the third line: it is every toy's convention (the gestures line follows
  it), not a placeholder; the rules' lines were never one per switch.
- The figures are still simpler than Hokusai's brush, and the pine's tiers read a little heavy; next if a
  critic says so.
- The playtest's hold (on the shime's half, away from the shime) still reads 333 ms in sight though it is
  heard at once: the small shime's ring is far from the finger.

**Gates (own target, Dec 29):** play-all 6/6 with the tap check, 0 touches did nothing; chaos seeds 1–3 ok
(frames 0.03 ms 1 in 100, one 28.9 ms spike under the 50 ms budget, GPU flat at 23.6 MB, heap +0.8 MB at
most); listen ok (blocks 45 µs typical, at most 235 µs of 5333, no heap, no subnormals); flashes 0 a second
on every plan; lint clean but the iOS/wasm clippy steps (can't run here). Playtest: tap and drag answer in
17 ms with sound; every bot's go ends at 0 (no bot beats trying; a game of skill). Touch to sound in the
start film's audio: 0–38 ms after each scripted tap, which is the wait for the next 24 fps frame (a tap on a
frame's time sounds in the same ms); the toy adds nothing past the frame. −16.5 LUFS, peak −3.6 dBFS.

## Round 2 (Dec 30, 2026): close, not shippable; a blue ring the only unprinted thing

**Verdict:** a clear step up: the small roped shime keeps the ji, the ō-daiko is yours with カ on the rim
and ドン on the head, the sheet is read from the right with brush weight. Weakest: every tap leaves a glossy
blue ring, the one unprinted thing on the page; then the sheet's figures one stamp in every cell. Ranked: a
mark in the print's inks; a pose for each stroke (don, ka, rest); the colour block more off register and a
less even key line; a miss inside its cell; the faint figures' meaning. Words: "The rules are above." read
as line 3 of 4; a museum line garbled ("every drum is its modes"). Sound: −16.5 LUFS, weight under 200 Hz,
clean transients. Couldn't judge: timbre by ear, latency, a miss's sound, two players.

**Fixed:**
- The blue ring (weakest) was the film's finger mark (`tools/toys/taiko/fingers.py`), not the toy's: it is
  now a translucent grey fingertip pad with a fingerprint's ridges, 0.2 s down and gone in 0.15 s, so it
  reads as a finger over the glass. The toy's own answer is in its inks: a don presses a grey dent into the
  hide where it lands, filling back out with the rings.
- Poses: each hand's don and ka has its own arms (a don with the far arm flung back, the other with the
  near arm raised over the head; a ka from the wrist with the free hand at the hip, the other across the
  body with the free arm held out behind); a rest prints the drummer upright in the grey block alone,
  bachi lowered and crossed, beside the book's dot, so a rest is never mistaken for a step to play.
- The tints slip 2–3.8 points off the key block (was 1.2–2.6); the key line sways and swells more.
- A miss in its cell: a step gone by unplayed takes a sumi blot over its figure's drum with a smear run off
  it as soon as the next slot sounds (a wrong stroke at once); the margin's blots stay.
- The unplayed steps stay in fine black lines only: with rests now grey, the fine figure means "yours to
  play here".
- Words: "The rules are above." is the last line; the Kodo card says each drum's voice is made from the
  ways its heads vibrate, struck where you touch.
- Stills: alone, first-touch (the finger and the dent), miss (the blot in cell 五), grown.

**Left, and why:** the figures are still simpler than Hokusai's brush. The playtest's hold (on the shime's
half) still reads 333 ms in sight though heard at once (the small shime's ring is far from the finger).

**Gates (own target, Dec 30):** play-all 6/6 with the tap check, 0 touches did nothing; chaos seeds 1–3 ok
(frames 0.03 ms 1 in 100, slowest 0.3 ms, GPU flat at 23.6 MB, heap +0.6 MB at most); listen ok (blocks
40–63 µs typical, at most 378 µs of 5333, no heap, no subnormals); flashes 0 a second on every plan; lint
clean but the iOS/wasm clippy steps (can't run here). Playtest: tap and drag answer in 17 ms with sound;
every bot's go ends at 0. The sound is unchanged: −16.5 LUFS, peak −3.6 dBFS.
