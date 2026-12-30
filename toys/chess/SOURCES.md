# Chess at Uig: sources

Chess as FIDE plays it, with the Lewis chessmen, at Uig on the Isle of Lewis (58.179 N, 7.026 W). Every page
below was fetched on December 28–29, 2026; quotations are verbatim. What is drawn or invented rather than
taken from a source is said under each heading.

## The rules

FIDE, *Laws of Chess taking effect from 1 January 2023* (https://handbook.fide.com/chapter/E012023). The
toy plays Article 3 whole and the draws of Article 5 and 9:

- En passant, 3.7.3.1–3.7.3.2: "A pawn occupying a square on the same rank as and on an adjacent file to an
  opponent's pawn which has just advanced two squares in one move from its original square may capture this
  opponent's pawn as though the latter had been moved only one square." "This capture is only legal on the
  move following this advance".
- Promotion, 3.7.3.3–3.7.3.5: "he/she must exchange that pawn as part of the same move for a new queen,
  rook, bishop or knight of the same colour"; "The player's choice is not restricted to pieces that have been
  captured previously." The four pieces stand up on the square and the player touches one.
- Castling, 3.8.2: "the king is transferred from its original square two squares towards the rook on its
  original square, then that rook is transferred to the square the king has just crossed." 3.8.2.1: the
  right is lost "If the king has already moved, or … With a rook that has already moved." 3.8.2.2: prevented
  for now "If the square on which the king stands, or the square which it must cross, or the square which it
  is to occupy, is attacked", or "If there is any piece between the king and the rook".
- Stalemate and dead positions, 5.2.1–5.2.2: "The game is drawn when the player to move has no legal move
  and his/her king is not in check"; "drawn when a position has arisen in which neither player can
  checkmate the opponent's king with any series of legal moves." The toy knows the dead positions of bare
  material (king against king; with one bishop or knight; bishops all on one colour).
- Repetition and the fifty moves, 9.2 and 9.3, with 9.2.3.1: a position differs if "at the start of the
  sequence a pawn could have been captured en passant" (the toy counts en passant only when such a capture
  is legal). **Changed:** in the Laws these draws are claimed by a player; with no arbiter on a phone the toy
  draws at once on the third time and the fiftieth move, rather than waiting for 9.6's fivefold and
  seventy-five.

The switches turn off, one at a time, three rules a reader can see go: the pawn's two-square first step
(3.7.2), castling and en passant. With the two-step off, en passant has nothing to take.

**The tests.** Perft counts from the Chess Programming Wiki, *Perft Results*
(https://www.chessprogramming.org/Perft_Results): the start position to depth 5 (4,865,609), Kiwipete and
positions 3 to 6 to depth 4 or 5, all in `cargo test`.

## The engine

Written here from the Chess Programming Wiki's descriptions, with no code from any engine: a 0x88 board with
Zobrist keys; negamax alpha-beta with iterative deepening, kept on an explicit stack so it can stop after any
number of nodes and go on next frame (3,000 nodes a slice, about 2 ms); a transposition table of 2^16 entries;
MVV-LVA ordering, two killers a ply and the history heuristic; a check extension; a null move (R = 2); and
quiescence search with stand-pat (https://www.chessprogramming.org/Quiescence_Search). The evaluation is
material and the piece-square tables of Tomasz Michniewski's *Simplified Evaluation Function*
(https://www.chessprogramming.org/Simplified_Evaluation_Function).

The three strengths are the candle's three lengths: depth 2 and 6,000 nodes with ±70 centipawns of noise at
the root (and now and then depth 1 and wilder); depth 5 and 60,000 nodes with ±15; and up to 400,000 nodes
with none. The noise is the toy's own choice.

**Alone,** before anyone touches it, the toy replays the Opera Game, from Wikipedia's *Opera Game*
(https://en.wikipedia.org/wiki/Opera_Game): "a chess game played in October or November 1858 at the Salle
Ventadour in Paris. The American master Paul Morphy played against two amateurs: the German noble Karl II,
Duke of Brunswick, and the French aristocrat Comte Isouard de Vauvenargues."

## The real thing

The Lewis chessmen, from Wikipedia's *Lewis chessmen* (https://en.wikipedia.org/wiki/Lewis_chessmen):

- "Almost all of the pieces in the collection are carved from walrus ivory, with a few made instead from whale
  teeth." "The Lewis chessmen were probably made between 1150 and 1200 AD", "commonly believed to have been
  made in Trondheim, Norway". "Today, 82 pieces are owned and usually exhibited by the British Museum in
  London"; the other 11 are at the National Museum of Scotland.
- "The kings are depicted sitting on thrones, wearing crowns, and holding swords"; the queens sit with "their
  right hands on their faces"; the bishops: "each holds a crozier and some also have books"; the knights ride
  small horses with spears and shields; "four of the rooks are shown as wild-eyed berserkers biting their
  shields with battle fury"; the pawns are plain, "tombstones" among them.
- "Some pieces bore traces of red stain when found (which has since vanished)".

The British Museum's own pages refuse this session's fetcher (403); its pieces are linked through Google Arts &
Culture (https://artsandculture.google.com/asset/the-lewis-chessmen/QwF6Au2fAMWStQ, fetched, 200). National
Museums Scotland's site refuses it too.

**Drawn, not copied:** each piece is drawn front on from those descriptions, not traced from a photograph. All
four rooks are berserkers here (of the real warders, four are); Black's pieces are the stained ones. The page,
fetched again on December 29: "Some pieces bore traces of red stain when found (which has since vanished)",
"possibly indicating that red and white were used to distinguish the two sides"; a study of the Edinburgh
pieces "found traces of mercury on the surface of the pieces", which its authors "suggested that this was due
to the use of the red pigment cinnabar." So White is walrus ivory, yellowed, and Black ivory stained cinnabar
red. **Invented, for a small screen:** the king's crown has three tall points and the bishop's mitre its two
peaks either side of a cleft, so each reads at a square's size (the carvings' crowns and mitres are lower).

## The place

Wikipedia's *Uig, Lewis* (https://en.wikipedia.org/wiki/Uig,_Lewis): "Before 1831, a local crofter discovered a
buried hoard of chess pieces, uncovered by a storm." "Pennydonald by Camas Uig was the place of discovery of the
Lewis Chessmen in 1831." "Camas Ùig contains a vast strand of shell beach which produces a fertile "machair"
fringe." Its caption: "Chessman standing on the Uig Dunes near the site where the Lewis Chessmen were
discovered." The coordinates, 58.179 N 7.026 W, are its infobox's. (*Lewis chessmen* notes that Caldwell and
others think Mealista more likely than Uig Bay; the toy keeps the usual account.)

**Drawn, not surveyed:** each player's margin holds the bay as a painted background (see *The look*). It is the
shape of a Hebridean bay, not a map of Camas Uig; the blackhouse is the islands' old thatched house, drawn from
no particular one.

## The look

*Noggin the Nog*, Smallfilms for the BBC, 1959–65: Peter Firmin's drawings and cut-outs, Oliver Postgate's
camera.

- Wikipedia, *Noggin the Nog* (https://en.wikipedia.org/wiki/Noggin_the_Nog): "Visually, the series was
  primarily inspired by the Lewis chessmen (of Norse origin); one of the stories is about Noggin playing
  chess with Nogbad the Bad." "The appearance of the characters was influenced by that of the Lewis chessmen in
  the British Museum."
- Wikipedia, *Smallfilms* (https://en.wikipedia.org/wiki/Smallfilms): "Setting up the business in a disused
  cowshed at Firmin's home in Blean near Canterbury, Kent"; Postgate "moving the (originally cardboard)
  characters himself"; "Noggin the Nog (1959–1965, black and white for the BBC"; "16 mm Bolex Camera used for
  all the Smallfilms programmes."
- Wikipedia, *Oliver Postgate* (https://en.wikipedia.org/wiki/Oliver_Postgate): "with Postgate moving the
  cardboard pieces himself", "working his 16 mm camera frame-by-frame with a home-made clicker".
- Wikipedia, *Peter Firmin* (https://en.wikipedia.org/wiki/Peter_Firmin): "Firmin made the sets, puppets and
  backdrops for the programmes".

**Colour.** The same page: "Production company Smallfilms made 21 programmes in black and white, and six in
colour"; "When the programme made a comeback in 1982 it ran for just six episodes and was made in colour"; the
books were "illustrated in full colour by Peter Firmin". The toy is filmed as those colour programmes were, not
the first black-and-white series (critic round 1 found the grey film cold and the stained side lost in it).

**The process as built.** Each chessman is drawn once, at the start, in pen and wash on white card (outlines in
a pen of varying width, washes of colour, hatching for the dark folds, the line wavering a little as a hand's
does) and cut out with a margin of card, as a scissor would; on the side away from the lamp the card's cut edge
shows, the grey-brown core of the board. The background is painted once for the screen as Firmin painted
Smallfilms' in watercolour (`bay.wgsl`): each wash's pigment pooling dark at its edge and settling in the
paper's grain, the shapes outlined in brown ink. The board is a sheet of card on it, its dark squares washed in
slate, its pen lines and hatching over them, a gilt interlace round it (the patterns on the chessmen's thrones),
throwing its shadow on the picture. At each player's edge, the right way up for them, the bay at Uig: the
machair's turf and its flowers, the dunes and their marram, the shell sand, the sea in its turquoise and its
blue, a blackhouse on the hill, a boat with a tanned sail, gulls, the far hills and the sky. A moved card is
pushed toward its square a step at a time and photographed between steps: the cards move on twos (12 steps a
second), the camera shoots 24 frames. The rostrum has two lamps, one over each player's half: the side to move
has its lamp up, the other's turned down (over half a second, never a flash). The film is a colour print
(`cine.rs`, `print.wgsl`, the toy's own because the kit's film keeps one grey): the stock's curve and a warm fog
in the shadows, grain new each frame, the gate's weave, the lamps' slight flicker, a fleck of dust now and then.
A candle's flame is three cut-outs swapped under the camera. **Invented:** the step's size and the card's wobble
as it is pushed are the toy's, not measured from the films; no source here says Postgate used a pin, so the toy
says only that the cards are moved by hand. The bay is the shape of a Hebridean bay, not a map of Camas Uig.

**The lights.** A side played by the toy has a candle in a pricket dish, its length the toy's strength; a
side played by a person has an iron pan lamp. The flame burns on that side's turn. The lamp is of the crusie
kind; Wikipedia's *Betty lamp* (https://en.wikipedia.org/wiki/Betty_lamp): "The Crusie lamp consists of two
lamp pans, one above the other", "commonly made of iron or brass", "These lamps burned fish oil or fat
trimmings and had wicks of twisted cloth." The toy's is one pan on a stand, drawn, not from a museum piece;
the candle and the lamp as a choice of player are the toy's invention. By a toy-played side's candle sits the
toy's player, an old islander in a hooded cloak of green wool with his beard in his hand, drawn for the toy (no
character of the films); he rocks a little while he thinks, and a side a person takes has no one by its lamp.

## The sound

Vernon Elliott's music for Smallfilms. Wikipedia, *Vernon Elliott* (https://en.wikipedia.org/wiki/Vernon_Elliott):
"a British bassoonist, conductor and composer"; "he was asked to help Oliver Postgate by writing a bassoon theme
for Ivor the Engine"; Bob Stanley: "playful, but extraordinarily melancholy ... led by Elliott's bassoon with
support from woodwind, piano and the odd choir". *Noggin the Nog*: "These opening lines were accompanied by
Vernon Elliott's bassoon score."

**Synthesised here, none of it sampled:** a bassoon (a sawtooth reed through two formants near 450 and 1,150 Hz,
with breath and a slow vibrato) and a piano under it play short phrases in D dorian, written for the toy, not
Elliott's: a game's start, check, castling, a promotion, a mate, a draw, a candle chosen; and between them a
theme of two halves the bassoon keeps coming back to, the piano striking under its long notes, so the music
runs through the whole game. The heart of it is the
pieces: an ivory card set on a wooden board (the board's modes with the ivory's click), a capture, a lift, a
slide; the toy's clock ticking while it thinks; and the sea wind at Uig in gusts under it all. Mono at its
middle, printed through a 16 mm optical track's narrow band and its hiss.

## Where the game comes from

- **Name:** Chaturanga
- **Where and when:** Gupta India, about 600
- **How it reached us:** Carried west through Persia as shatranj, it became chess.
- **Link:** H. J. R. Murray, *A History of Chess* (Oxford, 1913), the Internet Archive:
  https://archive.org/details/AHistoryOfChessHJRMurray (fetched, 200).
- **lon/lat:** 79.92, 27.05 (Kannauj, Uttar Pradesh)

Wikipedia, *Chaturanga* (https://en.wikipedia.org/wiki/Chaturanga): "The earliest clear reference comes from north
India from the Gupta Empire, dating from the sixth century AD. Banabhatta's Harsha Charitha (c. AD 625) contains
the earliest reference to the name chaturanga". "It was adopted as chatrang (shatranj) in Sassanid Persia, which
in turn was the form of chess brought to late-medieval Europe." The point is Kannauj, Harsha's capital, where
Bana wrote the *Harshacharita*: the earliest reference by name. (Harsha reigned just after the Guptas; "Gupta
India" is the era of the first clear reference, as the page puts it.)
