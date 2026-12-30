# Khoomei: critics' log

Each round a fresh critic judges the toy from frames, films and its words only (not the code), with the
verdicts before it. Under each verdict, what the maker changed.

## The maker's own look, before round 1 (Dec 29, 2026)

Judged from the start film (half size, with sound), stills, and spectrograms of the start, sing and
kargyraa plans.

- **Strongest:** the sound. The spectrogram of a held sygyt note shows one harmonic standing 20–30 dB over its
  neighbours with the drone under it, as the eLife spectra do; a finger scribbling up and down slides through
  the harmonics as a smooth "wah" and settles on one when it rests, so a random finger only ever plays the
  overtone series. Kargyraa's undertone harmonics come in between the drone's. Touch to sound: the touched
  harmonic is 10 dB up within about 7 ms of the touch (a 10 ms analysis window); the playtest's first frame
  answers in sight and sound (17 ms, one frame at 60).
- **Weakest:** at first sight the picture is a ladder of thirteen near-identical white strips over a small
  scene, nearer an equaliser than a place; the singers were small and read as cones; only one comb moves.
- **Changed:** the singers redrawn in profile, larger and nearer, a separate arm piece, the robe's sash and
  collar laid on in white paper; they sway as they sing and their chests fill with breath; cut-paper clouds
  drift behind the combs, the grass leans with the wind at twelve a second, the river kept clear of the
  singer; each comb laid by hand, a little askew and its own length.
- **Still open for a critic:** whether the ladder reads as Voinov's combs or as a UI; whether the track down
  the left edge reads as a sound track; the khoomei phrase's broad focus (truer to the softer style, less
  striking than sygyt); the second singer joins the attract only in the fourth phrase (about 30 s in).
- **Ready for critic round 1.**

## Round 1 (Dec 29, 2026)

**Verdict** (from the start film, three stills and the words): the sound ready (about −17 LUFS, a random
slide always in tune, the duet's overtones stacking well); the picture not. Weakest: the sky, thirteen
near-identical flat grey strips, read as ruled paper or a form, the brightest thing on screen scaffolding.
Ranked: make the strips part of the sky (uneven, gaps, sag, wind); warm the paper; tie the singing to the
singers; cut the ~1 s dips to hiss between phrases; a bigger comb in the first second. "The rules are
above." read as dangling. Couldn't judge touch to sound: no finger in the film.

**Fixed:**
- The sky: each strip is pinned as wide as the sound has spread at its height, a fan rising from the first
  singer's head (short just over him, wide near the top), each its own length and tilt, sagging between its
  ends and stirred by a slow wave of wind; one in four is cut in two. Quiet strips are grey card that
  recedes into the sky; the sung one is cream with teeth that stand past the rung above, laid last so
  nothing covers them (this also makes the first second's comb big). The strips' chances come from golden
  ratio sequences, since a sine hash of a whole number differs between GPUs.
- Warmth: the print keeps the papers' faded colours (slate-blue sky card, cream cartridge strips, warm
  ochre steppe and hill, a pale blue river, warm brown-blacks), as tinted and toned prints of the time did;
  Voinov's own films were black and white, said in the shader's header.
- The singers: a cotton thread runs from each singer's mouth to the strip he is singing, visible only while
  he sings, bowing in the wind; his head lifts with the note's height; the sway is doubled and the mouth
  notch opens wider.
- The dips: the second singer now carries a soft kargyraa drone through each of the first one's breaths
  (an ensemble's staggered breathing); a test holds that some voice always sounds in the attract.
- Touch to sound: the mouth's glide in the synth is 18 ms (was 45). Measured with
  `tools/toys/khoomei/onset.py` (the touched harmonic 6 dB over the moment before, a 6 ms window): 1–10 ms
  after the touch's time at 60 fps (`tools/toys/khoomei/latency.json`), 2–17 ms in the start film.
- The start film now shows the attract for 6 s, then a beginner's eight random taps (sky and ground), a
  tune walked on harmonics 8–13, a second finger's kargyraa under it, and the singers taking their song back;
  each finger is ringed on the film.
- "The rules are above." moved to be the rules' last line, the app's convention for the switches above.

**Left:** the critic's cut of "The rules are above." (kept: it is the app's convention, and the line now
closes the rules instead of interrupting them). The track down the left still unjudged as a sound track.

**Gates after the fixes:** lint clean (but the iOS clippy step, which can't run here); chaos ok on seeds
1–3 (frames 0.2 ms typical, 0.5 ms 1 in 100, slowest 1.3 ms; open 3 ms); listen ok (peak 0.885, no heap,
no subnormals); flashes ok on every plan (at most 1 a second, in sing); playtest: tap, drag and hold answer
in sight and sound in the first frame (17 ms); play-all: 7 plans, 0 failed.

**Ready for critic round 2.**

## Round 2 (Dec 30, 2026)

**Verdict** (from the start film, four stills and the words): much better; the thread from the singer's
mouth to the ringing strip the best new thing; round 1's fixes 1, 2, 3 and 5 landed. Weakest: the top
two-thirds still thirteen grey rules stacked like a form, only one alive at a time. Ranked: let the idle
strips belong to the sky (fainter, thinner, trembling with the drone); make the second singer's part as
readable as the first's; show that the ground is playable; the dips came back smaller (about −38 dB for
half a second at 10.5 s and 2.5 s at 20.5–23 s); replace the old pitch.png. The switches' names were
jargon a cold reader can't use. Couldn't judge: latency under a real finger, feel.

**Fixed:**
- The sky: a quiet strip is thin tissue now, under half as thick, about a third opaque, with no shadow,
  shivering along its length with the drone's strength; only a strip that rings is solid cream card.
- The second singer: each comb knows how much of it is his (`Choir::second`), and his strips are cut
  square, as battlements, beside the first one's points; his thread is as strong as the first's, both
  a little thicker.
- The ground: a finger held there spreads rings of thread over the steppe at the pulse, the card pressed
  round it, for as long as its singer sounds.
- The dips: after the last finger lets go, a singer whose breath has ended holds a quiet kargyraa drone
  (half voice) until the song comes back; the release no longer zeroes a singer half a second past its
  end. The start film's quietest quarter second is now −32 dBFS against a −20 median (was −38), measured
  with `tools/toys/khoomei/gaps.py`; a test holds the drone through the wait.
- The switches say what they do: "The tongue picks out a whistle", "The throat hums" (off: a whisper),
  "A low growl joins in" (kargyraa).
- pitch.png and the stills from this build; the film (attract, a beginner's taps ringed, a tune, a second
  finger on the ground) from the same plan.

**Left:** nothing of the verdict. Two quick taps in the start film now measure 29–30 ms by `onset.py`
(the others 1–11 ms): the wait's drone already sounds under them, so the touched band's 6 dB rise over
the moment before comes later; the note itself still starts in the next block. At 60 fps
(`latency.json`) every touch measures 2–15 ms.

**Gates after the fixes:** lint clean but the iOS clippy step (can't run here); chaos ok on seeds 1–3
(0.20 ms typical, 0.47 ms 1 in 100, slowest 1.2 ms); listen ok (peak 0.885, no heap, no subnormals);
flashes ok on every plan (at most 2 a second, in sing); playtest: tap, drag and hold answer in sight and
sound in the first frame (17 ms); play-all: 7 plans, 0 failed. Run in the shared target to spare the CPU.

**Ready for critic round 3.**
