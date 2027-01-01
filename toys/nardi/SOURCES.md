# Nardi: sources

Backgammon as it is played in Tbilisi, Georgia, where it is called nardi, painted as Niko Pirosmani painted
on black oilcloth. Everything is made from code: no recordings, no pictures, nothing fetched at run time.
Every page quoted here was fetched on December 28–29, 2026.

## The game as Tbilisi plays it

Georgians call backgammon nardi, and play two games under the name. A British player who went to play in
Tbilisi's tournaments wrote it down (Andrew Tucker-Peake, "Triumphs and Tribulations in Tbilisi", UK
Backgammon Federation, 8 May 2023, <https://ukbgf.com/triumphs-and-tribulations-in-tbilisi/>):

> "Nardi or ნარდი in Georgian script is what Georgians call backgammon"

> "there are two kinds: short nardi, the game most of us play" and "long nardi, the game that you see the
> old guys playing in the park in the city."

> "nardi is a national game in Georgia and holds a special place in people's hearts."

> "the shouts of ori shashi (double sixes) echoing in the background"

> "games can be played clockwise as well as anticlockwise and dice on checker is definitely not a valid
> roll here."

(*ori* is Georgian for two; *shashi* is the Persian *shesh*, six. The calls mix languages as they do all
over the region: Wikipedia's Backgammon article, below, on "shesh besh", the Persian six and the Turkish
five.)

So the toy plays **short nardi** by default, the game most Georgians play, and **long nardi** is its first
switch ("Opposite ways round" off), the game of the old men in the parks. Georgian Wikipedia's *ნარდი*
(<https://ka.wikipedia.org/wiki/ნარდი>) says only that it is "a board game for two players on a special
board" and that it has many variants; its sister page in Russian is *Короткие нарды*, short nardi.

### Short nardi (backgammon)

From Wikipedia's *Backgammon* (<https://en.wikipedia.org/wiki/Backgammon>):

> hitting: "the blot has been "hit" and is placed in the middle of the board on the bar"
>
> the bar: "must re-enter the game through the opponent's home board before any other move can be made"
>
> bearing off: "the player must use that die to bear off one piece from the highest occupied point"
>
> doubles: "If a player rolls two of the same number, called doubles, that player must play each die
> twice."
>
> both dice: "a player must move according to the numbers on both dice if it is at all possible to do so"
>
> the larger die: "If moves can be made according to either one die or the other, but not both, the higher
> number must be used."

Built (`src/game/`): fifteen a side on the 24, 13, 8 and 6-points (two, five, three, five); each side throws
one die and the higher starts, playing both numbers (a tie throws again); two checkers hold a point, a lone
one is hit to the bar and must come back in first; all fifteen home before any bear off, from the highest
point with a larger die; a game won scores one, a **mars** (the loser has borne off none) two. The
doubling cube is not played: the Georgian accounts above never mention it at the street boards, and the
claims line's "doubling of doubles" is the double played four times.

### Long nardi

From Wikipedia's *Long Nardy* (<https://en.wikipedia.org/wiki/Long_Nardy>):

> "Each player places all 15 of their pieces on the rightmost point in their opponent's home board"
>
> "both players in Long Nardy move in the same direction — anticlockwise — around the board."
>
> "Only one piece can be moved from the head in a single turn (except in specific first-move exceptions)."
>
> "A player may create a row of six consecutive points occupied by their own pieces (a "prime")." ... "it
> is illegal to trap all 15 opposing pieces; at least one must be beyond the prime."
>
> "Hitting opponent's pieces is not allowed."
>
> mars: "The winner bears off all pieces while the opponent has borne off none."
>
> It "is now especially popular in countries such as Russia, Georgia, Azerbaijan and Armenia."

Built: both sides' fifteen on their own head (the heads diagonally across), both going round the same way;
one checker leaves the head a turn, except on a side's first turn with 6-6, 4-4 or 3-3, when two may (the
throws whose single checker the other side's head would stop; the page names only "specific first-move
exceptions": these three are the usual Russian rule, not quoted from a fetched page); a single checker holds
a point and nothing is hit; a wall of six of one's own points is barred unless at least one enemy checker is
already past it; bearing off as in short nardi.

### The switches

Each is a real rule, off showing what it holds: "Opposite ways round" (off: long nardi, a new game at once);
"Doubles four times" (off: a double is played twice, as any throw); "Hit a lone checker" (off: a lone
checker holds its point, as in long nardi); "No wall of six" (long nardi; off: a wall of six may shut
everyone in); "Use both dice" (off: a player may stop after any step, a touch on the dice ending the turn).

### Moves as text, for a game by link

A move is a line: `o:35` the opening throw (white's die, then black's), `64:24/18,13/9` a turn (the dice,
each checker's step from and to in the mover's own count, `bar` and `off` by name, a `*` for a hit allowed),
`52:-` a turn with nothing to play. `Move::from_line` refuses a junk line or one the position doesn't allow;
`Game::from_lines` gives the whole game back from its lines. The saved game is these lines.

## The engine

Written here, from the textbook expectiminimax over chance nodes (a max node for the mover's choice of
whole play, a chance node averaging the other side's 21 distinct throws by their 36ths, each answered by its
best play), with a hand-built evaluation (`src/engine/eval.rs`): the pip count, the chance a lone checker is
hit (the standard count of the 36 throws that hit at each distance, no blocks), points made (the home board
most), the longest prime, the other side on the bar; in long nardi points held, runs in the other side's
road and piles. No code or weights from any other program (no GNU Backgammon). Three strengths, the cups:
one cup, a beginner (one ply, then any of the plays within a few pips of the best, now and then a worse);
two, a player (one ply, the best); three, a master (one ply, then two ply on its best six). It thinks in
slices of about 2,400 positions a frame, never past 2.5 ms where the platform has a clock; measured on the
build machine at 0.84 µs a position (`cargo test --release -p nardi time_a_unit -- --ignored --nocapture`).

## Where the game comes from

- **Name where it began:** nard (*nēw-ardaxšīr*, "brave Ardashir")
- **Place, era:** Sasanian Persia, 3rd–6th century
- **How it reached us:** From Persia's boards it went west as tables and backgammon and north to the
  Caucasus as nard; in Tbilisi it is nardi.
- **Link:** the Middle Persian *Wizārišn ī čatrang ud nihišn ī nēw-ardaxšīr*, J. C. Tarapore's 1932
  translation, <https://www.avesta.org/mp/chatrang.htm>
- **lon/lat:** 44.58, 33.09 (Ctesiphon, the Sasanian capital: the text's court of Khosrow, placed there
  by this toy, not by the text)

The text (Tarapore, *Vijârishn I Chatrang*, Bombay, 1932, §§20–31) has the vizier Wuzurgmihr (Bozorgmehr)
make the game as the Persian answer to chess:

> "I shall make the board of the Vin-Artakhshir like the earth Spandarmad." "And 30 pieces I shall make like
> the 30 days and nights" ... "15 white to resemble the day and 15 black to resemble the night." "The turning
> of the board I shall make like the revolution of the stars and the rotation of the sky."

Wikipedia's *Backgammon*: "The Persian tables game of nard or nardšir emerged somewhere between the 3rd and
6th century AD". An older relative: the board found at Shahr-e Sukhteh in Sistan, Iran, which Wikipedia's
*Shahr-e Sukhteh* (<https://en.wikipedia.org/wiki/Shahr-e_Sukhteh>) calls "the earliest known example of a
twenty square game with a complete set", "c. 2700 BC", with four dice: a race game, not nard itself (30.595
N, 61.326 E).

## The place

Old Tbilisi below Narikala (44.8085, 41.6895): its courtyards, parks and pavements, where boards are opened
on knees and doorsteps. The toy's light on the Earth.

## The look

Niko Pirosmani (1862–1918), the self-taught painter of Tbilisi's taverns. From Natalya Apchinskaya, "Niko
Pirosmani: 'Glory to this right hand'", *Tretyakov Gallery Magazine* 1 (22), 2009
(<https://www.tretyakovgallerymagazine.com/articles/1-2009-22/niko-pirosmani-glory-right-hand>):

> "contrived to use a material unheard-of among painters — high quality black oilcloth produced for
> industrial needs."

> "because black showed through the lightly applied paint, the colour scheme looked solid."

> "Pirosmani, applying only one layer of paint, achieved unity of image and background."

> "Pirosmani's colour range included a relatively small number of hues."

> "White paints were used to create a colour scale of light tones — grey, ochre, lavender, pale blue, rosy."

> "paints applied more thickly became especially vibrant and luminous in contrast with black."

> "Painted with wide, liberal strokes, the figures shine against a black background."

> "several brushstrokes produce a fish, eggplants, or a radish..."

> "worked as a painter in taverns and other similar establishments in Tiflis."

The Fondation Beyeler's press kit for its 2023 exhibition
(<https://archive-2026.fondationbeyeler.ch/fileadmin/user_upload/Presse/Medienmitteilungen_E/en2023/EN_Press_Kit_Niko_Pirosmani.pdf>):
"Most of them are painted with precise and energetic brushstrokes of vibrant colours on black oilcloth";
1888, "Pirosmani opens a sign-painting workshop in Tbilisi"; 1901, "As a tavern—or dukhan—painter with no
fixed abode, he starts producing signs and paintings in exchange for food and lodging." Wikipedia (*Niko
Pirosmani*): "One of his specialties was painting directly onto black [oilcloth]"; "Placements of the
figures are frontal".

Built, the long way:

- **The ground is the cloth** (`cloth.wgsl`): nothing is painted for the black. The oilcloth is near-black,
  warm, its coat a little uneven, a faint weave under it, a crease where it was folded, the lamp's sheen on
  it. The box's floor, the night, the gaps between checkers and every shadow are the bare cloth.
- **One layer, few hues** (`art.rs`): lead white, ivory, ochre, an earth brown, vermilion, a wine red, the
  light tones made with white (grey-white, rose), and a black paint only for the black checkers, their
  shadows and the pips. No mixing on the canvas, no glazing, no second layer.
- **The wide brush** (`brush.rs`): every mark is one stroke of a flat brush loaded at its start, each
  bristle carrying its own share and running dry at its own place, so a stroke frays into bristle marks
  with the black between; where the paint is thin the black shows through it, where thick it stands up and
  takes the lamp's light (`cloth.wgsl` reads the paint's thickness as relief). A point of the board is three
  tapering strokes, a checker a round dab with a curved stroke of the lighter tone and a thin rim, a die
  three strokes and its black pips: "several brushstrokes produce" each thing.
- **Painted, not animated.** The box is painted once onto its own sheet; everything that moves is painted
  again each frame with its own strokes (each checker always the same strokes, by its number), as a sign
  painter repaints a figure rather than moving a drawing.
- Invented: the box's design (Pirosmani painted feasts, animals and people; no board of his is known to the
  sources fetched), the lamp, the crease, the cups of wine as the toy's strength (his feasts are full of
  them), the score chalked as a tavern keeps a tab, the lid's rosette.

## The sound

The heart of it is the box, all modal synthesis run live from the game (`sound.rs`): each die's knock on
the wooden floor or a wall (its own click, the box's low modes answering) and on the other die, as the dice
simulation (`dice.rs`) hits them; a checker set down (a bright wood knock, a fuller one onto a pile); one
lifted; the scrape of a checker slid under a finger, as fast as the finger; a hit's checker knocked to the
bar under a deep doli stroke; the lid slammed shut, the box's cavity and the checkers rattling inside.

The music is the city's own. Tbilisi's urban music around 1900 was played "in Tavernen und Kaffeehäusern"
(taverns and coffeehouses) on tar, santur, kamancheh, zurna, duduk, daf and daira (Jonas Löffler, "Zwischen
Stadt und Nation. Die urbane Musikkultur von Tiflis/Tbilissi um 1900", Gesellschaft für Musikforschung,
2023,
<https://www.uni-saarland.de/fachrichtung/musikwissenschaft/gfm-tagung-2023/programm-gfm-tagung-2023/zwischen-stadt-und-nation-die-urbane-musikkultur-von-tiflis/tbilissi-um-1900.html>).
Its duduki ensemble is a soloist, a drone player and a doli drummer (the documentary *Duduki of Tbilisi*,
2012, as described in its distributor's catalogue, Documentary Educational Resources; the page could not
be fetched from here, only found by search: so the ensemble's shape is from the search's summary). The
duduk's "sound closer to the English horn than the oboe", "a very large reed", and the second player's
"steady drone called dum" (Wikipedia, *Duduk*, <https://en.wikipedia.org/wiki/Duduk>). Georgia Today on
the old courtyard songs (Ivan Nechaev, "Echoes from the Courtyards", 24 April 2025): the duduk "rich in
microtonal melancholy", the doli and daira's "contrapuntal life-beat".

Built: the duduki is a reed's soft square (odd partials, a near-cylindrical bore) through two body
resonances, with breath and a slow vibrato, gliding between notes; the dam is the same voice holding the
tonic an octave down, always, softly, while a game is on; the doli is a struck membrane (a deep centre
stroke, a sharp rim stroke). The soloist calls each throw as players call it: the two numbers as two notes
of a bayati-like mode on A (a three-quarter step above the tonic; die 1 the tonic up to die 6 the minor
sixth), the higher first after a grace note, so six-five falls a half step as "shesh-besh" does; a double
four times. A game won is a falling phrase to the tonic, the doli, and the slam. Crickets in the courtyard.
Drawn, not attested: the mode's tuning, the notes chosen for the numbers (players call the numbers in
words), and every timbre (synthesised, nothing recorded or sampled).

## Licence

The code is the repository's (MIT). The quotations are short, for the record of what was followed, with
their sources.
