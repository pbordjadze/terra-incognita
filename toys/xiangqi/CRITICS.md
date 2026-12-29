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
