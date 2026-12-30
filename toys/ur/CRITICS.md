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
