# Castells: sources

A human tower at the Concurs de castells in Tarragona's old bullring, the Tarraco Arena Plaça (41.1144 N,
1.2457 E, OpenStreetMap's relation 1273385 through Nominatim). Every page below was fetched on December 28,
2026; quotations are verbatim (the Catalan ones as written). What is drawn or invented rather than attested is
said under each heading.

## The real thing

**The tower.** Wikipedia, "Castell" (https://en.wikipedia.org/wiki/Castell):

- the pinya, "the ground-level base, often composed of several hundred people";
- the folre, "a second-level base built on top of the pinya", and the manilles, "a third-level base built on
  top of the second-level folre", "often used for nine- or ten-level castells";
- the tronc, "The vertical part of the castell", and the pom de dalt, "The top three levels of the castell:
  dosos, aixecador, and enxaneta";
- the enxaneta "raises his or her hand in a four-finger gesture called the aleta";
- a castell is descarregat when it reaches the top and is taken down safely, carregat when it reaches the top
  but falls while coming down; an intent is a tower that falls before it is complete, an intent desmuntat one
  taken down safely before the top.

UNESCO, "Castells" (https://ich.unesco.org/en/RL/castells-00364), inscribed in 2010 on the Representative List:
castellers stand on each other's shoulders in six to ten stages; the second level, the tronc, usually has two
to five heavier adults supporting lighter children; the top three levels, the pom de dalt, are young children;
the base is the pinya, "a throng that anyone is welcome to join"; the gralla's music "sets the rhythm for
building the tower".

**The contest.** Viquipèdia, "Concurs de castells de Tarragona"
(https://ca.wikipedia.org/wiki/Concurs_de_castells_de_Tarragona): held at the Tarraco Arena Plaça, "antigament
anomenada "plaça de braus"", every two years ("se celebra cada dos anys"), now on the first weekend of October
in even years; first held in 1932; castells "carregats" score less than "descarregats". The contest's own site
(https://www.concursdecastells.cat/) lists the 2026 sessions at "TAP" on October 3 and 4. Viquipèdia,
"Tarraco Arena Plaça" (https://ca.wikipedia.org/wiki/Tarraco_Arena_Pla%C3%A7a): finished in 1883, "obra de
l'arquitecte Ramon Salas i Ricomà", given a retractable dome in the remodelling of 2006–2010.

**What the toy takes from them.** The levels counted as castellers count them (the baixos are level 1, the
enxaneta the top); three a level in the tronc, two dosos, one aixecador crouched, one enxaneta; the pinya round
the baixos, with a folre for eight and nine and manilles for ten; the climb, the aleta, the coming down, and a
round's outcome as the contest names it (descarregat, carregat, intent; only the first two are chalked on the
barrera, the loaded one without its ground line).

**Invented, for the toy.** The sway as one number, a lean that grows with every level (an inverted pendulum)
and is held back by the pinya; how much the colla's own pinya, a folre, manilles and each finger hold
(`tower.rs`, tuned with `examples/rounds.rs` so that a tower of six with no help comes down whole about seven
times in ten, and a tower with just the fingers it needs held still about seven to nine in ten). That a pair of
hands braces hardest on the side the tower leans toward, that a finger put down pushes the tower away from its
side and one lifted lets it lurch into the gap, and that the number of fingers held as the pinya forms decides
the tower (two for seven, four for eight with a folre, six for nine, eight for ten with manilles): a reading of
"more people, bigger towers", not a rule any colla states. The climb's times (about 3 s a grown level, 2 s a
child's; coming down a little faster). That the pinya catches everyone who comes off (it is there to soften a
fall; the toy shows no one hurt). The pom de dalt wear helmets, as they have in real colles for years; their
history isn't sourced here. That a tower going over hangs a moment at its worst, trembling, before it can come apart (`tower.rs`'s
`HANG`), and is drawn leaning further than the sim's number, is ours: a table has to see it coming. The folre
drawn a tone lighter than the pinya, standing up out of its shade, the stands cut into sections with each
colla's supporters sitting together in their colour, are drawn, not sourced. Sizes, the people's clothes beyond the white trousers, black faixa and a colla's
shirt, and every crowd in the stands are drawn.

## The look: Segundo de Chomón's dolls, one turn of the crank at a time

Segundo de Chomón (Teruel 1871 – Paris 1929) made trick films for Pathé. Viquipèdia, "Segundo de Chomón"
(https://ca.wikipedia.org/wiki/Segundo_de_Chom%C3%B3n): "Va treballar a Barcelona, París i Torí"; he moved to
Barcelona in May 1897, "on montà el primer petit taller de pintat de pel·lícula"; he founded "la primera
productora de cinema espanyola «Macaya i Carro» i d'un taller d'acolorit i retolat"; and among his contributions,
"l'ús sistemàtic del pas de maneta de la filmació imatge per imatge" (the crank-turn, shooting picture by
picture). Wikipedia, "Segundo de Chomón" (https://en.wikipedia.org/wiki/Segundo_de_Chom%C3%B3n): he "relied
extensively on animation, a field in which he was a pioneer"; "Chomón and his wife also specialized in
producing stencil colored film prints". Wikipedia, "Hôtel électrique"
(https://en.wikipedia.org/wiki/H%C3%B4tel_%C3%A9lectrique): "one of the earliest uses of stop motion animation
in history", "also an early use of pixilation". His *Le Théâtre électrique de Bob* (Pathé, 1909) is described in
the Filmoteca de Catalunya's catalogue entry on the European Film Gateway (found through a search on December 28,
2026; the entry's page could not be fetched, so this is from the search's summary of it) as a toy theatre on a
table coming alive: puppet bouts of fencing, boxing, wrestling and gymnastics on the parallel bars, dolls brought
to life by shooting frame by frame. Wikipedia's "Hôtel électrique" dates a "Le théâtre de Bob" to 1906; the
toy's credit follows the catalogue's 1909.

**As built** (`dolls.rs`, `scene.rs`, `camera.wgsl`): every figure is a jointed doll, each limb a turned piece
(a capsule) on a pin, clothed in paint, lit from the upper left like a doll under a studio's glass roof (each
piece drawn twice, its body in shade, then its lit face). The dolls are set in their poses for one exposure,
sixteen a second, and held until the next: nothing moves between exposures, and nothing is blurred. The hand
that sets them misses a little each time, more for the dolls it moved (the climbers, the newcomers, the swaying
tower) and almost not at all for the pinya standing still, so the moved ones shiver as hand-posed puppets do.
They stand in front of a painted flat: the bullring's sand, the red boards of the barrera, tiers of stands with
the crowd dabbed in, the arcade along the top and a pale sky, painted once and never moving. The camera: each
exposure a little lighter or darker than the last (a crank turned by hand), the film a little off in the gate;
orthochromatic stock, blind to red and quick to blue, so the colla's red shirts and the barrera photograph dark,
the newcomers' blue shirts and the sky pale; grain new in each frame, dust, a scratch; the print dyed in an
amber bath, the dye taking in its clear parts, and the projector's fall-off. Reduce Motion halves the exposures
and holds the gate still.

**Invented or ours.** No surviving frame of Chomón's was copied or consulted for this; the dolls' build, the
studio light, the 16 a second (a common silent rate, not a measured one of his), the orthochromatic weights (in
the spirit of the stock, not measured) and the amber tint are ours. The iris that closes on a fall is the era's
common device, not one of Chomón's shots.

**The stencil colour, one dye a seat.** Wikipedia, "Pathécolor" (https://en.wikipedia.org/wiki/Path%C3%A9color,
fetched December 29, 2026): "Each frame of an extra print of the black-and-white film to be colored was
rear-projected onto a sheet of frosted glass"; "The stylus was connected to a reducing pantograph"; "This had to
be done for each individual frame"; "as many different stencil films had to be made as there were different
colors to be added", each "run through a machine that applied the corresponding dye through the stencil". With
Chomón's own workshop for stencil-coloured prints (above), that is how the toy tells the players apart: each
seat round the table is one stencil and one dye, cut for every exposure (`dolls.rs`'s `Pen::stencil`) on a
quarter-size sheet below the picture, as a reducing pantograph would, and laid a little off the picture each
print, as registration wandered. The dye goes on the newcomers' white shirts, the rings under the fingers and
each seat's row of marks, and takes the amber bath's place where it lies, strong on the light parts of the print
and hardly showing on the dark (`camera.wgsl`). The six dyes themselves are ours, chosen to stay apart.

**The score as built** (`marks.rs`, `game.rs`): scratched into the print at each seat's edge, the right way up
for whoever sits there: a mark for each castell this run brought down whole, three dots a level like the
barrera's chalk; the one going up grows as it climbs; a line at tonight's record. A fall strikes the run through.
Ours, not a Concurs scoreboard.

## The sound: gralles and timbal on a Pathé disc

**The toc de castells.** Viquipèdia, "Toc de castells" (https://ca.wikipedia.org/wiki/Toc_de_castells): it
"Comença a sonar quan pugen els terços o el pis corresponent en funció de l'alçada del castell"; a first part
accompanies the loading, as long as the loading takes; then a call to attention when the enxaneta reaches the
top, a trill on re4 and mi4, and "es fa sonar el sol4" when the enxaneta raises the arm; the unloading
"Comença amb tres notes descendents (sol4, fa4, mi4)"; a short closing tune, the sortida, once the castell is
down; "Els instruments presents en tota actuació castellera són la gralla i el timbal"; "Està en mode mixolidi
... o hipofrigi", in mixed binary and ternary bars. Wikipedia, "Gralla (instrument)"
(https://en.wikipedia.org/wiki/Gralla_(instrument)): "Double-reeded aerophone with conical tube"; the gralla
seca "has a harsher or strident sound"; "usually played with the timbal"; the toc tells the castellers inside
the tower what stage the construction has reached.

**The disc.** Wikipedia, "Pathé Records" (https://en.wikipedia.org/wiki/Path%C3%A9_Records): "The discs rotated
at 90 rpm"; they "normally required a special Pathé phonograph equipped with a sapphire ball stylus"; "the groove
started on the inside, near the center of the disc"; masters were cut on master cylinders and the discs "dubbed
(or "pantographed") from these masters"; acoustic recording until January 1927.

**As built** (`music.rs`, `sound.rs`): the toc's shape as attested, sequenced by the tower: silent while the
pinya forms, the loading part from the first climb as long as it lasts, the trill on D and E as the enxaneta goes
over the top, the G as the hand goes up, the descent opening on G, F, E, the sortida when it is down, and
nothing when it comes apart. Two gralles a few cents apart (a buzzing reed through the bore's resonances,
scooping up into each new breath, a vibrato that grows on a held note), and the timbal on the bars' strong
beats. The plaza: a murmur that hushes as the tower goes up and comes back when it's done, an "oh" at a lurch, a
roar at the aleta, applause when it is down, a cry and the thump of bodies when it falls. A finger put down is
heard at once, a hand slapped on a back; one lifted is a scuff of feet; a climber's step on a shoulder is a soft
thud. All of it goes through the record: a horn's three resonances, a narrow band, the cutting stylus
flattening the loud parts, the disc's wobble once a turn at 90 rpm with a scratch ticking at it, the shellac's
hiss and crackle, in mono.

**Invented or ours.** The melody's phrases between the attested notes are ours, written in the mixolydian mode on
G in bars of two and three: not the tune any colla plays. The instruments are synthesised, not sampled; the horn's
resonances, the stylus's limit and the disc's noise are drawn from how acoustic recording behaves in general,
not measured from a Pathé disc. A gralla's real pitch and the Pathé recording of one are not sourced here.
