# Meander: sources

What is measured, what is modelled, what is drawn (painting-company row 218).

## Measured (data)

- **The floodplain**: Copernicus Sentinel-2 L2A true colour (TCI, 10 m), tiles 19LFF and 19LGF of
  15 August 2024 (cloud under 0.01 %), read from the AWS open-data bucket `sentinel-cogs` (Element 84's
  earth-search). Licence: Copernicus open data (free, full and open); credit: contains modified Copernicus
  Sentinel data 2024. `tools/toys/meander/build.py` cuts a 22 km square of the Rio Beni's meander belt
  centred near 67.03 W, 12.97 S (Beni department, Bolivia, between Rurrenabaque and Riberalta), turns
  it 29 degrees so the belt runs up the screen (the river flows north: up), and writes
  `toys/meander/data/plain.jpg`. The dark crescents (oxbow lakes), the faint arcs (old scroll bars), the
  forest of the belt and the pastures on the terraces either side are the photograph.
- **Today's river is taken out**: the channel and its bare sand bars (bright, warm pixels joined to the
  long channel) are filled from the forest round them (their low tones blurred in from outside, the
  detail copied from real forest nearby). A faint trace of where it ran is still visible; nothing else in
  the picture is changed beyond a mild contrast lift in the shader.

## Modelled (the science)

- **Bank migration**: A. D. Howard and T. R. Knutson, "Sufficient conditions for river meandering: a
  simulation approach", Water Resources Research 20 (1984), as written in Z. Sylvester, P. Durkin and
  J. A. Covault, "High curvatures drive river meandering", Geology 47 (2019) and their `meanderpy`
  (Apache 2.0; read, not copied): each point of the centreline moves sideways at
  `R1 = omega R0 + gamma * (R0 upstream, weighted by exp(-alpha xi))`, `R0 = kl W C`, with
  meanderpy's omega = -1, gamma = 2.5, kl = 60 m a year, Cf = 0.022. Loops grow, skew and travel
  downstream because of that rule alone. Where two parts of the river far apart along it come within
  1.1 widths of each other, the neck is cut and the loop becomes a lake (the neck cutoff of Camporeale,
  Perona and Ridolfi and every such model).
- **The Beni**: a width of 260 m (its channel is 200-400 m wide in this reach); lateral migration of
  tens of metres a year in its bends, as measured from Landsat (E. Gautier, D. Brunstein, P. Vauchel,
  M. Roulet, O. Fuertes, J. L. Guyot, J. Darozzes and L. Bourrel, "Temporal relations between meander
  deformation, water discharge and sediment fluxes in the floodplain of the Rio Beni (Bolivian Amazonia)",
  Earth Surface Processes and Landforms 32, 2007); the model's rates come out in that range.

## Drawn (not measured)

- The pace: a second is seven years. The depth in the model (16 m, setting alpha and so the loops'
  size) was chosen so the bends are the size of the photograph's old loops at this width; the beginning
  wobble the opening course is given (a few waves of 2-4 km); the finger's push (the channel under a
  fingertip carried along with it, and the bank it pushed eroding up to 3.5 times as fast for a few
  decades: a stand-in for a bank loosened, so the bend made keeps growing); a whisper of random noise on the banks; light smoothing of the line every step; the belt's
  edges (a bank outside the forest belt erodes a quarter as fast, as older cohesive ground does).
- The colours: the water's café-au-lait (a white-water river carrying the Andes' sediment, as the
  photograph shows it), the wet-sand bank, the bare sand of a new point bar greening to cane and back to
  forest over a few hundred years, its scroll-bar ridges (one every seven years or so), a cut lake
  clearing to black water in a few decades, its ends silting shut, then narrowing to marsh and fading.
- The flecks of light riding the current, the ring where a neck breaks, the sound (below, *The sound*)
  and the haptic tap at a cutoff: a way to see and feel the event, not measured things.

## The look: sand on a lightbox, grain by grain (after the real method; the details drawn)

- **Caroline Leaf, *Sand, or Peter and the Wolf*** (Harvard, 1969): "made by pouring sand on a light box
  and manipulating the shapes frame-by-frame", beach sand spread on a lightbox
  (https://en.wikipedia.org/wiki/Caroline_Leaf; 1969 per Annecy's archive).
- **How she worked** (R. H. Blumer, "Caroline Leaf: smiles in the sand", *Cinema Canada*, 1977,
  https://cinemacanada.athabascau.ca/index.php/cinema/article/download/648/720.pdf): "A small square box
  with a one-inch layer of sand is lit from below and filmed from above. When a drawing is made in the
  sand, it shows up as white but by varying the thickness of the sand, all shades of grey are possible.
  At work, Caroline makes her marks on the surface with either her hands or a small tool, photographs two
  frames and then changes the configuration of the sand slightly and takes two more frames … sand
  animation is a question of displacing masses." And Leaf: "In my films the camera is completely static
  and I provide the movement in my drawings"; "I like to work under the camera because accidents happen
  … I stick to my storyboard but go off in all sorts of little directions." From the Harvard Film Archive
  (https://harvardfilmarchive.org/conversations/330): "when I wanted to get rid of something, I just made
  it go back into a pile of sand."
- **Here, the same way** (`src/glass.rs`, `src/board.rs`, `src/sand.rs`, `src/sand.wgsl`): the glass holds
  a count of grains in every cell and no grain is ever made or lost: the picture changes only as grains
  are moved. Each drawing (twelve a second, each shown for two of the film's frames) the storyboard says
  how deep the sand should lie for the floodplain as the river now leaves it (the forest deep, deeper
  where the photograph is darker; lakes swept thin; the channel cleared to a film of grains; a new point
  bar thin; the lines of old banks scratched in, as with a small tool), and the hand moves the sand
  toward it: sand where the river is cutting is carried in a stroke to the nearest place that wants more
  (so a cut bank builds the bar across the channel), else heaped on the bank; a course given up is filled
  from the heaps beside it; and a slope steeper than sand stands at slides; a band of the glass is swept smooth each drawing
  (all of it about once a second), so what an old course leaves fades over a few seconds. Where the sand is already
  deep enough to stop the lamp, a little more or less is left as it lies, as the camera can't see it.
  A finger on the screen ploughs a furrow through the sand, heaped ahead of it, which the hand smooths
  back over the drawings after. The lamp's light through each grain-sized spot of the glass is dimmed by
  the grains that came to rest there; the lamp is hot in the middle of the box; the print is black and
  white, as her film was. The camera never moves.
- **The look before** (a shader that read a colour picture of the floodplain as a depth of sand, `src/plain.wgsl`
  and `src/sand.wgsl` on toy_kit::film) is whole at commit 0e9152f, main before Dec 28, 2026.
- **Drawn, not sourced:** the grains' size and how much light each lets through, the depths, how far a
  stroke reaches and how much it carries, the angle the sand stands at, the pinch sprinkled from (or
  brushed off to) a pile beside the glass where a stretch has nothing beside it to work with, the lamp's
  falloff, the print's tone.

## The sound: the sand, and a voice for each thing

- What the style's film sounded like is not found: Leaf's own account (Harvard Film Archive,
  https://harvardfilmarchive.org/conversations/330) says how it was made ("I discovered that I could put
  sand on a light box, and roughly draw figures in the sand and move them"; "when I wanted to get rid of
  something, I just made it go back into a pile of sand") but nothing of its soundtrack; no fetched page
  names music, narration or Prokofiev.
- So (`src/sound.rs`) the sound is the material's and the fable's convention: the grains ticking and
  hissing on the glass as a finger pushes them, as loud as the grains its furrow moves; and, as the fable gives each
  character an instrument, one voice for each thing here (never Prokofiev's music): the river a reed, each
  stretch under the finger a note rising, a touch by the river a low one; a bend cut off into a lake the
  horns, low, swelling and falling away, while the neck's sand runs back into a pile.
- **Drawn, not sourced:** all of it: the grains' sound, the instruments given to the river and the cut,
  the scale and chords, and every level and length.
