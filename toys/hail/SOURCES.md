# Hail: sources

What the toy follows and what it draws. It loads no data: the storm is a few equations (`src/storm.rs`),
the cloth is dyed by code (`src/scene.wgsl`, `src/cloth.wgsl`), the cut-outs are painted (`src/cuts.rs`).
Every quotation below is from the page named, fetched on December 28, 2026.

## The place

- **The tea estates of Kericho and Nandi Hills, Kenya.** T. J. Henderson (Atmospherics Inc.), "The Kenya
  Hail Suppression Program", *Journal of Weather Modification*
  (https://journalofweathermodification.scholasticahq.com/article/132522-the-kenya-hail-suppression-program/attachment/272209.pdf, the 1975 paper):
  "The estates lie at elevations between 6,500 and 7,000 ft. msl"; "The Kericho area of Kenya may possess
  the highest hail incidence of any location in the world. On the average, thunderstorms occur on more
  than 200 days per year"; "more than 90% of the individual thunderstorms contain hail during some period
  of their life cycles"; "The daily weather pattern is repetitious with mostly clear mornings ... small
  cumuli are noted over the high country before noon and these often exhibit a vigorous development by
  1400. As vertical development proceeds to upper levels, the cumulus cells begin to move westward away
  from the mountains out across the tea estates"; "hail does fall every month of the year". Of the tea:
  "the tea bushes act as nearly infinite hail indicators". The program seeded the storms with silver
  iodide from aircraft, October 1967 to January 1975, after anti-hail rockets from 1963.
- Wikipedia, "Kericho" (https://en.wikipedia.org/wiki/Kericho): "Kericho has up to 50 days of hail each
  year, but large hail is rare." (A count of hail days at one place; Henderson counts thunderstorm days over
  the whole estates. Both are kept to what they say.) The rules say "more than 200 days a year" and "nine
  in ten", Henderson's.
- **Not found:** hail nets over the tea, which the brief named. No fetched source shows them at Kericho;
  the toy draws none. The estates' answer recorded here was cloud seeding.

## The rules it follows

- **A stone hangs where the updraft is as fast as it falls, and falls faster the bigger it is.** NOAA's
  National Severe Storms Laboratory, "Severe Weather 101: Hail"
  (https://www.nssl.noaa.gov/education/svrwx101/hail/): "Hailstones are formed when raindrops are carried
  upward by thunderstorm updrafts"; "The hail falls when the thunderstorm's updraft can no longer support
  the weight of the hailstone"; fall speeds of 25 to 40 mph for 1 to 1.75 in stones and 44 to 72 mph for 2 to
  4 in. `storm::fall_speed` is 9 √D m/s (D in cm), inside both ranges. The first switch takes the growth out
  of the fall speed: every stone falls as the first pellet did, and the updraft holds it however big.
- **Clear and white ice.** NSSL, the same page: "If the water freezes slowly, the air bubbles can escape
  and the new ice will be clear"; "Hailstones can have layers of clear and cloudy ice". J. S. Soderholm and
  M. R. Kumjian, *Atmos. Meas. Tech.* 16, 695 (2023) (https://amt.copernicus.org/articles/16/695/2023/): hailstones'
  layers record "the sensitivity of rime deposit type to environmental conditions". That clear ice is wet growth and white ice
  dry growth is the textbook reading (Wikipedia, "Hail"), not quoted from a fetched source here. The toy's
  test for wet growth (warmer than a limit that falls with more water and a bigger stone, `storm::fly`) is
  drawn in the manner of Ludlam's limit, not computed from the heat balance. The second switch turns wet
  growth off: every ring freezes white.
- **The rings are the cloud crossed, not trips up and down.** NSSL: the layers come from the stone moving
  through parts of the storm with different temperature and water, not from up-and-down cycling. Eos,
  "Isotopes map hailstones' paths through clouds" (2025,
  https://eos.org/articles/isotopes-map-hailstones-paths-through-clouds): of 27 stones, "only one had more
  than one upward flight segment"; they "primarily grew between −10°C and −30°C". The brief said a ring a
  trip; the toy follows these: a ring begins wherever the growth changes from wet to dry or back.
- **Growth.** The stone sweeps up the cloud's supercooled water as it falls through it: its mass grows by
  the water in the volume it sweeps (collection efficiency 0.8), so its diameter grows by E·L·v/(2ρ), ρ the
  ice's density (900 kg/m³ clear, 700 white). The water (`storm::water`) lies between the freezing level and
  about -40 °C, thickest in the core (2.75 g/m³, in drifting pockets of half to half again as much): drawn, not measured.
- **The updraft** (`storm::updraft`) is a core about 1.7 km wide, up to 26 m/s, strongest in the cloud's
  middle, the air sinking slowly round it, blown out sideways under the anvil; it builds, holds and dies
  over the round, as a cell's life does. Its numbers are drawn to be typical of a vigorous cell, not
  measured at Kericho. The third switch stops it wandering.
- **Below the freezing level the stone melts**; the air cools 6.5 °C a kilometre from 21 °C at the ground
  (Henderson: "Average monthly maximum temperatures are about 74°F").

## What is the toy's own

- **The time is pressed**: 45 seconds of the storm a second (a cell's life in under a minute), and the
  steering is a game's: a tilt or a finger carries the stone across the storm at up to 14 m/s. In a real
  storm the winds move it.
- The picture is 4.8 km across and 11 km high, from the estates to the anvil, stretched to the screen. The
  stone is drawn hundreds of times its size; the stones kept are all drawn at one scale, so they compare.
- Left alone, the storm steers its own stone (`storm::pilot`); its stones are not kept.

## The look

- ***Shiku's Song*** (Moses Wanjuki and Tony Sankale, UNESCO / Africa Animated, Kenya, 2004, 2:20,
  cut-out): Mohamed Ghazala, "African Animation Panorama"
  (https://filme-aus-afrika.de/fileadmin/user_upload/filme-aus-afrika/texte/African_Animation-list_02.pdf):
  "Film: Shiku's Song / Director: Moses Wanjuki (Kenya) & Tony Sankale / Production: UNESCO / Africa Animated
  2004/ KENYA / Technique: Cut-Out / Duration: 02:20". Bizcommunity
  (https://bizcommunity.co.ke/Article/111/17/29001.html): "Another entry, "Shiku's Song" uses cut-out
  techniques on a batik background"; the Africa Animated projects were "hosted in Nairobi, Kenya". UNESCO,
  *Nyonyi* (https://www.unesco.org/archives/multimedia/document-2872): the 2004 workshop began at the Zanzibar
  International Film Festival, then four weeks "at Nairobi's Kenya College of Communications Technology".
- **Batik, the long way.** Cornell's Fashion in Transit, a Kenyan batik
  (https://exhibits.library.cornell.edu/fashion-in-transit/catalog/78-4926): "a labor-intensive resist dyeing
  technique called batik"; "The linear crackles in the background of this works are a result of" it, and the
  figures are "hand-painted onto the textile after the batik process is finished". So the scene says only
  which bath each point was last let into (the palest waxed first); the cloth's threads read it
  (`toy_kit::film`, a thread a cell); the cloth shader gives each bath its dye, runs the next darker dye
  into a crackle fixed in the cloth (most where wax lay longest), a thread's bleed under each wax edge, the
  unevenness of a bath, and the weave. The sky and cloud are one indigo series of baths; the tea is brushed
  greens. The cloth is dyed again four times a second, as the cloud moves: a new cloth under the camera.
- **The cut-outs** move on twos (twelve drawings a second), each laid a hair off where it was meant to go,
  with a small shadow on the cloth: the stone cut open on a card of its player's colour (clear ice dark
  and glassy, white ice paper-white), the drops, the stones kept. What *Shiku's Song*'s own cut-outs looked
  like is not documented in what could be fetched: the colours, cards and shapes are drawn.

## The sound

- **The Kipsigis bowl lyre**, as Hugh Tracey recorded it round Kericho in 1950 (International Library of
  African Music, Rhodes University). "Arap chemonget" (ILAM, Kapkatet; digitalarchives.ru.ac.za item
  72985): "This lyre is strummed and fingered like the Bangwe zither of Nyasaland. The right hand strums the
  strings and the left mutes or opens the siz strings making it possible to play two or three chords on the
  open unmuted strings ... The player flips the body of his lyre on the 2nd and 4th beats ... Praise song
  with Chepkongo 6 string bowl lyre." "Arap Tapartele oleiy o laleiy o"
  (https://digitalarchives.ru.ac.za/s/ilam/item/72981), Kepkoske Arap Chepkwony with Kipsigis men, Kericho,
  1950: "The player flips the bridge of the lyre with a finger tip as he plays ... Praise song with Chepkong
  6 string bowl lyre."
- **Made live** (`src/sound.rs`): six plucked strings (Karplus and Strong's delay lines), strummed in
  eighths at a pace the updraft sets; the stone's growth is the left hand: freezing clear, the chord's
  strings open and ring; freezing white, all are held and thud; not growing, a quiet strum a bar. The
  stone's height picks one of three chords. The body knocks on two and four. A new ring strums all six; a
  touch, or the first tilt of a round, strums at once. The updraft is noise through a band that opens as it
  blows harder; a stone landing knocks and rattles like hail on leaves. Heard through a field reel's band
  and hiss. **Drawn:** the tuning (no source gives one: an anhemitonic six, D E G A B D), the chords, the
  pace.

## Pass the phone

Up to four players' stones are kept, one each, in madder, saffron, turquoise and plum: the next player's
place is ringed in their colour on the tea, and a round becomes theirs when they first tilt or touch. A
player's new stone takes their old one's place. Kept while the toy is open (and in its save); a round no
one steered is not kept.
