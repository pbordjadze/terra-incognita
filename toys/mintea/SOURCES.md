# Mint Tea: sources

What the toy follows and what it draws. It loads no data: the pour is a few equations (`src/pour.rs`), the
round is `src/tea.rs`, the papers are cut by code (`src/cut.rs`, `src/scene.rs`, `src/glass.rs`, `src/pot.rs`)
and painted by `src/paper.wgsl`, and the sound is made live (`src/sound.rs`). Every quotation below is from
the page named, fetched on December 28, 2026.

## The place and the tea

- **Mint tea poured from high.** Wikipedia, "Maghrebi mint tea"
  (https://en.wikipedia.org/wiki/Maghrebi_mint_tea): a "preparation of gunpowder green tea with spearmint
  leaves and sugar"; "It is poured into glasses from high above"; "Typically, at least three glasses of tea
  are served"; "The tea is traditionally made by the head male in the family and offered to guests as a sign
  of hospitality" (so the toy's host is a man's striped sleeve).
- **The foam, and the height.** Yahoo Lifestyle, "The mesmerizing Moroccan tea technique I couldn't stop
  watching"
  (https://www.yahoo.com/lifestyle/articles/mesmerizing-moroccan-tea-technique-couldn-150000281.html):
  "Moroccans pour their tea in a very distinct fashion, pouring from at least a foot above the glass"; "the
  high pour creates a foamy top called Rezza"; "The foam helps trap the minty aroma"; "The challenge is to aim
  the stream of scalding hot tea into a small glass from a height of up to 20 inches"; "without splashing any
  drops (or as few as possible)"; "Splashing is considered clumsy and messy"; "Beginners usually start low
  (around 5 to 7 inches)". The toy's spout goes from 4 to 60 cm above the rim (20 inches is 51 cm; the last
  few centimetres are for a show-off).
- **Poured back into the pot.** Ingenium, "Moroccan inspired mint tea"
  (https://ingenium.ca/agriculture/en/recipes/moroccan-inspired-mint-tea): "Pour the tea into glasses or mugs
  and then pour it back into the teapot a few times. This traditional Moroccan step mixes and aerates the
  tea"; "Pouring the tea from a height aerates it and creates a foamy top". Left alone, the toy's host pours
  his own glass and pours it back into the pot, again and again; nothing of his is kept.
- **Marrakech.** Wikipedia, "Jemaa el-Fnaa" (https://en.wikipedia.org/wiki/Jemaa_el-Fnaa): "a square and
  market place in the medina quarter (old city) of Marrakesh"; "As darkness falls, the square fills with
  dozens of food-stalls"; "storytellers, musicians and performers". The light on the Earth is at the square.
  The room (red-earth plaster, zellige, a horseshoe arch onto the evening and the Koutoubia's minaret, a brass
  tray on a low table) is drawn, not a particular house; the minaret's lantern and three balls are drawn
  from memory of its outline, not measured.
- **The brief named the foam "the turban" (rezza).** Rezza is the foam's name in the fetched page above;
  "turban" was not found in a fetched source, so the toy's words don't use it.

## The rules it follows

- **A falling stream carries air down, more the faster it strikes.** I. Redor, G. Guyot, M. Obligado,
  J.-P. Matas and A. Cartellier, "Air entrainment by turbulent plunging jets: effect of jet roughness
  revisited" (2024, https://arxiv.org/abs/2411.05426): for short falls the air entrained by a plunging water
  jet "scales as Ui^3/2", Sene's air film model of 1988, Ui the speed it strikes at. The toy makes foam at
  `FOAM_K · q · (U^1.5 − U0^1.5)` (`pour.rs`), q the tea going in. U0, the onset, is drawn at 1 m/s, the low
  end of the onsets reported for rough jets (a figure the search found quoted from a review, 0.8 to 3.7 m/s,
  but whose page could not be fetched: drawn). FOAM_K is drawn so a glass poured steadily from 40 cm wears
  a head of about 2 cm, from 6 cm a few millimetres.
- **A stream falls faster the further it falls**, and thins as it speeds up: free fall from the spout,
  `pour::fall`; its width goes as the inverse square root of its speed (the same tea passing a point each
  second, faster, so thinner).
- **A thin stream breaks into drops.** Wikipedia, "Plateau–Rayleigh instability"
  (https://en.wikipedia.org/wiki/Plateau%E2%80%93Rayleigh_instability): a falling stream of water "will break
  up into drops if its length is greater than about 3.13 to 3.18 times its diameter" (Plateau, 1873); "The
  wavelength of maximum instability increases as the radius of the fluid thread increases". How far a
  teapot's stream falls before it breaks (20 cm, and 0.9 cm more for each ml a second it pours,
  `pour::breaks_at`) is drawn, not computed. Past it the beads scatter, more the further they fall, and those
  that miss the mouth, or strike the tea faster than about 2.6 m/s, splash onto the tray. Beads carry
  little air down (the air film the whole stream drags in is gone: drawn as the foam made falling off with
  the beads' scatter, `pour.rs`), so a broken pour wears almost no head and leaves its spill on the tray.
  The second switch stops the stream breaking.
- **The hand aims by the flow it has settled to.** The stream leaves the spout faster when the pot is tipped
  further, so it is thrown further across; the host's hand holds the spout back by the throw it expects, but
  follows a change only over about half a second (`HAND_LAG`). A steady pour lands in the middle; a sudden
  tip from high throws it past the glass. This is the toy's own reading of "the challenge is to aim".
- **The glass sings higher as it fills.** Stony Brook University's lecture demonstration "Resonance tube:
  pouring water"
  (https://labdemos.physics.sunysb.edu/h.-sound/h3.-standing-sound-waves/resonance-tube-pouring-water.php):
  pouring water into a tall cylinder makes a gurgling sound as the level rises; the air column above it
  shortens and its resonances rise. P. Bagad, M. Tapaswi, C. Snoek and A. Zisserman, "The Sound of Water:
  Inferring Physical Properties from Pouring Liquids" (2024, https://arxiv.org/abs/2411.11222), on the
  pitch of pouring. The toy's glass sings at c / 4(L + 0.62 r), a pipe closed at one end with an open end's
  correction, L the air over the head. The third switch holds the note where the glass was empty.
- **The glass** is drawn: 6 cm across the mouth inside, 4.6 at the foot, 8.5 cm deep, about 190 ml to the
  rim. The pot pours up to 45 ml a second, drawn.
- **The first switch** stops the stream drawing in air: no head is made, and what there was settles.

## What is the toy's own

- The round: each player pours one glass; it is held up to the lamp in front of a paper rosette, then kept on
  the player's napkin at their place on the tray, with a stain round its foot for what was spilled. The best
  (the head in millimetres, on a glass at least two-thirds full, less half a millimetre for each ml spilled)
  wears a sprig of mint. An untouched glass stays empty and is never kept.
- How the phone pours: tipped to the right, the pot tips with it; stood up from how it was held at the
  round's start, the host lifts the pot. By touch, a held finger pours and the spout follows it up and down,
  a drag to the right tipping it further.
- The host's foam fades over minutes in the toy (`HEAD_LIFE`, 90 s); how long a real rezza lasts was not
  found.

## The look

- ***Ayam* (*The Days*)** (Sofia El Khyari, Royal College of Art, London, 2017). Stefanie Van De Peer, "The
  Days / Ayam by Sofia El Khyari: the Revelation of FICAM", Moroccan Cinema (University of Exeter)
  (https://moroccancinema.exeter.ac.uk/en/2018/04/the-days-aya-by-sofia-el-khyari-the-revelation-of-ficam/):
  the film is made in "mixed-media paper cut-out, stop-motion, acrylic paint and soft pastels, ink and crayon
  on brown paper"; it depicts the preparation of the Eid al-Adha tea ceremony; its look joins "soft contours,
  bright colours, decorative backgrounds, geometrical shapes" and flowing calligraphy. Cartoon Brew, "Short
  Pick Of The Day: 'Ayam' by Sofia El Khyari"
  (https://www.cartoonbrew.com/cartoon-brew-pick/short-pick-of-the-day-ayam-by-sofia-el-khyari-186997.html):
  "Student film made at the Royal College of Art by Sofia El Khyari, Morocco/U.K., 2017". The director's page
  (https://www.sofiaelkhyari.com/ayam/): "Three generations of Moroccan women exchange feelings and anecdotes
  while preparing the traditional ceremony of Eid Al Adha", the film embedded from her own Vimeo.
- **Why this film.** Morocco's own animation history before it is barely documented in what could be fetched:
  Hamid Semlali, its pioneer (*Didi la poule*, early 1980s; Le Matin, FICAM 2024,
  https://lematin.ma/culture/le-ficam-2024-rend-hommage-a-hamid-semlali-et-bill-plympton/225586), with no
  word of his technique. *Ayam* is a Moroccan animator's film of this very ceremony, and its materials are
  written down.
- **The long way, as built.** The ground is a sheet of brown paper (its fibres, mottle and flecks). Every
  other thing is a piece of paper painted before it was cut: acrylic dragged with a flat brush (its passes
  and dry edges), soft pastel that catches only the paper's tooth (the light down a glass, the air rising in
  the tea, the stars), wax crayon (the hand, the napkins), ink lines (the zellige's grout, the bubbles in the
  foam, the brass's chasing). Each is cut by scissors in short straight cuts, the same cut every frame, or
  torn (the plaster's foot); each lies a hair above the one under it with a small shadow. The pieces are
  moved by hand twelve times a second, each frame's moving pieces laid a hair off where they were meant to
  go; the stream, its beads and the rising air are cut fresh each frame, as replacement pieces are. The
  rosette behind a served glass is three eight-pointed stars of cut paper ("geometrical shapes").
- What *Ayam*'s own pieces look like beyond those words is not in what could be fetched: its colours,
  shapes and room here are drawn.

## The sound

- **The glass and the stream** (`src/sound.rs`): the stream's splash is filtered noise, stronger for a
  faster strike and a fuller flow, patter when it has broken into beads; the glass sings it back through two
  resonances, the closed pipe's first and third, at the air column's note (above); bubbles of air rising are
  short rising chirps, as many as the foam being made; drops that miss ring the brass tray (three inharmonic
  partials, drawn); a glass set down or a stream started rings the glass.
- **The guembri.** Wikipedia, "Sintir" (https://en.wikipedia.org/wiki/Sintir): "The body of the instrument is
  hollowed out from a single piece of wood, and covered with camel or goat skin"; the Gnawa guembri has
  three strings, "two that reach the end of the neck, and one that reaches the middle"; "The buzzing sound
  often heard emanating from the sintir is caused by metal rings dangling off of a galvanized metal feather";
  "it is not uncommon to add a piece of metal that rings when the guembri is played (sersara)"; "The goat gut
  strings are plucked downward with the knuckle side of the index finger and the inside of the thumb"; "The
  hollowed canoe shaped wooden body resonates a percussive tone created by knuckles slapping"; the Gnawa clap
  "and not playing with the krakebs (a form of castanets)"; the brothers Ahmed and Mustapha Baqbou of
  Marrakesh among its players. CREM-CNRS, "Chants Gnawa et luth"
  (https://archives.crem-cnrs.fr/archives/items/CNRSMH_I_1968_021_008_01): recorded by Mohammed Ait Youssef
  in Marrakech, 1966; the "Gambri" with hand claps and a man's voice. The toy's guembri is one plucked string
  (Karplus and Strong's delay line, a soft gut's quick loss of brightness), the sersara's rattle (noise let
  through while the string is loud), and the body's knock. A served glass is answered with a phrase as long
  as its head is good, falling to the low string on a long-short swing; the pot taken by a player is the low
  string at once; while the host pours his own, the string keeps a slow ground. A glass kept is set down with
  the krakebs' ta-ka-ta. The notes (55 to 131 Hz, a pentatonic) and the swing are drawn: the sources give no
  tuning.
- *Ayam*'s score (credited to Abdelhak Tikerouine) is not described in what could be fetched; the sound is
  the place's and the pour's, not the film's.
