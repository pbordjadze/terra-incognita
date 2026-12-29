# Steelpan: critics' log

Each round a fresh critic sees only the brief, the evidence (stills, the film with its sound) and the verdicts
before it. Evidence: `/mnt/project-files/music-toys/steelpan/` (pitch.png, start.mp4, still-*.png).

## The builder's own look before round 1 (Dec 29, 2026)

- Weakest, fixed once: left alone the toy played only in C, so its paint stayed on one side of the face and the
  "whole keyboard an awning" never came. Now its tune walks a fifth each time through and the paint goes round
  the wheel in about a minute and a half (`plans/alone.json`).
- Open: the paint marks are round (Painter's discs and rings); D'Avino's had brush texture and patterns
  (chevrons, dots in rows) this doesn't reach. The stripes are full circles inside ovals.
- Open: the floor above the pan is dark and empty; the band's other pans read as smudges at the top.
- Open: the Panorama round's door is the iron alone, unmarked but for the rules' line; the playtest's bots never
  find it, so it has no bot verdict. A count-in and drops are the only cues; a round's end has no flourish beyond
  the rim's stripes and the band's closing roll.
- Open: the sound was judged by spectrogram, loudness and onsets only, not by ear: the iron may still sit
  bright over the pan, and the 1963 tape on the band is a guess.
- Ready for critic round 1.

## Round 1 (Dec 29, 2026): the critic's verdict, and what was done

Verdict (`verdict-r1.md`): not yet. Weakest: paint only on the right half, never fading, the pan lopsided
like a progress meter by 15 s. Then: the white rings on lit notes read as UI targets; the pitch still's steel
broke into blocky squares; nothing says tap the iron. Sound: −16 LUFS with a 1.7 LU range and no rest; a
beginner's tap may drown in the band. Couldn't judge touch, latency or the round's hits and misses.

Fixed:
- The whole face, painted and changing: the toy's player takes the tune through C, E and A flat (a key's
  seven notes are seven neighbours round the fifths; three keys a third apart cover all twelve), E and A flat
  taken below C so the outer circle's big low notes get paint. It opens with two earlier passes' paint already
  on, drying. Paint dries duller over 18 s and goes after 30, so the newest notes lead.
- No more target rings: a stripe is a brush stroke pulled part way round its dent, loaded then dry at its
  tail with the bristles' streaks, in the note's colour and its neighbour's round the fifths, never white; a
  hard blow's dab runs downhill into the bowl; a struck dent's shimmer is a bloom of the bulb's light.
- The steel: the peen's grain is per blow (it was hashed on a square grid), the face sampled four times a
  pixel; drawn once a size.
- The iron: the engine room's rod strikes the brake drum on every open stroke, its lip glinting, so it keeps
  visible time; the rules call it "the iron, the brake drum on the floor".
- The sound: a finger's note ducks the band by half, recovering over about a second; the band rests through
  the tune's last bar while the toy plays alone (a break before each key change). The start film: −17.4 LUFS,
  3.7 LU range (was 1.7). In a round, a stroke off its drop catches the groove: a dull clank under the note.
- The film shows touches: `tools/toys/steelpan/start_plan.py` writes a start plan of the toy alone, a random
  beginner's taps, a roll, a strum, then the iron and a round with drops struck on time, one let go by (it
  drips grey) and one struck late (the clank); `touch_marks.py` marks each landing, fading over half a second.
  Film at 1080 wide.

Measured: playtest, every gesture answers in the first frame (17 ms at 60 fps) in sight and sound; in the
check's audio a tap's onset is at its own sample (0 ms after the touch's time). Chaos (3 seeds × 30 s) ok,
frames under 0.1 ms CPU typical; flashes ok on every plan; listen ok (peak 0.66, blocks ~0.23 ms of 5.3);
play-all 9 plans ok. Lint clean but for the iOS/wasm clippy steps that can't run here.

Left, and why:
- The marks are still mostly discs and strokes, not D'Avino's chevrons and rows of dots: the brushed stripe
  and the runs were the step the critic asked for; patterns would be the next.
- The floor above the pan is still dark and empty, the band's pans smudges.
- The playtest's bots never find the iron, so the round has no bot verdict; the start plan's round shows a
  hit, a miss and a slip by script.
- play-all's touch check calls the start film's quick beginner taps "may have done nothing" (4 of 17): each
  lands while earlier taps' paint is still moving, and the run's own noise is high; each one sounds and
  paints in the film.
- Sound still judged by meters and spectra, not by ear.
