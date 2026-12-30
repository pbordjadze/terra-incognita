# The Royal Game of Ur: critics' rounds

Each round's critic judges from the stills and the clip only (`start.mp4` and the plans' shots), not the
code. The maker logs the verdict and what was done about it here.

## Before round 1

The maker's own looks at the half-size renders: the friezes made taller and their relief deeper so the
figures read; each strip's figures turned to stand upright for the player whose strip it is; the seal's
shadow softened; the dice made larger. Dice lying flat with only contact chatter now come to rest, so
the self-played game moves on at a throw every few seconds instead of four. No fresh reader has seen it yet.

## Round 1 (December 29–30, 2026)

Verdict: recognisably Ur and handsome, but small: a thin band in the middle of empty sand between two
clay strips that never change; the seals only decoration; the board flat vector inlay; pieces blink
square to square; dice land on pieces; no turn or score besides where the dice land; scaffolding in the
words; sound peaking at 0.0 dB; a self-played game of about ten minutes. Ship: no.

What was done:
- **The seals do the work.** Each player's seal is rolled one figure on along their strip for each piece
  borne off, seven figures the game, the pieces home stacked beside it; on their throw it is held up and
  turned in the hand; the winner's strip is fired red at the end (the `end` plan restores near the end and
  plays to it).
- **Whose turn, at a glance from both sides:** a lamp over the thrower's end throws a warm pool on their
  seal and dice; the other end sits in the dusk; the dice are always on the thrower's side.
- **The board twice as big**, running down the table between the players; the strips taller.
- **The board in its own making, not a filter:** each shell plaque is set a little off true as a hand
  set it, domed, dirt in the fall of its edges, some cracked or chipped to the bitumen bed, the lapis
  strips cut in short lengths. It stays shell, lapis and bitumen, as the British Museum's board is: the
  seals and clay are the players' own things on the table, the board is the board.
- **Pieces slide along the route** (the bridge path reads); the dice are handed to the next thrower round
  the board's side, and the toy flicks them across its own end, never onto the board or a stack.
- **Words:** "Each end is a player" gone; the middle-lane rule said plainly; a throw of none passes the
  turn.
- **Sound:** each player plucks their own place on the lyre, the throw counted on the high strings, the
  turn sounded on the thrower's string; the limiter's ceiling at 0.66 so the film's encoded peaks stay
  under -1.5 dBFS. The lyre's grave checked by fetch: grave 789, the King's Grave (SOURCES.md).
- **Brisker:** about two seconds a throw; the self-played game now in five to eight minutes.
- **Restore:** save and restore in `saving.rs` with tests: a save restored and saved again is the same
  text, switched rules and a finished game come back as they were, junk changes nothing; a rule switched
  while a throw waits re-reads it (a throw is never left waiting with no move).

## Round 2 (December 30, 2026)

Verdict: a big improvement: the board fills the phone and looks like the British Museum's; the pieces good
to touch; the seal score the best idea in the build; the end reads. Weakest: whose turn it is still can't be
told at a glance, only a slow shift in light and where the dice lie; the two clay plaques look like
decoration, nothing says they are the toy's player; before a game the strips are empty grey slabs; dice
thrown near the plaques and the board's edge; the ⋯ mark beside the near seal; the rules' last line
scaffolding; the sound mostly dice clicks, no lyre phrase heard. Ship: no; close.

What was done:
- **The turn on the table:** the lamp moves to the mover in about a tenth of a second (was half a second),
  lighting their end, strip, seal and dice warm and bright (×1.14), their stacks in the notch and the toy's
  player for them; the other end, its stacks and its player sink into a cool dusk (×0.56).
- **The toy's player reads as a player:** his tag is now a seated man on a crossed-leg stool at his own
  board on a stand, its pieces standing on it (the side view borrowed from Egyptian senet paintings, said
  so in SOURCES.md); on his turn his hand rises over the board holding a piece, waiting it rests on his knee,
  so the tag moves every turn he plays. Both tags on one side of the phone.
- **The strips read as seals before a game:** ahead of the seal the last game's impression is left faint,
  smoothed over in patches; the rolled figures stay full and matt.
- **Dice clear:** handed round the side of the board away from both tags; their ground keeps a quarter
  square from the board's frame and clear of the seal held up (now lifted in place, not toward the board).
- **Clear of the frame:** the strips sit 46 points in on a tall phone (clear of the sensor housing and
  home bar) and in the middle of each end, clear of the corner buttons both ends (64 points, tested); the
  borne-off pieces stand in the notch by the exit square, the waiting ones by the entry, so nothing sits
  beside the strips in the corners.
- **Words:** "The seated man on a clay tag is the toy, playing that end: tap him and he plays harder. Touch
  his end to play it yourself. The rules are above." (85 words in all.)
- **Sound:** the lyre answers the turning moments with phrases chosen among several and never the same
  twice running, loose in time as a hand plays: a rosette's dichord and a turn, a knock-off's falling run,
  a climbing phrase for each piece home, a tune for the win; the dice 4 dB under the lyre (-20 LUFS, peak
  -4.2 dBFS).

## Round 3 (December 30, 2026): passed

Verdict: passed. Polish only: each player's clay tag sat in the middle of the table's side, belonging to
neither end; the win had no one clear moment; the waiting stacks in the notch beside the bridge read as
pieces in play; the lyre counted every throw of a number the same way; the ⋯ near the near seal.

What was polished, closing the loop (passed, and only polish left):
- **Each tag at its own end:** beside that end's dice, past the strip's end, above the corner's buttons
  and short of the board; the dice's ground stops short of it (`Layout::token`, `dice_ground`; the layout
  test at four sizes holds both clear and in their own half).
- **The win, one moment at the winner's end:** as the seventh figure is rolled and the strip fires, the
  winner's seal is held up large over its strip, the pale dust in its cuts showing its figure whole as it
  turns slowly by; the toy's player there rises off the table, larger, his shadow under him, his hand up
  with a piece; the lyre ends the winner's tune with a closing phrase down to the lowest string, rung with
  the fifth over it. Nothing else on the screen changes: no flash (test
  `the_win_is_one_moment_at_the_winners_end`, `the_win_closes_with_a_phrase_after_the_tune`).
- **The waiting stacks off the board:** beside its frame on each player's own side, their side of the
  table's middle, by the squares they enter on; the notch holds only the pieces borne off. A finger on a
  person's own piece is theirs wherever it lies (the exit squares lie in player 0's half), so two people can
  each lift their own pieces anywhere (test `a_persons_piece_is_theirs_in_either_half`).
- **The throw counted in its own figure:** one pluck for each white tip, in one of seven figures on the high
  strings, never the last throw's, the beat a little loose.
- **The ⋯** is the frame's own button; the near seal, held large too, keeps clear of it.
- Rechecked on its own target: the tests (62), the plans, chaos (and `--deep`), listen (48 k, 44.1 k, the
  rate moved) and flashes pass; save, restore and save again is the same text.

The loop is closed.
