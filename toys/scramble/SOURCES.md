# The Scramble: sources

Shibuya Crossing, Tokyo (139.7005 E, 35.6595 N), seen from high over its north-east side, near
MAGNET by SHIBUYA109 on its corner. What is measured or published, what is a model's number, and what is drawn.

## The place

- **The crossing's geometry and the buildings round it**: OpenStreetMap (© OpenStreetMap contributors,
  ODbL 1.0), fetched through the Overpass API by `tools/toys/scramble/build.py` into
  `data/shibuya.json`. The five signalled crosswalks tagged `crossing:scramble=yes` with zebra markings
  (the four sides and the one painted diagonal, south-east to north-west), the building footprints within
  230 m and their heights (OSM's `height`, else `building:levels` × 3.5 m, else 10 m), and the streets'
  centre lines and lanes. MAGNET's own height (34.2 m in OSM) and a standing eye 1.6 m over it put the roof
  deck's eye, from which the camera is placed (below).
- **Five crosswalks, one of them diagonal, about 36 m from Hachikō's corner to QFRONT's; a scramble since
  1973; "1回の歩行青信号で1000人以上" (over a thousand people a walk), up to 3,000 at the busiest; the walk
  comes round every two minutes; MAGNET's roof a known place to photograph it from**: Japanese Wikipedia,
  渋谷スクランブル交差点 (fetched Nov 30, 2026).
- **The walk light "said to average about 40-50 seconds"; 44 m on the longest crossing, north-east to
  south-west, "no crosswalk patterns drawn" on it; about 4 km/h a Japanese walk**: LIVE JAPAN, "Shibuya
  Scramble Crossing" (livejapan.com/en/in-shibuya/article-a0002128, fetched Nov 30, 2026).
- **1,000–2,000 a green light, up to 3,000; 260,000 a weekday (2014 survey)**: English Wikipedia,
  Shibuya Crossing.
- **The guidance tones**: Japan's accessible signals call and answer from the two ends of a crosswalk about
  every 1.5 s, "piyo" and "piyo-piyo" one way, "kakkō" and "ka-kakkō" the other (Kagawa Prefectural
  Police, 音の出る歩行者用信号,
  <https://www.pref.kagawa.lg.jp/police/kokikaku/koutsuuanzen/koutsuu/otonoderusingou.html>, and its page on
  the accessible crossings, <https://www.pref.kagawa.lg.jp/police/kskisei/koutsuuanzen/koutsuu/bariafree.html>:
  the far speaker answers "about 1.5 seconds" later; fetched Nov 30, 2026). OSM tags Shibuya's crosswalks
  `traffic_signals:sound=yes`; which tones Shibuya plays, and their pitches, are not from a source: the
  tones here are synthesised in that pattern.

## The crowd

- **Helbing, D. & Molnár, P. (1995), "Social force model for pedestrian dynamics", Phys. Rev. E 51,
  4282** (arXiv cond-mat/9805244, fetched): desired speeds Gaussian, mean 1.34 m/s, s.d. 0.26 m/s, capped
  at 1.3 times each one's own; relaxation time τ = 0.5 s; repulsion V⁰ = 2.1 m²/s² over σ = 0.3 m;
  effective angle of sight 2φ = 200°, what lies outside it counting c = 0.5; lanes "not a result of the
  initial pedestrian configuration but a consequence of the pedestrians' interactions". Used as the
  repulsion here is the paper's exponential potential on distance (its circular form; the paper's ellipse
  over the other's 2 s step is left out, see below).
- **Karamouzas, I., Skinner, B. & Guy, S. J. (2014), "Universal power law governing pedestrian
  interactions", Phys. Rev. Lett. 113, 238701** (arXiv 1412.1082, fetched): walkers respond to the time τ
  until they would collide, E(τ) = k/τ² · e^(−τ/τ₀), τ₀ ≈ 3 s, and lanes self-organise in their
  simulations. This is the "Step aside" rule. Its strength k = 1.5 m²/s², the walkers' radii (0.25 m each),
  the cap on its push (4 m/s²) and the 5 m a walker looks ahead are this toy's choices, not the paper's.
- **Measured here** (`cargo run --release -p scramble --example measure`, two cycles from the opening):
  with step aside on, crossers average 1.2 m/s at the busiest and a handful of over a thousand stand in
  the road, and 1,105 crossings are made; off (each walker only slows or stops for whoever is in its way,
  as if no one would step aside), 976 are made, some 125 stand at once, and the slowest takes twice as
  long (129 s against 63 s); with waiting for the light off as well some 270 stand, at 0.7 m/s. The
  flows stay fairly mixed by this measure (of a crosser's in-line neighbours, 0.30–0.42 walk the other
  way): the lanes are short and many, not two clean ones. A preferred side would sort them further, but no fetched
  source gives one for Shibuya, so the toy has none. Turning off the anisotropy (c = 1)
  changed nothing visible (it made the crowd slightly faster, not "sticky"), so it is in the model but is
  not a switch.
- **Run long** (`measure -- long 30`: thirty minutes of the lights, cars and all): at every red-every-way
  none or one is still crossing, about 500 wait, 1,200–1,400 are about (never the cap of 1,500), and some
  5–14 cars get through each cycle while about 25 queue (the queues fill to their streets' ends).

## Drawn (invented or tuned, not measured)

- The signal's cycle: 42 s of walk and 6 s flashing (within the published 40–50 s), then 27 s for the cars
  and 3 s of red every way while the last cars clear (shortened from the real remainder of two minutes,
  so the crowd comes round sooner). A tap while the cars go gives that red first. No one heeding the lights
  starts across, after its first 4 s, when the walk has too little left for them to reach the far kerb
  before the flashing ends at their own pace slowed by a quarter. When the cars' light comes on, whoever
  has not yet stepped off, or is still in the first 30% of the crossing, goes back to the kerb; the rest
  hurry (1.4 times their pace); a crosser is over at 3 m from the far kerb, or on the pavement within 8 m
  of its far end. A waiting crowd lets people through it (their push felt at 40%).
- 10 arrivals a second across the four corners, at most 1,500 people about (inside the published
  1,000–3,000 a crossing); 420 already waiting as the toy opens; which corner people go to (each side
  30%, the diagonal 40%: no source gives the share; it is set so the diagonal, the scramble's own way,
  fills the middle). The waiting crowd stands up to about 5 m back from the kerb and fans out along it,
  deepest at the corner, not a line along the kerb.
- The sidewalks people come in by and leave along (`ARMS` in the build tool), placed by hand on the map.
- The road: each street within half its width of its OSM centre line, at 3.1 m a lane and half a metre of
  gutter (a guess), and the junction between the crosswalks' ends; the kerbs are its outline. Walkers not
  crossing keep to the pavement within 42 m of the middle (beyond, they cross the side streets as they
  come), and wait on the pavement behind the kerb.
- The crosswalks' width (6 m) and how far across it a crosser keeps (±3.4 m); the zebra stripes 45 cm
  with 45 cm gaps, each drawn as one thin stroke; a storey 3.6 m and a window bay 3 m, a line at each.
- MAGNET itself is left out of the buildings (the camera is placed from its roof deck and stands near
  over it).
- The camera: 85 m up and 35 m out from the crossing's middle, on the north-east side but turned 30°
  east of the way MAGNET's roof looks (the roof deck itself is 36 m up, 57 m out), so that the crossing's
  long way runs up the screen; its painted crosswalks fitted to 88% of the screen's width, set a little
  low. From the deck the crossing is cut off at a phone's sides and the nearest walkers dwarf the far ones.
- The cars: a car on each way every 5–12 s at 8 m/s, kept to the left as Japan drives, on the stretch
  of its way that is road; they stop 2.5 m short of the first painted crosswalk, wait there while anyone
  is crossing within 22 m beyond it, and stop for anyone in the road ahead; the lanes they drive are
  drawn straight through the crossing. One street goes at a time: the green passes to the other once a
  street has had it 10 s or has no one ready to go, and no car starts over its line while the other
  street's cars are still short of where the lanes cross, or in the cars' turn's last 4 s.
- A finger's walker: it walks up to 1.7 m/s toward the finger, others give way to it more (×2.2) and it to
  them less (×0.35).
- The figures' two contours (legs apart, legs passing) and the 1.4 m stride.
- The trails: a crosser's ink is solid and of one width, and each stroke goes whole once it is 5 s old.
  Your walker's trail lasts 30 s, in a broad black pen, and your figure is drawn solid and a quarter
  larger.
- The walk lights are drawn 1.8 times their size (7 pt at least) and swell for a moment when they change;
  the lit lamp is filled solid, the dark one left empty; the blue blinks as the walk ends.

## The style: the Computer Technique Group (CTG), Tokyo, 1966–69

- **Who and how**: CTG was founded by Masao Komura, Haruki Tsuchiya, Kunio Yamanaka and Junichiro
  Kakizaki in December 1966 and, "with the cooperation of Japan IBM", used "a large-scale calculator and
  plotter"; disbanded November 1969 (Electronic Arts Intermix, CTG artist page, fetched). "CTG used a
  large computer (IBM7090) and a plotter (CalComp 563) from Japan IBM, and programmed with FORTRAN IV"; the
  plotter drawings were then screen-printed or offset; Komura's three techniques (Design No. 106, 1968):
  data exchange, pattern making, random composition; for their animation they used an IBM 2250 vector
  display and photographed the screen frame by frame on 16 mm film (Feral File, "The Dawn of Computer Art
  and 1968", fetched).
- **Running Cola is Africa**: "a sequence of contour drawings, showing the transformation of a running
  person into a Cola-bottle", then into the map of Africa; made late 1967 or early 1968 at the IBM
  Scientific Data Centre in Tokyo; "Idea by Masao Komura, data by Makato Ohtake, programme by Koji Fujino"
  (V&A collections, and the Science Museum Group collection, fetched). **Return to a Square**: "A
  computer metamorphosis. A square is transformed into a profile of a woman and then back into a square"
  (V&A).
- **The plotter**: the CalComp 563 drew on roll paper (a 29.5" plotting area on 31" sprocket-fed paper),
  in steps of 0.01" (or 0.005"), about 200–300 steps a second; the host computer "has to do all the work
  of creating lines … using single steps" (pdp8online.com, CalComp 563 page, fetched); a spring holds the
  pen to the paper and a solenoid lifts it; ball-point as standard, liquid ink for publication (Wikipedia,
  CalComp plotter).

How the toy follows that: everything is straight pen strokes (0.45 pt, about 0.3 mm on a print the
phone's width, and broader multiples of it), ink on paper; nothing is shaded; the buildings are boxes on
their real footprints with their hidden lines taken out, floors and window bays as lines; each walker is a contour figure blended point by point between two contours
as it strides, CTG's metamorphosis; and every crosser's path is laid down as it walks, the pen coming down
at the kerb, a point every 45 cm, in two liquid inks for the two ways across (red and blue) and black for
yours. Invented: the colours of the inks and paper; the two inks (CTG's prints were black); the hidden
lines are found with a depth buffer (`hidden.rs`), not a method of the time; ink that goes is no
plotter's (a 1968 plotter would have drawn each frame on a sheet of its own for a camera); the lit lamps
are filled solid rather than hatched; the plotter's steps are finer than a pixel here and are not drawn.

## The sound

The sound is made live from the crowd (`sound.rs`), as music was computed on CTG's own machine, the IBM
7090. No account of CTG's own sound was found: their Computer Movie No. 2 is "1969, 8 min, b&w, sound, 16 mm
film on video" (Electronic Arts Intermix, <https://www.eai.org/titles/computer-movie-no-2>, fetched), with nothing said
of what the sound is; nor any Japanese computer music on a 7090. So the voice is the 7090's music
elsewhere in those years.

- **Attested**: Xenakis's stochastic program ST "which he developed 1956–62 on an IBM 7090 computer", ST/10
  one of seven pieces of 1962 (eContact! 10.4, Tsabary, <https://econtact.ca/10_4/tsabary_treasures02.html>, fetched
  Nov 30, 2026). "The Free Stochastic Music program was run at IBM France on an IBM 7090 mainframe"; each
  note's "time at which it begins", "instrument", "pitch", "glissando", "duration" and "dynamics" are
  chosen in turn; "textural density is quantified … in terms of the average number of sounds per unit of
  time", the least for Atrées "0.05 sounds per second", on "a logarithmic scale of densities, using e"
  (R. Squibbs, in Meta-Xenakis, Open Book Publishers 2024,
  <https://books.openbookpublishers.com/10.11647/obp.0390.08.pdf>, fetched). Xenakis on crowds: "Everyone has observed
  the sonic phenomena of a political crowd of dozens or hundreds of thousands of people … The statistical
  laws of these events … are the same as those of the cicadas or the rain … They are stochastic laws"
  (quoted from Formalized Music in P. D. Miller's essay, Ars Electronica 2003 catalogue,
  <https://webarchive.ars.electronica.art/en/archiv_files/20031/FE_2003_pauldMiller_en.pdf>, fetched). At Princeton "composers entered their punched cards to
  activate the MUSIC III program on the IBM 7090", got back "a role of magnetic tape" and took it to Bell
  Labs to be converted, the 7090 run "between 1962 and 1969" there (Princeton Engineering, "Composers in the
  computer center", <https://engineering.princeton.edu/news/2022/05/06/episode-2-composers-computer-center>, fetched).
  The guidance tones: the place's own (above, The place).
- **Our reading, not from those pages**: the sound computed with MUSIC's unit generators
  (`toy_kit::voice::music`, `docs/voices.md`), whereas Xenakis's program wrote scores for players; each
  way's crossers a timbre class, glissandi rising one way and falling the other (the two inks), their
  density 0.03 sounds a second a crosser on Xenakis's e-step scale, their slide as fast as the crossers
  walk; a jam turning glissandi into pizzicato points (Xenakis's order and disorder, our mapping); the
  waiting crowd low points; pitches spread evenly over two octaves and lengths from an exponential law
  (the program's own laws are not modelled); the random generator's rumble; a tap a struck cluster; your
  walker's steps a wood note. The tables' harmonics, and the converter: one channel held at 10 kHz under a
  4.5 kHz filter, 12 bits (no fetched page gives the converter's rate or bits).
