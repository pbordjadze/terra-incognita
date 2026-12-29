# Huddle: sources

What is real, what is drawn, and where each comes from. No data file is bundled: the ice and the
penguins are worked out from the constants and rules in `src/`.

## The place and the birds (real)

- **Atka Bay**, on the sea ice near Germany's Neumayer Station (70°39′ S, 8°15′ W), where a colony of
  about 2,000 emperor penguins breeds through the winter. On 3 August 2008 its huddles were filmed
  from 12 m up and 115 m away for four hours, at −33 to −43 °C with the wind at most 8.3 m/s:
  D. P. Zitterbart, B. Wienecke, J. P. Butler & B. Fabry, "Coordinated Movements Prevent Jamming in
  an Emperor Penguin Huddle", *PLoS ONE* 6 (2011) e20260, https://pmc.ncbi.nlm.nih.gov/articles/PMC3106014.
  From it: the density, about 21 penguins a square metre; the jammed huddle broken "every 30–60 s by
  small 5–10 cm steps" that "travel as a directed wave with a speed of ∼12 cm/s through the entire
  huddle"; the steps moving the whole huddle forward; and penguins that "tend to join a huddle at its
  rear (trailing) end and leave it at the front (leading) end". The paper leaves open who starts a
  wave.

## The rules (drawn, after the real behaviour)

- A penguin is in the wind if no one stands upwind of it (the huddle cut in strips a penguin wide
  across the wind; the first met from upwind takes all of it, the next two a little), or partly if
  it stands on the edge with few neighbours. In the wind it gets cold; sheltered it warms. A cold
  penguin on the windward edge walks round the outside (the nearer way) and presses in again on the
  lee side; this turnover is the pattern of the huddling models (e.g. R. Gerum et al., "The origin of
  traveling waves in an emperor penguin huddle", *New Journal of Physics* 15 (2013) 125022, and
  A. Waters, F. Blanchette & A. D. Kim, "Modeling Huddling Penguins", *PLoS ONE* 7 (2012) e50277,
  where the huddle drifts downwind; not fetched for this toy). The rates of cooling and warming, the
  walk's speed and the lean toward the middle are drawn.
- A wave: a penguin takes a 7.5 cm step forward; each neighbour steps after the time a 12 cm/s wave
  takes to reach it, unless it stepped in the last nine seconds. One starts on its own every 30–60 s
  at the huddle's upwind back, and a touch starts one. They face downwind (their backs to it), which
  the paper says is not the rule in light winds; drawn.
- Everything runs four times the real pace.

## The look (drawn)

- The ice (wind-carved sastrugi, drift streaming with the wind, the trodden snow under the huddle),
  the low sun's rose light and blue shade with a little of the aurora's green, the long shadows, the
  frost on the backs of those in the wind, the snow blowing: drawn in `ice.wgsl` and `lib.rs`.
- The sound: below, *The sound*.

## The look: a line-printer film (after the real method; the details drawn)

- **Kitty** (*Koshechka*, Moscow State University's department of educational and scientific
  photography and cinematography, 1968; written by Nikolai Konstantinov, directed by Viktor Minakhin):
  a cat's walk modelled by differential equations and solved on the BESM-4, each frame made by "printing
  onto paper using the alphanumeric printing device ACPU-128" and transferred to film
  (https://en.wikipedia.org/wiki/Kitten_(film)); "printing hundreds of cat shaped numerical patterns on
  paper and photographing them one at a time" (https://www.animatsiya.net/film.php?filmid=617).
- Here (`src/stand.rs`, `src/printer.rs`, `src/printer.wgsl`): the huddle drawn standing, from a camera
  raised over the ice and looking across it low, at 15° (Zitterbart's huddles were filmed from 12 m up and from
  the side; from straight above a huddle at 21 birds a square metre is one dark mass), close enough that
  each bird is a figure many characters tall, as Kitty's cat was: a black back under a light dusting of snow, a black head
  with its gold, the white front where it faces the camera, and a rim of the snow's light that leaves
  paper between it and the birds behind. Read into 128 character places across (the ACPU-128's line), a digit or mark struck at each by how
  dark it is beneath (`tools/toys/printer_glyphs.py` cuts them from
  DejaVu Sans Mono Bold and sorts them by ink); a sheet twelve times a second.
- **Drawn, not sourced:** the type's face and the places' shape (a usual line printer's 10 by 6 to the
  inch, not the ACPU-128's measured), the camera's height and angle, the snow on the backs, the rims, the darkest places struck twice, the drum's characters standing a little
  high or low, the worn ribbon, the paper's colour, each sheet a little askew under the camera.

## The sound: the huddle read as an ANS plate

- *Kitty* had no score of its own: "Wordless except for the credits and the cat exclaiming "Meow!""
  (Animatsiya.net, animatsiya.net/film.php?filmid=617); no soundtrack credit was found in English or
  Russian. So the voice is chosen by place and time, not by the film: Moscow's photoelectric synthesizer of
  those years, which no source ties to Kitty's team.
- The ANS (Wikipedia, *ANS synthesizer*): sound "printed onto five glass discs"; "Each disc has 144
  individual tracks … for a total of 720 microtones"; "1/72 octave (16.67 cents)"; plates "covered in
  non-drying opaque black mastic", the composer "makes marks by scratching through the mastic"; "a vertical
  bank of twenty photocells … twenty amplifiers and bandpass filters"; time runs horizontally and pitch
  vertically "on a logarithmic scale"; housed "above the Scriabin Museum". 120years.net: it "was moved to
  the Scriabin Museum in 1960" and "formed the basis of the USSR's first electronic music studio".
- Here (`src/sound.rs`, `src/plate.rs`): the huddle seen from above is the plate. A reading line sweeps
  across the screen (faster as the wind blows harder) and every penguin under it sounds the pure tone of
  its height on the screen, in seventy-seconds of an octave over three octaves from A2: the packed huddle a
  dense microtonal cloud, its edges thin threads, shifting as the birds peel off and press in. A finger put
  down is a scratch through the mastic, heard at once at its height and again each time the line passes it;
  a call, a short scratch. The wind tilts the filter bank, brighter as it blows. Tones never glide: one
  that moves fades out and in again, as one scratch ends and another begins.
- **Drawn, not sourced:** the pairing itself (an invention by period and place); the range, the line's
  speed and width, the tilt of the filters, every level; at most 32 tones at once (the ANS could sound all
  720).
