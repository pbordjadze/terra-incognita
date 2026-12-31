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

## Round 2 (a fresh critic, Dec 30, 2026 ET) and the maker's fixes

**Verdict:** no, but close. The opening sounds and moves now, and the lowered pole shows whose turn it is.
The game's signs were small and beside the bells: a faint ring about a fingertip wide, four tiny
lozenges under the drum for the bar, a small score ring, a miss as a red cross, a screen glyph rather than
a mark on the bronze. About 1.7 s of quiet as the turn passed. "Strike where the gold rings close" makes
sense only once you have seen the rings. Latency, centre against side under a finger, frame rate and the
low end on a phone speaker couldn't be judged.

**Fixed (weakest first):**
- *The target on the bell.* For a beat and a half before its note, a bell the answer wants warms toward the
  yellow and is outlined in gold, the line swelling as the beat comes. A ring as wide as the bell closes on
  the point, thicker and brighter than before.
- *A miss on the bell.* A wrong strike dulls the struck bell's bronze and shakes it briefly under the palm
  (with reduced motion it only dulls). A missed note (struck wrong or let pass) leaves the wanted bell
  dull, with a dead black spot at the point where it should have rung. The red cross is gone. A go lost
  dulls every bell for a moment as they are stilled.
- *The bar in the world.* The lozenges over the drum are gone. The drum swells on every beat (the light
  beats now visibly), the players nod, and through the answer's bar the drum's head warms toward the
  yellow.
- *The score in the scene.* Each answer held gilds a boss on the top beam, from the middle outward, the
  same bronze boss as the beam's end caps. They fade together when a go is lost. The rings by the drum
  are gone.
- *The quiet as the turn passes.* The drum strikes the breath beat after the answer's bar. What is left is
  a rest of about 0.5 s before the next call's downbeat (the start plan's audio, -35 dB windows).
- *The words.* The third rule now says what a player sees: "Then strike each bell as it glows gold."
- *The film.* As before, it shows the attract mode (7 s), then a beginner's random taps, a phrase answered
  right and one with a wrong last bell, every touch drawn as a finger mark. A new still ("called") shows a
  bell glowing before its note.

**Left, and why:** the weight below 150 Hz stays: those are the bass bells' real low modes, and a phone
speaker drops them on its own. The centre and side points are marked as before.

**Measured:** in the start plan's audio.wav, every scripted tap sounds 0.5 to 35.7 ms after its touch, all
inside the 41.7 ms frame at 24 frames a second, so the toy adds nothing. The first tap is masked by the
call. The playtest answers a tap, a drag and a hold in 17 ms, in sight and sound, with no flags. Loudness
-17.6 LUFS, peak -1.3 dBFS. Chaos (seeds 1–3, 30 s: frames 0.03 ms 1 in 100), flashes (every plan, at most
0.5 a second), listen, play-all and the unit tests pass. Lint passes except the iOS clippy step, which
can't run here.
