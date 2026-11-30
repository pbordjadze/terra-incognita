# Grunion Run: sources

Grunion Run (a working title) is the California grunion's spawning run on Cabrillo Beach, San Pedro, on a
night after the full moon, drawn the way William Kentridge draws his films: one sheet of paper, charcoal,
a little pastel and an eraser. It loads no data: the beach, the fish and the sheet are made by code. All
pages below were fetched on November 30, 2026.

## The phenomenon

California Department of Fish and Wildlife, "The Amazing Grunion"
(https://wildlife.ca.gov/Fishing/Ocean/Grunion/Amazing), quoted:

- "Grunion spawn only on 3 or 4 nights after the highest tide associated with each full or new moon"; runs
  "on the second, third, fourth, and fifth nights following the night of the new or full moon".
- "Grunion spawn only on these higher tides, and after the tide has started to recede." "The time of the
  run will be 30 to 60 minutes past high tide and it will last from 1 to 3 hours."
- "Females ride a far reaching wave onto the beach accompanied by as many as eight males." "If no males
  are present, a female will return to the ocean with the outflowing wave."
- She drills in "vigorously wriggling her tail back and forth", "twists her body and drills herself
  downward until she is buried up to the pectoral fins", "emitting her eggs 2 or 3 inches beneath the
  surface of the sand". "The male (or males) curves around her as he lies on top of the sand, with his
  vent close to or touching her body." "This entire process takes about 30 seconds, but individual fish
  may remain on the beach for several minutes." She "returns to the sea with the next wave to reach her."
- The eggs "will be ready to hatch in about 10 days"; "The baby grunion hatch 2 or 3 minutes after the
  eggs are freed from the sand."
- "Their average length is between 5 and 6 inches." "The spawning season extends from late February or
  early March to August or early September."

California Sea Grant, "Grunion: bridging land and sea"
(https://caseagrant.ucsd.edu/our-work/resources/grunion-bridging-land-and-sea): eggs are laid "in the sand
above the high tide line"; a high tide "washes them to the surface and into seawater, triggering the
embryos inside to hatch"; "With their heads sticking up out of the sand, the females lay their eggs";
"Male grunions then curl around the half-buried females and secrete their milt."

The place: Cabrillo Marine Aquarium, "Meet the Grunion" (https://cma.recreation.parks.lacity.gov/events/meet-grunion):
"Watch the captivating grunion come up on the beach to spawn! … a guided observation at the beach. Cabrillo
Beach closes at midnight." Wikipedia, "Cabrillo Beach": "The outer beach is located on the outside of the
breakwater, which is where one would find the ocean surf"; the bathhouse is on the outer beach. The light
at the end of the San Pedro breakwater, Angels Gate (Los Angeles Harbor Light), flashes green every 15
seconds (Fl G 15s; US Coast Guard light list, as given by Wikipedia's "Los Angeles Harbor Light").

### What the toy does with it

- The tide (`beach.rs`): the night's waves reach highest at the start, just after the high tide, and fall
  through the night (about two minutes here for a run of one to three hours); then the next spring tide
  rises over the night's high water in about twenty seconds (ten days or two weeks, really) and digs the
  eggs out, and ripe eggs hatch. The switch "Spawn after high tide" off makes the tide rise instead, so
  every wave reaches higher than the last and digs out what was just laid: why the real fish wait for the
  ebb.
- The fish (`fish.rs`): each wave brings eight to eighteen, a female with one to four males, or males
  alone; they ride the swash up and are left on the sand as it drains. A female with males beside her drills
  in (2.6 s), tail first, her head out of the sand and sinking to her fins, and lays (8 s: shortened from
  about thirty seconds) while the males lie bent round her; then she wriggles free and goes back with the next wave to reach her. With
  "Males curl round her" off, the females go back with the outflowing water, unlaid. "Full moon" off is the
  same run at the new moon (they run on both); the moon and its road are rubbed out and more stars come.
- Invented: the beach's slope (1 in 14) and the waves' timing and reach; how many fish; that at most three males lie round
  each female (the real number is up to eight; more read as a tangle at phone size); that each spawning
  leaves a hollow that fills in after fourteen seconds; the eggs' "ripe" age (55% of a night); the run
  never ending. Cabrillo's outer beach faces the open sea with the breakwater and Angels Gate to the left
  and the Point Fermin bluff to the right; Catalina's low outline on the horizon is drawn where it would
  plausibly stand, not surveyed. The footprints in the dry sand are the watchers' (the aquarium's guided
  nights), invented. The moon is drawn about five times its size, at 10° up, a little left of
  straight out (a few nights after the full moon it rises in the east-south-east an hour or two after
  sunset). The lighthouse's green flash is drawn as a rubbed-out white flash: the sheet keeps to two
  pastels, as Kentridge's do.

## The style: William Kentridge's drawings for projection

William Kentridge studio, "Drawings for Projection"
(https://www.kentridge.studio/william-kentridge-projects/drawings-for-projection/), quoted:

- "The films of Soho Eckstein and Felix Teitlebaum were all made with the principle of NO SCRIPT, NO
  STORYBOARD."
- "The imperfect erasures of the successive stages of each drawing become a record of the progress of an
  idea and a record of the passage of time. The smudges of erasure thicken time in the film".
- "the crude charcoal and fat erasures that are inevitable when using these materials".
- "the materials (charcoal, one or two pastels, an eraser, and a cloth of chamois leather), and the format
  (film, not 4:3 video) stay the same."
- "a sufficient impetus to put the camera in front of the paper and shoot the first frame".
- *Felix in Exile*, 1994, "35mm film transferred to video, 8 minutes 43 seconds"; "Music Philip Miller,
  String Trio for Felix in Exile (musicians: Peta-Ann Holdcroft, Marjan Vonk-Stirling, Jan Pustejovsky);
  Go Tlapsha Didiba by Motsumi Makhene (sung by Sibongile Khumalo)". The series includes *Tide Table*
  (2003). Its drawings are listed as "Charcoal and pastel on paper", e.g. 120 x 150 cm.

SFMOMA, *Preparing the Flute* (2005), its audio transcript
(https://www.sfmoma.org/artwork/2006.79.A-C): "A drawing is done on a sheet of paper that's on the wall of
a studio and half-way across the studio is the camera." "And I'll draw the first image, and shoot two
frames with the camera, then walk back across the studio to the drawing." "not make a whole new drawing,
but just erase and change the shape of the white line minutely … maybe add some charcoal below."

The Art Story, "William Kentridge": in *Felix in Exile*, "an epic, Biblical flood of blue water drowns
Felix's hotel room"; of a later drawing, "Though mostly monochrome, small touches of blue bleed through";
"Evidence of the erased changes were left behind on the page". Strauss & Co. (lot: "Drawing for 'Felix in
Exile'", 1994, "charcoal and pastel on paper, 118 by 148cm"): "The film concludes with Felix bathing in the
blue pool depicted in this pivotal drawing."

### How the toy makes it (`sheet.rs`, `update.wgsl`, `show.wgsl`)

- One sheet, never cleared: a texture the toy keeps, at half the screen's resolution. The scene is never
  drawn to the screen; only the sheet is.
- Two frames a change: a new exposure every 2/25 s (12.5 a second); between exposures nothing moves.
- At each exposure the drawing as it should now be is made (`scene.wgsl`, then the fish as strokes,
  `draw.rs`), and the hand works the sheet toward it: where it must darken, charcoal is laid on, catching
  the paper's tooth first (a fixed grain of the sheet) and filling over a few exposures; where the drawing
  has grown lighter since the last exposure, the eraser lifts the charcoal, but never all of it (about
  40% stays, varying stroke to stroke) and drags a little of what it lifted round the stroke; everything
  else fades very slowly, as a chamois wipe would. So a fish that moves leaves a grey trail of where it
  was, the foam leaves the lines of past fronts, a moon put out leaves its ghost.
- Light is rubbed out of charcoal, as Kentridge draws it: the moon, its road on the water (glints on the
  swash and on the glassy sand just above it, none on dry sand), the foam, the fish's silver flank, the
  lighthouse's flash.
- The fish are drawn by hand each exposure, never quite the same twice: a soft contour, a grey body, the
  back pressed darker, the silver flank rubbed out; so they boil a little as his figures do. Blue pastel is the water (his *Felix in
  Exile*); the second pastel is gold, for moonlight. Charcoal laid over pastel buries it.
- The sheet is shown as photographed: the paper's colour and tooth at full resolution, charcoal from grey to
  near black, a little fall-off at the corners, and the lamps' small flicker from one exposure to the next.
- Invented: the exact rates (charcoal's take, the eraser's 40%, the fade); the paper's grain; the 25 fps
  base. Kentridge's films shot on 35mm (16mm for the first ones); this is not a film grain filter: no
  grain is added that the paper and the charcoal don't make.

## Paint by Moonlight

The homage is its palette and its one gesture, where the run already does them: the paper is Paint by
Moonlight's (#F4EFE6) and the charcoal its night ink (#141117, with #2A2430 in the greys); the blue pastel is
its midnight pot (#2F3F70) and the moonlight its gold (#C9A24A), gold being only for the moon, its road, the
stars and the sparkles; each female that finishes laying gets the fill moment's two gold sparkles, which
pop and fade, and plucks the next note of a pentatonic tune.

## The sound

`sound.rs`, procedural, in the voice of Kentridge's films and studio. From the studio's page above: Philip
Miller's score for *Felix in Exile* is a string trio. Philip Miller, "Paper Music"
(https://www.philipmiller.co.za/projects/paper-music): "Their artistic partnership dates back to
Kentridge's 1993 film Felix in Exile, part of his celebrated Soho Eckstein series for which Miller wrote
the score"; "a song-and-film cycle; it unites films, mostly animations based on William Kentridge's
charcoal and ink drawings".

- A cello, bowed low (D2) under the sea, swelling as each wave breaks (a filtered sawtooth with a slow
  vibrato).
- Each female that finishes laying plucks the next note of a D major pentatonic tune on the strings
  (Karplus–Strong), Paint by Moonlight's note a fill; eggs hatching, a run of harmonics; eggs dug out too
  soon, one dull, muted low pluck.
- The studio: the charcoal's scratch (grains of band-passed noise) and the eraser's rub (a rubbery
  low-mid noise, back and forth at about seven strokes a second), each as loud as what moved between
  exposures.
- The sea: a low bed always; each break a brushed hiss that swells and dies over a few seconds (a touch
  breaks one at once); the swash rushing up the sand, a band of noise from 800 Hz to 5 kHz; fish slapping the
  sand as they flip.
- Invented: everything is synthesized; the tune, the levels, the cello's pitch. No recording is used.

## Museum card

| what | URL | what it shows | host | fetched |
| --- | --- | --- | --- | --- |
| real | https://wildlife.ca.gov/Fishing/Ocean/Grunion/Amazing | "The Amazing Grunion": the run, the spawning, the eggs, the season | California Department of Fish and Wildlife | 2026-11-30 |
| look | https://www.kentridge.studio/william-kentridge-projects/drawings-for-projection/ | *Drawings for Projection*: the films (with excerpts), their drawings and the artist's notes on charcoal and erasure | William Kentridge studio (the rights holder) | 2026-11-30 |
| sound | https://www.philipmiller.co.za/projects/paper-music | *Paper Music*: Philip Miller's scores for Kentridge's films, from *Felix in Exile* on | Philip Miller (the composer) | 2026-11-30 |

Also fetched, a good second "real" link: Cabrillo Marine Aquarium, "Meet the Grunion",
https://cma.recreation.parks.lacity.gov/events/meet-grunion (the aquarium's guided grunion nights at
Cabrillo Beach). MoMA holds *Felix in Exile* (https://www.moma.org/collection/works/82013), but its page
refused this session's fetch, so it is not used.
