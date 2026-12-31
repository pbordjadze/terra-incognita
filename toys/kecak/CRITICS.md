# Kecak: critics' log

Each round a fresh critic judges the toy from full-size frames and films only (not the code), with the
verdicts before it. Under each verdict, what the maker changed. The maker could not start critics itself on
this build; each round's evidence is in the party-toys evidence folder and the thread runs the critic.

## Round 1

Ready for a critic. Evidence, all from one build: pitch.png (three people near the top, iPad), start.mp4 (the
first 20 s on a phone, with sound), three.mp4 (three people to the top and the Cut, iPad, fingers shown, with
sound), three-fingers.png, top.png (arms up) and lying.png (the men lying back after the Cut).

Verdict (ship: no): the disc is beautiful, but a table can't tell whose arc is whose, when their counts are, or
whether they won. Fixes, ranked: (1) mark each player's arc and its counts in the picture (the men of your part
lighting on your count) so the beat is seen; (2) a clear arc and ending: fire to a peak, men rise, lie back, with
how close you got shown without numbers; (3) on a phone the picture must fill the height, no half-screen of black;
(4) a dropped part should show as a gap, not be silently filled; (5) words: "Tap your arc on its counts" is
jargon, say it plainly (keep "The rules are above."). The sound was fine.

What changed for round 2:
- The look is new: the phenakistiscope belonged to another toy first, so the toy is now drawn as Dwi Koendoro and
  I Santosa made animation in Jakarta in 1974 (pen and ink on newsprint over a dish-rack light box lit by a
  kerosene lamp, tablecloth plastic for cels, 8 mm; `SOURCES.md`). The sound went with it: the men's own voices
  through a battery field tape recorder, in place of the 1830s speaking machine.
- (1) Every seat has its own colour: a strip of coloured plastic along its arc, outside the men. On it are the
  cycle's eight counts, one in front of each of its eight front-row men, its own three drawn big; a ring slides
  along every strip at once on the pulse. The man of the count flings up his arms when it is called; a person's
  men are drawn on their plastic, in their colour, brighter on the count; a true call bursts round its dot.
- (2) The fire has its top drawn dashed round it, and a thin ring where it reached this passage, so a passage that
  falls short shows how close. Held: the leader's cry, every arm up, the cut-off, the men lie back, and a flame is
  inked on every seat's strip (three held in a row is the match: all three flames drawn big). The next passage
  begins by itself after about four seconds; after the match the circle sits up and chants alone.
- (3) The ring is an ellipse filling the screen: on a phone held upright it fills the height.
- (4) A part nobody keeps is left in pencil, the men not inked, its count dots hollow: a gap in the ring. Missed
  counts are left hollow too.
- (5) Demo: "The kecak at Uluwatu. Tap as the ring lands on your big dots." The rules' last line: "Sit by an arc.
  Tap each time the ring lands on your big dots, and the fire climbs."
- The rounds and seats are the kit's (`toy_kit::rounds`, Play::Together; `toy_kit::seats`, six seats).

## Round 2

Ready for a critic: evidence in the party-toys folder (`r2-*` stills, start.mp4, three.mp4).

Verdict (ship: no): beautiful, and the arms-up wave on the strike is the shot; the phone frame fills the height and
the seat colours mostly landed. But a group can't tell it is cooperative or whether it is winning: empty seats are
full colour and get the same three flames at the match, and each strip carries too many kinds of mark (big dots,
small dots, hollow rings, sunbursts, keyhole ghosts, flame pills). Fixes, ranked: (1) an empty seat in pencil, no
flames at the match; (2) the strip cut to one moving ring and three big targets; (3) a hit loud (the dot fills, a
big burst) and a miss plain (hollow, a smudge), in the player's colour; (4) widen the side strips on a phone; (5)
show how close the fire got more boldly than the faint dashed ring. Sound: the iPad peaked at -0.1 dB. The
playtest bots: no table ever held a round, idle included; rounds ran a median 60 s.

What changed for round 3:
- (1) A strip is coloured plastic only once someone has tapped at that seat this match; till then it is only
  pencilled (its edges, its three circles and the moving ring in pencil). The held passages are no longer marked on
  the strips at all: one tally for the whole table, three small lamps round the fire, grey while waiting, lit in
  flame as each passage is held, all three big at the match. That is also what says the game is played together.
- (2) Each strip carries only its three counts, drawn as big ink circles, and the one ring sliding along it. The
  small dots, the pencilled flames and the hollow-by-default marks are gone.
- (3) A count called true fills solid and throws out a big burst of rays in the player's colour, outlined in ink so
  it reads over the plastic and the men; a count missed stays hollow under a grey thumb smudge; a tap off one's
  counts leaves a smudge where the pulse was.
- (4) The strip is at least 62 points across everywhere: on a phone the ring is drawn in at the sides to make the
  room (`Ring::strip`).
- (5) The fire's top is a heavy dashed ring; how far it reached this passage is a heavy solid ring, with a grey tone
  between it and the top, so the gap still to climb reads at a glance.
- Holding: from the kecak's own way of sounding (a hundred men's call smears a little either side of its moment), a
  tap now counts for the nearest of its own counts within 0.62 of a pulse; the pulse is slower (3.6 to 4.8 a
  second, was 4.8 to 7.2); the fire is drawn back toward its low burn steadily, so one person alone can't hold it,
  and a clash costs more than a call gives, so hammering or tapping at a steady rate never holds. A passage is 40 s
  (was 60). Tests (`chant.rs`): three newcomers (70 ms early or late, missing one count in seven, a stray tap now
  and then) hold at least 17 of 20 passages, median under 28 s (seen 11 to 29 s); one person tapping perfectly, two
  newcomers, an empty table and six bots tapping every 0.125 to 3 s never do. The kit's playtest bots still hold
  nothing (they don't aim), with rounds now 40 s.
- Sound: the soft limit's ceiling is a decibel under full scale; the three film peaks at -4.1 dB.
- The rules' last line: "Sit by an arc and tap as the ring lands on your circles. Together, bring the fire to the
  top to light a lamp; light all three." The demo: "... Tap as the ring lands on your circles."
- Museum labels carry their places (`.at`, `.here()`); a phone plan (`phone.json`) shows three people on a phone.

Ready for a critic: `r3-*` stills (r3-phone and r3-phone-held on a phone, the rest iPad) and three.mp4 (three
people, the third passage held and the match, with sound). The round-2 start.mp4 was removed and not remade: the
shared disk was full.

## Round 3

Verdict (ship: no, but close): still the most beautiful toy of the set; the pencilled empty seats, the loud hits and
plain misses, the wide side strips and the heavy dashed top landed. Not landed, ranked: (1) the moving ring is a
hollow black circle like the targets, so there is no ring to follow; make it plainly different (filled, or in the
player's colour); (2) the ending: the lamps are faint grey teardrops, all three stay grey in r3-match and the film's
match, and the match ends with the strips vanishing and a small fire, which reads as "it stopped", not "we won";
make the lamps bigger and brighter, lit in flame as passages are held, reading as the kecak's oil lamps, and at the
match all three huge with a moment of triumph (the fire's peak outdoing the strike flares) before the circle lies
back; (3) only the three targets on each strip, all one size. Sound: the film peaked at -1.8 dB; bring it near -4.
Check whether the match film shows the win at all.

What changed (the final pass):
- The round-3 film held nothing. Its people stopped tapping at the moment the fire had topped in an earlier build,
  and with this build's slower fire the last call or two fell just short: every passage ran out and the match was
  lost, so its lamps stayed grey. They now tap until a little after the top (`tools/toys/kecak/plans.py`: GOS and
  TOPS from the check's KECAK_LOG=1 lines, the top plus 0.4 s; those last taps are marked inert); the three film
  holds all three passages and the match (13.7, 27.4 and 40.7 s).
- (1) The pulse is a disc filled in a deep shade of the player's colour with an ink rim, under the three circles,
  so it is seen landing on them (a grey pencilled disc on a seat nobody has sat at).
- (3) The strip carries only its three circles, one size; the pulse is the only other mark, and it is filled.
- (2) The lamps are oil lamps: a clay dish with its wick, half as big again. Still to light, a dull grey dish and no
  flame; held, the dish is coloured and a tall flame burns from the wick, white at its root, with a warm glow round
  it on the floor (under the men), the newest bigger for a moment. At the match the end is longer (3.6 s of arms up,
  was 2.2): the fire flares to its greatest, far past the top and past any call's flare, all three lamps grow huge,
  then the cut-off, and the men lie back by the three blazing lamps while the fire burns on high. The circle sits up
  8.5 s after the match (was 7), and a touch can start another only after 4.6 s. The film ends before it sits up.
- Sound: the soft limit's ceiling is 0.72 (was 0.89): the final three.mp4 peaks at -4.2 dB, encoded.
- Checks: chaos (seeds 1,2,3 for 30 s; deep seed 11 for 20 s), listen (48 kHz, 44.1 kHz, the rate moved), flashes on
  every plan, the toy's tests, `bash ci/lint.sh` all pass; the three plan's tap check runs in under 2 minutes.

Evidence (party-toys folder): `final-*` stills (final-phone and final-phone-held on a phone, the rest iPad;
final-match is 1.6 s into the match's triumph, final-after the men lying back by the lamps) and three.mp4 (iPad, 17
s with sound: the third passage held and the match). The `r3-*` stills were removed. One thing seen and left: on a
phone the two side lamps still to light sit among the inner men and are hard to pick out until lit.

Closed after 3 rounds (the cap).
