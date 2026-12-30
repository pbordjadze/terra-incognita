# Singing Ice: sources

Everything is drawn from code: no data files, no recordings. What follows is what the drawing and the sound
stand on, quoted only from pages fetched while building it (November 30, 2026), and then what is invented.

## The place: Lake Baikal's ice off Listvyanka in March

- Wikipedia, *Lake Baikal* (https://en.wikipedia.org/wiki/Lake_Baikal): ice covers the lake from "early
  January to early May–June (latest in the north)"; "On average, the ice reaches a thickness of 0.5 to 1.4 m
  (1.6–4.6 ft)", and "in some places with hummocks, it can be more than 2 m (6.6 ft)"; "The first season is
  ice season, which starts usually in mid-January and lasts till mid-April"; Listvyanka: "Great Baikal Trail
  goes from Listvyanka to Bolshoe Goloustnoye along Lake Baikal coast." The toy's ice is 1 m.
- NASA, Astronomy Picture of the Day, December 29, 2024, *Methane Bubbles Frozen in Lake Baikal*
  (https://science.nasa.gov/image-article/apod-2024-december-29-methane-bubbles-frozen-in-lake-baikal):
  "Pictured, bubbles of rising methane froze during winter into the exceptionally clear ice covering the
  lake." The stacks (`lake.rs`) are these: flat discs, one under another.
- BaikalTek diving club, *Ice of Baikal* (https://baikaldiving.ru/en/more/article/baykalskiy-led-na-obratnoy-storone-baykalskikh-ldov/):
  "The thickness of ice is 80 – 120 cm"; "Cracks appear in early February as a result of temperature
  differences"; "Scientists explain the formation of "pushes" by thermal expansion of ice"; "Push formation
  is accompanied by a bang and crash comparable to the noise of a cannonade"; "A hummock, covering a slit
  like a dome, is formed of the gap broken edges"; "some were black because of depth that could be seen
  through the ice". The ridge (`ridge.rs`) heaves in jolts, each with a bang.
- Atlantika Collective, *Cyberian Dispatch 10: Baikal Speaks in Music*
  (http://atlantika-collective.com/blog/2019/3/11/cyberian-dispatch-10-baikal-speaks-in-music), on the
  ice's sounds: "It starts as a sort of science fiction-y pinging, a bit like the sounds you associate with
  old movies about submarines." "These pings and bwowops vibrate and stretch across vast expanses, often
  followed by a sharp crack or two or more." "you may hear tremendous thunder as the ice actually sunders
  apart somewhere nearby." And, after Andre Fevre's recordings, "the Lake is most vocal in mid-morning and
  late at night," "when undergoing significant temperature changes."

## The phenomenon: high notes outrun low in a floating plate

- *Pew, Pew: Bizarre Sounds from Frozen Lake Explained* (Yahoo News,
  https://www.yahoo.com/news/pew-pew-bizarre-sounds-frozen-lake-explained-154514156.html), after Mark
  Hamilton, professor of acoustics at the University of Texas at Austin: "When the stone hits, the impact
  launches a bending wave (also called a flexural wave) in the ice." "Because short waves travel faster than
  long waves, the higher pitches, or frequencies, hit your ear first." "It takes distance for the higher
  frequencies to outrun the lower frequencies."
- L. G. Bennetts, *Waves in ice*, arXiv:2505.18635 (2025, https://arxiv.org/html/2505.18635v1), eq. 13b,
  the flexural-gravity dispersion relation under ice: {F κ⁴ + ρ_w g − m ω²} κ tanh(κH) = ρ_w ω², where
  "F is the flexural rigidity of the ice, m is its mass per unit area, and ρ_w is the water density".
- A. A. Korobkin, S. Malenica, T. Khabakhpasheva, *Interaction of flexural-gravity waves in ice cover with
  vertical walls*, Phil. Trans. R. Soc. A 376 (2018) (https://pmc.ncbi.nlm.nih.gov/articles/PMC6107620/):
  the rigidity D_i = E_i h_i³ / [12(1 − ν²)] "for an elastic plate of constant thickness", m = ρ_i h_i, with
  ρ_i = 917 kg m⁻³ and ν = 0.33 among their values.
- `wave.rs` solves that relation for deep water (tanh = 1), 1 m of ice, E = 9 GPa (a value for fresh lake
  ice; chosen, not from these pages), and plays each knock by stationary phase: at time τ after a knock x m
  away you hear the pitch whose group speed is x/τ. For metre-thick ice this puts the sweep between about
  500 Hz and 10 Hz: a stone 100 m off arrives as a fall over about a fifth of a second, a crack a kilometre
  off as one over seconds.

**Where the brief was off.** The famous laser "pew" of a skipped stone is a thin-ice sound (a few
centimetres of new ice put the sweep in the kilohertz). On metre-thick Baikal ice the same physics puts it an
octave or more lower and shorter for the same distance: a stone's touch near you is a click and a low
"bwop", the far ones fall longer, and the long whistles belong to cracks running kilometres off. The toy
follows the physics. Also, a person's weight cannot crack a metre of ice: in the toy a held finger is a
last straw on a sheet the cold has already drawn tight, and the rules say only that the ice cracks under you.

## The style: Marey's chronophotography on a fixed plate

E.-J. Marey, *Movement*, translated by Eric Pritchard (London: Heinemann, 1895), read in the Internet
Archive's text (https://archive.org/details/movement00mare):

- The method: "Let us suppose that an ordinary photographic camera is directed towards a dark background,
  that the lens is uncovered, and that a ball, brightly illuminated by the sun, is thrown across the field
  of the objective." "If we repeat this experiment, but only admit light into the dark chamber in an
  intermittent fashion, and at regular intervals of time, an interrupted trajectory will be obtained." "To
  obtain the best possible results, the object must be brightly illuminated and the background absolutely
  dark."
- The disc: "a disc which is provided with small foramina, and which revolves in a slot cut in the mounting
  of the objective. The disc is made to revolve by a system of pulleys and a continuous chain worked by
  clockwork and controlled by a good regulator." And "a fenestrated diaphragm was fixed. This rotated at a
  perfectly uniform rate by means of a crank and regulator." One version: "The diaphragm contained five
  fenestrations, and consequently produced five images for every complete revolution. Now, one of these
  fenestrations was made larger than the rest, and consequently the particular image produced by it was of
  greater intensity than the others on the plate". So every fifth exposure here is the stronger.
- The rate: "The interval between each image was exactly [1/10, the scan's figure is illegible] of a
  second, and the duration of the exposure [1/500, likewise]". Wikipedia's *Étienne-Jules Marey* gives his
  1882 gun as "capable of taking 12 consecutive frames a second". The toy exposes ten a second.
- The instruments in front of the camera: "A metre rule with very clearly defined divisions was placed in
  front of the screen, and in the same plane as the object"; the chronometric dial: "Let a bright needle
  rotate on a dial (Fig. 11) covered with black velvet, and graduated by white lines", the needle making
  "one complete revolution in a second and a half", "the circumference of the dial is divided into eighteen
  equal parts". The dial stands faintly on the ice in the toy (`lake.rs`); the rule was tried and left
  out, since it outshone the subjects.
- The black shed at the Physiological Station: "a dark and capacious shed (Fig. 49) at the Physiological
  Station, the interior of which has been painted black, and by hanging a black velvet curtain at the back.
  The opening of the shed is eleven metres long by four in height." Here the black ice is the dark field.
- Fog: "Practically, when several hundred successive images of a luminous object have been taken, the plate
  sometimes appears "fogged" in the areas which correspond to the dark background." "since it affects the
  sensitized plate every time the objective is uncovered, the ultimate sum of these insignificant effects
  will finally become appreciable." The plate (`plate.rs`) is changed after 200 exposures.
- Geometrical chronophotography: "Such parts of the object as are not wanted in the photograph are blackened
  and thus rendered invisible ; on the other hand, those portions, the movements of which are to be studied,
  are picked out in white. Thus a man dressed in black velvet (Fig. 41), with bright stripes and spots on
  his limbs, is reproduced in the photograph as a system of white lines". You on the ice (`figure.rs`).
- The camera raised: "Above the dark background a framework is arranged for holding the camera at a
  distance of 12 metres, when it is necessary to photograph from above." The toy's camera is 6 m up.
- Development: "if the background against which they are projected is quite dark, by slightly prolonging
  the process of development the images are made to stand out quite clearly."

## The sound's voice: Edison's tinfoil phonograph (1877–78)

- Wikipedia, *Phonograph* (https://en.wikipedia.org/wiki/Phonograph): sound "recorded onto a thin sheet of
  metal, normally tinfoil, which was temporarily wrapped around a helically grooved cylinder"; a diaphragm
  "connected to a stylus that indented the foil into the cylinder's groove"; "its reproduction of sound was
  distorted, and good for only a few playbacks."
- Gizmodo on the 1878 St. Louis tinfoil
  (https://gizmodo.com/listen-to-the-first-ever-recording-of-a-musical-perform-5955067): "A hand crank turned
  the cylinder under a stylus that would move up and down over the foil"; "The stylus would eventually tear
  the foil after just a few playbacks".
- `phono.rs` follows these: a band through mouthpiece, diaphragm and horn, a dent that can go only so deep
  (so loud sounds flatten and grow overtones), a hand-cranked wobble in speed, the foil's hiss and crackle,
  and a thump once a turn where the foil's ends overlap.

## Invented (drawn, not measured)

- The camera frame's height (6 m), the lens, and the scene's layout: where the bubble fields, the old
  cracks, the ridge and the far shore's skyline lie.
- How fast cracks run (110–190 m/s), how often the lake cracks and the ridge shoves when left alone (every
  12–24 s, a far knock every 6–14 s: Baikal's day and night are folded into one ongoing minute), their lengths, and the forks.
- The stone's throw (skimmed from where you stand, or from under the camera, toward the touch, its first
  touch four metres out), skips and sliding friction (μ = 0.04), and its
  chatter's rate; the ice's loss with pitch and distance (spreading as a plate wave does, plus a little
  more); the knocks' spectra; the five overtones given to the bending note (so a phonograph's horn and a
  phone's speaker can carry it).
- The phonograph's resonances (950 Hz, 1250 Hz, 2300 Hz), its band, the crank's wobble and once-a-second
  turn: no measured tinfoil machine was found.
- The first plate's four seconds of the still scene before the reader arrives, with the walker crossing and a stone
  already thrown in its last moments.
- The plate's characteristic curve, grain, halation, uneven development, dust, the print's tone, and the
  dark slide's sweep; the 200-exposure plate.
- The drifting snow (pozemok)'s wisps and wind.

## The museum card (for `museum()`, once the kit has it)

- The look: E.-J. Marey, *[Bird in Flight]*, 1886, albumen silver print from glass negative, The
  Metropolitan Museum of Art, 2005.100.820, public domain (record read from the Met's collection API:
  https://www.metmuseum.org/art/collection/search/286544).
- The real: R. Romeyn, *Replication Data for Microphone recording of flexural waves for estimation of lake
  ice thickness*, DataverseNO, UiT The Arctic University of Norway, 2023 (https://doi.org/10.18710/C2ONEX):
  "a collection of audio recordings from three frozen lakes", the flexural waves "excited by different
  impulsive artificial sources (hammer strikes, jumping, ice skates) and natural sources (thermal
  expansion/contraction cracks i.e. icequakes)".
