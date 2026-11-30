# The Scramble: sources

Shibuya Crossing, Tokyo (139.7005 E, 35.6595 N), seen from over the roof of MAGNET by SHIBUYA109 on
its north-east corner. What is measured or published, what is a model's number, and what is drawn.

## The place

- **The crossing's geometry and the buildings round it**: OpenStreetMap (© OpenStreetMap contributors,
  ODbL 1.0), fetched through the Overpass API by `tools/toys/scramble/build.py` into
  `data/shibuya.json`. The five signalled crosswalks tagged `crossing:scramble=yes` with zebra markings
  (the four sides and the one painted diagonal, south-east to north-west), the building footprints within
  230 m and their heights (OSM's `height`, else `building:levels` × 3.5 m, else 10 m), and the streets'
  centre lines and lanes. MAGNET's own height (34.2 m in OSM) and a standing eye 1.6 m over it put the camera,
  before it is raised (below).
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
  Police, 音の出る歩行者用信号, fetched Nov 30, 2026). OSM tags Shibuya's crosswalks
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
  with step aside on, crossers average 1.2 m/s at the busiest and almost none stand in the road; off (each
  walker only slows or stops for whoever is in its way, as if no one would step aside), they average
  0.9 m/s and some 240 stand, and crossings take a third longer. Turning off the anisotropy (c = 1)
  changed nothing visible (it made the crowd slightly faster, not "sticky"), so it is in the model but is
  not a switch.

## Drawn (invented or tuned, not measured)

- The signal's cycle: 38 s of walk and 6 s flashing (within the published 40–50 s), then 30 s for the cars
  (shortened from the real remainder of two minutes, so the crowd comes round sooner).
- 14 arrivals a second across the four corners, at most 1,500 people about (inside the published
  1,000–3,000 a crossing); 420 already waiting as the toy opens; which corner people go to (each side
  38%, the diagonal 24%).
- The sidewalks people come in by and leave along (`ARMS` in the build tool), placed by hand on the map.
- The kerbs: each street's centre line offset by half its width at 3.1 m a lane (a guess).
- The crosswalks' width (6 m) and how far across it a crosser keeps (±3.4 m); the zebra stripes 45 cm
  with 45 cm gaps, each drawn as one light stroke; a storey 3.6 m, a line at every other one.
- The camera: over MAGNET's corner but 2.3 times as high as its roof deck (about 82 m) and 15% farther
  back, looking at the crossing's middle, its painted crosswalks fitted to 90% of the screen's width. From
  the deck itself the crossing is cut off at a phone's sides and the nearest walkers dwarf the far ones.
- The cars: a car on each way every few seconds at 8 m/s, kept to the left as Japan drives, stopping at
  the line and for anyone in the road; the lanes they drive are drawn straight through the crossing.
- A finger's walker: it walks up to 1.7 m/s toward the finger, others give way to it more (×2.2) and it to
  them less (×0.35).
- The figures' two contours (legs apart, legs passing) and the 1.4 m stride.
- The trails: a crosser's ink lasts 5 s, thinning toward the paper from the tail; the pen broadens by
  45% for each crosser going the same way within 1.6 m (up to four), so a lane draws heavier than a
  straggler. Your walker's trail lasts 30 s, in a broad black pen, and your figure is drawn solid and a
  quarter larger.
- The walk lights are drawn 1.8 times their size (7 pt at least) and swell for a moment when they change.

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
phone's width, and broader multiples of it), ink on paper; nothing is shaded; the lit lamps are filled by
hatching, as a plotter fills; the buildings are boxes on their real footprints with their hidden lines
taken out, floors as lines; each walker is a contour figure blended point by point between two contours
as it strides, CTG's metamorphosis; and every crosser's path is laid down as it walks, the pen coming down
at the kerb, a point every 45 cm, in two liquid inks for the two ways across (red and blue) and black for
yours. Invented: the colours of the inks and paper; the two inks (CTG's prints were black); the hidden
lines are found with a depth buffer (`hidden.rs`), not a method of the time; ink that fades is no
plotter's (a 1968 plotter would have drawn each frame on a sheet of its own for a camera); the plotter's
steps are finer than a pixel here and are not drawn.
