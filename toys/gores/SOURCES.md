# Gores: sources

Gores (a working title) is the Earth's skin as a globe maker's paper: printed flat as twelve gores, pasted
on a ball, peeled off and pulled flat into Mercator's map of 1569. Drawn as Mercator's own globe gores of
1541 were made. Every page below was fetched on December 3, 2026; quotes are from those pages.

## The real thing

- **Wikipedia, *Theorema Egregium*** (https://en.wikipedia.org/wiki/Theorema_Egregium): "proved by Carl
  Friedrich Gauss in 1827"; "A consequence of the Theorema Egregium is that the Earth cannot be displayed on
  a map without distortion"; "the surface of a sphere cannot be unfolded onto a flat plane without
  distorting the distances."
- **Wikipedia, *Mercator 1569 world map*** (https://en.wikipedia.org/wiki/Mercator_1569_world_map): titled
  "Nova et Aucta Orbis Terrae Descriptio ad Usum Navigantium Emendate Accommodata"; "constant bearing sailing
  courses on the sphere (rhumb lines) are mapped to straight lines on the plane map"; Mercator's own words,
  "We have progressively increased the degrees of latitude towards each pole".
- **Wikipedia, *Tissot's indicatrix*** (https://en.wikipedia.org/wiki/Tissot%27s_indicatrix): "presented by
  French mathematician Nicolas Auguste Tissot in 1859 and 1871"; "a circle of infinitesimal radius ... onto a
  map"; "Tissot proved that the resulting diagram is an ellipse". The toy's equal circles are such circles
  drawn large (7.5° of arc), one every thirty degrees, as cartographers draw them to show a map's
  distortion; they are a later instrument than the gores, kept as a switch.
- **Areas**: Greenland 2,166,086 km² (Wikipedia, *Greenland*), Africa 30,370,000 km² (Wikipedia, *Africa*):
  Africa is about fourteen times Greenland, which on Mercator's map at 72° north is drawn about ten times
  its area (sec² 72° ≈ 10.5; skin.rs's test).

The geometry (skin.rs) is exact: a gore's row at latitude φ keeps its true width (cos φ of the equator's);
closing the gaps stretches it by sec φ; Mercator's rows lie at ln tan(π/4 + φ/2), whose slope is sec φ,
so the stretch is the same both ways and shapes keep true. His map stops short of the poles (85° here).

## The look: Mercator's globe, Leuven, 1541

- **Royal Museums Greenwich, GLB0096** (https://www.rmg.co.uk/collections/objects/rmgc-object-19783):
  "Terrestrial table globe", Mercator, "Date made: 1541"; "Geographical details on the sphere include
  loxodromes for 32 compass points"; materials include "Copper plate engraved".
- **History of Science Museum, Oxford** (https://www.mhs.ox.ac.uk/exhibits/the-renaissance-in-astronomy/objects/17-globes-mercator-1541and1551/):
  "the paper 'gores' applied to the sphere were printed from a copper plate, not a wooden block";
  "Mercator had learnt the trade in Gemma's Louvain workshop"; "Original with Mercator, however, are
  'loxodromes' or 'rhumb lines'".

What the toy draws in that manner (engrave.wgsl), and what it invents: every mark is a line cut in the
plate's own coordinates (ruled sea, ripples following the coast, hatched hills from the hillshade, dotted
borders, the graticule, the gore's neat line), printed in black on laid paper and washed by country, as
hand-coloured prints of the time were. The ripples' spacing, the washes' colours and the hatching's angle
are ours. The coasts and borders are today's (Natural Earth, Globe/), not Mercator's 1541 geography: the
toy is about the paper's stretch, and today's coast is what a reader will compare with a wall map. The
compass lines spring from three roses we placed; Mercator's globe has thirty-two points' worth, as do ours.
The brass arms are ours, after the instrument makers' brass of the time; the twelve gores are the usual
count (the Greenwich record doesn't count them).

## The sound

- **Wikipedia, *Petrus Phalesius the Elder*** (https://en.wikipedia.org/wiki/Pierre_Phal%C3%A8se):
  "Phalesius started a bookseller business in 1545 and soon set up a publishing house"; "Des chansons
  reduictz en tabulature de lut a deux, trois et quatre parties" (Leuven, 1547); "Phalesius put out a number
  of lute publications during the early years of his activity."

Attested: lute music printed in Leuven in Mercator's years there. Drawn: the instruments are synthesised
(a Karplus–Strong lute in the Dorian mode, viols as a sawtooth, which is the motion of a bowed string, through
two body resonances), and the pitch rising with the paper's strain is physics borrowed for the toy (a
string's pitch goes with the square root of its tension), not a period practice. The paper's rustle, crackle,
tear and slap are noise shaped by the sheet's motion.

## The place

- **Duisburg, Kultur- und Stadthistorisches Museum** (https://www.duisburg.de/microsites/visit_duisburg/discover_the_city/museums/kultur-und-stadthistorisches-museum):
  "the 'Mercator Treasure Chamber', which received an impressive redesign in 2012"; "It is home to the
  Mercator collection"; "Johannes-Corputius-Platz 1 47051 Duisburg". The light is at the museum
  (6.762 E, 51.434 N, approximate). Mercator lived and worked in Duisburg from 1552 (not quoted from a
  fetched page; the 1569 map's place of making was not in the part of its article that was read).

## Data

The plate (`toys/gores/data/plate.png`: the coast's and borders' distances and the hillshade) and the
countries (`countries.png`) are the repository's Globe/ data (built by tools/globe/build.py from Natural
Earth and NASA data; see its docstring), halved to 2048 x 1024 by tools/toys/gores/build.py. Nothing else
is loaded.
