# The Gamelan: critics

Each round a fresh critic, given only the brief, the evidence (film and stills) and the earlier verdicts.

## Round 0: the maker's own look and listen (Dec 29, 2026)

Evidence: project files `music-toys/gamelan/` (start.mp4 with sound; alone, playing, held, miss).

- **Reads as a gamelan?** Yes from the second version on: the four instruments at the four edges, each with
  a painted musician on the far side facing its player, playing while the toy has the seat and resting their
  hands on their knees while a person plays it. Before the musicians it read as a diagram of instruments.
  Fixed (the weakest point of the first pass).
- **Busy.** Rays (sorot) round every instrument's next stroke made the whole pane bristle. Fixed once: the
  seats the toy plays get small rays, the seats being played the full ones. Still busy at the drum, which
  strokes every half beat.
- **Open: the wheel.** A newcomer may not read the wheel of the gongan (16 stations, a hand going round,
  the gong at the top). It is the one shared cue every seat can read; its stations bloom jasmine when hit.
- **Open: the score.** Passages held show as jasmine round the wheel's rim and buds along each edge, and a
  won performance opens the lotus. Small; a critic should say whether it reads.
- **Open: three of four instruments are sideways to a phone held upright** (by design: they face the other
  seats round a table). Alone, you play the saron, upright; the others play themselves.
- **Sound (judged from spectrograms, loudness and onsets only; no ear).** Every stroke lands in the cycle,
  so random fingers never sound out of the scale; a touch with no stroke near is a short dead knock, quiet.
  The kenong's ringing (a steady band near 600 Hz, beating) was dominant in the first pass and was cut back;
  the gong ageng's 44.5 Hz tail is long (by design). -16.7 LUFS on the start plan.
- **Bots.** The playtest's bots (which don't aim) never hold a passage, so it flags Together never held; a
  player on the beat holds all three (plan `match.json`).

Ready for critic round 1.

## Round 1: a fresh critic (Dec 29, 2026)

Verdict (project files `music-toys/gamelan/verdict-r1.md`): the art is ready (it reads as gambar kaca,
not a filter), but a cold player can't find their own part: gold rings pulse on every instrument at once,
and long arms and beaters cross the wheel and the gong rail. Ranked: seat colours with the toy's parts
dimmed; shorter arms; a louder miss; the wheel's dots tied to the instruments; a nod on the beat. Words:
"Gongs beat (ombak)" reads as a verb, "irama" is jargon. Couldn't judge: timbre, latency under a finger,
the miss's sound, because the film showed no touch.

Fixed, the weakest first:
- **Whose part is whose.** Each seat has its colour (the saron sky blue, the kendhang amber, the gongs
  vermilion, the kenong green): its musician's coat, its cue rays, its sound rings, its player's finger
  marks. The seats the toy plays ring thin and grey, their rays short. Before anyone joins, the saron
  (upright for one person) shows its colour, inviting.
- **Arms.** The musicians' hands stay within reach of their shoulders, holding short padded beaters
  pointed at the piece to come and raised as it comes; none crosses the wheel, the crossbar or the drum.
- **The miss.** A dead stroke lands where the finger is (the saron's key under it), a thick ring in the
  seat's colour closing in on it with four ink ticks, and the finger's mark closes too (a ring that rang
  opens). Its sound is the damped clack, louder (0.8 of a stroke, its knock 3.5×).
- **The wheel.** Each station is painted in the colour of the seat that strikes it (the gong and kempul
  the gongs' vermilion, the kenong and kethuk green), darker while the toy plays that seat.
- **A nod.** The four musicians bow on every beat (not with reduce motion).
- **Words.** "Gongs shimmer", "The drum can halve the tempo"; the rules name the colours; "The rules are
  above." kept as the last line (the app's convention).
- **Found on the way.** The saron's cue called the damping hand every frame, wiping every other key's
  marks (a dead stroke's among them); now only a stroke damps. A touch was judged at the last update's
  beat, up to a frame early; now at its own time. The body test's floor sat above the kenong's soft ring.
- **The film.** start.mp4 now shows five seconds alone, then a player keeping time on the saron (each
  finger on the key it plays), a beginner tapping all four instruments at random, two misses half a beat
  late, and the saron on the beat again; every finger is drawn where it lands.

Left: the drum is still the busiest seat (it strokes every half beat), and three instruments stay sideways
to an upright phone (by design, round a table).

Measured (this VM): the playtest's touches answer in sight and sound in the first frame (17 ms at 60 fps);
chaos ok (frames 0.04 ms 1 in 100, open 12 ms), flashes ok, listen ok (peak 0.55, no subnormals, no heap),
all eight plans play. The playtest still flags that its bots (which don't aim) never hold a passage, idle
included; a player on the beat holds all three (`match.json`). Evidence re-rendered: start.mp4 (with sound),
alone, keeping, beginner, miss.

Ready for critic round 2.

## Round 2: a fresh critic (Dec 30, 2026)

Verdict (project files `music-toys/gamelan/verdict-r2.md`): close. The seat colours read now, but the miss
still looks like an ordinary cue, and the painted players lose their arms when a person takes the seat.
Ranked: a miss unmistakable at the struck instrument; arms kept, striking with the person's taps; life in
the faces (a nod on the gong, a glance at the drum); the toy's grey cues tinted toward the seat. Words:
"Who keeps the time?" asks and answers itself.

Fixed, the weakest first:
- **The miss.** A dead stroke leaves a dark smudge on the struck body, edged in the seat's colour; round a
  gong, kettle or drum head its rays come out bent and sagging (not round a saron key, where they would lie
  over the neighbours: the smudge says it there); and the wheel gets a crooked tick in that colour across its
  rim where the stroke landed, between the stations, so it is seen off the beat. All gone in about a second.
- **Arms.** The musicians hold their beaters whoever plays the seat, and the beater comes down on the piece
  just struck for a fifth of a second (the player's own strokes and dead strokes too), else points at the
  one to come. The saron's mallet drops onto the key the finger struck.
- **Faces.** All four bow deeper as the gong ageng sounds; when the drum changes the pace, the others glance
  at the drum and the drummer at the gong for a couple of seconds (not with reduce motion).
- **Idle cues.** The toy's own seats' rays lean a third of the way toward their seat's colour.
- **Words.** "The small gongs keep the time, each on its own beats."

Left: the saron musician's mallet arm is still long (the handle's grip sits far right of the key); the miss's
sound is unchanged (the damped clack), which no critic has yet heard.

Measured (this VM): playtest touches answer in sight and sound in the first frame (17 ms at 60 fps); chaos
ok (frames 0.03 ms 1 in 100, open 1.7 ms), flashes ok, listen ok (peak 0.54, no subnormals, no heap), all
eight plans play; lint clean but for the iOS clippy step (can't run here). The playtest's flag that its
bots never hold a passage stands, as before. Evidence re-rendered: start.mp4 (with sound, -18.0 LUFS),
alone, keeping, beginner, miss.

Ready for critic round 3.
