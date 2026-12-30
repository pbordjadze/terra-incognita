# Shogi: sources

Every page below was fetched on December 28 or 29, 2026 before it was quoted. What the toy invents is said
under each heading. The game's community is the Japan Shogi Association (日本将棋連盟) and the clubs that keep
it played; the rules are theirs.

## The real thing

**The rules.** Japan Shogi Association, 対局規則 (https://www.shogi.or.jp/match/taikyoku_rules/). The aim
(第2条4項): "対局の目的は、相手の玉将（玉）を相手よりも早く詰ますことである。" Pieces in hand (第3条2項):
"持ち駒は、将棋盤の隣で、自身から見た右側に置くものとする。駒台が設置される場合は、駒台の上に持ち駒を置くものとする。"
So each player's stand is drawn at their right. The fouls (第10条): "二歩（同じ対局者が同じ筋に二枚の歩を置く行為）",
"行き所のなき駒の禁（盤上の駒を行き所のない升目に指す行為・持ち駒を行き所のない升目に打つ行為）",
"打ち歩詰め（持ち駒の歩を打って解除不能な王手をかける行為）", "連続王手の千日手". The toy never offers a foul: a
piece lifted shows only its allowed squares, and one set elsewhere slides home (`game/gen.rs`).

**Repetition** (第8条): "千日手とは、盤面（盤上の駒の配置）・双方の持ち駒・手番のすべてが同一となる局面（同一局面）が4回発生した場合を指す。"
"千日手が成立した場合は、先後の手番を交代して指し直しとする。" Perpetual check: "連続王手の千日手とは、同一局面が4回出現した一連の手順中、片方の手がすべて王手だった場合を指し、王手を続けた側がその時点で負けとなる。"
The toy ends a game at the fourth same position: a draw, and the next game begins with the sides swapped; or a
loss for the side whose every move in the cycle was check (`game/record.rs`).

**Impasse** (第9条): the 入玉宣言法, "〔条件1〕宣言側の玉が敵陣3段目以内に入っている。〔条件2〕宣言側の敵陣3段目以内の駒は玉を除いて10枚以上存在する。〔条件3〕宣言側の玉に王手がかかっていない。〔条件4〕…Ａ．31点以上あれば宣言側が勝ち。",
counting "玉を除く大駒（飛・角）1枚を5点、小駒（金・銀・桂・香・歩）1枚を1点", and "手数が500手に達した場合は持将棋とする。ただし、500手指了時点で王手がかかっている場合は、連続王手が途切れた段階で持将棋とする。"
**Invented:** a declaration is a spoken act at the table; the toy makes it for a player the moment their turn
finds all four conditions met with 31 points or more (no one would decline a won declaration), and never makes
a losing one. The 24-point count by agreement isn't offered: there is no one to agree with in a phone.

**The variant.** Modern hon shogi (本将棋) as the JSA plays it, with 玉将 for the player who moves first (sente,
at the bottom) and 王将 for the other, as tournament sets are written. Moves are written USI-like ("7g7f",
"P*5e", "8h2b+"), parsed only by matching a legal move; the game restores from its list of moves.

**The switches** turn off three real rules: drops (a taken piece leaves the game, as in shogi's ancestors
before the 15th century, below), the two-pawn rule (nifu and the pawn-drop mate both go), and forced promotion
(a piece may stay unpromoted where it could never move again, and is then stuck).

**The place.** Osaka Convention & Tourism Bureau, *Janjan Yokocho Alley*
(https://osaka-info.jp/en/spot/janjan-yokocho-alley/): "As the area was the birthplace of the famous Japanese
chess player Sankichi Sakata, the Go and Shogi clubs are thriving", "and it is fun to watch the games through
the glass windows." "Near Ebisu Higashi 3-chome, Naniwa-ku, Osaka City". `PLACE` is (135.5063, 34.6496), the
alley's middle by Shinsekai.

**The stand.** JSA, 日本将棋の歴史(4) (https://www.shogi.or.jp/history/story/04.php): Meiji professionals had
second trades; "飯塚 力蔵（龍馬）八段→貸し座敷（遊郭）の主人。駒台の発明者。" So the komadai the toy draws is a
Meiji thing; the 1840s print it is made as would have shown pieces in hand beside the board.

**The board.** Kuroki Goishiten, a kaya table board (https://kurokigoishiten.com/en/products/board-craftsman-mr-keiji-miwa-made-japan-grown-hon-kaya-2-0-sun-62mm-thick-kiura-1-piece-table-shogi-board-no-88006):
"Kaya is regarded as one of the best materials to make Go and Shogi boards", "because of its good sound and feel
when placing the stones, moderate elasticity"; "Japanese kaya is usually lighter and more yellowish in color";
of the lines (tachimori), "They apply Japanese lacquer on the tip of sword blade and gently press and print it
down on the wooden board." The lines are drawn raised; the board is 2 sun (62 mm) thick in the sound.

**The computer.** Written here from the Chess Programming Wiki's descriptions of the algorithms
(https://www.chessprogramming.org/Alpha-Beta, Iterative Deepening, Quiescence Search, Transposition Table,
MVV-LVA, Killer Heuristic, History Heuristic, Check Extensions); no engine's code was read or copied. A negamax
on an explicit stack, so it can stop after any number of nodes and pick up again next frame; quiescence over
captures; a 2^17 transposition table; a position that stood before, in the game or on the search's path, scored as
the game will judge its fourth (lost by the side that checked all the way, a draw otherwise); the evaluation is material (in hand worth a tenth more), the king's guard
and the attackers near the other king, the pawns' advance. Three strengths: depth 1 and 4,000 nodes with wide
noise at the root, depth 3 and 60,000 nodes with a little, depth 12 and 300,000 nodes with none. On a phone it
thinks until 2.5 ms of the frame are spent (in 400-node steps); headless, 1,200 nodes a frame, so every check
plays the same. The perft counts it is tested against (30, 900, 25,470, 719,731 from the start) are the ones
published for shogi; `game/tests.rs` lists them.

**The faces** are written in Yuji Syuku (Kinuta Font Factory, SIL Open Font License 1.1, `data/OFL.txt`), a
brush face; `tools/toys/shogi/glyphs.py` cuts them into `data/faces.png`.

## The look

**Kamigata-e.** JAANUS, *kamigata-e* (https://www.aisf.or.jp/~jaanus/deta/k/kamigatae.htm): "Ukiyo-e prints
from the Osaka-Kyoto area ( kamigata denotes this geographical area). Also called oosaka-e". Wikipedia,
*Hirosada* (https://en.wikipedia.org/wiki/Hirosada): "(fl. c. 1819–1863)", "the most prolific Osaka-based
designer of ukiyo-e woodblock prints during the late Edo period", "the majority of his works from 1847 and later
are medium-sized chūban rather than the previously dominant larger ōban size", "he specialized in yakusha-e
actor prints." Museum of Fine Arts, Boston, *On Stage in Osaka* (https://www.mfa.org/node/23375): "deluxe
features such as metallic pigments, burnishing, and embossing were generally limited to privately commissioned
prints"; "in Osaka, however, such embellishments were much more common."; "Osaka prints are also noteworthy for
the very high quality of the materials and printing techniques."

**The process, and how the toy does it** (`carve.rs`, `carve.wgsl`, `press.rs`, `press.wgsl`). Each picture is
cut as nine blocks, one per ink, then printed onto washi block by block:
- The key block. JAANUS, *omohan* (https://www.aisf.or.jp/~jaanus/deta/o/omohan.htm): "The most important or key
  block, used to print the thin black outlines". The sumi block holds the outlines and the pieces' characters.
- Registration. JAANUS, *kentou* (https://www.aisf.or.jp/~jaanus/deta/k/kentou.htm): "The marks carved in all
  the woodblocks of a set", an "L" shaped ridge-and-groove so "each sheet, when rubbed from the back with a
  baren" lands the same. Each block is laid a fraction of a point off, a new sheet's error for every move.
- The baren. JAANUS, *baren* (https://www.aisf.or.jp/~jaanus/deta/b/baren.htm): "The most important tool used
  in the process of woodblock printmaking." Colour is rubbed in circles, unevenly.
- Gomazuri. JAANUS (https://www.aisf.or.jp/~jaanus/deta/g/gomazuri.htm): "a thin layer of one color was printed
  over another color to suggest transparency"; "The second layer is lightly printed with a printer's pad". Thin
  places let the paper show in specks.
- Bokashi. JAANUS (https://www.aisf.or.jp/~jaanus/deta/b/bokashi.htm): "A gradation of colors or tones from dark
  to light". Wiped on the block before each pull, from each player's edge toward the board (`Cut::fade`):
  vermilion at the edge of the side to move, indigo at the other's, so the one whose turn it is sits in the
  warm light, seen from either side of the table.
- Flat colour inside the key line. Each block prints one ink flat; all that moves in it is the baren's tooth
  (the paper left bare in specks where it pressed lightly) and the water colour pooling a hair darker at the
  block's edge. The key line is heavy round the board, the stands and every piece, its edge wandering a
  hair as a knife's does; the pieces' names are cut in the same block. The board's top is one yellow with a
  darker yellow wiped from its far edge (a bokashi gives the wood its depth, never shading); its thickness
  a flat band wiped darker toward its foot. The stands are komadai as a carver draws furniture: a rim cut
  round the plate, the rosewood's figure carved as a knot's rings opening into straight grain, an apron
  with its arch and two legs. No rendered bevels, no photographed wood.
- Furikake. OsakaPrints, glossary (https://www.osakaprints.com/content/information/glossary.htm): "the application of
  glue through a stencil after all other parts of the print design had been completed", "powdered metallics were
  sifted through a fine mesh netting onto the still-moist glue and pressed gently", "Surplus metal powders not
  adhering to the glue were later brushed off." The brass block prints glue only where an Osaka printer put
  metal: the cartouches' frames, the fiercest actor's robe, the promotion's panel and the rim of the stand of
  the player to move; grains of brass catch the light by the sheet's tilt.
- Embossing (karazuri), last, printed without ink: the pieces and the board's lines stand up from the paper.

**The actors.** Hirosada's chūban are actors, head and shoulders. The toy's player at a seat is one, in a
cartouche, its face the bare paper (`actor.rs`); its strength is its role. Wikipedia, *Wagoto*
(https://en.wikipedia.org/wiki/Wagoto): "Wagoto (和事), or soft style, is a style of kabuki acting that emphasizes
realistic speech and gestures", "pioneered by Sakata Tōjūrō I, an actor in the Kamigata (Osaka-Kyoto) region",
without the make-up of "the more exaggerated aragoto". Wikipedia, *Kumadori* (https://en.wikipedia.org/wiki/Kumadori):
"the stage makeup worn by kabuki actors, mostly when performing kabuki plays in the aragoto style"; "Red
kumadori indicates a powerful hero role"; mukimi is "a stylish form of red kumadori used for young, handsome
and virtuous heroes"; suji-guma "the most well-known pattern of red kumadori", "Its dramatic red lines
represent the power and righteous anger of the character." So: the weakest is a wagoto lover, bare-faced on
pale indigo; the middle a mukimi hero on pink; the strongest a suji-guma hero on black, brass on his robe.
A seat a person plays is a townsman of the arcade, plain-faced in brown cotton in a plain wooden frame.
Whose move it is is the figures: the mover's opens its eyes and lifts a gold folding fan with a red sun
(an actor's prop; a sensu with a hinomaru) or, a person's, an open hand; the other shuts its eyes, its fan
folded at its chest.

**The end: a mie.** Wikipedia, *Mie (pose)* (https://en.wikipedia.org/wiki/Mie_(pose)): "a powerful and emotional pose
struck by an actor, who then freezes for a moment"; "if the character is meant to seem agitated or angry, the actor
will cross his eyes." The tsuke point it (Ritsumeikan, below). At a mate the winner's actor (a person's too, in
the hero's suji-guma) grows to fill their side of the table, and on the tsuke's last blow the head turns and the
eyes cross; the mated king lies down.

**Invented:** the baren's specks and the pooled edges' strength, the figures waking on their move, the nine blocks' particular inks, the registration's
size (0.9 pt), the bokashi's colours standing for the turn, the actors' drawing (no particular actor or print),
which role stands for which strength, and the mie's timing. A print is still; the toy re-presses only when something changes.

## The sound

Every sound is made from the table as it plays (`sound.rs`): struck modes, filtered noise and plucked strings,
nothing recorded.
- A piece set down: the boxwood piece's own click and, under it, the 2-sun kaya board's body; harder when the
  move gives check, panned by where it lands. Lifted, set on the stand, turned over to promote.
- Check: the tsuke. Ritsumeikan Art Research Center, *Tsukeuchi, Hyoshigi, and Makuhiki*
  (https://www.arc.ritsumei.ac.jp/lib/vm/kabuki2015_e/2015/11/post-18.html): "Tsuke is the beating of hyōshigi
  (wooden clappers made of oak) on a zelkova-wood board placed on the floor, stage left front, and used for sound
  effects such as the sounds of running or something falling, or to highlight and draw attention to techniques
  such as mie . In Edo, this job fell to those responsible for the sets, and in Kamigata (Ōsaka and Kyoto), it
  was the responsibility of low-ranking members of the playwriting staff."
- A new game: the ki, the oak clappers struck together, two strokes and then quickening, as for a curtain.
- A won game: a futozao shamisen. Wikipedia, *Shamisen* (https://en.wikipedia.org/wiki/Shamisen): "The futozao
  (太棹, literally "fat neck") shamisen is used in the robust music of gidayubushi"; "The lowest string is
  purposefully laid lower at the nut of the instrument in order to create a buzz"; "For honchoushi, the first and
  third strings are tuned an octave apart". A falling phrase to the buzzing open low string, then the ki.

- The tsuke's two clappers never meet the board together: each blow is two strikes a hair apart, and each
  strike's modes (a thick plank's, a short oak bar's, the stage floor's) are found afresh, as wood never
  rings the same twice. For a mie (a mate) they quicken and end in the two hardest blows (battari), and the
  pose is struck on the last.

**Invented:** every mode's frequency and decay, the flam's spacing, the battari's rhythm, the phrase, the
room's two reflections and its short tail (four damped combs, after Schroeder).

## Where the game comes from

- **Name:** 将棋 (shōgi); the oldest pieces are of Heian shōgi
- **By (place, era):** Kōfuku-ji, Nara, Heian Japan, 1058
- **How:** From India's chaturanga, by China or Southeast Asia; drops, unique to Japan, began in the 1400s–1500s.
- **Link:** JSA, 日本将棋の歴史(1) (https://www.shogi.or.jp/history/story/): "将棋の起源は、古代インドのチャトランガというゲームにあるという説が最有力です。";
  "伝来ルートは①インド～中国～朝鮮～日本と、②インド～東南アジア～日本のどちらかといわれています。"; "1993年（平成５年）に奈良県の興福寺境内から発掘された駒が最古といわれています。駒は16点あり、同時に【天喜６年】＝1058年＝と書かれた木簡";
  the pieces were "すでに五角形をしていました", held by the 奈良県立橿原考古学研究所附属博物館; "15、16世紀には小将棋から醉象が除かれて現在の本将棋になったと考えられます。"
  and "日本ではこの時期に相手側から取った駒を自分側の駒として盤上に打って再使用できるルール、つまり持ち駒の使用が始まりました。"
- **lon/lat:** 135.8317, 34.6830 (Kōfuku-ji)

As an exhibit, once the Games wing lands:

```rust
Exhibit::game("Shōgi", "Kōfuku-ji, Nara, Heian Japan, 1058", "From India's chaturanga; drops, Japan's own rule, came in the 1500s.")
    .at(135.8317, 34.6830)
    .see("Read the JSA's history", "https://www.shogi.or.jp/history/story/")
```
