# Terra Incognita: sources

What is measured, what is drawn, and from where. Each toy Terra holds has its own (`toys/<toy>/SOURCES.md`);
inside Terra they are the same toys, unchanged.

## Measured

- **The Earth**: the kit's globe (toy-kit `globe`), the month's ground from NASA's Blue Marble in Terra's
  light key, the sea by depth (GEBCO), the month's sea ice; by night the Black Marble's lights. The month
  is the reader's own (the device's clock).
- **The rivers** (painting-company row 258; off the globe since Nov 13, 2026, their data kept for when they return): HydroSHEDS' HydroRIVERS v1.0, every river reach with at least
  300 km2 upstream, its lines smoothed a little (they trace a 15-second grid) and simplified to about 220 m
  (`tools/toys/terra/rivers.py`, `toys/terra/data/rivers.bin`). Which show is drawn: a river comes in once its
  catchment is large for the scale on screen, so the closer the Earth, the more of them. HydroRIVERS is free for
  non-commercial and commercial use under the HydroSHEDS licence; cite: Lehner, B., Grill, G. (2013): Global river
  hydrography and network routing: baseline data and new approaches to study the world's large river systems.
  Hydrological Processes, 27(15): 2171-2186. Data available at www.hydrosheds.org.
- **The ground round the scenes** (painting-company row 258): Copernicus Sentinel-2 L2A true colour (TCI) from the
  AWS open-data bucket `sentinel-cogs` (found with Element 84's earth-search), 200 km squares at about 100 m a pixel
  round the Rio Beni (Meander) and Ham Wall (Murmuration), and 20 km at 10 m round the
  last (`tools/toys/terra/region.py`, `toys/terra/data/*.jpg`); the scenes' dates from mid-July to mid-September
  2024 (Ham Wall's from April 2023 to September 2024, Britain being seldom clear). Drawn: a later scene matched in
  colour to the one under it; toward a square's edge its broad colour eased into the month's ground; by a dusk, its light put into the night's tones. Licence: Copernicus open data; credit: contains modified Copernicus
  Sentinel data 2023-2024. Meander's own sheet is its own (`toys/meander/SOURCES.md`).
- **The places of the lights**: where each toy opens. Murmuration: Ham
  Wall, Somerset (the toy's `PLACE`). Fireflies:
  Elkmont, Great Smoky Mountains (the toy's `PLACE`, `toys/elkmont/SOURCES.md`). Battle: Cannae, Apulia. Throats: near Los Banos,
  California (the side-blotched lizards' study population, `toys/throats/SOURCES.md`). Meander: the Rio Beni's
  floodplain, Bolivia (the toy's Sentinel-2 scene). Frost: Oymyakon, Yakutia. Pando: the aspen clone by Fish Lake, Utah (the toy's `PLACE`, `toys/pando/SOURCES.md`).

## Drawn

- Every light's likeness of its toy: a small flock,
  a scatter of glows bursting together every few seconds (the fireflies' beat, quickened), an aspen grove's gold crowns with a gust turning them pale, a train of crests, an engraving's two inks closing. They are pictures of the rules, not the
  toys' simulations.
- The flights, the night falling, the crossfades, the Earth mark, the bells; a scene's window onto the toy in its
  light, growing with the zoom, and the Earth falling into that scene's dusk or night as it grows.

## The wings' globes

Each wing of the museum shows the Earth made the way its wing's works were made, and moves each toy's light to
where its label says the work was made: the film, the instrument or machine, the study (`.at` on each
`Exhibit`; `.here()` when the label names nowhere else, and the light stays at the toy's own place). Place is
the Earth above, unchanged. City precision; the places are the labels' own words, not research of ours.

- **Animation: an ink-and-paint cel** (`src/halls/animation.wgsl`). Ron Barbagallo, "A Quantitative Look at
  the 'Cel' Art Created for Walt Disney's Animated Films", *Topics in Photographic Preservation* 6 (1995),
  <https://resources.culturalheritage.org/pmgtopics/1995-volume-six/06_06_Barbagallo.html>: "Drawings are
  traced onto registered sheets of acetate with the use of a 'crow quill' pen"; "Colored 'ink' lines are made
  with the same paint used to make 'opaquing'"; "The 'opaqued' areas, most of which are applied on the reverse
  side, are painted in a heavy coat with a watercolor brush"; the studio's paint "was based on a watercolor
  gouache recipe" of "pigment for color, precipitated chalk and a gum arabic based gum solution";
  "Backgrounds are conceived as pencil layouts and later realized as detailed watercolor paintings."
  Liberties: the pots are our own night palette, not any film's; the line boils because the Earth turns and
  each frame is traced anew on twos; the gate weave, grain and dust are the camera's, drawn.
- **Sound: a 78 rpm record** (`src/halls/sound.wgsl`). One lateral-cut groove spiralling from the north
  pole's label to the south's, swinging where the Earth is land. George Brock-Nannestad on ARSCLIST (2003),
  <https://cool.culturalheritage.org/byform/mailing-lists/arsclist/2003/07/msg00090.html>: "a lateral groove
  of a 78 shellac has varying radii, in later years becoming the straight lines having an included angle of
  ca. 90 degrees between flanks and only a radius at the bottom". Liberties: 190 turns pole to pole, far
  coarser than a real disc so a phone can show them, doubling as you zoom; the strobe dots and the lamp's
  rainbow are the turntable's, drawn.
- **Science: a cyanotype** (`src/halls/science.wgsl`). The Royal Society, "Something old, something blue"
  (2021), <https://royalsociety.org/blog/2021/03/something-old-something-blue/>: "the cyanotype technique
  discovered by Sir John Herschel FRS in 1842; such images are better-known as blueprints"; "he mixed ferric
  ammonium citrate and potassium ferricyanide", "sensitised by the light, created an amazing Prussian blue when
  developed"; Anna Atkins, "born in Tonbridge on 16 March 1799", made her book of British algae the same way.
  Liberties: the Earth is laid on the paper as Atkins laid her algae, land as a frond and the sea a thinner
  film; the brush marks, tide lines and bronzing are a print's, drawn.
- **Games: a marquetry games board** (`src/halls/games.wgsl`). Marquetry is "the art and craft of applying
  pieces of veneer to a structure to form decorative patterns or designs"; two sheets are "temporarily glued
  together and cut with a fine saw", so the pieces fit (Wikipedia, "Marquetry",
  <https://en.wikipedia.org/wiki/Marquetry>). Sand shading, from Paul N. Hasluck's *Cassell's Cyclopaedia of
  Mechanics* (<https://www.chestofbooks.com/crafts/mechanics/Cyclopaedia/Shading-Marqueterie-Inlays.html>):
  "very fine sand is heated in an iron pan placed upon the top of a stove", "the heat being slightly greater
  than can be borne by the fingers, but not so hot as to char the veneers", and "the dark or nearly black tones
  are gained by placing the veneer in the sand at that point." Liberties: the woods are chosen for the ground
  they stand for; the sea is laid as a chessboard of fifteen-degree squares, and the poles as medallions; the
  lights are only the games, at the places their labels say they began.
