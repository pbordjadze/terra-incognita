# Saltstraumen: sources

What is measured, what is a rule from the science, and what is drawn. The toy loads no data: the race is
solved as it runs (`src/flow.rs`), and the place is painted from what the sources say of it.
`cargo run --release -p maelstrom --example profile` prints the jet's speed across the strait at several
distances after the race has run a while, the strongest whirlpools' spin, size and dip, and what a step
costs.

## The place and its numbers (fetched)

- **Saltstraumen**, about 10 km southeast of Bodø, Nordland, Norway (67.228° N, 14.616° E), "a 3 km (1.9 mi)
  long and 150 m (490 ft) wide strait"; "Up to 400 million cubic metres … of seawater" go through it every
  six hours, the current "can reach 40 km/h", and "whirlpools … up to 10 m (33 ft) in diameter and 5 m
  (16 ft) in depth" form when it is strongest. The strait links the outer Saltfjorden with the
  Skjerstad Fjord: the flood runs in, filling the fjord (https://en.wikipedia.org/wiki/Saltstraumen).
- Visit Norway: "Every sixth hour, 400 million m3 of water forces its way through the 3 km long and 150 m
  wide strait at speeds of up to 20 knots. This forms mighty whirlpools up to 10 m in diameter and 4-5 m
  deep" (https://www.visitnorway.com/listings/saltstraumen/502043/; Visit Bodø says the same,
  https://visitbodo.com/en/?p=755). Some call it the strongest tidal current in the world; Wikipedia notes
  the claim is questioned. The toy's strongest current is 20 knots (10.3 m/s).
- **The bridge** we stand on: the Saltstraumen Bridge, "768 metres … long", its longest span 160 m, "the
  maximum clearance to the sea is 41 metres" (https://en.wikipedia.org/wiki/Saltstraumen_Bridge). The
  eye is 41 m over the sea.
- **Børvasstindan**, the mountains seen out over Saltfjorden on the ebb: "et fjellparti i Bodø kommune
  … på sørsiden av Saltfjorden, bestående av to rekker med til dels spisse tinder" (a massif on the
  south side of Saltfjorden, two rows of partly pointed peaks), highest Store Åselitind, 1177 m
  (https://snl.no/Børvasstindan).
- **Eiders.** The strait's fish "make it an Eldorado for anglers and seabirds such as eider ducks and
  white-tailed eagles" (visitbodo); an eDNA survey there names "a population of eider ducks that once
  numbered in the thousands" (https://ednadev.obis.org/participating-sites/saltstraumen/).

## The rules (the science; how the toy uses it)

- **The race is a vortex method.** A jet leaving a narrows is bounded by two shear layers, each a sheet of
  spin whose strength is the jump in speed across it. Here each sheet comes down the narrows as a smooth
  sheet (Biot–Savart integrated exactly along it) and leaves them as point vortices every 5 m, each a
  Lamb–Oseen core; every vortex moves with what all the others induce, so the jet between the rows runs at
  the tide's speed and the water outside lies still, as the profile example shows. A shear layer is
  unstable (Kelvin–Helmholtz): the rows roll up into whirlpools, which ride at about half the jet's speed
  (the mean of the two sides', the textbook mixing layer), pair and merge. Our reading of standard fluid
  mechanics; the numbers of the sheets (5 m spacing, cores of 1.5 m, unevenness ±45%, an occasional gust)
  are tuned, not measured. The sheets' sideways part at the narrows' end is left out (the rock walls hold
  it back); vortices that run into the narrows' walls end there, and against the shore they break up.
- **Merging.** Like-signed vortices merge when the core size is about 0.31 of their separation: "The
  critical ratio (a/b)cr has been found to be between 0.23 and 0.31" (Jing, Kanso & Newton, *Insights into
  symmetric and asymmetric vortex mergers using the core growth model*, arXiv:1110.0237). Merged, their
  circulation adds and their core areas add.
- **The dip.** A whirlpool's surface is pulled down by its spin (the cyclostrophic balance, g dh/dr =
  v²/r); for a Lamb–Oseen core the eye lies ln 2 · Γ² / (4π² g r²) below the sea around it. With the
  race's whirlpools (circulation 150–200 m²/s, cores 3–4 m) that is 3–6 m, matching the measured 4–5 m.
  The toy caps it at 6 m.
- **Spreading and dying.** Cores spread (an eddy viscosity of 0.02 m²/s) and lose their spin with a time
  constant of 55 s: drawn, not measured.
- **A finger** is a body 4 m across in the race: the water past it sheds a vortex every 1.2 bodies of
  passage, alternately each side, each of about 0.9 × speed × size (a Kármán street; our reading).
- **Eiders** float: carried by the water, turned at half its vorticity (a small floating body spins with
  the fluid's local rotation, which is half the vorticity), drawn in toward an eye; caught in a deep one,
  they dive and come up downstream. Their paddling out of the jet (0.6 m/s) is drawn.
- **The tide.** The current is the strongest times the sine of the tide's phase; at slack it stops and
  turns. The toy runs a whole cycle in about six and a half minutes (the sea's is 12 h 25 min), hurrying
  through slack water (up to five times as fast; drawn, so the still water lasts seconds, not an hour); the moon, dragged across the
  sky, runs it faster: one cycle a sky, as the moon crosses the sky in about one tidal day's worth of two
  tides (our reading; the real lag of Saltstraumen's slack after the moon, and the Norwegian Pilot's
  times relative to Bodø high water quoted on Wikipedia, are not modelled). Through slack we keep looking down the
  old stream: its last whirlpools slow and fade, and its turbulence boils up in eddies of either sign (a
  few a second at the stillest, drawn); eiders come down to feed (drawn). Once the new stream runs at
  three tenths of its strongest we cross the bridge to look down it: in up the fjord on the flood, out
  over Saltfjorden on the ebb.
- **Jostling.** Each whirlpool wanders a little (±1.1 m/s, slowly) for the race's smaller turbulence,
  and the sheets shed at uneven spacings (3–7 m): drawn, to keep the rows from lying as even beads.

## Drawn

The strait is kept narrow for its length below the bridge (its banks a made-up curve, rock, birch and
spruce), opening into the fjord a little before its real 3 km. The mountains up the fjord are invented
shapes, not the real skyline; out to sea, Børvasstindan's pointed rows stand on the left as the fjord's
south side would, but their outline is drawn, not traced. The sky is a light northern summer night. The
eiders are drawn up to five times their size near the bridge (at 60 cm they would be specks). The
whirlpools are the board's own wet paint dragged round by a dry brush in torn arcs, drawn out along the
stream; the funnel a twist of a dark brush, its near wall in shadow and its far wall catching the sky;
broken foam on the strong ones.

## The look: Witold Giersz's oil paint, one board repainted (fetched)

- **Who and what.** Witold Giersz, at the Studio Miniatur Filmowych in Warsaw (1956–85, which he
  co-founded), made "malowane techniką olejną animacje" (animations painted in oil): *Mały western* (1960),
  *Czerwone i czarne* (1963), *Koń* (1967), *Pożar* (1975) (https://pl.wikipedia.org/wiki/Witold_Giersz).
  *Koń* won the Złoty Lajkonik at Kraków in 1967 "for its exceptionally interesting animation technique"
  (https://en.wikipedia.org/wiki/Witold_Giersz).
- **His process, in his words.** To the Museum of Cinematography in Łódź, of *Koń*: "na tym samym
  kartonie przemalowywałem szpachlą, pędzlem kolejne fazy ruchu farbą olejną" (on the same cardboard I
  repainted the successive phases of the movement in oil paint, with a palette knife and a brush);
  "Czasem na szkle zacząłem robić, ale na kartonie także" (sometimes I began on glass, but on card too);
  "filmowałem po jednej, po dwie klatki" (I filmed one or two frames [a phase]); of *Mały western*: "szkic
  od razu pędzlem … każda faza już swobodnie malowana" (a sketch straight away with the brush … each phase
  painted freely) (https://ahm.muzeumkinematografii.pl/rozmowy/witold-giersz-rezyser/). To Legalna
  Kultura: where classic animation draws each phase on a separate board, he paints them all on one
  surface: "Może to być karton, szyba lub … płyta kamienna" (it can be card, a pane of glass or … a stone
  slab); "maluję np. biegnącego człowieka, robię zdjęcie, zmywam ten rysunek, maluję drugą fazę biegu,
  robię zdjęcie, zmywam rysunek, maluję kolejną fazę" (I paint, say, a running man, take a photograph,
  wash the drawing off, paint the second phase of the run, take a photograph, wash it off, paint the
  next); in *Pożar* the fire is "agresywnymi, spontanicznymi maźnięciami farby olejnej" (aggressive,
  spontaneous smears of oil paint) (https://legalnakultura.pl/pl/czytelnia-kulturalna/rozmowy/news/3157,witold-giersz).
  To Sight and Sound (BFI): "I was working more freely, painting on a single sheet of glass or cardboard,
  modifying the image to reflect the changes of motion, and using the camera to register each change: in
  this way, the viewer had the impression of watching an animated painting"; "By drawing in paint with a
  blade I was able to achieve even deeper relief"
  (https://www.bfi.org.uk/sight-and-sound/interviews/wild-horses-witold-giersz-art-animation). The 1977
  television documentary *Witold Giersz. 24/sek.* records that a film of several dozen seconds took ten
  hours of painting (https://filmpolski.pl/fp/index.php?film=4213164).
- **Here** (`src/glass.rs`, `glass.wgsl`), the long way: one board of wet paint (colour, and the paint's
  thickness) that is never cleared. Each phase it is washed off, not quite clean, in streaks along the
  rag's way, leaving a stain of what was there, and its wet paint is dragged along the way the water goes
  (the earlier phases' traces stay, smeared); then the phase is painted over it with a loaded brush:
  bristle grooves, the load running out into dry-brush streaks, the end fraying, the wet paint under the
  stroke dragged into it; the moon with the knife. Every stroke is placed from the simulation: the water's
  ride the current from phase to phase and lie along its streamlines, the whirlpools' wind round their
  eyes. A phase is painted every two frames of 24 a second ("one or two frames"; we chose two), and
  between phases the camera photographs the same board: its relief lit by the rostrum's lamps, the film's
  weave in the gate, the exposure's flicker. Our reading: the palette (his are bolder and vary film to
  film), the strokes' shapes, the wipe's strength, the lamps.

## The sound: the Polish Radio Experimental Studio (fetched)

- The Studio was founded in Warsaw on 15 November 1957 and run by Józef Patkowski; "Early gear: a tone
  generator, a rectangular pulse generator, an oscillograph, RFT high-pass and low-pass filters, two
  Sander-Jansen SJ100K tape recorders, and a Polish-made mixing console with four output limiters"; its
  practice included playing tape "forward, backward, at different speeds" (Rudnik's *Skalary*), layering
  and multiplying material, and musique concrète such as Kotoński's *Study for One Cymbal Stroke* (1959)
  (https://en.wikipedia.org/wiki/Polish_Radio_Experimental_Studio). It made soundtracks for films,
  animated ones among them: Kotoński scored the animations *Albo rybka…* (1958) and Lenica and
  Borowczyk's *Dom* (1958), Rudnik Szczechura's *Podróż* (1970); its engineers "used various novel
  techniques—tape manipulation, added reverberation", and *The Saragossa Manuscript* (1964) used "mainly
  various sorts of multiplied reverberation" (MoMA post, https://post.moma.org/?p=3578). Giersz's own
  films were scored otherwise (*Mały western*: J. Matuszkiewicz, per Annecy's archive); the Studio is the
  period's voice for Polish animation, not his.
- **Here** (`src/sound.rs`), live from the race and only those means: the race is noise through the
  band of the two filters, rising with the current, and its rumble; each of the six strongest near
  whirlpools has a tone from the generator (a sine with a little octave, our reading of a valve
  oscillator), as high as it spins fast, its key tapped each time its arms come round, so two that merge
  glide into one lower tone and the race is heard turning; a deepening eye is a gulp of the pulse
  generator falling under the low-pass; a finger in the water is the pulse generator ticking as fast as
  the water passes it, and noise through a band that rises with it, a shed vortex a blip swept down by
  hand; eiders coming down are a cymbal's partials, slowed and long, and a croon on the generator's dial;
  a dive is a tone played backward on the tape. Everything goes onto tape (wow and flutter, saturation),
  into the second machine's echo and three combs of reverberation, and as the tide slackens the capstan
  slows, the whole studio sagging, and is dragged to a stop where the tide turns. The patch is ours.
