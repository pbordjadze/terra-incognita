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
