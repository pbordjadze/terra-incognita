# Dallol: sources

A working title. Every fact below was read on the page linked beside it (fetched December 3, 2026);
quotations are the page's words. What is invented is said so at the end of each part.

## The place and the phenomenon

- **The paper.** Kotopoulou, Delgado Huertas, Garcia-Ruiz, Dominguez-Vera, Lopez-Garcia, Guerra-Tschuschke and
  Rull, "A Polyextreme Hydrothermal System Controlled by Iron: The Case of Dallol at the Afar Triangle", *ACS
  Earth and Space Chemistry* 3 (2019, online December 6, 2018), 90–99
  ([PMC6380227](https://pmc.ncbi.nlm.nih.gov/articles/PMC6380227/)).
  - The springs: between "105.6 (±0.1) °C and 108.4 (±0.1) °C"; the upper pools 85–71 °C, falling to 32 °C
    downstream. Their pH "0.16 to −0.5 (±0.1)", the lowest measured −1.7.
  - Below sea level: the Danakil depression "120 m below sea level", the dome itself at 60 m below.
  - The forms: "salt chimneys, pillars, terraces, and pools"; pillars "up to 4 m high"; "almost instantaneous
    precipitation of halite" as the brine cools and evaporates; downstream "a series of self-organized halite
    terraces pool the brines". The paper gives no growth rate.
  - The colours: the iron's oxidation changes the precipitates' colour "from white to green, yellow, and
    finally to red"; solids near the springs start white and "turns to yellowish and then to orange and
    brown"; the pools go "from light green to dark brown". "Fe(Tot) is practically ferrous in the spring
    water", oxidising downstream until "completely converted to ferric iron" in the lowest pools; the colours
    come from "the slow oxygen diffusion and progressive oxidation of the dissolved ferrous iron".
  - The gas: from fumaroles and springs, mostly CO2 (70–99%), with H2S, N2 and traces.
  - Change: "Active spring sites go inactive and new springs emerge in new locations in the range of days";
    "Pillars formed by exhausted springs of past hydrothermal activity" stand as relics.
- **Wikipedia** ([Dallol (hydrothermal system)](https://en.wikipedia.org/wiki/Dallol_(hydrothermal_system))): at 14°14′30″N 40°18′00″E;
  "in the Danakil Depression, northeast of the Erta Ale Range in Ethiopia"; springs "hotter than 108 °C";
  "hyper-acidic (pH < 0)"; colours from "the inorganic oxidation of the abundant iron phases"; "Small geysers
  produce cones of salt"; "active springs go inactive and new springs emerge in new places in the range of
  days".
- **The salt caravans.** Afar camel caravans carry salt from the pans near Hamad-Ile to Berahile, "roughly two
  days' camel trek"; the blocks "were once used as a unit of money"
  ([VOA](https://www.voanews.com/a/ethiopia-salt-trade-danakil-depression-afar-mining-extraction-industry/1662972.html)).
- **Going there.** "The drive from Mekele into the Danakil Depression is around 3-4 hours"; "It is essential to
  have an experienced Ethiopian guide"; tours go "accompanied by a military escort"
  ([Brilliant Ethiopia](https://www.brilliant-ethiopia.com/how-to-get-to-the-danakil-depression)). The UK
  advises "against all but essential travel to the rest of Afar"
  ([GOV.UK](https://www.gov.uk/foreign-travel-advice/ethiopia)).

**Invented:** the times. Colours here turn in seconds to minutes and a chimney rises in seconds; at Dallol it
is hours and days. The stages of colour (for the brine green, yellow, ochre, red, brown; for the salt white,
yellow, ochre, red, brown) follow the paper's order, their lengths chosen; each pool shows one colour, its
distance from the nearest spring reaching it: rings round each spring, green, yellow, ochre, red,
spreading out from a new one over about ten seconds; past the rings a pool is dead, brown, ochre or the
near-black of the oldest (the paper gives the order of colours downstream, not rings or their sizes). The field as a grid of cells about half a metre
across, each with its salt's height and the brine on it, the brine running to lower neighbours and pooling
behind rims (a plain shallow-water rule, not the site's hydraulics). A spring's head of about three metres
(pillars are measured to 4 m), its life of a minute or two, its flow, the rule that salt falls out where
brine evaporates and fastest where it runs thin and hot over a lip, and the chimney's egg shape round the
mouth. The pan's layout: pools as a scatter of points with a rim where two meet (a Voronoi pattern, bent a
little), their floors stepping down from the springs, a pool in five run dry, one in twelve far from the springs holding an old mound, the terraces running on
unchanged past the grid's far edge almost to the horizon. A finger's heat, the boil and the geyser (small geysers there are; that a held spring throws its
brine up in a plume is the toy's). The guide and the wet crust breaking under him (the crust is real enough
to be the site's best-known danger; the toy's rule is invented). The caravan's route past the field and the
dawn; the field seen as a low wide pan rather than the dome's whole shape.

## The style: the ZX Spectrum, Sinclair Research, 1982

- **The machine.** "Clive Sinclair introduced the ZX Spectrum into the marketplace in August, 1982"
  ([Science Museum Group, object 1985-195](https://collection.sciencemuseumgroup.org.uk/objects/co62580/sinclair-zx-spectrum-microcomputer-1982-1985)).
- **The screen** ([Wikipedia, ZX Spectrum graphic modes](https://en.wikipedia.org/wiki/ZX_Spectrum_graphic_modes)):
  "The original ZX Spectrum has a screen resolution of 256 × 192 pixels"; "Colour information is overlaid onto
  this as a grid of 8 × 8 pixel regions known as attribute blocks"; PAPER is "applied to all pixels of value 0
  in the cell", INK to those of 1; BRIGHT gives "a total of 15 possible colours (black has no "bright"
  variation)"; "The flashing effect causes the displayed foreground and background colours to alternate every
  0.64 seconds"; "The addresses in the video DRAM are interleaved, which produces an unusual coordinate system
  for the pixel bitmap"; "this limitation of only two colours per attribute block is evident as the unwanted
  effect of attribute clash". The BORDER has no bright.
- **How it is done here.** `screen.rs` keeps the display file in the real one's form, made taller (below):
  bitmap bytes at the ULA's interleaved addresses (`address`, tested against the layout, its first 6144
  bytes exactly the machine's), then the attribute bytes (FLASH, BRIGHT, PAPER, INK). `scene.rs` is the program: twenty-five times a second it writes the whole screen, cell by cell, each
  cell given the two colours most of its pixels want and every other pixel the ink (so a third colour comes
  out in the ink: the clash), and the field's colours are solid, the machine's own: ochre is yellow without
  BRIGHT and brown red without it; only the sky is dithered. The figures are drawn after in ink only (PLOT INK), turning the cells they cross to their
  ink. `ula.wgsl` reads every pixel of the glass out of those bytes by the interleaved address, as the
  ULA did, with FLASH swapping ink and paper every 16 frames of 50 (0.64 s a whole cycle), and the border one
  colour a raster line. A shake loads a SCREEN$: the bitmap arrives byte by byte in the display file's own
  order (the thirds, each character row's top lines first) over the old attributes, then the attributes.
- **Colour values.** 0xD7 for a lit gun and 0xFF bright: an emulator's choice; boards differed.

**Invented:** the screen's height. The machine's picture was 256×192; this one is 256×512, the display
file's layout carried on for eight blocks of 64 lines instead of three, so the picture fills a phone's tall
glass (as tall as it, the sides cropped by up to a twentieth each, as a television's overscan cut the
edges). No Spectrum had such a screen. Also the border's colour per raster line as a phone's tall glass shows it (a television showed
about 48 lines above the picture; the phone shows several hundred, and the frame's 312 lines run on into the
next); the picture at a whole number of glass pixels to a Spectrum pixel only when that
loses little; the border still between loads and split line by line (blue lines thinning into black above
the picture, red lines over black below it), as games split the border with timed OUTs; the loading's length
(under three seconds, not twenty) and its messages ("Program: dallol", "Bytes: dallol"), drawn in letters of
the toy's own, not the ROM's font; the art: the field seen from low down and close in, drawn column by column
near to far as "voxel" landscapes later were (a 1990s way, on faster machines: this program would be slow on
a real Spectrum), each row of the field a constant fraction narrower than the one before (a cheap stand-in
for true perspective that keeps the pan reading flat); rims white lips with grey risers toward you, so the terraces read as steps, chimneys white with
grey flanks away from the sun; the pale salt plain under the horizon; the last stars.

## The sound: the beeper

- **BEEP.** "the ZX Spectrum has a loudspeaker built into it"; "BEEP duration, pitch": "The duration is given
  in seconds," and "the pitch is given in semitones above middle C"; "you can only play one note at a time"
  ([the manual, chapter 19](https://worldofspectrum.org/ZXBasicManual/zxmanchap19.html)).
- **Port 254.** Bits 0–2 set the border's colour and bit 4 drives the speaker
  ([Retro Game Coders](https://docs.retrogamecoders.com/platforms/zx-spectrum/), a secondary source); a
  beeper "cannot run in the background", the CPU toggling it
  ([8bitworkshop](https://8bitworkshop.com/docs/platforms/zx/index.html)).
- **The tape.** The leader's "halfwave length is 2168 T"; the sync "667 and 735 T"; "BIT=0 : about 2046.8 Hz
  (855 T)", "BIT=1 : about 1023.4 Hz (1710 T)"; the loader's border goes RED, then "from CYAN to YELLOW or from
  RED to BLUE" ([the ROM's tape loader, annotated](https://k1.spdns.de/Develop/Projects/zxsp/Info/File%20Formats/tapeloader%20in%20rom.htm)).
  "The border colour is toggled between red and cyan after each edge is found"; in the data "between blue and
  yellow for each edge" ([Hugi 20, How tape loaders work](https://hugi.scene.org/online/coding/hugi%2020%20-%20tadtape.htm)).
- **As built** (`beeper.rs`, `tune.rs`, `tape.rs`): one square wave, one bit, through a small speaker's band
  (no bass, the top rolled off). Every sound is a BEEP of a length and a pitch in whole semitones from middle
  C, a FOR loop of short BEEPs, or the bit flipped at random. The simulation schedules the notes one after
  another, one at a time, quiet ones dropped when the beeper is behind, a finger's cutting what waits; the
  audio thread plays the same notes in the same order. A bubble bursting is one short BEEP, lower when bigger;
  a spring opening a falling loop; a chimney rising a high tick; a held spring a loop climbing as it
  heats, then noise at the boil; a geyser noise and a fall; a spring going dry two low notes; feet clicks; a
  crust breaking a burst of noise. A shake plays the tape: the pilot at 807 Hz, the sync, then the data.

**Invented:** the border striped only while the tape loads, black and still otherwise; and the stripes'
colours, blue and black rather than the loader's red and cyan, blue and yellow, so
that a large area of the glass never changes brightness fast (those pairs would flash, WCAG 2.3.1). The data's
sound drawn as the bit flipped at random about 3000 times a second (the two pulse lengths' mean), not real
bytes. Which sound goes with which event, and every pitch and length.
