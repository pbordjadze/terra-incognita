# La Quebrada: sources

Nothing is loaded at run time: the cliff, the sea, the divers and the crowd are painted from code. What
follows is what the toy follows, where each fact was read (every page fetched on Dec 28, 2026), and what is
drawn or invented.

## The real thing

- Wikipedia, "La Quebrada Cliff Divers" (https://en.wikipedia.org/wiki/La_Quebrada_Cliff_Divers): "diving 30
  or 41 meters (98 or 135 feet) from the cliffs of La Quebrada"; "The depth of water in the "Gulch" can vary
  from 4.8 to 5.8 meters (16 to 19 feet)"; "The width of the channel varies from 12.8 to 14.6 meters (42 to
  48 feet)"; "Timing is crucial for the divers"; "During the night, they often hold torches while diving";
  "it was not until 1934 that the La Quebrada Cliff Divers was formed"; "They perform daily shows for the
  public".
- Wikipedia, "La Quebrada (Acapulco)" (https://en.wikipedia.org/wiki/La_Quebrada_(Acapulco)): two ledges,
  "one that is 40 feet (12 m) high and the top one which is 80 feet (24 m) high"; "At 35 meters (115 ft),
  there is a small platform where the diver takes time to calculate the movement of the waves"; "The divers
  must calculate the right moment to jump to catch an incoming wave and avoid serious injury or death"; "In
  one of the walls of the cliff there is a path and a restaurant where tourists gather to watch".

What the toy takes: the three heights (12, 24 and 35 m, the show climbing them), the gulch deep only while a
wave is in, the diver going before the wave arrives, the torches on the last dive, the crowd on the far
side. The brief's "about 35 m" is the platform's height; the page on the divers gives 30 or 41 m for the
shows, and the two pages disagree on the ledges. The time in the air is Newton's: a small spring up and
gravity, no air drag (from 12 m 1.7 s, 24 m 2.4 s, 35 m 2.8 s); with drag it would be a little longer.

Drawn or invented: the trough's depth (1.8 m; the pages give 4.8 to 5.8 m as the waves come and go, and the
Acapulco page has the early divers going "from up to 45 meters (148 ft) into a pool no more than 4 meters
(13 ft) deep"); the surge's shape and how long the cove stays
full; the swell's timing (sets of three to five big waves four to five seconds apart between lulls of one
or two small ones: real Pacific swell runs longer, but a show had to fit in a minute); where the divers
land; the three grades (white water from 5.15 m, clean from 3.6 m); the rocks either side of the landing
and how high they stand; the fisherman's boat moored where a diver's wave must be when he goes (a
reader's mark, not something the pages say the divers use: they say only that the divers watch the
waves); the white front a surge rolls in with; the paper flags and the sandal on the string; the crowd
in sombreros in front and its shouts; the cutaway, drawn twice as deep as it is so its metres read against the cliff, and
the diver drawn far larger than a man would be on a 35 m cliff (both a cartoon's licence). Nothing in the
toy hurts anyone: a shallow dive ends in the cartoon's bump and stars.

## The look

- Wikipedia, "Mexican animation" (https://en.wikipedia.org/wiki/Mexican_animation): "Salvador Pruneda,
  Bismarck Mier, and Salvador Patiño, founded an animation studio in Mexico City"; "the otolaryngologist
  Alfonso Vergara Andrade founded AVA Studios in Mexico City"; "The first short was Paco Perico en première
  (Paco Perico's Premiere, 1935), a gag film according to the American model"; *Los cinco cabritos* "was
  the first Mexican color animated film, using a bichromic Cinecolor or bicolor" and "was a Mexican version
  of Disney's Three Little Pigs (1933)"; "In 1939, AVA went out of business".
- Wikipedia, "Cinecolor" (https://en.wikipedia.org/wiki/Cinecolor): invented by William Thomas Crespinel in
  1932, used "from 1932 to 1955"; a bipack in the camera, the front film orthochromatic with an orange-red
  dyed face ("The orthochromatic film stock recorded only blue and green"), the panchromatic film behind it
  recording the red; the prints on duplitized film, each side's black-and-white positive toned, one
  blue-green and one red-orange; "From 1932 to 1935, at least 45 cartoons were filmed in Cinecolor"
  (Iwerks' ComiColor, Van Beuren's Rainbow Parade, Fleischer's Poor Cinderella).

As built, in the order the studio's work went:
- **The background** (`bg.wgsl`): painted once for the screen, as a background painter made one board a
  scene: the sky's wash, the sun, the far sea in level strokes with its road of glitter, the gulch's floor
  cut away, the board's tooth under it all.
- **The overlay** (`cliff.wgsl`): the cliff and the near rocks painted on a cel of their own, laid over the
  sea's cels so the swell passes behind the cliff, as studios laid foreground overlays.
- **The cels** (`cel.rs`, `scene.rs`): what moves, inked first (a black outline round every shape) and
  painted flat inside, drawn twelve times a second and each photographed for two frames; the diver in the
  rubber-hose manner of the American cartoons the Mexico City studios followed; water as inked scallops.
- **The camera and the print** (`print.wgsl`): the scene split into the two records the bipack made (the
  blue-green record from the green and blue, the red record from the red), each turned into a positive's
  density and seen through its toner, the red record's side a pixel out of register and softer (printed
  through the base); each emulsion's own grain; the gate's weave, the lamp's flicker, a dust fleck now and
  then. No true blue or green survives: the sea comes out teal, the sky turquoise to peach, as two-colour
  prints did. The paints were chosen for the process, warm and strong, as a two-colour studio had to.

Invented: the drawings themselves (no frame of *Los cinco cabritos* was seen; the look is its process and
its decade's American model, not a copy of the film); the toners' exact colours and densities; the grain,
weave and flicker's sizes; the slant of the cliff's brushwork.

## The sound

- Wikipedia, "Allá en el Rancho Grande" (https://en.wikipedia.org/wiki/All%C3%A1_en_el_Rancho_Grande): "a
  1936 Mexican romantic drama film directed and co-written by Fernando de Fuentes"; its song "sung by Tito
  Guízar"; "The film is considered to be the one that started the Golden Age of Mexican cinema."
- HuffPost, Bob Schulman, on "La Diana Ranchera"
  (https://www.huffpost.com/bob-schulman/la-diana-ranchera-pancho_b_7914474.html): "reveille-like Mexican
  military tunes mixed with traditional folk music", a snare's roll and then the trumpets, trombones and
  tubas, ending in a bullfight's flourish; "You'll hear it now and then at Mexican fiestas, in cantinas, at
  village festivals"; it "most likely comes from the western Mexico state of Sinaloa".

As built (`sound.rs`, live from the show, nothing recorded): a small band of 1936's Mexican cinema on an
optical track (`voice::optical::Track`: the highs cut, the grain's hiss, mono): a vihuela-like strum and a
guitarrón's bass playing a son in six-eight under it all, quieter while a diver waits; a snare's roll while
the reader's diver stands ready; a slide whistle down the length of the drop (the cartoons' sign for it);
the splash and its thump, sized by the depth; two trumpets playing a fanfare in the manner of a diana for
a dive into white water, a step higher for each in a row, and again for a new best show; a strum for clean
water; a wood block, a thud and a jaw harp's boing for the shallows; a bombo's blow at the moment of a white-water entry; the crowd's shouts (many throats as a buzz through two vowel formants: a rising "o-le" for white water, an "ah" for clean, a falling "oof" for the shallows); the surf in the gulch swelling with each surge;
the crowd's murmur and roar; a gust's whoosh as the flags blow off. A touch that sends no one is answered
by a strum.

Drawn: every instrument is a simple model (plucked partials, a few harmonics for a trumpet, filtered
noise); the fanfare's notes and the son's chords are ours, not the traditional diana's or any film's; the
film's own score (*Los cinco cabritos*) was not found.
