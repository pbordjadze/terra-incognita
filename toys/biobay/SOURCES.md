# Mosquito Bay: sources

What the toy follows and what it draws. It loads no data: the water, its light, the roots and the frogs are
made by code (src/bay.rs, src/bay.wgsl, src/sound.rs).

## The place

- **Puerto Mosquito, Vieques, Puerto Rico** (18.098° N, 65.443° W), a shallow mangrove bay with a narrow mouth
  on the island's south coast, counted among the brightest bioluminescent bays in the world. Its light is
  mostly the dinoflagellate *Pyrodinium bahamense*; the bay's narrow mouth and the red mangroves
  (*Rhizophora mangle*) round it keep the water calm and rich enough for them to stay thick in it.
  (Wikipedia, "Mosquito Bay" and "Pyrodinium bahamense".)

## The rules it follows

- **Only stirring makes light.** A dinoflagellate flashes when the water around it is deformed: a paddle,
  a swimmer, a fish or a raindrop bends the water, and the cells in that bent water flash for a fraction
  of a second. Still water is dark. `bay.rs`: each cell's light comes from its stirring, which settles in
  about a second and spreads a little into the water around it.
- **A flash tires them.** Flashing uses up the chemical that makes the light (luciferin), which the cells
  make again over hours (in the day, by photosynthesis). Stirred again and again, the same water gives a
  weaker light. `bay.rs` spends a cell's charge as it lights and gives it back slowly (a time constant of
  22 s, much quicker than the real hours, so the toy can be played with); the second switch turns this off.
- **The moon drowns it.** The light is faint; the bay's tours run on dark nights, because under a bright
  moon the glow is hard to see. The first switch puts the moon up: the water takes its glints, and the
  blue light all but disappears.
- **Fish light their own way.** Fish in the bay show as streaks of light, and they dart from a hand put in the
  water; the third switch takes them (and the fry) out.

## Drawn (not measured)

- Every number the rules above don't give: how bright, how wide a finger's stirring is (2.2 cm), how fast the
  stirring settles and the light dies (1.3 s, 0.45 s), the fish's sizes, speeds and darts, the fry's sparks,
  the rain's shower (a shake), the haze and the single cells' sparks.
- **The look**: no longer Paint by Moonlight's night paper (the toy's first look, until November 30, 2026);
  now Oskar Fischinger's Lumigraph, below.
- **The sound**: no longer the place's water, splashes and coquí frogs (until November 30, 2026); now
  Fischinger's Ornament Sound, at the end.

## The style: Oskar Fischinger's Lumigraph (Los Angeles, 1950)

Followed from Fischinger's patent, US 2,707,103, "Device for producing light effects" (filed 1 September
1950, granted 26 April 1955; text on Google Patents, drawings via the Center for Visual Music), and the
Center for Visual Music's Lumigraph page (centerforvisualmusic.org/Fischinger/Lumigraph.htm), which
quotes William Moritz.

- **The skin** (`skin.rs`): "a taut, flexible element … preferably of rubber", stretched in a frame. The
  patent's performer pushes it from behind with hands, elbows or tools, making "protuberances" that "form
  cone-like reflecting surfaces". Here the bay's light is the hand: each cell's flash pushes the skin
  forward, and the skin, solved as an elastic sheet held at the frame, carries the push out into a cone.
  How hard light pushes and how stiff the rubber is are drawn, not measured.
- **The beams**: "a source of light … adapted to project rays through a narrow slit … substantially
  parallel with the plane of the membrane, or only at a slight angle thereto", one in each of four
  enclosures along the frame's four sides. "Light touches skin only if pushed forwards into the light"
  (the patent's Fig. 6). A bump catches each beam on the side facing that slit; a bump nearer the slit
  shadows the skin behind it (a sweep in from each edge); a lamp's light is brighter near its own edge.
- **The colour wheels**: one in each enclosure, its filter areas "arranged at different radial distances
  from the axis of the wheel to produce thin, superposed layers of light of different colors close to the
  plane surface", so "the heights of the protuberances determine the variety and number of colors cast
  upon them". Four layers here, four filters a wheel (the CVM's photograph shows "4 basic colors"); the
  colours themselves (a deep blue, a cyan, a violet, a sea green) are chosen for the bay. CVM: two players
  were needed, one at the skin and one pulling "color control ropes" that moved the wheels; here a new touch
  pulls the next wheel one filter round, and left alone one is pulled every seven seconds.
- **The room**: "In a darkened room (with a black background) you can not see anything except when
  something moves into the thin 'sheet' of light" (Moritz, quoted by CVM). The moon switch brings the house
  lights up: the grey rubber shows and the beams wash out, as the moon drowns the bay's glow.
- **The crystals**: the skin's paint "may include fine reflecting crystals": sparse glints fixed to the
  rubber, showing only where a beam falls.
- Invented: everything the sources don't give, above all the four filters' colours, the layers' depths, the
  beams' slope, and how long a wheel takes to turn. No film of Oskar's own performances exists (CVM); the
  look was not matched to Elfriede Fischinger's later 16mm films, which were not seen.

## The sound: Fischinger's Ornament Sound (Berlin, c. 1932)

The Lumigraph made light only, to records ("Music from LP records was used, there is no keyboard", CVM,
centerforvisualmusic.org/Fischinger/Lumigraph.htm), so the sound comes from Fischinger's own drawn sound,
the closest thing in his work to the instrument's way of making a picture by hand.

- His essay "Klingende Ornamente" (*Deutsche Allgemeine Zeitung*, 28 July 1932, as given by CVM,
  centerforvisualmusic.org/Fischinger/SoundOrnaments.htm): "These ornaments are drawn music -- they are
  sound"; "flat and shallow figures produce soft or distant-sounding tones, while moderate triangulation
  give an ordinary volume"; "sharply-pointed shapes with deep troughs create the loudest volume"; "Shades of
  grey can also play a significant role"; the artist would "utilize several 3mm soundtracks running
  parallel to each other", "Each track would produce a different, well-defined sound".
- How they were made: "Fischinger cut out templates for each design, then photographed them one frame at a
  time", played back "at 24fps" (Light Cone, lightcone.org/en/film-499-ornament-sound); "The identical
  patterns are generating both the picture and the soundtrack" (em-arts, em-arts.org/en/node/587).
- Here (`src/sound.rs`): four parallel tracks, one for each quarter of the bay. Each track's ornament is a
  cut template (a round lid, a triangle, a block, a tooth), the one its quarter's colour wheel has turned
  to, crossed with the next while the wheel turns; it is drawn deep where that quarter's light is strong,
  shallow where faint, and pointed by its brightest cell, after his rules; its repeat, so its pitch, is
  where the light stands, higher up the screen higher. Every ornament is redrawn only once a frame, at
  24 frames a second, and read through an optical slit with the grain's hiss (`toy_kit::voice::optical`).
  A finger going in stamps a lid at once; a shower drop is a single frame's tooth; a fish's dart two frames
  of block.
- **Drawn, not sourced:** the four templates, the scale (a minor pentatonic over D3), how light becomes
  depth, sharpness and pitch, the loudness of each. Fischinger's own templates were not seen, and the film
  was not heard.
