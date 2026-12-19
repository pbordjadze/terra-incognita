# Stag Beetles: sources

What the toy rests on, what it invents, and where each comes from. One data file is bundled: the puppet's
pieces, cut from a photograph of a real stag beetle (`data/specimen.png`, below). The set is ray-traced in
`src/set.wgsl`, the puppets are laid from those pieces in `src/specimen.rs` and `src/puppet.rs`, the
film is printed in `src/projector.wgsl`, and the beetles follow the rules in `src/wood.rs`. The quotes below
come from pages fetched while the toy was being built. Where the fetch tool returned a summary instead of
the page's own words, this file says so. Where a page refused the fetch, this file says that too.

## The real thing

- **Who fights and how.** Redolfi De Zan, Carpaneto & Romiti, "Know your enemy and know yourself:
  mechanism of contest resolution in the European stag beetle (*Lucanus cervus*)", Research Square
  preprint, 2023-06-15 (https://www.researchsquare.com/article/rs-3047542/v1). The study's males came
  from "a forest of 15-years-old Turkey oaks (*Quercus cerris*)" in Umbria. The quotes that set the
  toy's rules:
  - the mandibles are "used as weapons to dislodge their opponent from branches";
  - "Contestants use their tarsal claws to seize the substrate, as a defensive mechanism to avoid
    dislodging, and to maintain balance while they lift the rival" (the switch *Claws hold the bark*);
  - "a stag beetle stands over its rival body and grabs it with the mandibles trying to lift and release
    the loser in the air" (the lift and the throw);
  - their ethogram's states are "Tussle", "Clamp", "Pressure", "Lifting", and "Dislodging: One male
    released its rival high in the air" (the grapple's shoves, then the lift);
  - "A fight ended when: the loser was thrown off the log, the loser retired or 30 minutes after the
    start";
  - "Smaller males avoid great energy expenditure and injuries from encounters with excessively large
    rivals, retreating after having gathered enough information about their opponent" (the switch *Size
    each other up*: the smaller beetle backs off at the squaring);
  - "larger males are equipped with more efficient weapons. Their larger body enhances grip strength,
    allowing them to avoid dislodging attempts by their rivals and to perform lifting and dislodging
    actions" (who wins: `wood.rs` weighs each grapple by size to the fourth power).
- **Dusk, June, flight.** Harvey et al., "Novel pheromone-mediated reproductive behaviour in the stag
  beetle, *Lucanus cervus*", *Scientific Reports* 2024
  (https://www.nature.com/articles/s41598-024-55985-8, the PDF): "On suitable evenings during the mating
  period (June-July) when temperatures rise above 16.5 °C, L. cervus males are seen flying at dusk in
  circular paths". Wikipedia's *Lucanus cervus* page, as the fetch tool returned it: "Their slow,
  lumbering flight, usually at dusk, makes a distinctive low-pitched buzzing sound"; "Males grow up to 7.5
  centimetres"; the males fight "intending to throw their opponent off the log or branch they are on".
- **The sap.** Harvey, Gange, Hawes & Rink, "Bionomics and distribution of the stag beetle, *Lucanus
  cervus* (L.) across Europe", *Insect Conservation and Diversity* 4 (2011): 23–38 (PDF fetched from
  natura2000.gov.si): "Across Europe, there are scattered records of adults (particularly males) feeding at
  sap runs on tree trunks, yet this behaviour has never been recorded in the UK." The rule *Smell the
  sap* draws males to the run.
- **Size.** The toy's males are 0.9 to 1.08 of a 7 cm stage size, and their jaws grow faster than their
  bodies (size to the power 2.2). Harvey et al. 2011 fit "Allometric relations between mandible size and
  total body length"; the exponent here is a stage choice, not their fit.

## The place

- **Kaunas.** Ąžuolynas, the oak grove of Kaunas (Wikipedia, as the fetch tool returned it): "a public
  park in Lithuania's second largest city, Kaunas"; its oaks are aged "from 100 to 320 years old"; "the
  largest urban stand of mature oaks in Europe". The door is at 54.9045° N, 23.9395° E.
- **The brief's line was wrong in the present tense.** Stag beetles no longer fly in a June wood by Kaunas.
  Alekseev, "Threatened beetle species (Coleoptera) on the territory of the Kaliningrad Region, including
  those listed in the Red Data Book of Lithuania", *Acta Zoologica Lituanica* 20(1), 2010: "Two beetle
  species (Calosoma sycophantha Linnaeus, 1758 and Lucanus cervus Linnaeus, 1758) are not included in the
  Lithuanian list of endangered beetles. On the territory of Lithuania, these species are considered to be
  extinct." Harvey et al. 2011 rate Lithuania's data "Low" (Pileckis & Monsevičius 1995). The toy is
  therefore set in 1910, the year of Starewicz's film, and the place card says the beetles are thought gone
  from Lithuania now.

## The look's process

- **The puppets.** Wikipedia, *Lucanus Cervus (film)*, as the fetch tool returned it: Starewicz made it
  "while directing the Museum of Natural History in Kaunas"; live beetles were killed by the era's stage
  lights; "Starevich experimented with making articulated puppets out of dried stag beetle specimens";
  wires were attached with sealing wax and stood in for the legs; the film was shot pose by pose "at 16
  frames per second". Wikipedia, *Ladislas Starevich*: the legs were replaced with wire "attached with
  sealing wax to their thorax"; a British reviewer "thought the stars were live trained insects". The Public
  Domain Review (https://publicdomainreview.org/collection/cameramans-revenge/), quoting Starewicz, as
  the fetch tool returned it: "I separated their legs and jaws from their abdomens, and then put them back
  in place with the help of thin wires"; the live beetles "froze with stage fright" under the lights.
  The Lithuanian encyclopaedia (https://www.vle.lt/straipsnis/lietuvos-kinas-1897-1940/) credits "V.
  Starevičiaus Kaune sukurtas eksperimentinis lėlių filmas *Elniaragių kova*" as the start of Lithuanian
  animation.
  - Built (`specimen.rs`, `puppet.rs`), as Starewicz built his: from a real beetle, taken apart and put
    back on wire. The beetle is a photograph of a live male, "European male stag beetle" by Omerv85,
    Wikimedia Commons (https://commons.wikimedia.org/wiki/File:European_male_stag_beetle.jpg), whose
    licence the Commons API gave as "CC0" ("Creative Commons Zero, Public Domain Dedication"), credited
    "Own work". `tools/toys/stagbeetles/cut.py` lifts it off its background and cuts it into ten pieces:
    the body, the body without its wing cases, a wing case, the antlers, an antenna, three near legs and
    two far ones. The beetle in the photograph is wet with rain. The drops' small, hard glints are darkened
    to the shell's level round them, so the chitin's own broad sheen is what catches the light.
    - The body never bends. The antlers turn only at their base, wider as they open.
    - Each leg turns at its hip and stretches a little along itself, so that its foot stands on the bark,
      in four poses a stride. In the air, the legs are set about at random.
    - At each near hip there is a blob of red sealing wax, with a glint of grey wire out of it along the
      leg.
    - In flight, both wing cases are raised about their hinge and the hind wings beat out from under them.
      A thread runs up from each flying puppet.
    - The beetle is seen from its side: it is mirrored when it faces the other way, and narrowed as it
      turns.
    - Shapes under the pieces cast their shadows on the bark.
    - The toy's earlier puppets, modelled from ellipsoids and capsules, are gone.
  - Frames: the picture is exposed 16 times a second (`EXPOSURES`); between exposures nothing on the
    screen moves.
  - Pose by pose: a gait has four poses a stride, and the animator's hand sets each puppet a little off
    every exposure. A flying beetle's wings show in three positions, and its legs take a new pose every
    two exposures.
- **The negative.** Wikipedia, *Orthochromasia*, as the fetch tool returned it: an orthochromatic emulsion is
  "sensitive to blue and green light but not red light", so "blue objects … appear lighter, and red ones
  darker". Built: the projector shader weighs red at 0.05, green at 0.4 and blue at 0.55. The beetle's
  red-brown wing cases and the red wax go dark, and the pale dusk sky goes white.
- **The tint.** Flueckiger's *Timeline of Historical Film Colors*, Tinting
  (https://filmcolors.org/timeline-entry/1216/), as the fetch tool returned it: the print was immersed in
  dye baths; "Tinting can be identified by the brighter image parts which are colored uniformely while the
  darker parts remain black"; it notes conventions such as "blue tinting for night scenes", which were
  "neither stable nor mandatory". Built: the whole print is dyed blue for a dusk scene, and the dense
  silver is toned a little warm.
- **The print and the projector** (grain, dust, scratches, the hair in the gate, the gate's weave, the
  hand-cranked exposure flicker, the lamp's hot centre) are the general wear of nitrate prints shown on a
  1910 projector. No fetched source covers them, so they are invented in their particulars.
- **Invented:** the set itself: a painted dusk backdrop of trunks and canopy, the bark (its ridges run
  along the branch, as an oak's do), the sap's dark wet streak down it, and the oak twig. Starewicz's own sets for *Lucanus Cervus* are not described in any source
  fetched. Whether the 1910 print was tinted at all is also unknown; the Silent Era listing
  (silentera.com, *Zukow Rogachi*) gives "B&W" and "Survival status: (unknown)". The blue dye is the
  convention for a night scene, chosen for this one.

## The sound

- **Attested: a picture house in Kaunas.** The Lithuanian encyclopaedia, *Lietuvos kinas 1897–1940*:
  "1905 Vilniuje ir Kaune pradėjo veikti pirmieji stacionarūs kino teatrai" (in 1905 the first permanent
  cinemas opened in Vilnius and Kaunas). Kaminskaitė-Jančorienė & Paškauskas, "Local and Global Framework
  of Early Cinema in Lithuania", *Images* 32(41), 2022 (Vilnius programmes, 1905–1915) record special
  showings "accompanied by a symphony orchestra and a military choir" and "additional musical or theatrical
  performances offered before films". Those were the exceptions.
- **Attested: the pianist's trade.** Б. Б. Бородин (B. Borodin), *Наука телевидения* 16.2 (2020), 161–187
  (https://gitr.ru/data/events/2020/borodin_16.2.pdf):
  - "Основную нагрузку аудиального оформления кинолент несли, все же, пианисты" (the main load of the films'
    sound was nevertheless carried by pianists);
  - illustrators drew on "популярными классическими мелодиями и современными танцами" (popular classical
    tunes and current dances), "сочиняя или импровизируя связки между номерами" (composing or improvising
    the links between numbers);
  - a pianist was sometimes made to produce non-musical effects "например, топот ног или грохот от падения
    тела" (for example, the stamping of feet or the crash of a falling body);
  - Altman's advice to showmen: "нанимая пианиста, необходимо убедиться, что он хороший имитатор птиц и
    животных" (when hiring a pianist, make sure he is a good imitator of birds and animals);
  - Khudyakov's 1912 manual for "пианистов-импровизаторов и содержателей электро-театров" (improvising
    pianists and keepers of electro-theatres), and the polka "нередко применялся для иллюстрации
    юмористических ситуаций" (often used to illustrate comic situations).
- **Built** (`piano.rs`, `pianist.rs`, `sound.rs`): an upright piano, slightly out of tune (two strings a
  note, a few cents apart), played by a pianist who watches the screen. The music follows the screen:
  - a slow waltz in A minor while the beetles drink (a current dance);
  - a low trill for each beetle on the wing (an imitator's buzz);
  - a diminished tremolo when two square up;
  - a galop while they wrestle, with a crashed chord at each shove;
  - octaves climbing chromatically during the lift;
  - the throw played as a run down the white keys and a cluster crash in the bass (the "falling body").

  A beetle set down gets a full A-minor chord. A lifted one gets a quick arpeggio up. One landing gets a high
  spread chord. One backing away gets a falling chromatic line in octaves. The hall is a short room
  (Schroeder reverb). At the back, the hand-cranked projector clatters about sixteen times a second, its
  speed wandering with the crank.
- **Invented:** every tune (the waltz and the galop are not period pieces), the exact cues, the room, and
  the projector's sound. No source fetched says what was played in Kaunas in 1910, or whether a given hall
  had a piano. A pianist is the most likely accompaniment, from the trade as Borodin describes it, not from
  a Kaunas record.

## What else is invented

- The fight's timings (squaring 1.4 s, grapple 2.5 to 5 s, the hold before the claws tear 0.9 s, the
  throw 1.5 s after the lift), the retreat probability (0.8 under a size ratio of 0.9) and the size of the
  winner's advantage are stage choices. The studies give their shape, not these numbers.
- There is no female. The studies stage fights with and without a female; the toy keeps to the males,
  because on a cut-out puppet she could only pass in front of them or behind them.
- The losers fly back after 6 to 13 s, so that the evening keeps going.
- A thrown beetle falls at 200 cm/s², not the 981 of real gravity. This is an animator's fall, slow enough
  to follow down the bark a frame at a time.
- The lift: the winner's antlers get under the loser's front, which is raised over about ten exposures.
  The studies say the winner lifts the loser; the timing is the toy's.

## Pages refused

kerbtier.de (stag beetle page), visit.kaunas.lt (Starewicz in Kaunas) and awn.com (a Starewicz biography)
returned 403. riviste.unimi.it returned a bot wall. apparatusjournal.net was too long for the fetch tool to
reach the passages on method. Nothing above rests on them.
