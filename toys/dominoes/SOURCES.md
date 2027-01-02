# Dominoes: sources

Dominoes (a working title) is the double-nine game in pairs as it is played on the street tables of
Havana, for one to four people round one phone laid flat on a table, the toy playing every empty seat. It is
drawn the way Juan Padrón's *¡Vampiros en La Habana!* (ICAIC, 1985) was made, on hand-drawn cels over a
painted background, and heard as a Havana street with a radio playing a son, on the film's optical track.
Every quotation below was fetched from the page named, on 28 and 29 December 2026. Nothing is loaded at run
time; nothing is bundled: the toy inks and paints everything from code.

## The real thing: the game's rules

**Cuban dominoes.** John McLeod's pagat.com, "Cuban Dominoes"
(https://www.pagat.com/tile/wdom/cuban.html), the rules the toy follows (`game.rs`):
- a double-nine set of 55 tiles, "four people in two partnerships, with partners sitting opposite", play
  going counter-clockwise (the seats go round bottom, right, top, left: counter-clockwise seen from above);
- the tiles are mixed face down (*darle agua*); each player draws ten; "the remaining 15 stay face down and
  are not used" (the toy's "sleeping" tiles);
- a hand with five or more doubles may be shown and the tiles redealt (the toy always redeals: a player
  so dealt may ask, and its players and a person both would);
- "Doubles are placed across the line. A player with no match passes";
- the hand ends when a player plays their last tile (*dominar*), or it is blocked (*trancado*): "In a block,
  the player with the fewest pips wins";
- "The winning team scores the pips left on its opponents' tiles", and leads the next hand; "A tied block
  scores nothing, and the team that did not start the tied round leads next";
- "The first team to reach 100 wins";
- the variants the switches give: "A double-six set of 28 tiles, with 7 tiles each and all tiles in play",
  and the draw game ("Lankford's draw game with a double-six set for 2 to 4 individual players, with a
  boneyard"); each for themselves is the draw game's way of playing.

The first hand opens with the highest double: one of pagat's variants ("The holder of the highest double
leads, with a redeal if no one has a double"), and Havana's custom as Alejandro Benes describes it in *Cigar
Aficionado*, Nov/Dec 2021 (https://www.cigaraficionado.com/article/cuban-double-nine-dominoes): "The
double-nine, or *la gorda* (the fat lady) is the biggest", and "His team scores the sum of the pips held by
the losing team". The page is about Miami's Little Havana: "The clatter of colliding plastic fills the air".

**Where double-nine is played.** thecubanhistory.com (https://thecubanhistory.com/?p=98143), citing the
Cuban researcher Migdonio Torres Romero: double-nine is "very popular in the western and central areas" of
the island, Havana, Pinar del Río, Matanzas, Cienfuegos and Camagüey, while double-six is played more in
"the eastern zone: Santiago, Guantánamo, and Holguín". It also gives "A popular adage says that Cubans either
do not arrive or pass." The place label says Havana plays double-nine and Santiago double-six.

**Invented, or a modeller's choice:**
- The knock for a pass (a person taps; the toy's players rap twice with their knuckles) is the custom at
  dominoes tables, not quoted from a fetched source. The slam of the last tile is the same: no fetched page
  describes it, though everyone at a table knows it.
- In the draw game a player draws only when nothing in hand goes, and must play if able (the common rule;
  pagat's page names the draw game but its own page was not fetched).
- Each for themselves is scored as pairs are: the winner takes every other hand's pips; a block tied between
  any two players scores nothing.
- The toy's players (`bot.rs`) are our own reading of good play: heavy tiles and doubles first, keep the
  numbers you hold open, leave the next opponent a number it passed on, don't shut out your partner. They see
  only their own seat (`game::View`), and play a little worse against a person, and worse still when far ahead.
- When a person waits, the table plays for them after 6 s, then 2 s, then 0.8 s each time it has had to (a step longer again each time they play)
  (their lightest tile that goes), and knocks for them after 1.6 s when they can't go: a street table
  doesn't wait for ever. Our choice, so the game can never stall.
- The score is chalked on the table, a mark for every ten points, every fifth across the four before it:
  a tally, our choice. Cuban players keep score on paper as often as not.

## Where the game comes from (for the Games wing)

```
Exhibit::game(
    "Pupai",                                   // the domino tiles' name in Song China
    "Hangzhou, Southern Song, 13th century",
    "Dominoes appear in Europe in 18th-century Italy and France, perhaps from China, and reach the Americas by 1800.",
)
.at(120.155, 30.274)
.see("Read about it", "https://apps.jefpat.maryland.gov/curatorschoice/CCIssues/2023-11.aspx")
```

- Wikipedia, "Chinese dominoes" (https://en.wikipedia.org/wiki/Chinese_dominoes): "The oldest confirmed
  written mention of dominoes in China comes from the *Former Events in Wulin*" (the capital Hangzhou), by
  Zhou Mi (1232–1298), who listed "*pupai*" among things peddlers sold under Emperor Xiaozong; Andrew Lo
  (SOAS, "The Game of Leaves", 2000) reads *pupai* as dominoes because the Ming author Lu Rong so defined it.
  "Each domino originally represented one of the 21 results of throwing two six-sided dice."
- Wikipedia, "Domino": "Italian missionaries in China may have brought the game to Europe, although there
  is no evidence of this"; "there is no confirmed link between the two". So the label says "perhaps".
- pagat.com, "The History of Dominoes" by Joe Celko (https://www.pagat.com/domino/history.html), citing
  Michael Dummett's *The Game of Tarot* (p. 35): "dating the introduction of dominos in Europe to Italy,
  possibly in Venice and Naples, in the 18th Century".
- Rebecca Morehouse, State Curator, Maryland Archaeological Conservation Lab, "The Domino Effect: How an
  ancient Chinese game made it to America" (https://apps.jefpat.maryland.gov/curatorschoice/CCIssues/2023-11.aspx):
  the Western version "originated in Italy and France in the mid-18th century"; it "made its way to England,
  likely via French prisoners of war"; "The game found its way to America in the late 18th century".
- thecubanhistory.com (above): "In the middle of the XVIII century the first vestiges of this game appear,
  particularly in Italy and France", and it reached "America … by way of Spanish and English conquerors".
- Where it was first played: Hangzhou (120.155 E, 30.274 N), the Southern Song capital Zhou Mi wrote of.

## The look

**Juan Padrón.** Wikipedia (https://en.wikipedia.org/wiki/Juan_Padr%C3%B3n): born in Matanzas on 29 January
1947; he created Elpidio Valdés in 1970, "a cartoon character (and series) with more than twenty shorts and
three feature-length movies"; *Vampires in Havana*, an "adult-oriented comedy feature", "gathered a cult
following abroad"; died in Havana on 24 March 2020. *Cinema Without Borders*
(https://cinemawithoutborders.com/the-history-of-cuban-animation-from-icaic-cartoons-to-a-distinct-national-art/):
"Padrón joined ICAIC in 1972"; Elpidio "first appeared as a comic character in 1970"; and of the studio's means,
"Drawings require time, film stock and specialized equipment".

***¡Vampiros en La Habana!* (1985).** Wikipedia (https://en.wikipedia.org/wiki/Vampires_in_Havana): made by
ICAIC with Manfred Durniok and Televisión Española, set in Havana in the 1930s; music by Rembert Egües, with
trumpet by Arturo Sandoval. Kristian Van Haesendonck, "Animated film and the Construction of a Caribbean
Cultural Identity", Universidad de Murcia, vol. 13, December 2015
(https://repository.uantwerpen.be/docman/irua/e196a5/133315.pdf):
- "the simplicity of the hand drawn celluloid animation, as well as with the high quality of the musical
  score";
- "The film was made long before computer-generated images entered the animation production scene";
- "a tour de force when taking into consideration both the limited team of animators, as well as the
  difficult logistic conditions in which they often worked";
- quoting Ann Marie Stock, *On Location in Cuba* (2009): in 2000–2009 "computer-generated images have replaced
  much of the hand drawing and painting, the ICAIC's Animation Studio has expanded from a suite of rooms in a
  house to a seven-story building";
- the poster carried the label "dibujo de animado cubano".

OnCubaNews, "Juan Padrón, un pillo manigüero" (https://oncubanews.com/cultura/cine/juan-padron-un-pillo-maniguero/),
on making *Vampiros*: "Cada vez que soldaban, bajaba el voltaje de las luces en las cámaras", and so "se
descubrió que tenía flicker en la mayoría de los planos" (each time someone welded, the voltage of the
cameras' lights dropped; it was found to flicker in most shots). And "la inolvidable música de Rembert
Egües" with "el virtuosismo del trompetista Arturo Sandoval".

**As built** (`cel.rs`, `scene.rs`, `draw.rs`, `camera.rs`, `camera.wgsl`):
- Every mark is inked and painted: its line on the cel's face, its flat colour behind the line so the paint
  never covers it (`cel.wgsl`'s fill-then-line in one mark). No gradients on the cels; shadows are painted
  as flat translucent shapes, as a cel's shadow paint was.
- Three levels under the camera, as a cel set-up was: a painted background (the table, painted once), a
  held cel (what lies still: the line of play, the standing tiles, the sleeping tiles, the chalk; drawn
  again only when something on it changes), and an action cel (the players, a tile on its way, a person's own
  tiles) drawn anew every drawing.
- Twelve drawings a second ("on twos"), photographed every frame of 24; a dragged tile goes on ones, as fast
  action was.
- Each cel is a little grey (a cel's acetate is never quite clear) and sits on its pegs a little
  differently each drawing; dust; the flat colour's faint brush unevenness; the background's paper tooth.
- The lights: a faint breath frame to frame and, now and then, a dip of the voltage as the welding next door
  pulls the power down: the flicker in most of *Vampiros*' shots. Small and slow (5% over a tenth of a
  second), never a flash.
- Our reading, not from the sources: the background's medium (a water-based paint on paper, the common
  practice for cel backgrounds; no fetched page names Padrón's), the ink's colour (a near-black brown), the
  palette (a sunny afternoon), the players' looks and the view from straight above the table.

## The sound

Attested: the son's instruments from PBS, *Buena Vista Social Club* glossary
(https://www.pbs.org/buenavista/music/a_son.html): the 1920s sextet's "guitar, tres, marímbula, double bass"
and "two vocalists (who played maracas and claves)"; "In the 1930s, the sextet became a septet with the
addition of a trumpet"; "a standard sextet ensemble came to represent urban son in the 1920s". *Vampiros*' own
music: Rembert Egües, with Arturo Sandoval's trumpet (Wikipedia and OnCubaNews, above): the trumpet that takes
up the tune when a game is won is theirs in spirit, a short phrase of our own.

As built (`sound.rs`): a tile laid is bone on wood (the tile's own short ring at about 2, 3.5 and 5 kHz,
the table's knock at about 190 and 430 Hz, a click of contact; a double fuller); the last tile slammed (a
deep thump and the line's tiles rattling); a pass knocked twice with the knuckles; a draw slid off the
sleeping tiles; the mixing a long clatter; the chalk a scratch every ten points. The radio across the street:
the son clave (3-2), a tres's guajeo plucked on doubled strings, the bass's tumbao on the "and" of two and on
four, and a bongó once a hand is under way, over C, F, G, F at 104 beats a minute, all through a small
speaker's band; it grows as the hand nears its end and leans back while a person is choosing. Under it, far
traffic and the sparrows. Everything on the film's optical track (`toy_kit::voice::optical::Track`, its top at
7.5 kHz and its grain's hiss).

Our reading, not from the sources: every pitch and time above, the tune, the radio itself, the traffic and
the birds. No recording is used.
