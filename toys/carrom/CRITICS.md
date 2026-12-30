# Carrom: critics' log

Each round: a fresh critic given only the brief, the evidence (stills, the film) and the earlier verdicts.

## Round 1 (December 29, 2026): ship no

First impression: a loud red-and-yellow sunburst, then a board that reads as carrom at once; small chips and
rows of rings top and bottom that meant nothing; the striker on a red base line. The pull-back with dotted aim
clear; the iPad's four the best picture. Weakest: on the phone the board ~45% of the height and the sunburst
given more room than the game, reading as pop-art dots, not a Sivakasi label (no figure, no lettering, no
misregistration); nothing happening in the 20 s film (coins barely moving, no pocket, no end of a board).
Fixes asked: the board bigger and the bands given a real label's content (a cartouche, a figure, a plate off
register); the centre's red dot reads as a second queen; the score readable cold (whose board, who has the
queen, how far to 25), each player's turned to them; each shot a visible event, a crisp break first; the end
of a board and of a game shown. Words: "Touch a side to take it", "carromman", "The striker's due", "Boric
powder" unclear. Sound: the radio never heard.

What was done:
- The board's frame is the thinnest a real board has (5 cm) and the board bleeds to the phone's edges: the
  playing surface 6% larger. A square board can't take more of a phone's height; the bands now hold the game.
- Each band is a label's cartouche (`label.rs`), the right way up for its player: the toy's player drawn as
  an old club player in a turban (his strength the three stars over his head, a printed hand on his
  medallion's rim breathing slowly: a seat for your hand), or a person's open hand once someone sits there;
  the side's points in big block numerals, a ruler to 25 with 25 at its end, their colour of coin, the queen
  beside it when she is theirs (ringed while she waits to be covered), nine slots filling as their nine go
  in, and eight pips along the border for the game's eight boards.
- Whose turn from both ends: the label's sunburst radiates only from the mover's medallion (the other band is
  plain yellow), and the mover's figure reaches toward the board.
- The ground printed solid, the halftone kept for tints; the press's own slip doubled to about a point, so
  the paper shows where colours miss.
- The centre circle printed as rings, no red disc.
- The film opens with the toy's hand drawing back for the break; the flick lands a fifth of a second in. The
  toy's own games are brisker (its hand and the pause between strokes shorter while it plays every seat): a
  stroke every two seconds or so. A pocket throws out a printed burst of rays (pink for the queen).
- A won board stands 3.6 s and its points are counted in: the loser's coins left are ringed one by one as
  the winner's numerals and ruler climb, each with a note and a click. A won game: the winner's arms up with
  a marigold garland, fireworks bursting round their label, the other's head bowed. `plans/ending.json`
  films it from a restore five strokes from the end (`examples/nearend.rs`).
- Words: the rules say plainly who the turbaned man is and how to take his place or change his strength;
  "coins" for carrommen; the switches "Pocketed striker costs a coin" and "Powder on the board".
- The radio strikes up at every board's break (a chord and a climb), plays each pocket of yours, and counts a
  won board's points in.

Checked in renders before round 2 (December 30, 2026): the board takes the phone's whole width at 390×844
(the bands its two labels, the mover's in the sunburst); the break flicks in the first fifth of a second and
the pack is scattered by 0.6 s, a pocket's burst at the corner by 1.5 s; the toy strokes about every two
seconds. `plans/ending.json` now restores three strokes from the end (it had five, and eight seconds of a
nearly empty board): the queen is covered at 4 s, the board's points counted in from 15 to 19, the winner's
garland and fireworks stand from about 5 s to 15 s, then a new game is broken. On an iPad's four the side
players' labels were slivers (77 points deep against the ends' 180): the board now takes 72% of the short edge,
not 78%, so the sides' labels read.

## Round 2 (December 30, 2026): ship no

Weakest: still pop art, not a Sivakasi label: Ben-Day dots over everything, the board's surface too; no
lettering (no brand, no display type); inks in perfect register; the figure clip art. Fixes asked, ranked: the
label's grammar the long way (a lettered title cartouche, an ornate border, flat spot inks off register, the
halftone off the plywood, the figure redrawn as printed); the end of a board and of a game shown (the 20 s film
stayed at 0–0; the ending was a game won by boards at 19, not at 25); the far player's upside-down 7 read as L;
the radio inaudible (a tune over the clicks); whose turn obvious cold (the two plaques nearly alike); the eight
dots, the pink hand and the three stars unexplained, the queen like the base lines' red circles. Words: the
sentence around "The rules are above." plainer; the queen's cap at 22.

What was done:
- The press prints flat spot inks only, no screen: six plates (a buff added for the plywood and the skin), each
  a point or so out of register, the black key overprinting as a printer's does (`print.wgsl`, `plate.rs`). The
  playing surface is one solid buff.
- Each label: a beaded blue border with a rosette at each corner, a vermilion ribbon with swallowtail ends
  lettered QUEEN BRAND in chamfered block capitals with a key line and drop shadow (`letters.rs`), the score
  in inline figures underlined, the seven barred (upside down it is no L). No Tamil: no licensed font.
- The old club player redrawn (`figure.rs`): one silhouette of tapered brush strokes in a key line, flat
  colours inside, interior lines over them, cut to his roundel but for a reaching arm with a striker under his
  finger.
- Whose turn: the mover's label lifts off the sheet over its shadow and keeps the sunburst; the waiting label
  prints quiet, in black and blue only. At a game's end the loser's label prints quiet.
- Cut: the eight board pips, the pink hand on the rim. The stars sit on a ribbon under his roundel and the
  rules say what they are. The queen is pink with a yellow star.
- The film opens on a seed (`OPENING`, found by `examples/opening.rs`) whose breaker clears the first board in
  eight strokes at full strength: won at about 18 s, counted in to 11 while he cheers, the next board set by
  22 s. `plans/ending.json` restores three strokes from the end of a game won at 28 (`examples/nearend.rs`,
  seed 5; saves now keep their seed, and a restore sets the strength before seating the toy, which it didn't).
  A won board's coins, slots and colour stay the board's while it is counted.
- The radio plays a tune (lead accordion and piccolo in Mohanam over tuba and bongos) at each break, each won
  board and a won game; by spectrum (`tools/toys/carrom/radio.py`) every 0.17 s window of the break and the
  board's end has a pitched peak 35–60 dB over the rest, on the tune's notes.
- Rules: "The pink queen adds 3 to a board you win if a coin of yours follows her in, unless you have 22 or
  more. The rules are above: switch any off." (85 words.)

Checked before round 3 (December 30, 2026): every plan played on the toy's own target; chaos and --deep pass
(frames 1.8 ms 1 in 100, slowest 2.5 ms); listen passes (peak 0.93); no flashes (at most 1 a second).

## Round 3 (December 30, 2026): passed but for four

Asked: the line round "The rules are above." plainer; the queen pink on the board but red in the museum's
words; the printed hand in a roundel not reading as your seat; a pink line from the striker to the far label.

What was done:
- Rules: "The rules are above. Turn a switch off to play without it." on its own line (85 words in all).
- The museum's laws: "the queen (red; pink here)"; the rules and the board say pink.
- A seat someone has taken reads YOU on the blue ribbon under its hand, where the toy's stars would be; the
  rules say "your hand takes his place".
- The pink line was the pull drawn to the finger wherever it was, so a far player's reach crossed their own
  label. Now the striker's ghost is drawn back behind it on a tapering band, as far as the shot is strong.
