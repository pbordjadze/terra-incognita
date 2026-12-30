# Go: sources

Every quotation below is from a page fetched while building (December 28–29, 2026). What is my own
invention is said so where it is.

## The game and its rules

Go began in China as weiqi and is played today by the same few rules in China, Korea and Japan, which
differ mostly in how the end is counted. This toy plays the **Japanese Rules of Go of 1989** (Nihon Ki-in
and Kansai Ki-in), the rules of the place on its claims line, with territory scoring. The English text is
James Davies's translation, at https://www.cs.cmu.edu/~wjh/go/rules/Japanese.html:

- Article 4: "a group of one or more stones belonging to one player exists on its points of play on the
  board as long as it has a horizontally or vertically adjacent empty point, called a 'liberty.' No group
  of stones without a liberty can exist on the board." So a move that leaves its own chain with no liberty
  and takes nothing is not a move (**no suicide**, `Illegal::Suicide`).
- Article 5: "If, due to a player's move, one or more of his opponent's stones cannot exist on the board
  according to the preceding article, the player must remove all these opposing stones, which are called
  'prisoners.'" Captured stones go to the taker's lid, where they are kept to be counted.
- Article 6: "A player whose stone has been captured in a ko cannot recapture in that ko on the next move."
  (`Board::ko`: the point is barred for one move only.)
- Article 8: "Stones which are alive but possess dame are said to be in 'seki.' Eye points surrounded by
  stones that are alive but not in seki are called 'territory'". So the eyes of a group in seki count for
  no one. The dame a seki possesses is read as a shared liberty neither side can fill, a point where a
  stone of either colour would be left in atari taking nothing; dame one side can fill safely is only
  dame, and a race to take is no seki (`score::seki_chains`, and the tests
  `the_eye_of_stones_in_seki_is_not_territory`, `a_race_to_take_is_not_seki`,
  `a_stone_that_one_move_joins_home_is_not_in_seki`).
- Article 9: "When a player passes his move and his opponent passes in succession, the game stops." /
  "After stopping, the game ends through confirmation and agreement by the two players about the life and
  death of stones and territory." / "If a player requests resumption of a stopped game, his opponent must
  oblige and has the right to play first." A touch on an empty point after the stop asks to resume (the
  person against the computer, or between two people the one whose side of the table it is nearer); if the
  asker is to move, that is a pass of theirs and the other plays first, the passes before it no longer
  counting (`Table::resume_for`, `Game::play`).
- Article 10: "each player removes any opposing dead stones from his territory as is, and adds them to his
  prisoners." / "Prisoners are then filled into the opponent's territory, and the points of territory are
  counted and compared. The player with more territory wins. If both players have the same amount the game
  is a draw, which is called a 'jigo.'"
- The commentary on Article 3: "The players may of course agree to use other boards, such as a 9 x 9
  beginners' board, a 13 x 13 board". The toy opens on 9×9 and offers 13×13 and 19×19 as three small boards
  by Black's bowl.

**Komi.** The 1989 rules do not mention komi (the CMU text has no such word); it is a tournament rule. The
Komi (Go) article at https://en.wikipedia.org/wiki/Komi_(Go): "The Nihon Ki-in increased the komi to 6.5 in
2002, citing Black's 51.855% win rate under the old rule." The toy gives White 6.5, six coins and a half brought in
from White's side only at the count, where they begin his row. With komi a jigo cannot happen, so the result is always a win.

**How the end is played here.** After two passes the stones the computer's census thinks dead are marked
with a cross. Either player taps a chain to change its mark (the "confirmation and agreement" of Article 9);
playing on the board instead resumes the game, and the other player plays first, as clause 3 says. Both
bowls tapped agree. Then the dead stones fly to their takers' lids, the prisoners are filled into the
other side's territory, and what is left of each territory is marked with a square of its owner's paper.
The stones go back to their bowls and the squares are gathered on the cleared board into two blocks side by
side, in rows of tens, Black's toward Black and White's toward White, White's after his komi (the toy's
form of Article 10's "the points of territory are counted and compared": players rearrange their
territories into shapes of tens to count them, and here the squares are lifted off for both to see); the
winner's block lifts into the lamplight with the winner's seal pressed after it. Before the computer
passes it fills the dame, the open points between the two sides: left open, a border gives the whole area
behind it to no one at the count. A game of two
computer players agrees to the census at once. Article 7's rule on ko captures during the confirmation is
not modelled (the census settles life and death by playouts, not by play).

**Moves as lines.** A move is a point in the Western convention, columns A to T without I, rows from
Black's edge ("D4"), or "pass". `Move::parse` refuses anything not a legal move in the position, and
`Game::from_moves_line` replays a whole game from its moves.

## The place: Jakkō-ji, Kyoto

The light on Terra's Earth is Jakkō-ji (寂光寺), Sakyō-ku, Kyoto (35.0112 N, 135.7774 E, from
OpenStreetMap), the temple where the first Honinbo lived. Go's homeland is China (below, *Where the game
comes from*); its rules as played in this toy were made in Japan, and the Japanese go house began here.

- Kotobank's entry for 本因坊算砂 (https://kotobank.jp/word/%E6%9C%AC%E5%9B%A0%E5%9D%8A%E7%AE%97%E7%A0%82-15010),
  from デジタル大辞泉: 「日海と称し、寂光寺の塔頭本因坊に住んだ。」 (He was called Nikkai and lived in
  the Honinbo, a sub-temple of Jakkō-ji.) From the Britannica 小項目事典: 「江戸で没し，寂光寺に葬られた。」
  (He died in Edo and was buried at Jakkō-ji.) From the 世界大百科事典: he was appointed to the 碁所
  and became the founder of the Honinbo house, 「以後300年にわたって名人・上手を輩出した」 (which for three
  hundred years after produced meijin and jōzu).
- Wikipedia, Hon'inbō Sansa (https://en.wikipedia.org/wiki/Hon%27inb%C5%8D_Sansa): "Hon'inbō Sansa (本因坊
  算砂; 1559 – June 13, 1623) was the assumed name of Kanō Yosaburō"; "It was Nobunaga who, in 1578,
  recognized twenty-year-old Nikkai as the first Meijin of Go"; his name "comes from a sub-temple of the
  Jakkōji temple complex in Kyōto"; he "became the first go-dokoro".
- The temple's history, from an encyclopedia page I could not trace to the temple itself
  (https://pedia.3rd-in.co.jp/wiki/%E5%AF%82%E5%85%89%E5%AF%BA), so used only for what the label does not
  claim: 「1708年（宝永5年）：宝永の大火により焼失。」 and 「1708年（宝永5年）：現在の地に移転し、再建。」
  (burned in the Hōei fire of 1708 and rebuilt on its present site); its grounds hold the graves of the
  Honinbo house, 「本因坊算砂墓所」 among them; its treasures include 「近衛関白公拝領碁盤」 (a go board
  received from the regent Konoe), 「碁器」 and 「囲碁狂歌」 (go verse).

My claims line names the temple's old district, Teramachi; it moved after 1708 and stands now in Sakyō-ku.
The PLACE is the present site.

## Where the game comes from

- **Title:** Weiqi (圍棋, "the surrounding game")
- **By:** China, by the 6th century BC
- **How:** Carried to Korea by the 7th century and Japan by about 700; a German, Oskar Korschelt, brought it
  west from Japan in the 1880s.
- **Link:** "Read about it at the Met": https://www.metmuseum.org/art/collection/search/40217 (the Met's
  record, fetched through its collection API: "Dish with immortals playing weiqi", China, "Ming dynasty
  (1368–1644), Xuande period (1425–36)", "Carved red and green lacquer").
- **lon/lat:** 112.45, 34.62 (Luoyang, the Zhou kings' capital: the earliest mention below is of the
  Zhou states of the Central Plain, and names no single city, so this is the region's centre, my choice).

From Wikipedia, History of Go (https://en.wikipedia.org/wiki/History_of_Go): "Its origins are rooted in
ancient China, with the earliest textual reference found in the Zuo Zhuan (c. 548 BCE)." / "Go spread from
China to Korea between the 5th and 7th centuries CE, where it became known as baduk, and later to Japan in
the 7th century, gaining popularity at the imperial court from the 8th century onward." / "the Taihō Code,
enacted in 701 CE, has a description of Go" / "In 1612, at the beginning of the Edo period (1603–1868), the
Tokugawa shogunate established Four hereditary 'houses' to teach the game of Go: Hon'inbō … Hayashi …
Inoue … and Yasui" / "Go's introduction to the Western world occurred in the late 19th century when German
scholar Oskar Korschelt published descriptions of the game after his time in Japan."

## The style: Yasuji Murata's kirigami, Yokohama Cinema Shōkai, 1927

Murata's cut-out films for the Yokohama Cinema Shōkai (Tako no hone, 1927; Kobutori, 1929; Norakuro, 1933)
are silent, black and white, and were shown tinted.

- Japanese Wikipedia, 村田安司 (https://ja.wikipedia.org/wiki/%E6%9D%91%E7%94%B0%E5%AE%89%E5%8F%B8):
  「横浜シネマ商会で働いていた村田は、山本早苗から切り抜きアニメーションの手法を習い、1927年のデビューから
  その名手となる。」 (Working at the Yokohama Cinema Shōkai, Murata learned cut-out animation from Sanae
  Yamamoto and was its master from his debut in 1927.) 「『蛸の骨』、横浜シネマ商会、1927年」.
- A reader's note under Cartoon Research's article on Murata
  (https://cartoonresearch.com/index.php/yasuji-murata-the-droll-fantasist/), on Tako no hone: "These were
  individually cut figures that were drawn and cut to represent successive movements. They were then
  photographed sequentially, against a contrasting background (stop-motion)." The article itself, on Two
  Worlds (1929): "The film is presented in its original tinted colors."
- Antti Alanen's notes from the Pordenone silent film festival of 2011
  (https://anttialanenfilmdiary.blogspot.com/2011/10/japanese-animation-i-gems-of-japanese.html), quoting
  its catalogue: "He specialized in cut-out animation" and "Murata was a technical innovator, collaborating
  on the invention of a motor-driven shooting table for animation which permitted increases in shooting
  speeds and adjustments to uneven exposure speeds"; on Kobutori, Jasper Sharp's "fine, intricate line
  drawings", and Alanen's own "There is a beautiful touch in the pen and the paintbrush."
- MoMA's press release of 1976 for its programme of Japanese animators
  (https://www.moma.org/docs/press_archives/5461/releases/MOMA_1976_0121_104.pdf): "Yasuji Murata,
  represented by six films made between 1924 and 1929"; "Monkeys, in fact, even play a role in 'Octopus
  Bone' made by Murata in 1927".

**As built** (`cut.rs`, `paper.wgsl`, `camera.rs`, `print.wgsl`): everything is a piece of paper on a
stand. Each piece is a drawn outline cut with scissors (the edge snipped in short straight cuts with a
little wobble, `Stand::cut`), inked with a pen-and-brush texture of its own (the board's grain, the bowls'
turned rings, the tatami's weave, the sleeve's kasuri, slate's crescent of light, shell's stripes), and laid
with a small drop shadow, as paper sits a little above the ground under a stand's lamps. Moving pieces
are re-laid only on the stand's own beat: a new drawing twelve times a second while all is still, on ones
while an arm or a stone moves. The camera photographs the stand in black and white and prints it: a soft
lens, the print's curve, grain new every exposure, the gate's weave, a hand-set stand's flicker, dust and
now and then a scratch; then the print is dyed amber (by day) or blue (at night), as tinted prints were.
The computer's arm is a jointed cut-out (sleeve, forearm, hand) moved by two-bone reach between exposures,
as a cut-out animator moves a jointed figure.

Invented, and said so: the arm's look and its timing, the incense as the computer's strength, the dyes'
exact colours, the paper textures (drawn after the look of the films, not traced from any frame).

## The sound

The stones on the board are the heart of it. Wikipedia, Go equipment
(https://en.wikipedia.org/wiki/Go_equipment): "With a little practice a stone can be placed gracefully and
forcefully and with a big click. The keys to a loud click are the force of the middle finger and the late
release of the stone." / "when submitting to an opponent's threat, a quiet placement is more in keeping
with circumstances; probing moves or clever responses may be slid slyly into place. The ability to express
oneself in the manner of making a move explains why one of the names for the game is 'hand talk'". / "the
stones make a nice sound when placed firmly on the board" / the floor board's "undersides often have a
square recesses (heso) to prevent warping and to amplify the sounds of the stones hitting the surface." /
"the traditional Japanese and Korean stones are made out of slate for black and clamshell for white."

The period voice: Murata's films were silent, so their sound was the room's: Wikipedia, Benshi
(https://en.wikipedia.org/wiki/Benshi): "Japanese films had a score which supported the traditional
Japanese instruments of a kabuki play" and "Since benshi performed without external amplification, they had
to carefully coordinate with the orchestra to be heard." So nothing here is a recording or passes through a
recording's band: it is the stones heard live in a quiet hall, with two short early reflections. The game's
beginning and end are struck on hyōshigi, kabuki's clappers (Wikipedia, Hyōshigi,
https://en.wikipedia.org/wiki/Hy%C5%8Dshigi: "two pieces of hardwood or bamboo", used "to announce the
beginning of a performance", and "Sometimes they are struck slowly at first, then faster and faster").

**As built** (`sound.rs`): every knock is a short contact (a half-sine of 0.3 to 0.9 ms, shorter the harder)
ringing six two-pole modal resonators: slate or shell on kaya (the block's low body modes and the surface's
bright click), stones in a wooden bowl, stones on a lid's thin wood, and the clappers. The speed of the
reader's placement sets the hardness: a quick tap is a loud click with a second settle-tap, a slow one a
quiet placement. Lifting a stone rattles the bowl; a capture drops stones into the lid one by one; the
count fills territory stone by stone; the result is the clappers struck faster and faster, then a last pair.
The mode frequencies are drawn from the sound of the materials, not measured (I found no published
spectrum of a go stone on kaya): that is invented.

## The computer opponent

Written here from the papers; no code from any other engine.

- **Monte-Carlo tree search with RAVE**, after Gelly and Silver, "Monte-Carlo Tree Search and Rapid Action
  Value Estimation in Computer Go", Artificial Intelligence 175 (2011): "Q⋆(s, a) = (1 − β(s, a))Q(s, a) +
  β(s, a)Q̃(s, a)" ... "When only a few simulations have been seen, we weight the AMAF value more highly,
  β(s, a) ≈ 1. When many simulations have been seen, we weight the Monte-Carlo value more highly, β(s, a) ≈
  0." Its hand-selected schedule, β = √(k / (3n + k)) with "an equivalence parameter of 1,000 or more", is
  `tree.rs`'s (k = 1000).
- **The playout policy** is MoGo's as that paper gives it: "four prioritised rules after any opponent move
  a: 1. If a put some of our stones into atari, play a saving move at random. 2. Otherwise, if one of the 8
  intersections surrounding a matches a simple pattern for cutting or hane, randomly play one. 3.
  Otherwise, if any opponent stone can be captured, play a capturing move at random. 4. Otherwise play a
  random move." (`policy.rs`; the 3×3 patterns are my own small set of hane, cuts and edge shapes, not
  MoGo's.) Playouts never fill their own true eyes and avoid big self-atari.
- **Tree priors** (`tree.rs`'s `prior`: captures, saves, the third and fourth lines early, nearness to the
  last move) are my own heuristics, in the spirit of Coulom's Crazy Stone (2006).
- **Strengths**, chosen by the incense beside each bowl: 400, 2,500 or 9,000 playouts a move, the weakest
  with a little chosen randomness in its final choice.
- **Slices**: the engine thinks in slices of 9,000 playout moves a frame (`engine::SLICE`), about 2 to 3 ms
  on a laptop core; it keeps its tree between frames and never blocks a frame. Measured with
  `cargo run --release -p go --example think`: on 9×9 a median slice of 2.15 ms (worst 6.35 ms).
- **Dead stones** at the end come from a census of 300 playouts: a chain is marked dead when the other
  colour owns its points in most of them; the players correct it by touch.
