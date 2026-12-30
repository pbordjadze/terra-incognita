# Xiangqi: critics' verdicts

Each round's critic judges from the evidence alone (start.mp4 and the stills), not the code.

## Round 1

**Verdict: not yet** ("the shadow puppet part is just the hands"). Warm lit screen, red balustrades, a real 9×10
board, the start correct; the green-sleeved arms on rods sliding discs read as xiangqi playing itself, and are
the charm. Weakest: only the arms were shadow puppet; the board and discs flat paper and wood, no carved
translucent dyed hide, no fretwork. Fixes asked: carve the discs and the board's edge as hide (fretwork, dye,
light through); whose turn at a glance (both lamps looked lit always; an idle arm isn't a signal); the ⁘ marks top
and bottom after a touch unexplained; Black's gold glyphs thin on black, and traditional characters as a real set
has them (red 俥/傌/炮, black 車/馬/砲); the legal-move dots tiny, green on tan. Words: the rules link went to an arXiv
paper; nothing invited a tap on the lamp. Also: self-play slow (two moves in 13 s); the end couldn't be judged.

**What was fixed** (for round 2):
- Discs carved as hide (`tools/toys/xiangqi/build.py`): a dyed rim pierced with clouds (red for Red, green for
  Black), a cut ring tied by bridges, the field the hide's own yellow pierced with diamonds, the character kept
  whole and dyed red or black with a darker edge. The hide lets about half the lamp through, so the cuts shine.
  The board's frame is a key fret standing in a cut band, red rosettes at its corners.
- The traditional set, from Wikipedia's *Xiangqi*: Red 帥 仕 相 傌 俥 炮 兵, Black 將 士 象 馬 車 砲 卒, the river 楚河
  漢界, carved from LXGW WenKai TC Bold (Ma Shan Zheng has no traditional characters). Black's are black on yellow.
- Whose turn: the light behind the screen falls on the side to move, the other in the dusk; the toy's hand waits
  raised near the board on its turn and drawn back to its edge on the other's; its lamp's flames tall on its turn,
  banked low on the other's.
- The ⁘ medallions (a match score) are gone: a game is the whole match now, and a touch after the end plays again.
- The legal points: bigger rounds of deep red hide with a black heart and petals cut.
- The lamp invites: the next spout holds a small breathing spark. The rules line says plainly that each flame makes
  the toy stronger and that the light falls on the side to move.
- The museum's rules link is the World Xiangqi Federation's own 2018 rulebook.
- Self-play: the toy thinks at most at strength 2 and its hands move quicker, a move every 1 to 2 s (a test holds
  it, at a film's 24 frames a second).
- The end: `plans/ending.json` restores a game a ply from mate; the toy's hand mates, the light goes to the winner,
  the beaten general turns edge-on and falls back, the winner's is raised toward the lamp.

**Evidence for round 2** (`/mnt/project-files/games/xiangqi/`): `start.mp4` (19 s with sound: the toy playing itself
from the first frame, a seat taken, a drag, the lamp tapped, a horse lifted and set down), `red-to-move.png`,
`black-to-move.png`, `lifted-marks.png`, `ended.png` (from `plans/ending.json`). Gates on the fixer's own target:
`cargo test -p xiangqi` (35 passed, perft depth 4 ignored), chaos seeds 1–3 and `--deep` ok, listen ok, flashes ok
on every plan, clippy and ruff clean; the hide sheet's upload now goes half a megabyte a warming slice (a slice
had reached 28 ms with the machine at a load of 17).

## Round 2

**Verdict: ship, yes, narrowly** ("obviously xiangqi and pretty at once"). Fixed since round 1: the turn, the
glyphs, the rosettes, the marks, the museum's links, the pace, the ending shown, the perforated rims. Partly: the
board's lines read as brass rods on paper, not carved hide; nothing on screen invited a tap on the lamp. Weakest:
the ending is quiet: the faded black discs could read as a glitch, and nothing marks the moment of mate. Fixes
asked, ranked: give the mate a beat (the losing general falls with a sound, the winner's hand lifts, the lamp
flares, no full-screen flash); the board as hide on a light (translucent dyed fields, the lines cut); invite a
lamp tap (a flicker or ember on the idle lamp); the far lamp's upside-down flames hang like tassels; make the
sentence round "The rules are above." plain. Words: the lamp line should say the toy gets stronger.

**What was fixed** (for round 3):
- The mate's beat (`play.rs`, `lay.rs`, `hands.rs`, `sound.rs`, `lamp.wgsl`): the bowl at the mating slap; the
  winner's lamp flares, a warmer pool of light round it that catches in half a second and dies back over two (no
  more than one flash a second anywhere, by the flashes check), its flames leaping; the beaten general trembles,
  tips edge-on (narrow and soft, off the cloth), falls back on its side toward its own player, knocks down and
  rocks still, with a heavy wood knock, two small rocking knocks, the bowl and the clappers hurrying; the yueqin's
  cadence after it. The winner's puppet hand rises off the cloth over its end of the board, bigger and softer
  toward the light, open and waving. The beaten side's discs no longer fade or tilt: their half is in the dusk.
  A test holds the beat (one fall, the flare up then down, the winner's hand alone lifted).
- The board (`tools/toys/xiangqi/board.py`): one sheet of hide scraped thinner than a figure's, its palaces dyed a
  light red and its river a light green; the ranks, files and palace diagonals cut through it as slots stopping
  short of every point, so the lamp draws the lines in light and a knot of hide holds each point. The corner
  marks cut likewise.
- The lamp (`puppet.py`, `lay.rs`): seen from above, a lotus dish with its four spouts out to either side, so it
  reads the same from both chairs and the flames lean out, never hang; a new flame shape, round at the root. The
  next spout's ember catches every 2.2 s and throws a spark; a wick lit by a finger leaps as it catches.
- Words: "Switch a law off and the game goes on without it. The rules are above." and "Tap the hand's lamp to
  light another wick: each flame makes the toy a stronger player."

**Evidence for round 3** (`/mnt/project-files/games/xiangqi/`): `start.mp4` (19 s with sound, as before: the toy
playing itself from the first frame, a seat taken, a drag, the lamp tapped, a horse lifted and set down),
`ending.mp4` (9 s with sound, from `plans/ending.json`: the mate and its beat; a clip at 1080×1920, so the
screen's far ends are cropped), `red-to-move.png`, `black-to-move.png`, `mate-falling.png`, `ended.png`,
`pitch.png`. Gates on the fixer's own target: `cargo test -p xiangqi` (36 passed, perft depth 4 ignored), chaos
seeds 1–3 and `--deep` ok, listen ok, flashes ok on every plan (at most 1.0 a second).

## Round 3 (critic, December 30, 2026)

Verdict: passed. Polish asked: the idle lamp's ember a touch bigger and brighter.

What was done (polish only; the loop is closed here, as round 3 passed):
- The next spout's ember (`lay.rs`) burns a little taller at rest (0.18 of a flame, from 0.13) and less faded
  (0.72, from 0.55), still catching every 2.2 s and throwing its spark. `start.mp4` and `pitch.png` refreshed.

Gates on the toy's own target: `cargo test -p xiangqi` (36 passed, perft depth 4 ignored), chaos seeds 1–3 and
`--deep` ok, listen at 48 and 44.1 kHz ok, flashes ok on every plan (at most 1.0 a second).
