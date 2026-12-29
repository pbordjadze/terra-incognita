# Dung Beetles: critic rounds

Each round a fresh critic, given only the brief, the evidence (films and stills) and the verdicts above it.

## Round 1

Ready for critic round 1: evidence in the owner's project files (`duels/dungbeetles/`): `start.mp4` (the
veld playing itself, with sound), `duel.mp4` (two players: a raid, a wrestle, a stolen ball), stills.

Final gates (own target): every plan ok with taps checked (28 touches in the duel, none did nothing); chaos
seeds 1–3 and deep ok, frames 0.04 ms 1 in 100, GPU flat at 46.7 MB; listen ok, peak 0.61, no subnormals, no
heap on the audio thread; flashes 0.0 in every plan.

Verdict (ship: no): a lovely plate (the three-exposure star triplets a great find) and the race reads, but no
winner shown: in both 16 s films all six score rings stay empty even after both balls reach their edges
(~11–12 s); steal and wrestle are black-on-black knots at the pile, whose ball is whose unreadable. Fixes,
ranked: 1 fill a ring visibly with a beat when a ball reaches its edge, and do something with the winner's
whole half; 2 make the two beetles and balls different so a steal shows; 3 something moving in the first
second (nothing moved for ~5 s); 4 a large bright blob beside the pile reads as a moon or a flaw; 5 the cloud
must read as cloud. Words: "Dance to take a bearing" needs the dance shown. Sound: the constant loud hiss may
tire people.

## Round 2

What changed for each point:
1. Scoring did work in a match, but the start film is the veld's own game before a touch (no match), and the
   duel film's round ran past 16 s. Now the veld keeps its own match in the rings too, so the card fills them.
   A round won: the winner's ring fills with an ink blot that swells and settles, a ripple out of it, their
   track inked over from the pile, their half ruled round in their ink; the match won: a double rule, the
   half hatched, the rings swelling in turn, the pendulum's case struck three times. A `match` plan shows it.
2. Two inks, red near and blue far: a ring round the ball each beetle rolls (a stolen ball changes ink), a
   spot on each beetle's back, the score's rings (larger, 11 points) in the same ink; in a wrestle the ball's
   ring splits between the inks as the tug goes.
3. The veld's own player raids no one in the round's first 2.2 s (the opening was a wrestle); the first dance shown 1.1 s
   with a turning arrow round the beetle, then the bearing ruled out ahead; a cloud on its way in.
4. The Coalsack moved off the pile (the sky's middle at 311°) and made shallower.
5. The cloud is a heaped cumulus of lobes, smaller, grey where the town lights its underside, starless.
Words: the dance is drawn (point 3). The duel film runs 20 s so its round is won in it; a `match` plan films a match won. Sound: the clock's whirr is a low hum now, the breeze faint until a cloud.

Ready for critic round 2: evidence in `duels/dungbeetles/`: `start.mp4` (the veld playing itself, its own
match in the rings), `duel.mp4` (20 s: a raid, the tug, a stolen ball, a round won), `match.mp4` (two all,
the match won), stills `opening-dance`, `wrestle-tug`, `round-won`, `match-won`, `cloud`.

Final gates (own target): every plan ok with taps checked (28 touches in the duel, none did nothing);
chaos seeds 1–3 and deep ok, frames 0.05 ms 1 in 100, GPU flat at 46.7 MB; listen ok, peak 0.69, no
subnormals, no heap on the audio thread; flashes 0.0 in every plan; films near −16 LUFS.

Verdict (ship: no, but close): the winner fixed (reads across the room), whose ball mostly fixed, the first
second fixed in the start film, the cloud better. Weakest: a 3.7 s dead wait after the touch in a played
round before the dance's arrows; and the sound, loud broadband noise up to about 15 kHz for most of a round
while the cloud is in. Fixes, ranked: 1 the dance starts as soon as the round starts; 2 each beetle more ink
of its own (a bigger back mark, tinted legs) so the two at the pile are told apart; 3 remove or soften the
dark round smudges near the pile and on the left edge; 4 a crisper cloud edge; and quieten the cloud's noise.
A bot playtest of the same build: an idle thumb won 56% against the toy's side and 22-0 against a flailer; no
random thumb beat the toy's side.

## Round 3 (the last)

What changed for each point:
1. The beetles climb their balls 0.4 s into the count-in and dance, arrows turning, until the go, when they
   set off at once with the bearing the dance took (a finger held in the count-in sets it).
2. Each player's ink goes over their beetle's six legs and a broad ringed mark on its back.
3. The smudges were the bright stars' emulsion skirt and halation: a bright star is now a hard burnt-out
   disc with a thin faint ring.
4. The cloud's limb is a few points wide whatever its size, billowed small. The noise: the ball's scrape
   dulled above about 2 kHz and fewer crumbs, the clock train's ticks rung through brass instead of bare
   impulses, the breeze under cloud lower and quieter, the dance's clicks softer (10-16 kHz while rolling
   down about 15 dB; films -16 to -17.4 LUFS).

The playtest: a finger that lands in a half plays it for the whole match; let go, the beetle rolls on 1.5 s,
then stops on its ball to dance and waits. A ball in its own half is never steered back toward the pile. An
unplayed half in a match is the veld's, gently. At 45 s the ball nearer home wins. A finger held through a
round's end keeps steering (it was dropped at each fresh round). `tests/bots.rs`, 24 seeds a pairing, rounds
(bottom-top): sensible v idle 600-0, v mash 600-0, v flail 600-0, v the toy's side 599-1 (and 4-596 swapped);
the toy's side v idle 316-0, v mash 325-0, v flail 319-32 (flail 38-299 from the bottom); flail v idle 175-0;
sensible v sensible 312-288, flail v flail 120-109; the veld alone 319-329.

Ready to show: evidence in `duels/dungbeetles/`: `start.mp4`, `duel.mp4` (both thumbs held, the dance in the
count-in, a raid, a tug won by the faster, the round won), `match.mp4`, stills `opening-dance`,
`wrestle-tug`, `round-won`, `match-won`, `cloud`.

Final gates (own target): every plan ok with taps checked (duel: 23 touches, none did nothing); chaos seeds 1-3
and deep ok, frames 0.04 ms 1 in 100, GPU flat at 46.7 MB; listen ok at 48 and 44.1 kHz, peak 0.68, no
subnormals, no heap on the audio thread; flashes 0.0 in every plan. Done after three rounds.
