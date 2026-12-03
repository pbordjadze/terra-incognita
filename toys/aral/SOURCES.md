# The Aral Sea: sources

A working title. Every fact below was read on the page linked beside it (fetched December 3, 2026); quotations
are the page's words. What is invented is said so at the end of each part.

## The place and the phenomenon

- **The sea in 1960.** "with an area of 68,000 km2 … and a volume of 1,100 km3"; its level "held steady at
  53 m" ([Wikipedia, Aral Sea](https://en.wikipedia.org/wiki/Aral_Sea)). The toy's map holds 68,800 km2 and
  1,230 km3 under 53.4 m (below).
- **Why it went.** "The Aral Sea gets almost all its water from the Amu and Syr rivers … Today heavy irrigation
  for crops such as cotton and rice siphons off much of the two rivers … Evaporation vastly outpaces any
  rainfall, snowmelt or groundwater supply, reducing water volume and raising salinity." "By the late 1980s the
  sea's level had dropped so much that the water had separated into two distinct bodies: the Small Aral (north)
  and the Large Aral (south). By 2007 the south had split into a deep western basin, a shallow eastern basin and
  a small, isolated gulf." Salinity "had risen from 14 to more than 100 grams per liter" in the Large Aral. Canals
  "are simply cuts through sand". The recent inflow of the two rivers is "the recent average of 13 km3"
  (Micklin and Aladin, "Reclaiming the Aral Sea", *Scientific American*, April 2008,
  [copy at the Zoological Institute, St Petersburg](https://www.zin.ru/labs/brackish/pdfs/2008/Reclaming_the_Aral_Sea.pdf)).
  "In 1987, the lake split into two separate bodies of water" (Wikipedia, above).
- **The dike.** "a much heftier, 13-km earthen dike with a gated concrete dam for water discharge, completed in
  November 2005 … The water rose from 40 to 42 meters — the intended design height — in only eight months. Area
  increased by 18 percent, and salinity has dropped steadily, from roughly 20 to about 10 g/l today. Fishers are
  once again catching several species", and an earlier dike's "catastrophic failure in April 1999 destroyed it"
  (Micklin and Aladin, above). Wikipedia's [Dike Kokaral](https://en.wikipedia.org/wiki/Dike_Kokaral) gives
  46°05′48″N 60°47′35″E, 12 km, August 2005, and says the dam raised the sea "to 38 m … from below 30 m"; the two
  sources disagree; the toy follows the scientists (40 to 42 m).
- **The south's end.** "an isolated eastern basin would stabilize at an area of 4,300 square kilometers"; "The
  western basin's fate depends on groundwater inflow … numerous freshwater springs on the western cliffs … the
  basin would settle at about 2,100 km2" (Micklin and Aladin, above). "In 2014, the eastern lobe of the South Aral
  Sea completely disappeared" ([NASA Earth Observatory, World of Change: Shrinking Aral
  Sea](https://science.nasa.gov/earth/earth-observatory/world-of-change/aral-sea)).
- **Moynaq and Aralsk.** Moynaq's fishing boats "lie scattered on the dry dusty land"; the town "now lies 30–90
  kilometres from the shore"; from Aralsk the sea "had receded almost 100 km" and is now "a mere 25 km" away
  (Wikipedia, Aral Sea). Moynaq is "200 km from Nukus" and "has the status of a city-museum"
  ([Uzbekistan's tourism portal](https://uzbekistan.travel/en/i/muynak/)).
- **Dust.** "wind-borne toxic dust that spread quite widely" (Wikipedia, Aral Sea).

**Measured, in the toy:** the ground and the seabed the sea had left by February 2000 (below); the sea's area and
volume at each level from it; the 1960 level; the dike's place and its 42 m; the order of things (the split, the
eastern basin's going, the north held behind the dike).

**Drawn or chosen:** the toy's clock (two years a second; the canals all take their share from the first second,
where in fact irrigation grew through the 1960s to 1980s, so the sea goes faster than it did and the dike, in
2005, comes after the sea has gone); each river carried on across the seabed the sea has left, to the floor of the
basin it feeds, along the ground's fall (the channels across the dried deltas are drawn, not mapped); the rivers' 55 km3 a year before the canals (what 68,000 km2 loses at 0.8 m a year), split Amu 40, Syr 15 and what each canal takes
(all open, the Amu brings about 3 and the Syr 1.5, less than the 13 reported as the recent average, so that the
Small Aral falls to about 35 m, between Wikipedia's "below 30 m" and the scientists' 40 m; a dike holds only what the
river brings, so the north fills behind it once a Syr canal is shut); net evaporation 0.8 m a year; springs set so the basins settle near Micklin and Aladin's 2,100 and 4,300 km2;
the pass the Small Aral spilled over before the dike, 40 m; the salt the fish bear (23 g/L); fish, boats and
ships as signs, at poster scale, not counts (Aralsk's boats float off as soon as the water is back at the harbour,
above 41 m, ahead of the fish); the tide staff by Aralsk (30 to 54 m, marked at the 1960 sea and the dike's 42 m),
which no photograph shows there; where the canals and fields stand along the rivers (cotton along the
Amu in Karakalpakstan, rice along the Syr at Kazaly, both true of the regions, not of these places).

## The data

`tools/toys/aral/build.py` writes `data/aral.png` and `data/aral.json`.

- **Ground:** [AWS Terrain Tiles](https://registry.opendata.aws/terrain-tiles/) (Mapzen's, Terrarium encoding,
  zoom 8), which over the Aral are SRTM's (February 2000). The water of 2000 is flat there: the Large Aral at
  29 m, the Small at 39 m.
- **Under that water** nothing is measured, so the floors are drawn: each basin's falls from its 2000 shore to a
  depth chosen from what is reported (the sea was 69 m deep at most in 1960, in the western trench; the eastern
  basin shallow; the Small Aral a bowl), and the eastern and western basins meet below 29 m only through the
  strait south of the island. Invented, within the reported depths.
- **Basins:** grown from a seed in each by a priority flood over the ground under 53.4 m; the passes between them
  measured from the ground.
- **Rivers:** [Natural Earth](https://www.naturalearthdata.com/) 1:10m river centrelines (public domain).

## The look: *Story of a Crime* (Fyodor Khitruk, Soyuzmultfilm, 1962)

The brief asked first for Uzbekfilm's animation studio (Tashkent, from 1966). What could be fetched of it says
what it made and when, not how its films looked: its first films were puppet films ("In a 6x6 square", "The Magic
Chest", 1966, Petrov and Salimov); "the first hand-drawn film 'The Brave Sparrow'" came in 1969; when celluloid
and paints ran short in the 1980s, "M. Makhmudov managed to create the first film of the shift … 'Khoja
Nasriddin' (1982)", made "with the technology of shifting", i.e. cut-out (Makhmudov, "The role of Russian
animators in the formation of animation art in Uzbekistan", *European Science Review*, 2022,
[CyberLeninka](https://cyberleninka.ru/article/n/the-role-of-russian-animators-in-the-formation-of-animation-art-in-uzbekistan));
"В стране появился станок, который позволил делать мультфильмы марионеточно-перекладным способом. Первой
ласточкой созданной по этой технологии стал «Ходжа Насреддин»"
([Anhor.uz, 2014](https://anhor.uz/culture/uzbekskomu-mulytfilymu-ispolnyaetsya-50-let/)). No description of
those films' look, nor a picture, could be fetched, so the toy takes the brief's fallback, the flat cut-out
tradition it came from, at its source:

- "The director used eccentric shapes and lines, flat perspective and spare movement; … Story of One Crime looked
  like graphic design set in motion" (Anna Fomicheva, [BFI, 2013](https://www.bfi.org.uk/sight-and-sound/news/fyodor-khitruk-1917-2012)).
  "The film is a hybrid of Traditional animation and Cutout animation"; "It was produced by Soyuzmultfilm"; "The
  score is by Andrey Babaev" ([Wikipedia](https://en.wikipedia.org/wiki/The_Story_of_a_Crime)).
- Khitruk's own account ([his memoir *Профессия — аниматор*, excerpt at
  Kinopoisk](https://www.kinopoisk.ru/media/article/2938543/)): Sergei Alimov, still a VGIK student, brought a
  drawing "в современном стиле, очень жестком и остром"; "Здания будто висели в воздухе"; the group's motto was
  "Минимум средств — максимум выразительности"; they cut what the action did not need ("Потом попробовали
  устранить ступени, а с ними и всю лестницу"); a still crowd was glued to a train, which "уезжая, как бы
  слизнул ее с перрона"; and they split the screen to play scenes side by side.

**As built:** every shape is coloured paper cut with scissors, so its edge is a run of short straight cuts (the
pieces, `cut.rs`; the map's three sheets, `map.wgsl`, cut on a lattice of triangles a few points across, the line
within each straight); each piece lies on the one under it and throws a small shadow from the lamps; the sea is
re-cut each drawing, as a replacement cut-out is, the same cut for the same shore; pieces move on twos at 24
exposures a second; the buildings of Moynaq and Aralsk hang in the air over their shadows, after Alimov; the
ships and boats are whole pieces slid and tilted, the minimum of means. Each canal's gate is a red board on a pin, swung
across or back in a quarter of a second, and a shut gate lets a pale tongue of water run down the river to the
sea; the dunes are crescents cut from darker card, in fields; the dust storms are ochre and brown tongues with
their shadows. The print (`print.wgsl`) is a colour print
of the time, its grain new each exposure. **Invented:** the palette (no colour still of the film was fetched), the
map itself (the film has none), the pen marks inked on the sheets, the print's warm fading.

## The sound

- **The kobyz (qobyz):** "made and played in the Republic of Karakalpakstan, an autonomous region of Uzbekistan",
  a "traditional string instrument with an arc shape and two strings made from horsehair", played by "storytellers
  known as 'zhyrau', primarily men, who perform epic tales"; inscribed 2025 as in need of urgent safeguarding
  ([UNESCO](https://ich.unesco.org/en/USL/art-of-crafting-and-playing-kobyz-02329)). Moynaq is in Karakalpakstan.
- **The dombra kuy:** "a short solo composition performed on a traditional pear-shaped, long-necked, two-stringed,
  plucked musical instrument known as a dombra" ([UNESCO](https://ich.unesco.org/en/RL/kazakh-traditional-art-of-dombra-kuy-00996)).
  Aralsk is in Kazakhstan.
- **The medium:** a Soviet animated film of 1962 carried its sound on an optical track: one band, the grain's
  hiss (`toy_kit::voice::optical`).

**As built (`sound.rs`):** the Large Aral is a bowed two-string drone (a sawtooth through two body resonances,
the bow's pressure wavering), as loud and bright as the southern sea is full, a rasp under it as it goes; the
Small Aral is a plucked two-string figure (Karplus–Strong) at a fourth, heard while Aralsk's boats are out, its
pace rising as the north fills; the rivers run as band-passed noise where they still reach the sea; the wind
rises with the bare seabed, gusts with each dust storm; a gate shut is a wooden thud and a high pluck, opened a
dry clack; the dike goes on in thuds and ends on a plucked chord, bursts in a roar; a ship coming to rest groans
(FM, inharmonic), floats off with a ring, rings when knocked; fish dying fall in a short blip, coming back rise.
**Invented:** all of it is drawn from noise, strings and sines; the dombra's figure (D, a fourth over it) is not a
kuy; no recording is used; Babaev's score is not imitated (it could not be heard here).
