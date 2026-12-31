# Giraffes: sources

Two giraffe bulls necking, a duel for two people on one phone, on the Maasai Mara (Narok County, Kenya;
PLACE 35.1 E, 1.5 S). Every page below was fetched on December 28, 2026; quotations are verbatim. What is
drawn or invented rather than attested is said under each heading.

## The real thing

**Necking.** Wikipedia, "Giraffe", the section on necking (https://en.wikipedia.org/wiki/Giraffe):

- "This behaviour occurs at low or high intensity." "In low-intensity necking, the combatants rub and lean on
  each other." "The male that can keep itself more upright wins the bout."
- "In high-intensity necking, the combatants will spread their front legs and swing their necks at each other,
  attempting to land blows with their ossicones."
- "The contestants will try to dodge each other's blows and then prepare to counter."
- "The power of a blow depends on the weight of the skull and the arc of the swing."
- "A necking duel can last more than half an hour, depending on how well matched the combatants are."
- "Necking is used to establish dominance, and males that win necking bouts have greater reproductive success."
- Its range: the Masai giraffe "occurs in central and southern Kenya and in Tanzania".

E. M. Williams, "Giraffe Stature and Neck Elongation: Vigilance as an Evolutionary Mechanism", *Biology* 5(3):35,
2016 (https://pmc.ncbi.nlm.nih.gov/articles/PMC5037354): "Male giraffe fight for dominance using their elongated
muscular necks, large bony heads and ossicones." "From an early age males spar with one another using their heads
to take swinging blows at their opponent's body." "In young males it is a playful behaviour but in adult males
this behaviour can lead to severe injuries and death." "Sparring with a head weighing up to forty kilograms,
requires a strong neck, which can itself weigh over 100 kilograms". The same review: "The evidence for this
mechanism of sexual selection is weak", so the toy says nothing of why the neck is long.

NPR's report from a safari in Tanzania (WFAE, January 18, 2013,
https://www.wfae.org/science-environment/2013-01-18/no-fists-gentlemen-just-necks-the-ali-frazier-of-the-giraffe-world):
"the two of them are slamming, parting, clinging, pushing", and "males with the longest and most massive necks
don't always win these contests."

How the toy follows them (`src/duel.rs`):

- A blow is the head (the ossicones) landing on the other's neck; its power is the skull's weight times the
  arc's speed at contact (`Duel::power`). A blow of power 1 or more is a good blow; three good blows and the
  bull gives up and walks away. The switch "A heavier skull lands a harder blow" off gives both bulls a skull
  0.42 as heavy (a young bull's sparring): their necks are quicker, their blows rarely good, their ossicones
  drawn thin and tufted.
- "Front legs spread to brace": a bull standing still (or rearing back) has its front legs spread, and a blow's
  shove is smaller and springs back sooner; a bull caught mid-swing toward, or carried over by a swing that met
  nothing, has its legs moving and takes a blow 1.6 times. Off, the legs stand together always, as a bull
  caught mid-swing.
- "Lean away to dodge": a neck can lean back from upright, and a lean just begun (half a second) rides a blow,
  which lands with a quarter of its power; a lean held longer is a wind-up for the counter, and open. Off, a neck
  can't lean back past upright: no dodging, and short swings only.
- A blow is meant: a neck springing back upright after a blow taken, or one held at rest, lands none. A neck held
  out over the middle tires (1.6 s) and sags back until it has rested; a swing that meets nothing is carried over,
  open, for 0.7 s. These are the toy's, standing for what the sources say of a long bout ("slamming, parting,
  clinging, pushing"), so a thumb hammering away does worse than one that waits its moment.
- Two heads swinging into each other crack and both bounce (no blow).
- A round that runs past 30 s goes to the less hurt bull (the low-intensity rule, "the male that can keep itself
  more upright wins"), then to the one that has pushed the other's neck more, then to the next blow; only two
  bulls level that have landed nothing are parted at 45 s, a draw. Real duels last much longer; the toy's are
  seconds.
- Invented: the bulls each stand on their own player's end of the board, their necks meeting over the middle,
  rather than side by side on one ground (a duel's board is shared by two people facing each other); the necks are
  drawn longer and the bodies shorter than a real giraffe's, as Tingatinga's are. A bull no one has played this
  match fights by a simple plan of its own, as a beginner would (lean a little, a short swing, a long watch; seldom
  dodging); before the first touch both fight by a better one, so the card shows how it goes. Once a finger has
  played a bull in a match it is that player's to the match's end: lifted, it stands.

## The place

Wikipedia, "Maasai Mara" (https://en.wikipedia.org/wiki/Maasai_Mara): "a large national game reserve in Narok
County, Kenya, contiguous with the Serengeti National Park in Tanzania"; "In the south-east region are clumps of
the distinctive acacia tree."; monthly counts from 1989 to 2003 showed "a decline of giraffes by 75%". The board's
flat-topped acacias are its trees; the grass, the sky and the sun are painted, not a view of one place.

## The look

**Tingatinga painting.** Wikipedia, "Tingatinga (painting)" (https://en.wikipedia.org/wiki/Tingatinga_(painting)):
"Tingatinga painting is traditionally made on masonite, using several layers of bicycle paint, which makes for
brilliant and highly saturated colours." "It was named after Edward Tingatinga, who started painting in 1968."
"He employed low-cost materials such as masonite and bicycle paint". "When Tingatinga died in 1972, his style had
become so popular ...". "The Tingatinga cooperative sold their work in Oyster Bay, Dar es Salaam." Its subjects
"are intended to appeal to Western buyers (e.g. the Big Five and other wild animals)".

Princeton University Library's Graphic Arts Collection, "Tingatinga School of Art" (September 18, 2019,
https://graphicarts.princeton.edu/2019/09/18/tingatinga-school-of-art): Edward Said Tingatinga "often used Masonite
and commercial enamel paints for his work"; the school was "originally found in the Oyster Bay area in Dar es
Salaam (Tanzania) but later spread to most of East Africa."

Circle Art Agency, Nairobi, *Untitled (Elephant Eating from the Marula Tree)*, 1971
(https://circleartagency.com/artworks/1009-edward-saidi-tingatinga-untitled-elephant-eating-from-the-marula-tree-1971/):
"Enamel paint on board", "58.2 x 61.1 cm", signed "12-5-71 E. S. TINGATINGA". africancontemporary.com
(https://africancontemporary.com/edward-saidi-tingatinga-first-students.htm): he "began painting in Dar es Salaam in
1968", and his career "was cut short by his death in a police shooting in 1972".

A seller's page, Tingatinga Art (https://www.tingatingaart.com/blogs/articles/the-tingatinga-african-painting-style),
not a scholarly source: "Traditional Tingatinga paintings are composed in a square format", "undiluted and often
unmixed enamel and high-gloss paints", "The design is then outlined using black paint", "starting with the
background and then moving on to the foreground".

How the toy follows them (`src/enamel.wgsl`, `src/board.wgsl`): every pixel is painted layer by layer in the
painter's order, each layer one flat unmixed tin (eighteen, the `TIN_*` constants; no gradient anywhere in the
colour), the background first and the foreground after it: the sky's one tin and its sparse dots, the bush along
the horizon (round shrubs shoulder to shoulder, dotted), the grass and its rows of dots and black blades, the
acacia's trunk, the boughs that crowd the sky between the bulls (each leaf laid on its own over a black line, a
lime vein down it, alternating sides along the bough, dots along the bark), the birds on the boughs (a teal and
lilac one and a red one in each half), the acacia's flat crown, the sun, then each bull (its black outline laid
wider than the fill, the fill, the patches, the mane, the ossicones and hooves, the eye), the score's medallions
and the dust last. The two bulls wear two coats, the near one yellow with brown patches and the far one cream with
indigo, and each player's medallions, cue and the burst of a good blow they land are painted in their bull's
coat. Each layer adds to the enamel's thickness, and because enamel levels itself each layer's edge is a rounded
lip about three pixels wide; the board's gloss is computed from that thickness: lips facing the window (up and to
the left) catch a bright line, those away from it darken a little, a faint band of the window's reflection lies
across the board and bends where the paint rises, and the flat fields carry a faint orange peel. The board's own
cut edge shows brown round the screen. Invented: the square board is cut to the phone's shape and rotated like a
playing card so each player has a bull upright; Tingatinga's boards were painted once, not animated, so the toy
paints each frame afresh in the same order; the leaves, birds and bush are decoration in the school's crowded
manner, not a survey of the Mara's plants or birds, and the far bull's cream and indigo coat is a painter's
colour, not a real giraffe's.

## The sound

**Muziki wa dansi.** Wikipedia, "Muziki wa dansi" (https://en.wikipedia.org/wiki/Muziki_wa_dansi): bands of the
1960s and 1970s typically used "electric guitars and electric bass guitars"; its pioneers include Dar es Salaam
Jazz Band (1932), Morogoro Jazz and Tabora Jazz; each band made its own *mtindo*, often named after a dance.
Wikipedia, "Radio Tanzania Dar es Salaam" (https://en.wikipedia.org/wiki/Radio_Tanzania_Dar_es_Salaam): RTD
"became the main advocate of Tanzanian musicians", with "a chronic shortage of studio space and production
equipment"; "Nyerere and his government banned most foreign music on national programs in 1973."

Giraffes' own sounds are left out: Wikipedia lists "snorts, sneezes, coughs, snores, hisses, bursts, moans, grunts,
growls, and flute-like sounds", none of them of necking.

How the toy plays it (`src/sound.rs`, made live, nothing recorded): a dance band of Tingatinga's Dar es Salaam on a
mono tape. Each bull is an electric guitar (plucked strings by Karplus and Strong's method through a valve
amplifier's soft edge), the near bull's higher than the far's: its neck swinging plays a run up the A major scale
as it swings toward the other bull and down as it leans away, a note each 0.11 radians, so a swipe is heard as it
is made. A blow is the bass and a tumba-like drum whose pitch falls under the stick, louder for a harder blow; a
good blow has the horns' A major stab; two heads meeting are claves. The rhythm guitar keeps an off-beat vamp on A
and E7 at 126 a minute, with the bass on the bar, louder while a round is played and the fight is busy. The
count-in is the drummer's sticks, "go" a strummed chord, a round won the turnaround, the match a four-note horn
cadence. Everything goes through a tape's narrow band (90 Hz to 7 kHz) and a little hiss. Attested: the period's
electric guitars and bass, the city's dance bands, the radio's tape. Invented: the guitars' parts, the key, the
tempo, the vamp's chords, the horns' figures; no particular band's song.
