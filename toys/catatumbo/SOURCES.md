# Catatumbo: sources

What is real and what is drawn. The sources were found by web search on Nov 13, 2026 and are cited as
those results gave them. Catatumbo loads no data: the lake, the storm and its sound are made by code.

## Real

- **The place and its storm.** Lake Maracaibo, Venezuela, where the Catatumbo river meets it, is the
  densest lightning on Earth: 232.52 flashes per km² a year (Albrecht et al., *Bulletin of the American
  Meteorological Society*, 2016, as reported at
  https://www.smithsonianmag.com/smart-news/researchers-announce-worlds-new-lightning-hot-spot-180958994/),
  its storms coming on about 297 nights a year (the same team's figure, as quoted in the results; older
  counts are lower, see https://en.wikipedia.org/wiki/Catatumbo_lightning).
- **How the channel grows.** Niemeyer, L., Pietronero, L. & Wiesmann, H. J. (1984). Fractal dimension of
  dielectric breakdown. *Physical Review Letters* 52(12), 1033–1036. doi:10.1103/PhysRevLett.52.1033. The
  "simplest nontrivial stochastic model for dielectric breakdown": the potential between the electrodes
  obeys Laplace's equation, and a cell beside the discharge breaks down with a chance of the local field
  to a power η (https://en.wikipedia.org/wiki/Dielectric_breakdown_model). `bolt.rs` is that model, η = 1.9.
- **The thunder.** Sound in air at about 343 m/s; each piece of the channel heard after its own distance,
  the near pieces first, so a stroke's thunder rolls for as long as its channel is deep.
- **A held finger strikes again.** A flash is several return strokes down the same channel.

## Drawn

The shore and its stilt-house lamps, the cloud, the colours, the eye's 60 m height over the water and
the lens. The leader is slowed (a real one takes hundredths of a second) so it can be seen. The air's
damping of the thunder's highs is a filter by distance, not a measured curve.

## The look: an oscilloscope film, made as Bute made hers

- **Mary Ellen Bute, *Abstronic*** (New York, 1952, colour, 7 minutes; with Ted Nemeth;
  https://en.wikipedia.org/wiki/Mary_Ellen_Bute). From the Center for Visual Music
  (https://www.centerforvisualmusic.org/ButePhotography.htm): her oscilloscope "a Precision Series
  ES-500A", its controls "intensity, focus, vertical and horizonal centering and gain, sweep selection and
  synchronization"; its images "captured on film and then optically printed with other images and color
  filters"; "calligraphic", not raster; the Bute–Nemeth negatives' "ovoid mesh" that "resembles the
  plotted results of Lissajous maths". In her words (*Films in Review*, 1954, quoted there): "By turning
  knobs and switches on a control board I can 'draw' with a beam of light … By changing and controlling the
  electrical inputs in the 'scope an infinite variety of forms can be made to move in pre-determined time
  rhythms, and be combined or altered at will."
- Here (`src/scope.rs`) nothing is traced from a picture: each part is a recording of a beam driven by
  signals, printed through its own filter. The lake: the sweep mode, the beam crossing at a steady rate with
  the storm's own sound as its vertical input (the rain, and each crack of thunder as `sound.rs` plays it),
  thirteen sweeps at their own centering and gain for the water's perspective, the phosphor fading behind
  the beam's head. The cloud deck: Lissajous figures, two oscillators near a whole-number ratio with one
  phase walking so each figure turns, a third swelling their gain into nested shells, turned up by the
  flashes inside the deck. The bolts: the beam led down the channel. Every stroke's light is the beam's
  dwell (slower, brighter). Twenty-four frames a second.
- **Drawn, not sourced:** which signals, their frequencies and ratios, the sweep's speed and the phosphor's
  persistence, the filters' colours, the halation round the trace. Bute's own signals for *Abstronic* were
  not found; the film itself was not seen.

## The sound: the beam's inputs, heard

- ***Abstronic*'s music** was two existing pieces: "music by Aaron Copland's Hoe Down and Don Gillis's Ranch
  House Party" (https://www.em-arts.org/en/node/53; Canyon Cinema lists "Music: Don Gillis and Aaron
  Copland", https://canyoncinema.com/catalog/film/?i=5183). Neither is used here.
- **Her figures were driven by sound.** The Center for Visual Music
  (https://www.centerforvisualmusic.org/ButePhotography.htm): the patterns were "produced by audio stimuli";
  in her words, "By careful conscious repetition and experiment, I have accumulated a 'repertoire' of
  forms."
- Here (`src/sound.rs`) the direction is turned round: what is heard is what drives the beam. The cloud
  deck's eight Lissajous figures are eight oscillator pairs at the figures' own ratios over an A
  (55 Hz), X in the left ear and Y in the right, swelling as the deck flickers and flashes; each stroke's
  channel, as the beam traces it, is played as an X–Y signal going down and back up; the thunder and rain
  under them are the storm's (and the lake's vertical input, `scope.rs`).
- **Drawn, not sourced:** treating a figure's X and Y as stereo, the base pitch, the trace's rate and decay,
  the loudness of each part. Bute's own signals were not found and the film was not heard.
