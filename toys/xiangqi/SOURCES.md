# Xiangqi in the Long Corridor: sources

Xiangqi (Chinese chess) as it is played on the benches of the Long Corridor in the Temple of Heaven park,
Beijing (39.8836 N, 116.4117 E), made in the manner of the Huaxian shadow puppets of Hua County, Shaanxi.
Every page below was fetched on December 28–29, 2026; quotations are verbatim. What is drawn or invented
rather than taken from a source is said under each heading.

## The rules

The toy plays the modern rules of the World Xiangqi Federation, *World Xiangqi Rules* (2018, English,
https://www.wxf-xiangqi.org/images/wxf-rules/2018_World_XiangQi_Rules_English2018.pdf: its chapters "Chapter 1
Playing the game", "Chapter 2 Basic Rules for competition", "Chapter 4 Detailed Rules"; the PDF's pages are scanned
images, so its words are quoted here from the pages that state them in text), the museum card's link. From
Wikipedia's *Xiangqi* (https://en.wikipedia.org/wiki/Xiangqi):

- First move: "Generally, Red moves first in most modern tournaments."
- The river: "only two pieces are affected by its presence: soldiers have an enhanced move after crossing the
  river". The elephants: "Elephants may not cross the river to attack the enemy general, and serve as
  defensive pieces." "Blocking an elephant with a diagonally adjacent piece is known as "blocking the
  elephant's eye" (塞象眼)."
- The palace: "Each of these areas is known as 宮 gōng, a palace." The general "may move and capture one
  point orthogonally and may not leave the palace"; the advisors "move and capture one point diagonally and
  may not leave the palace, which confines them to five points on the board."
- The flying general: the generals may never face each other on an open file; Wikipedia: "this rule means
  that creating this situation in the first place means moving into check".
- The horse "can be blocked by a piece of either colour located one point horizontally or vertically adjacent
  to it." "Blocking a horse is called "hobbling" the horse's leg."
- The chariot "moves and captures any distance orthogonally, but may not jump over intervening pieces."
- The cannon moves as a chariot "but can only capture by jumping a single piece of either colour along the
  path of attack."
- The soldiers: "Once they have crossed the river, they may also move and capture one point horizontally."
- Stalemate: "Unlike in chess, in which stalemate is a draw, in xiangqi, it is a loss for the player who has no
  legal move."

**Repetition.** Wikipedia: "Perpetual checks with one piece or several pieces are not allowed; doing so
results in a loss." "Perpetual chases of any one unprotected piece with one or more pieces, excluding generals
and soldiers," are prohibited likewise. Daniel Tan and Neftali Watkinson Medina, *Complete Implementation of
WXF Chinese Chess Rules* (arXiv:2412.17334, https://arxiv.org/html/2412.17334v1): "The player that performs a
perpetual chase or a perpetual check loses the game." "If both players simultaneously perform perpetual
checks, then the game will result in a draw." "If neither player is doing a perpetual check nor a perpetual
chase, then the game is ruled a draw."

**Simplified, and said so:** the federations' full repetition rules run to dozens of illustrated cases. The
toy judges a position's third occurrence (same side to move, no capture since): a side all of whose moves in
the cycle checked outranks one that only checked or chased, and the higher loses; level, it is a draw. A chase
is a new attack, by a piece other than a general or soldier, on a piece other than the general (and not an
uncrossed soldier) that is unprotected, or on a chariot by a horse or a cannon; an attack that is an even
exchange of like for like is not a chase. Also the toy's own: a game with 120 plies (60 moves each) and no
capture is drawn, as the federations' natural limit is long and needs an arbiter.

The switches turn off, one at a time, four of these laws a reader can see go: the generals never facing, the
elephant's eye, the horse's leg and the cannon's screen (off, the cannon takes as a chariot does).

**The tests** (`cargo test -p xiangqi`): every law has one, with perft counts of the start position (44, 1,920,
79,666; 3,290,240 at depth 4, ignored by default) and of positions from the Chess Programming Wiki, *Chinese
Chess Perft Results* (https://www.chessprogramming.org/Chinese_Chess_Perft_Results), and moves read and written
as ICCS coordinates ("h2e2"), a game restored from its list of moves.

## The engine

Written here from the Chess Programming Wiki's descriptions, with no code from any engine: negamax alpha-beta
with iterative deepening, kept on an explicit stack so it stops after a slice of 2,400 nodes and goes on next
frame (no threads, so it runs the same in a browser); quiescence search on captures with stand-pat; a
transposition table of 2^16 entries; MVV-LVA ordering, two killers a ply and the history heuristic; a check
extension; repetitions scored in the search as the rules above score them. The evaluation is material and
placement written for the toy (soldiers worth more across the river, horses and cannons nearer the middle, a
general short of guards weaker).

The four strengths are the lamp's flames: 1, depth 1 with wide noise at the root; 2, depth 2 and 20,000 nodes;
3, depth 4 and 120,000 nodes with a little noise; 4, depth 8 within 250,000 nodes and none. Measured on this
machine unloaded, a slice takes a median 0.5–1.5 ms, its 99th percentile at most 2.4 ms; the strongest beat the
weakest in four games of four.

## The place

The Long Corridor (长廊), Temple of Heaven, from Travel China Guide, *Long Corridor*
(https://www.travelchinaguide.com/attraction/beijing/temple-of-heaven/long-corridor.htm): "Originally built with
75 rooms, the Long Corridor was rebuilt in 1752 to contain 72 rooms"; "In 1937, the management converted the
Long Corridor's connected rooms into today's open gallery." "Heavy wooden windows and walls were removed to
install benches". Its caption: "Locals Playing Chess in Long Corridor". WildChina, *Temple of Heaven:
Everything You Can Do* (https://wildchina.com/2017/01/temple-of-heaven-everything-you-can-do/): "Today you will
find its red frames occupied by locals focusing hard on their game of cards, chess"; "Retired locals like to
rise early and head home before midday." "Visiting before 9am will put you in the heart of the action."
Wikipedia's *Xiangqi* has a caption: "Xiangqi is a popular weekend activity in Beijing."

**The characters.** Wikipedia's *Xiangqi*: "Pieces are flat circular disks labelled or engraved with a Chinese
character identifying the piece type." "The pieces of the opposing sides are distinguished by the colours of the
ink in which their names are written on them." "The sides may also be distinguished by the use of two different
characters for each piece." "Even in mainland China, most sets still use traditional Chinese characters." Its
names, followed on the toy's discs: "Horses (or knights) are labelled 馬 mǎ for Black and 傌 mǎ for Red."
"Chariots (or rooks or cars) are labelled 車 jū for Black and 俥 jū for Red." "Cannons are labelled 砲 pào
("catapult") for Black and 炮 pào ("cannon") for Red." "Soldiers (or pawns) are labelled 卒 zú ("pawn" or
"private") for Black and 兵 bīng ("soldier") for Red." "Elephants (or bishops) are labeled 象 xiàng ("elephant")
for Black and 相 xiàng ("minister") for Red." The generals are 將 for Black and 帥 for Red, the advisors 士 and
仕. So Red's seven are 帥 仕 相 傌 俥 炮 兵 in red, Black's 將 士 象 馬 車 砲 卒 in black, and the river's words
楚河 漢界. (Round 1 carried the simplified characters of the park's cheap sets; a critic found Black's hard to
read, and the traditional set with its two characters for each piece is the one most sets carry.)

**Drawn, not surveyed:** each player's edge holds the corridor carved as scenery: its green glazed roof, the red
beam with its painted lozenges, the fretwork brackets, the red columns and a bench. It is the corridor's shape,
not a measured elevation.

## The look

Huaxian shadow puppets (华县皮影), Hua County, Shaanxi, after the carver Wang Tianxi.

- *Shining a light on Hua County Shadow Puppets*, by China Intangible Heritage Industry Alliance, Google Arts &
  Culture (https://artsandculture.google.com/story/YQXxSQbOimSrJA): "The making of shadow puppets involves
  eight procedures traditionally, namely, selecting ox skin", then preparing the skin, drawing, reviewing the
  drawing, openwork carving, colouring, ironing and piecing together. "Born in 1959 in Hua county, the cradle
  of shadow puppets, Wang Tianxi started to learn carving" from his brother.
- Beijing Review, *Huaxian shadow play: A treasure of puppetry*
  (https://www.bjreview.com/China/202303/t20230322_800326458.html): "The carving skills utilized in Huaxian
  shadow puppets is staggeringly unique: moving the hide while keeping the knife still". "The basic color of
  Huaxian shadow puppets are red and green, complemented by black", with "the yellow color of the cowhide, and
  the white color of the hollowed-out part."
- Chinese Shadow Puppetry, *Tools and Materials* (https://chineseshadowpuppetry.com/tools-and-materials):
  soaking and scraping a hide in rounds until it is evenly translucent.
- China Culture, *Huaxian Shadow Play* (https://en.chinaculture.org/chineseway/2014-09/26/content_566002.htm):
  "The puppets used in Huaxian Shadow Play are carved out of cattle hide." They are "string-pulled with wires
  attached to 10 joints at the neck, shoulder, waist, knees, and elbows."

**The process as built** (`tools/toys/xiangqi/build.py`, its header the layout). Every figure is carved once,
before the toy runs, on one sheet of hide: the hide is scraped (its thickness a low noise, thinner and brighter
where scraped more), the design drawn as closed outlines, the openwork cut away at twice the sheet's
resolution and brought down so a cut has a knife's clean edge, the cut edges a little darker where the hide is
compressed, then dyed in the five colours: red and green and black dyes, the hide's own yellow, and the white
of the cuts. The hide lets through about half the lamp's light, its dyes less, so every cut shines.

Each disc is carved as a figure's piece: its rim dyed (red for Red, green for Black) and pierced with a run of
clouds; a ring cut inside it, tied by eight bridges; the field left the hide's yellow and pierced all over with
small diamonds, the lamp showing through, except a margin round the character, which is kept whole (the hide
not cut away), dyed red or black and edged darker where the knife pressed. The board's frame is a band cut away
between two kept borders with a key fret (回纹) left standing in it, red rosettes at its corners; inside it the
board is one sheet of hide scraped thinner than a figure's, its palaces dyed a light red and its river a light
green, and the ranks, files and palace diagonals are cut through it as slots that stop short of every point, so a
knot of hide is left at each point and every field between the lines stays tied to the next (the lamp draws the
lines in light); the river's words are cut through it, each island inside a closed stroke tied back by a bridge,
as a carver leaves one. A legal point's mark is a round of deep red hide, a black heart, petals cut round
it. The sheet stores what light each point lets through; the toy lays
the pieces against a cloth screen lit from behind by one oil lamp, multiplying the light through each layer as
hide over hide does, the cloth's weave showing in the light. A disc lifted off the cloth goes soft and pale, as
a figure held toward the lamp does; a disc slapped down makes the cloth ripple. Each side's hand is a puppet's,
a sleeve and a hand on a rod, open and closed.

**Invented:** the discs, the board, the hands, the lamp and the corridor are the toy's designs in the Huaxian
manner, not copies of any figure of Wang Tianxi's or of a troupe's; a xiangqi set in shadow hide is the toy's
idea. The brief named donkey hide; the sources above say Hua County's troupes use ox (cattle) hide, and donkey
hide belongs to other schools, so the toy's is ox.

**The lamp.** A side played by the toy has a hide oil lamp, seen from above as it stands on the table: a lotus
dish with four spouts out of its lip, two to each side, so it reads the same from both chairs and its flames lean
out rather than hang. The flames lit are the toy's strength, and a touch lights one more (after four, back to
one), the new flame leaping as it catches; the next spout holds an ember that catches every couple of seconds
and throws a spark, waiting to be lit. The flames burn tall on the toy's turn and are banked low on the other's.
The lamp is drawn, not from a museum piece.

**Whose turn, and the end.** The light behind the screen falls on the side to move, the other half of the table
in the dusk (the toy's own staging, as the troupe's lamp lights the figure that speaks); the toy's hand waits
raised near the board on its turn and drawn back to its edge on the other's. At the end the light goes to the
winner and the mate has its beat: the bowl is struck; the winner's lamp flares, a warmer pool of light round it
and its flames leaping (never the whole screen); the beaten general tips edge-on to the cloth, falls back on its
side toward its own player, knocks down and rocks still, the bowl struck again and the clappers hurrying after;
the winner's general is held up toward the lamp and the winner's puppet hand lifted off the cloth toward the
light, waving; then the yueqin's cadence. A touch then plays again.

**The font.** LXGW WenKai TC Bold, by LXGW and its contributors, SIL Open Font License 1.1
(https://github.com/lxgw/LxgwWenkaiTC; Google Fonts' copy, `ofl/lxgwwenkaitc`), a brush-drawn regular hand with
the traditional characters; fetched by the build and carved, not bundled as a font. (Round 1's Ma Shan Zheng has
no traditional characters: 俥, 傌, 帥, 將, 車, 馬 and 砲 are missing from it.)

## The sound

The band of a Hua County troupe, its music *wanwanqiang*. The Google Arts & Culture story: the art is "also
called "Wanwan Qiang", meaning "bowl melody" literally." China Culture: "Huaxian Shadow Play is locally called
"the busy five," as the typical cast includes five members." "One plays the vocal part for all characters as
well as drum and Yueqin, a five-stringed plucked musical instrument." "The five members have to shift between a
dozen musical instruments, using both hands and feet." Beijing Review: "Huaxian shadow puppet opera band is
also called "wu ren mang," meaning five occupied people." "Zuocao, usually sitting at the back plays gongs,
bowls, and clappers."

**Synthesised here, none of it sampled** (`src/sound.rs`): at the heart, the game's own sounds: a disc slapped
down, wood on a board, louder from a hand that slams it; a capture, two discs knocking and one lifted off with a
click; a lifted disc's hide rustling; a refused one sliding back. Round them the band: after each slap the
yueqin plucks a note, its pitch the file the disc landed on, in the *kuyin* ("bitter") mode of Shaanxi's opera
(the scale the toy's own reading of it); a check is the copper bowl struck; the toy thinking is the clappers
played softly at the back; a new game is the clappers' roll; a game won, the beaten general's fall knocked onto the cloth with the bowl and the clappers hurrying, then the yueqin's cadence and the bowl. The
bowl is inharmonic struck modes near 1 kHz, the yueqin a plucked harmonic series, the clappers noise through
resonant filters. The phrases are written for the toy, not taken from a play.

## Where the game comes from

- **Name:** Xiangqi (象棋)
- **Where and when:** Song China, 12th century
- **How it reached us:** Its 32 pieces took their form in the late Song, and the game has been played so since.
- **Link:** Chengdu Museum, *Bronze Chinese Chess Pieces* (https://cdmuseum.com/en/tangsong/201901/50.html):
  "The Song Dynasty (960-1279)", "unearthed from the brick-walled tomb chamber of the Song Dynasty near Wan'an
  Town, Tianfu New Area, Chengdu in May 2016." "In the late Song Dynasty, the game pattern consisting of 32
  pieces came into being." Wikipedia's infobox gives its years active as "Southern Song dynasty (1127–1279) to
  present".
- **Lon/lat:** 104.07, 30.57 (Chengdu, where the museum's Song set was found; no source places a first game).
