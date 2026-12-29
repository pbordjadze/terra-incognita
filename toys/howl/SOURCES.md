# Howl: sources

Howl is the public wolf howl at Algonquin Provincial Park, Ontario, played round one big screen: the
screen is the lake at night, the pack on a granite point, the crowd on the road and the naturalist at the
water's edge; each phone that joins is a wolf. Every page below was fetched on December 28, 2026 and is
quoted from that fetch. What is ours and not from a source is said so under each heading.

## The real thing

- Algonquin Park, "Wolf Howls" (https://algonquinpark.on.ca/visit/programs/wolf-howls.php). The first
  formal public howl was on August 17, 1963, with about 180 vehicles and more than 600 people, and a
  faint reply from one wolf. The howls ran on Thursdays in August from 1969; 2020 and 2021 were
  cancelled, and the programme ended in August 2022. The page lists howl #116 on August 15, 2013 as the
  last one the wolves answered. (Paraphrased from the page's history; the toy says "from 1963 until 2022"
  on its card and keeps the dates out of its play.)
- F. H. Harrington, "Chorus howling by wolves: acoustic structure, pack size and the Beau Geste effect",
  *Bioacoustics* 2 (1989) (abstract,
  https://bioacoustics.info/article/chorus-howling-wolves-acoustic-structure-pack-size-and-beau-geste-effect).
  Choruses lasted about 60 s on average; replies came after about 40 s on average; choruses began simply
  and grew more modulated; pairs could not be told from larger packs by their choruses; and the abstract
  raises the Beau Geste effect (a few voices sounding like many) as a possibility, not a finding.
- F. H. Harrington and L. D. Mech, "Wolf howling and its role in territory maintenance", *Behaviour* 68
  (1979) (USGS record). Packs replied more often at kills, larger packs replied more often, and the alpha
  males approached.
- Passilongo et al. (2010), on wolf howls' structure: fundamentals from about 150 Hz to over 1,000 Hz,
  means between 274 and 908 Hz.
- Wolf communication, Wikipedia (https://en.wikipedia.org/wiki/Wolf_communication), secondary: howls of
  150–780 Hz (citing Mech 1974), and that wolves in a chorus "harmonize rather than chorus on the same
  note" (citing Lopez 1978).
- COSEWIC's assessment of the eastern wolf, the Algonquin wolf: packs of about six, territories of about
  190 km², at least 236 mature individuals.
- Common loon, Wikipedia (https://en.wikipedia.org/wiki/Common_loon), secondary: "A loon's wail … often
  compared to a wolf's howl"; more than half of North America's breeding loons are in Ontario.

How the toy follows these (`pack.rs`, `voice.rs`):

- Each wolf keeps its own note: a wolf of the place slides off a note within 45 cents of another's, and
  voices within 45 cents count as one when the pack's size is heard (`voice::sounds_like`). Each bending
  howl counts 0.8 of a voice more. That is our reading of "harmonize rather than chorus on the same note"
  and of the Beau Geste idea; the 45 cents and the 0.8 are ours.
- The pack across the lake answers what sounds like a big pack, usually with a chorus; a smaller one
  draws a lone wolf, or nothing (`Night::decide`, thresholds 3.6 and 1.8 voices, ours). Larger packs
  answering more, and silence being common, are from Harrington and Mech and the park's record; the
  numbers are not.
- Howls are kept within 190–760 Hz, inside the measured range.
- The answer comes a few seconds after the chorus ends, not after 40 s: compressed for play.
- With the naturalist: alone, or before phones join, a human howls first (rising to its note and over,
  then down) and the place's wolves sing with your finger.

Invented: the night's timings, the 12 drawings a second, the pigments, the ribbons (each howl's pitch
drawn as a line, read like a sonogram's trace, in its wolf's colour), the layout of shore, point and
road.

## The look: Theodore Ushev's encaustic, The Physics of Sorrow (NFB, 2019)

- Cartoon Brew's "How they did it" on the film, and Skwigly's interview with Ushev, in his own words:
  the film was painted in encaustic, hot wax with pigment, on a temperature-controlled "pancake
  electrical plate", with a soft brush, bleached wax and damar gum; the background in gouache and crayon
  covered with heat-resistant palm (carnauba) wax, the top layer beeswax mixed with paraffin, the moving
  figures in low-melt liquid wax with pigments; each image is melted with a heat gun and the next painted
  over it: "You have a drawing, then you completely destroy it", about "six seconds of film per day".
- The NFB's page for the film (https://www.nfb.ca/film/physics-of-sorrow/) and its press kit
  (https://mediaspace.nfb.ca/epk/the-physics-of-sorrow/): director Theodore Ushev, 2019, the NFB in
  Montreal; sound design by Olivier Calvert.

How the toy follows these (`wax.rs` and its shaders):

- The ground is painted once, as gouache and crayon (`ground.wgsl`): sky, hills and spruce, the lake and
  the moon's road, the granite point, the crowd and the naturalist as dark gouache shapes.
- Twelve times a second the wax board is melted (`melt.wgsl`: it runs and blurs a little, about a third
  kept, the ghost of the last drawing showing under the next), then the moving figures are dabbed into it
  stroke by stroke (`dab.wgsl`: a ragged brush with bristle streaks and wax piled at its edges).
- The two are laid together under a palm-wax glaze (`compose.wgsl`): the ground seen diffused through the
  wax, the wax's own relief catching a lamp, and thicker wax covering more. On a phone its words are
  scratched through the wax (sgraffito), from a sheet set in Libertinus (`tools/toys/howl/words.py`).

Invented: the glaze's tint, the lamp, the strokes' shapes and every figure; the wolves, the crowd and the
night are ours, not Ushev's.

## The sound

The film's sound is Olivier Calvert's design; its means are not described in the pages found. Ours is the
night as a sound designer builds it now, every part made live from the simulation (`sound.rs`):

- Each wolf a voice: a sine at its note with a few harmonics and its breath, swelling in, bending as its
  ribbon bends, and fading off its note at the end. The naturalist's is a human voice: a saw through three
  formant filters.
- The lake: a reverb of four combs and two allpasses, and the far shore's echo at 420 ms. Water lapping,
  wind in the pines, a cricket, and now and then a loon's wail.
- A phone sounds only its own wolf (the howl comes out of the phone, so the room is the chorus); when its
  note sits on another wolf's, it beats against that note, and the phone buzzes. The screen sounds the
  world: the lake, the place's wolves, the naturalist and the pack across, never a phone's wolf.

Invented: every voice's recipe, the reverb, the echo time and the ambience.
