# Go: critic rounds

Each round is a fresh critic judging only screenshots, contact sheets and films with sound, never the
code (painting-company's `process/critic.md`). The verdicts are summarised here.

## Round 1 (Dec 29, 2026): not yet

Verdict: reads as a go table at once (the 9×9 on tatami, bowls and lids, a paper-cut arm setting
stones, a slow believable rhythm), quiet and pretty; the komi coins lovely but unexplained. Weakest: the
end. White filled almost the whole board, its own territory too; stones spilled off the board's edge;
no score anywhere. Fixes asked: a count that reads as things on the table (territory and prisoners
against 6.5, prisoners filled in as players do, the winner's bowl lifted), the computer passing when only
dame remain and its game ending far sooner than ~290 s; a stronger turn cue (the incense was too faint);
a pass gesture that isn't tapping your own bowl; edge stones on the edge lines and on the wood; flat cut
black stones; plainer words for passing, the incense and the board-size tiles; a room between moves.

What was fixed:
- The count (`count.rs`): the dead stones fly to the lids, each side's prisoners are filled into the
  other's territory one by one with a click, then what is left of each territory is taken up as counters
  into a row of fives by its player's edge, White's after his six and a half komi coins; the winner's
  bowl lifts into the lamplight beside its seal, with the clappers.
- The computer leaves out a stone that only fills a point already settled (its own territory, or a
  hopeless one in the other's) and passes when nothing else is left: its games against itself end in
  65 to 85 moves (about 1.5 s a move), not a full board.
- Whose turn: the mover's bowl is lifted and stands in a pool of lamplight on the mat, readable from
  across the table; a person's turn also shows a stone held up over their bowl.
- A pass is a stone handed onto the other player's lid.
- The board's points sit on the lines and every stone, edge and corner, on the wood (checked on 9 and
  19 lines on a phone, 9 on an iPad and on its side).
- Black stones are flat black paper, cut like the whites.
- The rules say plainly what the paper arm, the incense, the little boards and the komi coins are.
- A room tone and the stand's hum between moves (the listening check: the quiet at about -49 dBFS).
- The save is a fixed point (`keep.rs`, tested): given back what it saved, it saves the same.

## Round 2 (Dec 30, 2026): not yet

Verdict: warm and handsome; the turn, the black stones, the edge stones and the pass fixed. The end half
fixed: the dead lift, the prisoners fly into territory, square counters line up under the board and the
winner's bowl glows with a small placard, but no number reads: 9 squares had to be compared with 6½ coins
across the board. White ended with almost no empty points despite owning half the board, so it still
looked as if the computer filled its own area. The incense line still puzzled. Fixes asked: totals in
rows the eye can compare from both sides, komi joined to White's row and brought in only at the count; a
check that the computer doesn't fill its own territory (and a fix if it does); a winner's placard that
reads from both sides; plain words for the incense.

What was measured (`examples/selfplay.rs` prints each game's empty territory, neutral points, prisoners and
the live stones touching nothing of the other side's, with the playouts' estimate when each was played):
over 20 games the computer almost never set a stone in ground it surely held (0 such moves with no stone of
the other side within two lines); the stones that end up walled in were played in fights whose other
stones were later taken. What was wrong was elsewhere: games stopped with borders open (up to 13 empty
points neutral), and Article 8's seki reading then gave a whole corner to no one, so White kept 2 points of
a territory of 15; and the count's filling put up to 13 prisoners into the territory left, which read as
filling.

What was fixed:
- Before it passes the computer fills the dame, a point the count gives no one beside a live stone of the
  other side (`Engine::dame`): neutral points at the end went from up to 13 a game to none in 17 of 20
  (2, 3 and 9 in the others; test
  `it_fills_the_dame_before_it_passes`). Once a game is beyond doubt (a win rate under 4% or over 96%
  after the first quarter) it leaves out stones on decided points, which could only become prisoners.
- The count (`count.rs`, `scene_count.rs`, `Layout::block`): after the filling, the territory left is
  marked; the stones go back to their bowls in a wave; the marks are gathered into two blocks side by side
  across the middle of the cleared board, rows of tens in fives, Black's toward Black and White's toward
  White, both begun from the same side, so the longer block and by how much read from either side. White's
  block begins with his six coins and the half, which now come in from his side only at the count (none
  lie on the table while playing). The winner's block lifts into a pool of lamplight and the seal (a square
  with the winner's stone, the same either way up) is pressed in the place after its last counter, in the
  middle of the table; the winner's bowl lifts too. Checked at 390×844, iPad both ways, a phone on its side
  and a small phone (`count-sizes.png`), and the blocks tested to stay on the board apart at 9, 13 and 19.
- The count plan restores a close game of the computer's own (Black by 1½: 19 squares against 6½ and 11).
- Words: the rules say the incense sticks show the computer's strength, tap for more, past three it goes
  out and the side is yours; and that the territory is laid in rows, White's after the komi coins, the
  longer row winning (85 words).

## Round 3 (Dec 30, 2026): passed

Verdict: passed. The count reads from both sides: the blocks compare at a glance, the komi coins head
White's, the winner's block in the lamplight. Polish only: the winner's seal small for what it says; the
incense line still had to be worked out; the rules didn't say that prisoners count.

What was polished, closing the loop (passed, and only polish left):
- The winner's seal is pressed large on the open wood beyond the winner's block, toward the winner
  (`Layout::seal_spot`; in the place after the last counter only when the blocks leave no room), and the
  seal by the winner's bowl is half again as large (test
  `the_winners_seal_lies_on_the_wood_clear_of_the_blocks`, at four sizes and 9, 13 and 19 lines).
- Words: the incense by the computer's lid is its strength, tap for more, and a fourth tap puts it out so
  a person plays that side; the prisoners fill the other's territory and the rest is laid in rows (85
  words).
- Rechecked on its own target: the tests, chaos (and `--deep`), listen and flashes pass.

The loop is closed.
