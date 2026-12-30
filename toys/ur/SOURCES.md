# The Royal Game of Ur: sources

The race game of the royal cemetery at Ur, played on its shell-and-lapis board with four tetrahedral dice,
its turns told by the players' cylinder seals rolling across strips of wet clay. Everything is made from
code: no recordings, no pictures, nothing fetched at run time. Every page quoted here was fetched on
December 28–29, 2026.

## The game

### What survives, and what is a reading

Leonard Woolley "discovered five gameboards of the Game of Ur during his excavation of the Royal Cemetery
at Ur between 1922 and 1934" (Wikipedia, *Royal Game of Ur*, <https://en.wikipedia.org/wiki/Royal_Game_of_Ur>).
The British Museum's board, 1928,1009.378, is dated "-2600/-2400" (Google Arts & Culture, *The Royal Game of
Ur*, <https://artsandculture.google.com/asset/the-royal-game-of-ur/MwE2MMZNSKiTwQ>):

> "This game board is one of several with a similar layout found by Leonard Woolley in the Royal Cemetery at
> Ur. The wood had decayed but the inlay of shell, ..."

> "some sets of gaming pieces of inlaid shale and shell were excavated at Ur with their boards. ... Dice,
> either stick dice or tetrahedral in shape, were also found."

No rules survive from Ur. Irving Finkel read them, for a later form of the game, from a cuneiform tablet
(Irving L. Finkel, "On the Rules for the Royal Game of Ur", in I. L. Finkel (ed.), *Ancient Board Games in
Perspective*, British Museum Press, 2007, pp. 16–32):

> "In Babylon, on 3 November, 177–176 bc, the Babylonian scribe Itti-Marduk-balatu completed the careful
> writing of a most ..." (the tablet BM 33333B)

What Finkel says the third-millennium game had:

> "Each of the two players has seven identical pieces, while the dice associated with the finds were either
> tetrahedrons or four-sided stick dice. Tetrahedal dice from Ur are made of stone or lapis lazuli. ... In
> each case two corners are distinguished by inlaid points which provide the score when they fall
> uppermost, so that tossing a single tetrahedron gives two chances out of four."

What he reads from the tablet, for the first-millennium board with its run of twelve squares:

> "6 A piece landing on a square occupied by the opponent knocks off that piece, which must start the route
> over again after throwing the specific starting throw needed. 7 Pieces on a rosette square are safe from
> being knocked off. ... 8 Exact throws are needed to move the pieces off the end."

And what he proposes the rosettes did before that:

> "Let us suppose that originally, in the game's earlier manifestations, the rosettes were lucky in a very
> simple way: a player who landed on one gained a second throw".

### The rules this toy plays

The rules modern players call Finkel's (RoyalUr.net, <https://royalur.net/rules>): "Players start with seven
pieces each", "4 × tetrahedral dice", "Landing on a rosette grants an extra roll of the dice", "Pieces on
rosette tiles are safe from capture", "You need an exact roll to take a piece off the board", and a turn is
skipped only with no move: "Otherwise, you must move a piece!"

The route: each player's four private squares away from the bridge (the fourth a rosette), the eight squares
of the middle row (the fourth of them the central rosette, where the toy's switch makes a piece safe), and
two private squares back on the small block (the second a rosette), then off. A throw is the white tips up
on four dice, 0 to 4, with chances 1, 4, 6, 4 and 1 in 16. A throw of 0, or one with no legal move, passes.

### Where modern play differs from the tablet

- The tablet has five pieces a side, each different (Swallow, Storm-bird, Raven, Rooster, Eagle), counters
  and stakes, a numbered die and a yes-no die or astragals, and its board has the later twelve-square middle
  run. Ur's boards had seven identical pieces a side and tetrahedral dice: the modern game puts the tablet's
  knocking off, safe rosettes and exact bearing off onto Ur's board and Ur's equipment.
- The extra throw on a rosette is Finkel's proposal for the early game ("Let us suppose"), not on the
  tablet; RoyalUr.net goes further and says the whole ruleset was "created by Irving Finkel ... with the goal
  of making a fun game", and that it is "a common misconception" that it is the tablet's.
- The route across the board is a reconstruction. Finkel, of the route he draws: "it must be clearly stated
  that there is no evidence on the point."

### The switches

All three on is the game above. Each turned off is one of the tablet's or Finkel's rules taken away, so a
player can feel what it does: "Rosettes throw again" (off: a rosette is only a square), "Middle rosette is
safe" (off: a piece there can be knocked off), "Exact throw to bear off" (off: any throw that reaches past
the end takes a piece off). The rules a game was played under are in its record.

### Moves as text

A move is `<throw>:<from>`: `3:5` is a throw of three moving the piece on route square 5; `2:0` enters a
piece; `0:-` is a pass. A game is a first line `rules 111` (the three switches) and then its moves, each
checked against the position before it is played (`game::Move::from_line`); a game restores from its record
by playing it again.

## The engine

Expectiminimax over the dice (Wikipedia, *Expectiminimax*, <https://en.wikipedia.org/wiki/Expectiminimax>:
"a variation of the minimax algorithm", "firstly proposed by Donald Michie in 1966"): each throw a chance node weighing the five scores by 1, 4, 6,
4, 1 in 16, each move a max or min node, a rosette's second throw the same side's chance node again. The
leaf, the search and its slicing are written for this toy; nothing is taken from any engine (no GPL code).
The search is an explicit stack of frames held between frames, 10,000 positions a slice, with no thread.

Three strengths, chosen by touching the toy's player at an end it plays, a clay tag sealed with a seated man at his game, at that end beside the dice's ground on the phone's one side (one to three pits pressed under him):
looking no throw ahead with much noise on each move's worth, one throw ahead with a little, and four throws
ahead with none. Measured (`cargo run --release -p ur --example think`, on this machine, shared): the
deepest looks at about 67,000 positions a move on average, 4.9 ms of search spread over the frames, each
slice about 0.7 ms.

## Where the game comes from

- **Name where it began:** the Game of Twenty Squares (its Sumerian name is not known)
- **Place, era:** Sumer, about 2600 BC
- **How it reached us:** Played from the eastern Mediterranean to India until late antiquity, it lived on
  among the Jews of Kochi as asha until they left for Israel in the 1950s.
- **Link:** the British Museum's board, on Google Arts & Culture,
  <https://artsandculture.google.com/asset/the-royal-game-of-ur/MwE2MMZNSKiTwQ>
- **lon/lat:** 46.1031, 30.9626 (Ur, Tell el-Muqayyar, where the boards were found)

The British Museum's text (the page above): "Examples of this 'Game of Twenty Squares' date from about 3000
BC to the first millennium AD and are found widely from the eastern Mediterranean and Egypt to India. A
version of the Mesopotamian game survived within the Jewish community at Cochin, South India until modern
times."

Wikipedia, *Royal Game of Ur*: the game "remained popular until late antiquity, when it stopped being
played"; the Jews of Kochi played it as "Aasha" or "Asha" until the 1950s, when they began emigrating to
Israel, and there "each player had twelve pieces rather than seven, and the placement of the twenty squares
was slightly different." Finkel places the earliest boards' only other early parallel at "the
near-contemporary cemetery at Shahr-i Sokhta, Seistan, Iran." So "Sumer, about 2600 BC" is where and when the
oldest boards were made, not a proven first play.

## The place

Ur, Tell el-Muqayyar, in Dhi Qar, southern Iraq. UNESCO's *The Ahwar of Southern Iraq: Refuge of
Biodiversity and the Relict Landscape of the Mesopotamian Cities* (<https://whc.unesco.org/en/list/1481/>),
inscribed in 2016, takes in the ruins of Uruk, Ur and Tell Eridu with the marshes; Ur's ziggurat stands
there. Ur's lon/lat as the toy gives it: 46.1031, 30.9626.

## The look

### Cylinder seals, cut and rolled

A cylinder seal is a small stone cylinder carved into, and rolled across wet clay: "Most Mesopotamian seals
used depressions in the cylinder to make raised impressions on wet clay" (Wikipedia, *Cylinder seal*,
<https://en.wikipedia.org/wiki/Cylinder_seal>, paraphrased by the fetch; its list of stones includes
steatite, lapis lazuli and carnelian). Because the seal goes round, its figures repeat along the strip as
far as it is rolled.

How they were cut, period by period (Wikipedia, *Ancient Near Eastern seals and sealing practices*,
<https://en.wikipedia.org/wiki/Ancient_Near_Eastern_seals_and_sealing_practices>): Middle Uruk, "increasing
use of the drill, deeply cut designs smoothened with a graver"; Jemdet Nasr, "extensive use of the drill";
Isin-Larsa, "Drilling and filing with hand-held tools."; Old Babylonian, "Introduction of bow-driven cutting
wheels and drills during the mid-18th century BC".

The cutting wheel came late. M. Sax and N. D. Meeks, "The introduction of wheel cutting as a technique for
engraving cylinder seals: its distinction from filing", *Iraq* 56 (1994), 153–166
(<https://cambridge.org/core/journals/iraq/article/introduction-of-wheel-cutting-as-a-technique-for-engraving-cylinder-seals-its-distinction-from-filing/168720DCB026678AE76DFCDB50E4B40B>):
against publications placing it in the fourth millennium, they argue from tool marks that the wheel came
"probably not until the Old Babylonian period". So a seal of the royal cemetery, about 2600 BC, was cut
without a wheel, and this toy's are too.

The seal the look is after: Pu-abi's, British Museum 1928,1010.236, lapis lazuli, 4.4 cm by 2.3 cm, Early
Dynastic III (Google Arts & Culture, *Lapis lazuli cylinder seal*,
<https://artsandculture.google.com/asset/lapis-lazuli-cylinder-seal/eAGHetPBOwCC5w>): "This cylinder seal comes
from the grave of 'Queen' Pu-abi, one of the richest in the Royal Cemetery at Ur. The seal is engraved with a
banquet scene."

### How the toy makes it

Each seal is carved, as a depth map of the stone's surface unrolled, with the period's tools as code
(`carve.rs`): the drill (a round pit with the bit's cone at its bottom), the graver (a V-groove, cut in runs,
narrowing only where a run starts or ends) and gouging and hollowing for the larger bodies; the figure is
made from drilled heads and joints and graved limbs, as drill-and-graver seals are. Player one's seal is
lapis with its gold flecks of pyrite and carries the banquet's servant with a jar; player two's is a dark
stone (steatite or chlorite) and carries a rampant lion, the contest frieze's beast.

The seal keeps the score. Each seal carries its figure four times round, in four poses, and lies at the
head of a strip of smooth wet clay at its player's end. Each piece its player bears off rolls it a quarter
turn on, pressing one more figure into the clay as raised relief, so the strip is the count: seven figures,
a procession walking or clawing as it goes, is the game. On a player's throw their seal is held up off the
clay (its shadow stands away from it) and turned in the hand, and a lamp lights their end of the table;
the other end is in the dusk. The winner's strip, its seven figures done, is fired: the clay turns the red
of baked terracotta and loses its wet shine, as a sealed record was hardened.

The toy's player, at an end no one has taken, is a clay tag sealed with a seated man on a crossed-leg stool,
in the tufted skirt, as the cemetery's banquet seals seat their men (the banquet of Pu-abi's seal, above), cut
with the same drill and graver on a flat block (`seal::player`, two poses). Before him stands his game on a
stand, shown from the side with its pieces standing on top. That way of showing a player at a board is
borrowed: no picture of the game of twenty squares being played is known from Ur, and the side view is how
Egyptian tomb painters showed senet players ("Painting in tomb of Egyptian queen Nefertari (1295–1255 BCE)
playing senet"; "People are depicted playing senet in a painting in the tomb of the Fifth Dynasty vizier
Rashepses", <https://en.wikipedia.org/wiki/Senet>, fetched December 30, 2026). On his turn his hand is
raised over the board with a piece in it; waiting, it rests on his knee. The pits pressed under him are how
deeply he plays; a tap on him adds one, round again after three. A touch anywhere else on his end sits
there, and his tag is taken away. Each tag lies at its own end, beside that end's dice and past its strip,
both on the same side of the phone (player 0's right, player 1's left), so the dice handed round the other
side never pass over them. When he wins, his tag rises off the table, his hand up with a piece.

The board is the British Museum's, built as the original was (`inlay.rs`), laid down the table from one
player to the other (its big block at the far end) so it fills the phone: twenty shell plaques, each
incised and filled with black and red paste, some set with lapis and red limestone; lapis strips between
them and a black frame with small shell and lapis lozenges. Its designs and their places (the five rosettes,
the "eyes", the circled dots, the dotted squares) are drawn from the British Museum's photograph. The
pieces are shell and shale discs with five dots, as Woolley's sets have; the dice are lapis tetrahedra with
two white tips each, as Finkel describes.

### What is invented

The four poses are this toy's drawing after the period's figures: no seal of Ur is known to have been cut as
an animation, and rolling it a quarter-turn at a time is the toy's. The figures are simplified. Which design
is on each of the board's squares follows the photograph; their line work is redrawn. The clay strips at each
end, the seal as the score, the fired strip of the winner, the banqueter's tag for the toy's player, and the
pits that mark where a lifted piece may go are the toy's.

## The sound

The lyres of the royal cemetery are the oldest surviving stringed instruments: "Each lyre has 11 strings to
play on that would produce a buzzing noise that is repeated throughout the song" (Wikipedia, *Lyres of Ur*,
<https://en.wikipedia.org/wiki/Lyres_of_Ur>). The Penn Museum's bull-headed lyre: "ca. 2450 BCE", "Ur, Iraq", "Bull's head in sheet gold with lapis
beard found in grave 789 of the Royal Cemetery at Ur", object B17694B (Google Arts & Culture, *Lyre
Fragment, Bull Head*, <https://artsandculture.google.com/asset/lyre-fragment-bull-head/xwFWpRfCWqVzUg>,
fetched again December 29, 2026 to check the grave). Wikipedia's *Bull Headed Lyre of Ur*
(<https://en.wikipedia.org/wiki/Bull_Headed_Lyre_of_Ur>): "The lyre was found in "The King's Grave", near the
bodies of more than sixty soldiers and attendants." (Grave 1237, the Great Death Pit, held other lyres, not
this one.)

The Golden Lyre of Ur reconstruction (Tristan Le Govic, "The Golden Lyre of Ur", Harp Spectrum,
<https://harpspectrum.org/historical/The%20Golden%20Lyre%20of%20Ur.shtml>): "Strings made of cow gut were
offered by Bow Brand", "75 kg of Lebanon cedar"; "the buzzing noise resulting from the contact between the
strings and the bridge"; Bill Taylor: "The long gut strings of the lyre buzz in a satisfying growl, which
evokes the sound of the European renaissance bray harp"; "This validates ancient descriptions of the lyre
sounding like a softly lowing bull"; a CD, "Mesopotamian Poetry and Lyre Music". But "it is not possible to
determine the tuning of the strings from archaeological research".

Tuning comes from later tablets (Wikipedia, *Music of Mesopotamia*,
<https://en.wikipedia.org/wiki/Music_of_Mesopotamia>): "Two surviving tablets give instructions for tuning
string instruments" (UET VI/3 899, UET VII 74); "string instruments were tuned by alternating descending
fourths and ascending fifths"; "on a nine-stringed harp, the strings were numbered from one to five, then
back down to one"; seven named heptatonic scales.

### As built

Nine plucked gut strings (Karplus–Strong: a delay line a period long, a gentle low-pass in the loop), each
with a clipping contact in the loop that makes the bridge's buzz, over two body resonances; tuned by pure
fifths and fourths to a seven-note scale on D (147 Hz), its top two strings an octave over the lowest two.
The game plays it, each player's hand on its own place on the strings (player 0 near the middle, round;
player 1 near the bridge, bright): the thrower's own string sounds as their throw comes (D for player 0, the
A over it for player 1); the white tips are counted on the high strings, one soft pluck each, in a figure chosen for each throw and
never the last throw's; a sliding
piece plucks the string of each square it passes, louder the further along; landing plucks fuller. The moments that turn a game answer with a
phrase, chosen among a few for each and never the same twice running (`sound::PHRASES`), each note a little
loose in time as a hand plays: a rosette, the dichord of a fifth and a turn round its upper string; a piece
knocked off, the lowest strings struck hard and a run falling to them in its owner's hand; one borne off, a
phrase that climbs higher as the strip fills, with the soft hush of the seal pressed into wet clay; a game
won, every string swept up, the winner's tune, and a closing phrase down to the lowest string, rung with
the fifth over it, as the winner's seal is held up large over its fired strip, its figure rolling by. The dice sit under the lyre in the mix, heard, never over
it. A throw that moves nothing is a string stopped by the palm. The mix is held
2 dB under full scale by a soft limiter. The dice are four stone bodies knocking on dry clay and on each
other, from the simulation's own contacts (a click and short ringing modes, brighter stone on stone), and
rattling in a closed hand; the pieces click down onto shell.

Drawn, not attested: the scale chosen (which modern mode each Babylonian name is remains a reading), the
mapping of squares to strings, and every timbre (synthesised, nothing recorded or sampled).

## Licence

The code is the repository's (MIT). The quotations are short, for the record of what was followed, with
their sources.
