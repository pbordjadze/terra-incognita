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
- The answer comes a few seconds after the chorus ends, not after 40 s: compressed for play. While the
  room waits, a wolf of the pack that will answer stirs on the far shore with short yips; when none will
  answer, a loon calls instead. Both ours, so the wait is never dead air.
- As the chorus sounds bigger, wolves of the pack across come out onto the far shore to listen (Harrington
  and Mech: the alpha males approached); a chorus that draws no answer sees them slip back. How many per
  voice is ours.
- The place's wolves howl only with the players: once anyone plays, a place's wolf sings only while a
  player's wolf has sounded in the last 1.5 s, and a round no player howled in draws no answer (the
  opening, before anyone plays, draws a lone wolf); and once anyone plays, the players' own wolves count
  in full toward how big the pack sounds and the place's at half, so it takes held, bent howls, not a
  token touch, to draw the pack. Ours, so that trying beats doing nothing.
- With the naturalist: alone, or before phones join, a human howls first (rising to its note and over,
  then down) and the place's wolves sing with your finger.

Invented: the night's timings, the 12 drawings a second, the pigments, the ribbons (each howl's pitch
drawn as a line, read like a sonogram's trace, in its wolf's colour), the layout of shore, point and
road.

## The look: Theodore Ushev's encaustic, The Physics of Sorrow (NFB, 2019)

Fetched again on December 29, 2026 (round two, after a critic found round one's look a filter: clean
glowing lines on a navy night). Quoted from the fetch, or said to be paraphrased.

- Skwigly's interview with Ushev (https://www.skwigly.co.uk/theodore-ushev-physics-sorrow/), in his
  words: the old encaustic painters "heated beeswax until it turned into a liquid, mixed it with
  pigments, painted on wood while it was still hot"; his rig was "a pancake electrical plate (with
  controllable temperature)", "It's all about the temperature that heats the wax"; "You have a drawing,
  then you completely destroy it so you can create the next "frame."", "The wax melts in its own way, you
  control the movement and let it dry, then melt it again"; "you paint very fast, with a soft brush, with
  different mediums, bleached wax, damar gum"; "experimenting with carnauba palm wax, which raises the
  melting temperature"; "After a few months, I was able to animate six seconds of film per day."
- The NFB's press kit (https://mediaspace.nfb.ca/epk/the-physics-of-sorrow/): "the first fully animated
  film made using the encaustic-painting technique"; Ushev "mixed slightly bleached beeswax with
  pigments. "It was an old recipe that my father gave me""; "He then painted the ingredients onto paper and
  let it dry out. "After that," adds Ushev, "I make it hot so that it becomes liquefied. Then I can change
  the movement and colours. It's very physically demanding. You have to paint very fast because the hot
  wax dries out quite quickly.""; and, of the recipe, "I was then able to paint 50 frames a day, with great
  detail in every image." (The kit's 50 frames a day and Skwigly's six seconds a day disagree; the toy
  claims neither.) Its five production stills, looked at: figures blocked in near-black and umber with
  lights laid in thick cream and Naples yellow, edges dragged dry and broken, hair and folds cut into the
  wax; grounds of warm red, orange and ochre washes seen soft through wax, or near-black scumbled with red.
- Cartoon Brew's "How they did it" (https://www.cartoonbrew.com/shorts/how-they-did-it-inventing-a-new-animation-technique-for-the-physics-of-sorrow-180044.html),
  paraphrased from the fetch (its tool quoted only fragments): he invented "the recipe for the paints,
  the brushes, the hot plate temperature"; industrial paints failed; he imagined changing each image with
  a heat gun, repainting the next and melting it again; the backgrounds in gouache and crayons under
  heat-resistant palm wax, the upper layer beeswax and paraffin, the figures in a liquid wax needing less
  heat, so only the moving figures change; "Stop-motion paintings." Fetched again on December 29, 2026
  (round three), quoted: "I imagined that I could change every image with a hot gun, repaint the next
  one, melt it again"; "decor that doesn't get destroyed when hundreds of frames are animated on top of
  it"; "This is how I was able to change only the moving figures, without any multiple camera shots in
  complex settings."
- Skwigly, fetched again December 29, 2026, for what happens to a frame: "It can become a liquid or a
  paste, depending on what you need"; "You don't have time to attend to details, to fix your mistakes";
  "The wax melts in its own way, you control the movement and let it dry, then melt it again"; "It was
  like memory sculpting."
- POV Magazine, Pat Mullen, September 6, 2019 (https://povmagazine.com/physics-of-sorrow-theodore-ushev/):
  the panels were 30 cm by 42 cm, and "It gave a tonality to the film because you cannot go into
  details." (The article's own words; Ushev's quoted.) James Gurney's post of October 5, 2019 points to
  the NFB's making-of video, not fetched (a video); nothing here is taken from it.

What that says about a frame, which round two's build missed (a critic found its figures crisp, nothing
smearing between frames): the figures are animated on top of the same board, hundreds of frames over
the one decor, by melting the last frame's figures and pushing the melted wax ("you control the
movement") into the next; so each new frame is painted into what the melt left, the old figure's wax
never wholly gone, and nothing is detailed or clean-edged on a panel that small, painted that fast.

How the toy follows these, frame by frame (`wax.rs` and its shaders, `wolf.rs`, `mark.rs`, `scene.rs`):

1. The ground, once (`ground.wgsl`): gouache and crayon in the stills' earths, not blue: an umber-black
   sky warming to Venetian red at the hills, laid in broad flat strokes of a wide brush; the moon cream,
   its glow ochre; crayon dragged over it; the lake the sky mirrored in level strokes; the granite point
   umber with ochre crayon where the moon catches it; a low spit of the far shore on the right, where the
   pack across comes out; the near shore granite boulders and reeds, the naturalist on a rock and a few
   of the crowd sunk behind the boulders by them (the rest of the crowd is the room).
2. The palm wax over it (`compose.wgsl`): the ground seen diffused and warmed through a milky coat with
   its brush's ridges.
3. Twelve times a second, the heat gun (`melt.wgsl`): the last frame's figures pushed along a steady,
   swirling air and spread; their thick body mostly lifted (it runs off with the gun), and the thin film
   it leaves sunk into the palm wax as a stain that fades over a second or two, drifting on, so every
   figure bleeds into the ground behind it, a raised head that drops leaves its ghost a moment, and a
   howl's line, no longer repainted, melts away slowly; harder over the frame where the answer comes.
4. The figures painted into it fast (`dab.wgsl`), each stroke's edge feathered as hot wax spreads where
   it lands (no detail finer than a panel of 30 by 42 cm allows): each wolf blocked in dark with a loaded soft brush, the
   half-light scumbled dry over it, the moonlight laid last in thick cream (strokes with ragged ends where
   the wax set, piled edges and a dry brush skipping the tooth), then
5. scraped (`dab.wgsl` drawn as an eraser): the ruff's and flank's fur, a howling wolf's open jaw, and
   each player's number cut through its daub of pigment.
6. The camera's look (`compose.wgsl`): the wax's thickness as relief under a copy stand's lamp, the
   figures' wax still liquid as the frame is shot, so their edges stir a pixel or two from frame to frame.

Invented: the night's palette mapped onto the stills' (the film has no such scene), the glaze's tint, the
lamp, the heat gun's air, every stroke's shape and every figure; the wolves, the crowd, the howls'
ribbons (each howl's pitch drawn as a line, read like a sonogram's trace) and the players' marks are
ours, not Ushev's.

## The sound

The film's sound is Olivier Calvert's design; its means are not described in the pages found. Ours is the
night as a sound designer builds it now, every part made live from the simulation (`sound.rs`):

- Each wolf a voice: a sine at its note with a few harmonics and its breath, swelling in, bending as its
  ribbon bends, and fading off its note at the end. The naturalist's is a human voice: a saw through three
  formant filters.
- The lake: a reverb of four combs and two allpasses, and the far shore's echo at 420 ms, going round
  again fainter and darker each time, as a still lake's echo rolls. Water lapping,
  wind in the pines, a cricket, and now and then a loon's wail.
- A phone sounds only its own wolf (the howl comes out of the phone, so the room is the chorus); when its
  note sits on another wolf's, it beats against that note, and the phone buzzes. The screen sounds the
  world: the lake, the place's wolves, the naturalist and the pack across (nearer and louder now), and
  of the phones' wolves only the lake's echo, darkened and 420 ms late off the far shore, never the howl
  itself. The far wolves' yips before an answer are short, high howls of the same voice.

Invented: every voice's recipe, the reverb, the echo time and the ambience.
