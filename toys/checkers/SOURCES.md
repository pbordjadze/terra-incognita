# Checkers: sources

Pool checkers as it is played in Vine City, Atlanta, by the American Pool Checkers Association's rules, cut
and printed as Hale Woodruff's Atlanta linocuts were, and heard on a 1927 Atlanta 78. Every page below was
fetched on December 28–29, 2026; quotations are as fetched (some pages could only be read in short
excerpts, and those are marked as paraphrase).

## The real thing

### The place and its players

Pool checkers is the checkers of Black communities across the American South, and its home in Atlanta was
the Georgia Pool Checkers Association's club in Vine City. The Bitter Southerner's article on its champions
(https://bittersoutherner.com/unsung-southern-champions-pool-checkers):

- The club is a "shotgun house in Vine City, just west of downtown", at the corner of Griffin Street and
  Martin Luther King Jr. Drive (paraphrase of the page's directions).
- Pool checkers differs from straight checkers in that "all pieces, not just kings, can move backwards", and
  kings slide "several squares in a single turn, much like a queen in chess".
- The game has been played on boards in barber shops, on porches and under shade trees, and when there were
  no real pieces, "Soda caps would do just fine".
- Players are heard "slamming" pieces against the board while they talk; losers bought cookies and sodas for
  the room or put a dollar in a jar (paraphrase).
- The Georgia Pool Checkers Association was the first local chapter of the American Pool Checkers
  Association, formed in the mid-1960s to standardise the rules (paraphrase). Today about a dozen members,
  mostly men in their sixties and seventies.

Vine City (https://en.wikipedia.org/wiki/Vine_City) lies just west of downtown Atlanta; its southern edge is
Martin Luther King Jr. Drive (formerly Hunter Street), with the Atlanta University Center to the south. It
was "a predominantly African-American residential area" from the late 1800s; Martin Luther King Jr. moved
there in 1967. The toy's light is the corner of Griffin Street NW and MLK Jr. Drive, **-84.4087, 33.7537**
(placed from the street grid, not surveyed).

Other public checkers of the same kind, read while choosing the place: Checker Park, under the I-4 overpass
on South Parramore Avenue in Orlando, where "Most of the men have been playing here for decades"
(https://www.cfpublic.org/2015-08-21/checker-park-a-constant-amid-an-evolving-parramore-neighborhood); and
Wikipedia's American Pool Checkers page (https://en.wikipedia.org/wiki/American_Pool_Checkers): the game "is
mainly played in the mid-Atlantic and Southeastern US and in Puerto Rico" (paraphrase).

### The rules

The American Pool Checkers Association, "The Rules of APCA Tournament Play"
(https://www.americanpoolcheckers.us/index.php/history-of-the-apca/tournament-results/the-rules-of-apca-tournament-play).
Quoted where the page could be quoted; the rest paraphrased from it. Where each lives in the code:

| Rule | What it says | Here |
| --- | --- | --- |
| 1 | "The standard American pool checker playing board will consist of 64 squares, 32 dark and 32 light in color." | `game/board.rs` |
| 2, 4 | The board is set so the bottom corner square on the left is dark; pieces stand on and play from the dark squares. | `board.rs` (`at(7, 0)` is dark; test `the_board_is_numbered_as_players_number_it`) |
| 5 | "The black or darker in color pieces must always be placed on the first twelve dark squares of the board." | `Position::start` |
| 7 | "The first move must always be made by the person having the black pieces." | `Position::start`, test `black_opens_with_seven_moves` |
| 14 | A single man moves forward only; it captures forward and backward. | `moves.rs` (`men_back`), tests `a_man_moves_forward_only`, `men_capture_backwards_in_pool_only` |
| 15, 18 | A king moves forward or backward any number of open squares; it captures from any distance and "may capture by moving over and then as far past the captured man or men as desired". | `moves.rs` (`flying`), tests `a_flying_king_*` |
| 17 | "A single piece captures by moving over the captured piece to the vacant square behind it." | `Jumper::over` |
| 19 | "Captured men are removed from the board only when the capturing play is completed." | `Jumper` keeps taken pieces as obstacles; test `a_taken_piece_stays_until_the_jump_is_done` |
| 20 | "A player must take a 'complete jump'": every checker the jump can reach, not some of them (no rule of the most: which way is the player's). | `Jumper::jump` (a flying king lands where the jump goes on); tests `a_jump_goes_on_to_the_end`, `which_way_to_jump_is_the_players_but_not_the_most`, `a_flying_king_must_land_where_the_jump_goes_on` |
| 21 | "All capturing moves are compulsory." | `moves::legal` (`forced`), tests `captures_are_forced`, `without_forced_captures_a_quiet_move_may_be_played` |
| 16, 22, 23 | A man jumping onto the king row that must jump on through it does not become a king there; it is a king only if its jump ends on the king row. | `Jumper::finish`, test `a_man_jumping_through_the_king_row_goes_on_uncrowned` |
| 25 | A player wins by capturing or blocking all of the opponent's pieces. | `Game::refresh`, test `no_move_left_loses` |
| 26 | "If during any of these the same position repeats itself three times the game ends in a draw." The stronger side must win within thirty moves, the count restarting at twenty after a capture or a crowning; the weaker side calls it. | `Game::play`: the third repetition draws; thirty moves each with nothing taken and nothing crowned draws (simplified: the toy calls the count for the weaker side from the start and always counts thirty, never twenty). Tests `the_third_repetition_draws`, `thirty_moves_each_with_nothing_taken_draws` |
| 27 | With four pieces left, all kings, three against one, the lone king must be caught within its own thirteen moves or it is a draw. | `Game::lone_side`, test `a_lone_king_that_lasts_thirteen_moves_draws` |

Not kept: the touch-move rule (12, 13: the toy lets a cap be put back), clocks and forfeits, Rule 28's "long
line" count. Colours: the APCA's tournament boards are green and buff with red and white pieces (Rules 1, 3);
the toy's board is a painted plywood one, cut in black, and its pieces soda caps, as the club's players said
they used when they had no others.

**Straight checkers** (the switches off): with men that jump forward only and kings that step one square,
these same rules are English draughts / American checkers as most families play it: forced captures,
multiple jumps, a man crowned on the far row ending its move (it can jump on from there only backward, as a
man, which straight checkers doesn't allow). Wikipedia's Draughts page (https://en.wikipedia.org/wiki/Draughts):
"When capturing an opponent's piece is possible, capturing is mandatory in most official rules", and
"Multiple enemy pieces can be captured in a single turn provided this is done by successive jumps made by a
single piece"; its table gives pool checkers as 8×8 with the double corner at the near right and Black first,
"Any sequence may be chosen, as long as all possible captures are made". The test
`straight_checkers_perft_from_the_opening` holds the move generator to straight checkers' published perft
counts from the opening (7, 49, 302, 1469, 7361, 36768).

**Notation.** Squares numbered 1 to 32 as checker players number them, Black's back row 1 to 4; a move is
"11-15", a jump every landing, "15x22x29" (`Move::to_line`, `Game::from_line`, which refuses anything not
legal where it is read).

### The engine

Written here: negamax alpha-beta (Knuth and Moore, "An Analysis of Alpha-Beta Pruning", Artificial
Intelligence 6, 1975) with a principal-variation window, iterative deepening, a transposition table on Zobrist
keys, killer moves and a capture-only quiescence, as the Chess Programming Wiki describes each
(https://www.chessprogramming.org/Alpha-Beta, /Iterative_Deepening, /Transposition_Table, /Zobrist_Hashing,
/Killer_Heuristic, /Quiescence_Search). No code from any other engine. The evaluation is the ideas any
player is taught (kings worth far more than men, men worth more as they advance, the centre, the back row
kept while the other side has no king, the long diagonal for a flying king, trade down when ahead); its
numbers are invented and tuned only by playing.

It thinks in slices of 5,000 nodes a frame (about 1.7 ms on the shared Linux VM, which is slower than a
phone), stopping mid-tree; the table keeps finished subtrees, so the next frame's search of the same depth
runs ahead of where the last stopped. Three strengths, shown as soda bottles beside the toy's side: one
bottle, two plies and a random nudge of up to 0.9 men a move; two, six plies and up to 0.18; three, as deep
as 600,000 nodes reach, no randomness.

## The look

Hale Woodruff came to Atlanta in 1931, at the invitation of Atlanta University's president John
Hope, to build an art department for the Atlanta University Center, which borders Vine City. Spelman College
Museum of Fine Art's story on Google Arts & Culture (https://artsandculture.google.com/story/KQXBop1_4Z3SAA):
in 1933 he began a series of woodcut and linoleum-cut prints of the new buildings on the Atlanta
University, Morehouse and Spelman campuses and of the community around them (paraphrase); Amalia K. Amaki:
"Woodruff also gained distinction for creating stark, graphic portrayals of Southern life in black-and-white
linoleum prints."

Princeton University Art Museum, *Selections from the Atlanta Period*
(https://artmuseum.princeton.edu/art/collections/objects/65197): "1931–46, printed 1996"; "Linocuts on Thai
Mulberry paper in dark blue linen covered portfolio", "Printed at Robert Blackburn Printmaking Workshop, New
York"; Woodruff "exploited the stark linearity of the linocut medium". The Met, MoMA, the Hood Museum and
Syracuse University hold prints of the series (*Relics*, *Returning Home*, *Coming Home*, *Sunday Promenade*).

The process (Wikipedia, Linocut, https://en.wikipedia.org/wiki/Linocut): "A design is cut into the linoleum
surface with a sharp knife, V-shaped chisel or gouge, with the raised (uncarved) areas representing a reversal
(mirror image) of the parts to show printed. The linoleum sheet is inked with a roller (called a 'brayer'),
and then impressed onto paper or fabric. The actual printing can be done by hand or with a printing press."
Linoleum has "no directional grain and does not tend to split", so its prints "lack the often angular grainy
character of woodcuts".

As built, the long way:

- **The block.** Every picture is a linoleum block: what is cut away prints as paper, what stands takes the
  ink. The fixed part (the board's squares, its frame, the table) is cut by the press's shader
  (`press.wgsl`): light squares cleared, with a ridge the gouge left now and then; dark squares cut in
  parallel V-gouge lines, each square's lines its own spacing and angle; a cleared frame with one line left
  standing; the table left standing and inked, its grain and plank joints cut out, bending round knots. The
  moving part is cut again for each print (`print.rs`, `scene.rs`) into a sheet that says, for each pixel,
  cleared, standing or lined: the caps (each cleared round first, so it stands clear of the hatching; Black's
  face up, inked, its 21 flutes and a star cut in; White's face down, cleared to the cork inside a standing
  rim), a crowned cap's second cap below it, a held cap's hatched shadow, the soda bottles (cut out white
  from the black table, as a cutter shows a thing in light), the taken caps' piles, a person's marks (a
  movable cap's square cleared, a ring where a lifted cap may land, two cuts across a cap a half-made jump
  has taken).
- **Whose turn, and who plays.** A lamp hangs over the table and lights a pool round the seat of the side to
  move: there the grain is cut wide, thinning toward the pool's edge in a run of narrower cuts, as a cutter
  shows light by clearing more of the block; it fades across from one seat to the other as each move lands
  (0.8 s). At a game's end the winner's seat stays lit, the loser's goes dark, the winner's caps hop and his
  taken caps beside him are squared into rows, one by one, to be counted. The toy plays a side as a man at
  that end, seen from high across the table as Woodruff cut the people of Atlanta: a figure left standing in
  ink, its forms parted by the white line the gouge cuts round each (sleeve from coat, face from collar,
  brim from face), its features a few cut strokes; a coat with its lapels, a white shirt and tie, a felt
  hat's brim and pinched crown. His arms are a real arm's length (worked out as a two-bone arm in three
  dimensions and seen from above and in front); at rest his forearms are folded on the table; he reaches
  with the hand on the cap's side, his fingers at the cap's back edge, and slides it; for a cap past his
  reach he gets up and leans in over the board, the other hand propping him. His soda bottles stand at his
  right, one to three: a tap stands one more on the table from beside him, or takes two off. A person who
  takes his side sends him off the sheet; when the side is left alone he sits back down. Once the winner's
  caps are counted the two players lean across and shake hands over the board's middle, the two right
  hands clasped, pumped and held while the counted caps stand beside the winner (a person's opponent offers
  his hand): the end of a game as a thing done at the table, not a sign. (The handshake is the toy's, the
  courtesy every club game begins and ends with; not from a source.) While his hand goes for a cap, the
  square it will land on is ringed, as a lifted cap's landings are for a person.
- **The printing.** Twelve prints a second (four with Reduce Motion), each pulled anew: the block laid a
  little differently on the paper (the register, up to about a point and a half), the edges never quite where
  the cut was (hand burnishing), a brayer's faint bands and starved specks (salt), on a new sheet of cream
  mulberry paper with its own long fibres. Black ink, a warm black, thinner where fibres stand through it.
- **Invented:** the motion itself (Woodruff's prints are stills; here a print is a frame), the soda caps'
  and bottles' designs (no brand), the hatching angles, the knots, the lamp, and the player (no one real).

## The sound

Victor came to Atlanta to record; the New Georgia Encyclopedia's article on Blind Willie McTell
(https://www.georgiaencyclopedia.org/articles/arts-culture/blind-willie-mctell-1898-1959/): he showed "an
extraordinary range on the twelve-string guitar", having switched from six-string to twelve for volume on
the city's streets; his first recording was in 1927 for Victor Records; he "played for tips on Atlanta's
Decatur Street, a popular hangout for local blues musicians"; John Lomax recorded him for the Library of
Congress in 1940. The page describes the Eastern Seaboard / Piedmont style as "lighter, bouncier rhythms and
a ragtime influence".

As built (`sound.rs`), synthesised live from the game, nothing recorded:

- **The caps** (the heart of it): a crown cap set down on plywood: three low board modes (about 150, 230,
  390 Hz, 25–45 ms) under three tin modes (about 2.9, 4.3, 6.1 kHz, 15–30 ms), a click, and a quieter second
  touch some 25 ms later as the crimp settles. Each landing of a jump sounds; the last of a move is slapped
  hardest, hardest of all when the toy plays (the club's players slammed theirs). A taken cap clinks onto
  the pile, a crowning is cap on cap (a longer ring), a lift a little scrape, a cap that can't go sliding
  back a hush of noise, the soda bottles a glass clink each. Invented from the physics of struck plates;
  the frequencies are not measured from a real cap.
- **The guitar** the game plays: a twelve-string by Karplus and Strong's plucked-string method (Karplus and
  Strong, "Digital Synthesis of Plucked-String and Drum Timbres", Computer Music Journal 7(2), 1983): each
  course two strings, the low four an octave apart and the top two in unison, a little apart in tune. Each
  move plucks a note on E's blues scale chosen by the column it lands on, White's on the treble, Black's on the
  bass; a jump a semitone up (a hammered blue note); a win a blues turnaround (a line falling by half steps
  under the high E, then B7), a draw a soft E chord. Under each move the thumb's alternating bass, the low
  E and then its octave, as a Piedmont picker keeps it going. Invented: the mapping from moves to notes.
- **The record:** everything through a 78's band, about 120 Hz to 4.5 kHz (electrical recording's reach in
  the late 1920s, an approximation not measured from a Victor side), a soft limit as a cutting stylus
  overloads, the shellac's hiss and crackle, a tick once a turn at 78 rpm, the turntable's slight wow.

## Where the game comes from

- **Title:** Fierges, then dames (the game on the chessboard with alquerque's men)
- **By:** southern France, about 1100
- **How:** Alquerque's rules were put on the chessboard; as dames and draughts it crossed to England, and to
  America as checkers.
- **Link:** The World Draughts Federation's history, https://fmjd64.org/a-history-of-draughts/
- **Lon/lat:** 2.35, 43.6 (Languedoc, southern France: the region, not a recorded place)

The FMJD page (paraphrase, as fetched): historians date modern draughts to the 12th century, probably in the
south of France, when alquerque's rules were combined with an 8×8 chessboard; the game was called Fierges and
its pieces "ferses", the chess queen's name; by the 15th century it was the Jeu de Dames. Alquerque's 5×5
board and twelve men each is far older. The date is contested: tradgames.org.uk
(https://tradgames.org.uk/games/Draughts.htm): "H.J.R. Murray believed the genesis occurred in the 1100s",
while "David Parlett's more recent history of board games puts it later with the first possible reference
at 1380 in England."
