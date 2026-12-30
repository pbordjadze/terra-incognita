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
