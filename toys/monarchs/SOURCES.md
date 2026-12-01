# The Monarchs: sources

Everything on screen is drawn by code; the toy loads no data. What follows is what the rules and the
drawing rest on, quoted from pages fetched while building it (November 30, 2026), and what was invented.

## The place

El Rosario, in the Monarch Butterfly Biosphere Reserve, Michoacán, Mexico (about 100.27° W, 19.59° N, the
light on Terra's Earth). The colonies sit in the oyamel fir forest (*Abies religiosa*) of the Transvolcanic
Belt; Calvert, Brower and Lawton's colony at neighbouring Sierra Chincua was at "19°41'N, 100°18'W, altitude
3000 m" (below). Oyamel firs grow "between 2,400 and 3,600 meters", and the season is the dry season,
"(Nov.-May)" (Journey North, *The Monarch's Forest Ecosystem*,
<https://archive.journeynorth.org/tm/monarch/SanctuaryFactsOyamel.html>); visitors' season is roughly late
November to March. "Clustering monarchs are protected by the forest canopy and also by one another" (the
same page).

How many: a synthesis of six published estimates gives a median of "21.1 million butterflies ha−1", the
estimates "ranging from 6.9–60.9 million ha−1" (Thogmartin et al. 2017, *Density estimates of monarch
butterflies overwintering in central Mexico*, PeerJ 5:e3221,
<https://pmc.ncbi.nlm.nih.gov/articles/PMC5408724/>), and "more than 1,000 dead and moribund monarch
butterflies were counted in a single 0.04 m2 plot" after a storm. The toy has 12,000: a few hundred on a near
bough. The real thing is far denser; that is drawn, not measured.

## The rules (swarm.rs, perch.rs, motion.rs)

The primary source is W. H. Calvert, L. P. Brower and R. O. Lawton (1992), *Mass flight response of
overwintering monarch butterflies (Nymphalidae) to cloud-induced changes in solar radiation intensity in
Mexico*, Journal of the Lepidopterists' Society 46(2): 97–105
(<https://images.peabody.yale.edu/lepsoc/jls/1990s/1992/1992-46(2)97-Calvert.pdf>, read in full):

- **The flight threshold**: monarchs there "cannot fly until their thoracic temperatures reach 12.7-16°C
  (mean thermal flight threshold = 14.35°C, Masters et al. 1988)". Each monarch in the toy gets its own
  threshold, evenly between 12.7 and 16 °C.
- **The air**: "Ambient temperatures beneath the shaded forest canopy rarely exceed this flight threshold".
  The toy's air is 11.3 °C, the shade temperature of the experiment below.
- **Basking**: "in less than a minute an individual monarch can raise its body temperature from below to
  well above flight threshold" (citing Kammer 1970, Douglas, Casey 1988, Masters et al. 1988).
- **Cooling**: "when sun basking monarchs were moved into the shade at an ambient temperature of 11.3°C,
  their thoracic temperatures dropped from 29°C to below the lower flight threshold (12.7°C) in less than 7
  minutes" (Masters et al. 1988). The toy's heat loss is Newton's cooling fitted to that:
  ln((29 − 11.3)/(12.7 − 11.3)) / 420 s = 0.00604 a second, and full sun is the heat that holds a basking
  monarch at 29 °C in that air. With it, warming from the shade to above threshold takes under a minute, as
  the paper says.
- **The cloud response**: "when a cloud casts a shadow, the butterflies invariably fly from their perches in
  such large numbers that for several minutes the sky is partially darkened"; "if the cloud cover persists
  for more than about five minutes, the monarchs flutter down and land on less exposed positions of the
  tree boughs"; "Individual butterflies sometimes follow each other in undulating chains as they reform
  the clusters". Counted: a mean of 13 flying in the sun, up to 881 under the cloud; the paper concludes the
  response "is triggered by the butterflies' rapidly decreasing body temperature rather than by the
  decreased light intensity per se". In the toy a hanging monarch that is still above its threshold but
  cooling fast takes off, flies a while, and settles where it is shaded and among others.
- **The sun and the cloud**: 620–812 W/m² in the clear (mean 745) and a mean of 143 under the cloud: a cloud
  leaves 0.19 of the sun.
- **To water**: "huge streams of monarchs flowing out of the colony and down an arroyo in search of water.
  When suddenly shaded by a cloud, these streaming butterflies reverse direction back towards the colony."
  The third switch; a cloud turns them back.
- **Crawling up**: Calvert and Cohen (1983), cited there, *The adaptive significance of crawling up onto
  foliage for the survival of grounded overwintering monarch butterflies*.
- **The colony's sound**: "an increase in the tempo of sound caused by the butterflies colliding with each other and
  with the vegetation" as more fly. The toy's patter quickens with the share flying (below, The sound).

Bill Calvert, *Why Do Monarch Butterflies Shiver?* (Journey North,
<https://archive.journeynorth.org/jnorth/tm/monarch/ShiveringBehavior.html>): "Monarchs can crawl at
temperatures as low as 5 degrees C"; they can "get airborne and glide" at temperatures much lower than the
flight threshold. In the toy a monarch below its threshold in the air glides down; on the floor it crawls
above 5 °C.

### What is invented (drawn)

- **Time** runs 30 times the forest's: the paper's minutes are the toy's seconds, so a cloud is 6 to 11
  seconds (the paper's lasted ten minutes) and comes every 18 to 30.
- How much less heat a monarch loses deep in a cluster (half, at most), how much sun closed wings catch
  (0.55 of open), and that flying loses heat 1.6 times as fast. The direction is sourced ("protected ... by
  one another"); the amounts are guessed.
- The gust: the air 7 °C colder, the wind taking heat 3.5 times as fast, falling off over seconds, and the
  outermost on each beard shaken off. Monarchs are knocked from clusters by storms in the reserve; these
  numbers are not measured.
- Clustering off: a monarch with others round it walks out along the boughs to a place with no one beside
  it (among the needles, or under them), or, finding none near, now and then lets go and glides down. A way
  to show the rule, not an observed behaviour.
- The gust does not set off the cloud response (that is the sun going, not the wind's chill).
- Flying speeds, the crawl's speed, how long a flight lasts, how often a basking monarch takes off, how
  often one goes to drink, and the bough's sag under its load (a sixth of its length when full).
- Beard shapes: each bough's columns are deepest a little out from the trunk and hang in lobes; the
  clustering rule fills them.
- The light: one beam through a gap in the canopy, 0.06 of full sun beside it.
- The cloud's shadow on the grove: a soft band drifting left to right at 30 points a second with edges 180
  points soft, so the shaft dims from one side over several seconds, and the monarchs it passes over take
  off as it reaches them; the cloud itself drawn at the frame's top above its shadow.
- Clusters: one to four on a bough, each a pendant mass deepest in its middle and rounding to a point (the
  reserve's clusters hang from boughs; their shapes here are drawn). Only a monarch on a cluster's outside
  takes the full sun; one inside gets 0.3 of it, shaded by the others (the direction follows from their
  sheltering one another; the amount is guessed), so a warmed cluster opens from its sunlit skin.
- Flying in the beam they rise up it toward the gap, curving; a gust blows from one side, alternately left
  and right, carrying the flying and the falling downwind.
- The grove: one great fir near, a slim one at the left, four in the middle distance; their bends, the
  boughs' lengths, kinks and spacing, and the stream's line are all drawn, not surveyed.
- The boughs bending downwind in a gust (15 points at a tip, easing as the gust does).

## The style: Frédéric Back, *The Man Who Planted Trees* (1987)

*L'homme qui plantait des arbres*, Société Radio-Canada, 30 minutes, released May 1987; the Academy Award for
Best Animated Short Film, 1988 (<https://en.wikipedia.org/wiki/The_Man_Who_Planted_Trees_(film)>).

What was fetched about how it was made:

- Coloured pencil on frosted acetate. Back: "I use a type of grease pencil with a wax base"; "typical cels
  were too smooth for pencil drawings, but these made it possible"; after trying ink he moved to
  "Prismacolor pencil drawings and dry pastel backgrounds"; "Drawing straight onto cels", each "roughly 3.9
  inches by 5.9 inches, so that their textures became visible when blown up during projection"; "He drew
  some shots across several layers of cels; others were filmed with extensive double exposures", fading
  between drawings "in a seamless, semi-transparent flow"; "20,000 drawings in the end"; Lina Gagnon drew
  "around 3,000 frames"; the fixative was toxic and "on Crac! had already cost him an eye"; five years
  (Animation Obsessive, *'The Man Who Planted Trees' Was an Impossible Task*,
  <https://animationobsessive.substack.com/p/the-man-who-planted-trees-was-an>).
- Radio-Canada's account of his films: for *Crac!*, 8,000 drawings "réalisés avec des crayons de bois
  Prismacolor sur de l'acétate dépoli. Cette surface rugueuse ... permet au crayon d'y mordre"; for this film,
  "Cinq ans de travail sont nécessaires pour réaliser les 20 000 dessins"
  (<https://ici.radio-canada.ca/recit-numerique/3815/frederic-back-biographie-film-animation-realisateur-illustrateur-archives>).
- A teachers' dossier (Atmosphères 53, *Animations de Frédéric Back*,
  <https://www.atmospheres53.org/wp-content/uploads/2023/06/Animations-de-Frederic-Back.pdf>): wax-based
  coloured pencils on "cellulo dépoli, utilisé plutôt par les architectes et les ingénieurs. La surface
  granuleuse de ce transparent permet d'accrocher la matière grasse"; he draws and colours at once; because
  the acetate is transparent the cels can be laid one over another and the background need not be redrawn;
  Lina Gagnon took on 2,000 of the 20,000 drawings (the two sources differ); and "L'animation est décomposée
  en douze images par seconde, sauf pour les mouvements rapides pour lesquels vingt-quatre dessins
  successifs sont nécessaires."

How the renderer follows it (`pencil.rs`, `pencil.wgsl`, `lay.rs`, `figures.rs`):

- Every pixel is pencil marks on bare paper: each mark a short waxy stroke whose pigment catches only on the
  peaks of a fine grain (the frosting's tooth), tapering to its ends, laid along the form (down the bark,
  out and down the needles, across the water, hatched across the sky).
- Three cels laid one over another (far, middle, near), each frosted cel paling and softening what is
  beneath it, so the far firs sit back in the mist by the medium itself.
- Twelve drawings a second for the scene (on twos), each drawn whole: every mark moved, turned and pressed a
  little differently, so the line boils as hand-drawn frames do. The flying monarchs, fast movement, are
  drawn on ones: twenty-four a second.
- The light is the pencil's: in the beam each mark is drawn in its warmer, paler colour.

Invented or taken from watching the film rather than from a fetched page: the picture thinning out to bare
paper at its edges (each mark kept or dropped by its own chance near the edge); the frost's strength
between cels, and its unevenness as mist; the beam's haze as pale strokes; the shaft of sun hatched in warm
pencil over everything and a cloud's shadow hatched cold; the shade's cold blue-grey and the sun's warmth;
each drawing a fresh cel, so its tooth catches the wax in new places; a cluster drawn bottom up, so each
hung monarch overlaps the one below; one in 150 of the flying drawn four times larger, as if near the eye,
its forewings and hindwings outlined from a monarch's shape and filled with orange hatching, with veins,
the black border and its white dots; a glow where the shaft comes in at the top; the colours of every pencil; the mark sizes. Pastel
backgrounds and the film's dissolves are not used.

## The sound (`sound.rs`)

What was fetched about how the film's sound was made:

- Normand Roger wrote it: "Normand Roger – qui collabore aux projets du cinéaste depuis *Illusion?* – compose
  la trame sonore du film" (Radio-Canada,
  <https://ici.radio-canada.ca/recit-numerique/3815/frederic-back-biographie-film-animation-realisateur-illustrateur-archives>).
  The credits: "Musique : Normand Roger", "Mixage : Michel Descombes et André Gagnon", "Ingénieur du son ou
  Preneur de son : Hervé J. Bibeau" (Le cinéma québécois en France,
  <https://www.cinemaquebecois.fr/court-metrage/lhomme-qui-plantait-des-arbres/>); a film club's sheet adds
  "en collaboration avec Denis L. Chartrand" (<https://francoispapin.github.io/NPEi.lab/pdf2/L_homme_qui_plantait.cahier.pdf>).
- What it is like: "du fait de l'omniprésence de la voix du narrateur (Philippe Noiret), la musique,
  parcimonieuse, se fond avec le bruit du vent, les voix des humains, les cris des oiseaux, tandis que les
  bruits concrets accompagnent et illustrent le récit : bruits des pas, crissements des insectes, clochettes"
  (Atmosphères 53, the teachers' dossier above). A later dossier repeats the list and adds "bêlements des
  moutons, aboiements du chien" (Orchestre Régional de Normandie, 2022,
  <https://www.orchestrenormandie.com/wp-content/uploads/2022/10/dossier-pedagogique-lhomme-qui-plantait-des-arbres.pdf>;
  the instruments that dossier names are its own ciné-concert's, not the film's).
- Not found: which instruments the score was played on, or how Roger and Chartrand made it in 1987. An
  interview with Roger (Animation World Network) could not be fetched.

How the toy follows it: the track is mostly concrete sound, the music sparse and inside the wind.

- The concrete sounds: the monarchs' wings, a papery patter whose tempo rises with the share flying (the
  colony's sound, above), and the wind in the firs, always faintly there, a gust's roar on top from the side it
  blows. Both are noise shaped by filters: drawn, not recorded at El Rosario.
- The music: a reed line on six-operator FM (`voice::fm`, the DX7's manner; `docs/voices.md` says what is
  attested of the instrument). This is our choice of its year's instrument, not the score's: the score's
  instruments were not found. A note now and then, held long while the grove is still and coming quicker as
  more fly (from one in a hundred in the air to seven); on a pentatonic scale over D, wandering a step or two,
  drawn up the scale by a strong sun and down it under a cloud; sinking under the wind (three quarters
  quieter) at a gust, as the film's music "se fond avec le bruit du vent".
- A touch plays it at once: the finger that lays the sun sounds a note where it is (left low, right high) and
  one more for each step of the scale it crosses as it drags, with a small FM bell rung softly with the first
  (the film's "clochettes"; a sheep bell's sound in a fir forest is our liberty).
- Kept from the machine: no filter on the FM, operators read from a sine table, sixteen voices at most.
  Invented: the patch (algorithm 1, two pairs), the scale, the timings, the mix.
