# Nyunga Nyunga: critics' log

Each round a fresh critic judges the toy from full-size frames and films only (not the code), with the verdicts
before it. Under each verdict, what the maker changed.

## The maker's own look, before round 1 (Dec 29, 2026)

Measured: the first touch answers in sight and in sound in the first frame (playtest: tap, drag and hold 17 ms,
the check's frame); against the same plan without its taps the sound changes at the tap's own sample (0 ms
added beyond the frame). Chaos seeds 1–3 pass (frames 0.04 ms CPU 1 in 100, no growth). Sound near -16 LUFS;
power above 2 kHz 6–11 % (the tops' buzz), none of it before a pluck.

- **First film:** two steel-keyed boards on a riveted tin floor, puppet hands of striped tin playing both, the
  lamp and hosho in the middle. It reads as a pair of instruments; whether it reads as an mbira to someone who
  has never seen one is open.
- **Weakest, fixed once:** board, floor and the lamp's light were all one orange, and the instrument did not
  stand out from its set: the hardwood is darker, the calabash paler, the floor cooler.
- **Weakest, still open:** the picture moves little (3–4 % of the screen a second, the hands and the keys);
  the gourd mostly hides under the board; the hosho look more like brass balls than gourds; the guidance glint
  is small on a phone. On the sound, a machine can't say whether the hands' part is beautiful: the arrangement
  on Kukayiwa's chords is ours, and it wants a human ear.
- **Couldn't judge:** whether a random finger sounds good to a person (every key is in the six-note scale and
  the hands' part keeps going under it, so it can't go out of key; it can still be busy), and the feel of the
  hands giving the part over.

Ready for critic round 1.

## Round 1 (Dec 29, 2026): a fresh critic

**Verdict.** Warm and handsome, playing from the first second, reads as a board game for two. Weakest: you can't
see which notes sound; the keys don't flex or flash when plucked, and the "your turn" glint is a small pale dot.
Ranked: (1) a plucked key must move, its highlight run down it, a bottle top jitter; (2) the next key
unmistakable, pulsing on the beat; (3) the hands visibly lift and withdraw when they give the part over;
(4) depth between the upper and lower ranks; (5) the centre medallion and the two brass knobs look like buttons
with no job. Words clear, except "The rules are above." Sound clean, an even wash; nothing in the clip showed a
tap being heard. Couldn't judge latency, a random tap, a miss, two players. Ship as is: no.

**Fixed.**
1. A struck key flares as it is let go and rings on more quietly; ringing, it bends to and fro over the bridge
   and the lamp's highlight runs along it, caught at a new place each exposure, its shadow nearer and further;
   the bottle tops jump nearly three times as far.
2. The part's next key, for as long as a person plays, is lit along its length with a pool of lamplight on the
   wood round its tip, brightest on its pulse; it moves to the next key as the pulse passes.
3. At a person's first touch the hands lift off the keys (their shadows fall further and softer) and, as the
   part becomes the person's, draw back toward their edge and out of the picture; left alone, they come back.
4. The upper manual stands on its higher bridge: its shadow falls well across the keys below, its steel is
   brighter and its edges lit; the lower keys are darker, worn by thumbs.
5. They have jobs (the lamp lights the set; a touch on the floor shakes the hosho), so they now look it: the
   hosho are gourds on their necks, the lamp a tin with a wire handle and soot round the wick.
- The film now shows the touches: the hands playing alone, then a beginner's ten taps anywhere (a ring where each
  finger is down), the part followed on its pulses with one wrong key among them while the near hands draw back,
  a friend on the far mbira, a knock on the wood, a hosho, a finger drawn across the keys. Against the same plan
  without its touches the sound changes at each touch's own sample (0 ms beyond the frame).

**Left.** "The rules are above." stays as the last rules line: it is the app's convention, and on the phone the
switches sit just above it. There is no wrong-note sound: every key is in the six-note scale, so a wrong key is
just another note of the chord's scale, which is what a beginner should hear.

**Gates, after round 1's fixes.** Chaos seeds 1–3 ok; listen ok (peak 0.72, no subnormals, the heap asked in 0
blocks); flashes 0 a second on every plan; play-all 5 plans, 0 failed; playtest: tap, drag and hold answer in
17 ms (the check's frame) in sight and in sound; lint passes (the iOS and wasm clippy steps can't run here).

Ready for critic round 2.

## Round 2 (Dec 30, 2026): a fresh critic

**Verdict.** Still handsome; a sounding key now lights whole, so the music can be followed by eye, and the
hands leaving the board reads as two people playing. Weakest: the next-key cue and a sounding key look alike
(both a warm glow at the tip), and the hands' notes in the first seconds are much fainter than a finger's.
Ranked: (1) the next-key cue its own thing, a pulse on the beat plainly not a lit key; (2) the hands' keys lit
as clearly as a player's; (3) the bottle tops should shiver when a key rings; (4) the centre medallion and the
two brass knobs still look like buttons with no job; (5) the lower keys' tips melt into the board's dark. Words
short and clear. Sound -15.5 LUFS, peak -5.6 dB, clean, very even. Couldn't judge feel and latency, a miss,
whether random taps stay in key. Ship as is: nearly; no until the cue is unlike a sounding key.

**Fixed.**
1. The cue is a chalk arrow on the board below the next key's tip, pale and cool, broken where the chalk skipped
   the grain; it climbs to touch the tip as its pulse comes, thickest on the pulse, then moves on. Nothing on the
   key itself changes for it: a lit key is lamplit cream, the arrow is chalk. (A chalk ring closing on the key
   came first; in the film it looked like the check's own mark of a finger, also a pale ring, so it became a
   point.) The words say "follow the chalk arrow" and "play the key the chalk arrow points to, as it gets there".
2. A key's light in the picture no longer follows its loudness closely: a hand's quiet high line lights nearly
   as brightly as a finger at the tip (0.5 + 0.55 × the velocity), so the attract loop shows the keys lighting.
3. Buzzing tops are caught somewhere on their wires each exposure: some flat, some tilted on edge with their
   shadow parted from them and a brighter glint on the rim, and they jump about twice as far.
4. The lamp lights the set and a touch on the floor shakes the hosho: they keep their jobs. What made them
   read as buttons was the row they made, lamp and two knobs in a line; the hosho now lie where they were put
   down, off that line and not mirror-images, and jump and turn further when shaken.
5. The lower keys' tips are rubbed bright where thumbs land and take the room's cool light, so they stand off
   the dark wood.
- The film shows the attract loop, then a beginner's ten random taps, the part followed on its pulses (with
  one wrong key: on the mbira a "miss" is another note of the scale, by design), a friend's answer on the far
  mbira, a knock, a hosho and a finger drawn across the keys, a ring where each finger is down.

**Left.** A miss has no mistake sound, as in round 1: every key is in the scale, and the brief's rule that
nothing a beginner does sounds ugly wins here. The sound's evenness: the hands play at a steady touch, the
dynamics are in the parts' velocities (0.5–0.85); a louder first beat of each phrase would be a new arrangement
decision, left for an ear.

**Gates, after round 2's fixes.** Chaos seeds 1–3 ok (frames 0.04–0.05 ms 1 in 100, no growth); listen ok
(peak 0.72, no subnormals, the heap asked in 0 blocks); flashes 0 a second on every plan; play-all 5 plans,
0 failed; playtest: tap, drag and hold answer in 17 ms (the check's frame) in sight and in sound, and the
picture moves 6–9 % a second alone (3–4 % before round 1); against the start plan without its touches the
sound changes at each touch's own sample (0 ms beyond the frame); the start film -15.5 LUFS, peak -5.7 dBFS;
lint passes (the iOS and wasm clippy steps can't run here).

Ready for critic round 3.
