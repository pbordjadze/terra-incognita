# Bianzhong: the critics' log

Each round a fresh critic judges the evidence (stills and a film with sound), not the code, with this
log's earlier verdicts beside it. The maker's own self-critique comes first.

## Self-critique (the maker, before round 1, Dec 29, 2026)

Evidence: `start.mp4` (23 s with sound: the opening untouched, then a finger answering three phrases),
stills at 5.0 s and 22.8 s, a side strike, the switches' plan.

- **Good:** it opens playing (the players' poles swing to the bells on the beat, the drum on the bar);
  every touch answers in the first frame, in sight and sound; a centre and a side strike are plainly two
  notes; random fingers stay in C's notes and never clip (soft ceiling, eldest voices ducked).
- **Weakest, fixed once:** a strike landed too quietly in the picture (a small curl and ring). Now the
  struck bell's red lightens toward the yellow as hard as it rings and darkens back as it dies, so the
  bell you hit is the bell that glows; a floor tap on the drum sends scrolls up too.
- **Still open:** a dark empty band under the middle tier on a tall phone; the right-hand player takes
  most strikes, its pole crossing the bass bells; the players are simple figures, not yet the duck box's
  own; the phrases are short and similar (beats 1, 2, 3 at first); the bells don't swing on their hooks;
  the "Filed in tune" switch is mostly heard, its notches small to see; the playtest's bots' goes are
  short because one wrong answer ends a go (by design: a held go grows only with right answers).

## Round 1 (a fresh critic, Dec 29, 2026 ET) and the maker's fixes

**Verdict:** not yet. Beautiful, and a fine free instrument; the call-and-answer game can't be read cold:
the painted players' strikes and a finger's looked the same, the answer's bar had no start, and a hit or
a miss didn't show. The first second was silent. "The rules are above" confused, out of context. Latency
and which strikes were the user's couldn't be judged (the film drew no fingers).

**Fixed (weakest first):**
- *Whose strike is whose.* Each painted player is now one part: the left the melody (the middle tier),
  the right the bass. A person who taps a tier takes its part, and its player lowers the pole to the
  floor and waits through the answer's bar. A finger's strike throws a burst of strokes where the finger
  is (gold for a right note, red for a wrong one, pale gold in free play or on the drum); the players'
  strikes throw none.
- *Hit and miss.* A gold ring closes on each point of the answer as its beat comes; struck right it turns
  to a gold boss; a wrong bell or a note let pass leaves a red cross at the point that was wanted, and the
  first wrong strike of an answer is caught by the palm (a dull choked clank, `What::Choke`). A held answer
  runs a soft ripple up the played tier, every bell lighting; a go lost still stills every bell, now with
  the palm's thud.
- *The first second sounds.* The first call's downbeat (drum and bass bell) is at 0.02 s.
- *The downbeat.* The drum keeps every beat of both bars (the downbeats full, the rest light); four
  lozenges over it light in turn, red in the call's bar, yellow in the answer's; the players nod on each
  beat, deepest on the first; the drum swells more.
- *The film shows fingers.* `start.json` is written by `examples/start_plan.rs`, which plays the round
  headless to answer its phrases: the opening untouched (7 s), a beginner's random taps, one phrase
  answered right and one with a wrong last bell, every touch drawn as a finger mark (`film.fingers`).
- *The words.* The rules' third line says what to do ("Tap a bell and its player lowers the pole: the
  next bar is yours. Strike where the gold rings close."); "The rules are above." stands alone as the
  last line, the app's convention.

**Left, and why:** the centre and side points (fix 5) are as they were (the scroll at the centre, a ring
at each side): the closing rings now point at the exact spot whenever it matters, and more marks on every
bell would crowd the bronze. The melody player's pole still crosses the bass bells to reach the middle
tier: that is where the part hangs. The playtest's bots never hold an answer (they don't aim), so their
goes are one bar long; it flags "runs end in 2 s", which is a go lost on its first answer, by design.

**Measured:** every tap in the start plan's audio.wav starts in the block of the frame after the touch
(0.3 to 35.6 ms after the touch at 24 frames a second, all inside the frame; the toy adds nothing); the
playtest answers a tap, drag and hold in 17 ms, sight and sound, the first frame it can. -17.4 LUFS, peak
-1.3 dBFS. Chaos (seeds 1–3, 30 s), flashes (every plan), listen and play-all pass.
