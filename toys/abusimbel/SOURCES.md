# Abu Simbel: sources

Every fact below was read on a page fetched on 3 December 2026; quotations are from those pages. What is
ours (invented, chosen or rounded) says so.

## The real thing

- **The dates, the light, Ptah.** Wikipedia, *Abu Simbel* (https://en.wikipedia.org/wiki/Abu_Simbel): "the
  axis of the temple was positioned by the ancient Egyptian architects in such a way that on October 22
  and February 22 … the statues of Ramesses, Amun, and Ra-Horakhty were illuminated by the sun's rays,
  while that of Ptah was not"; Ptah is "a god connected with the realm of the dead, who always remained in
  the dark"; the sanctuary is "63.1 metres inside"; the temple was "cut into 1,036 blocks" and lifted
  "vertically 65 m (213 ft) higher for the Great Temple"; "the current alignment may not be as precise as
  the original one"; the site is at 22°20′13″N 31°37′32″E.
- **About 60 m, about 20 minutes, the crowd and its music.** CP24 / Associated Press, 22 October 2026
  (https://www.cp24.com/news/world/2026/10/22/twice-a-year-a-golden-sunbeam-illuminates-a-3000-year-old-egyptian-temple/):
  "lit by a beam of sunlight that travelled about 60 metres (200 feet) into the temple"; "The illumination
  … lasts about 20 minutes"; "Hundreds of tourists from around the world and locals gathered at dawn";
  "the percussion of the tabla and the distinct sound of mizmars". Daily News Egypt, 26 February 2014
  (https://www.dailynewsegypt.com/2014/02/26/abu-simbels-sun-festival): "the rays illuminate the statues
  at the back wall only, except for Ptah"; "Around 1000 people gathered"; "Traditional Nubian music was
  performed by folkloric dance and music troupes". The National, 22 February 2022: "about 20 minutes".
- **The day the dates moved.** Many travel and news pages say the alignment fell on the 21st before the
  temple was moved and on the 22nd since. No page that says so could be fetched (several refused); the
  toy says only "near 22 February and 22 October" and does not model the shift. Wikipedia's caution above
  is the one fetched statement on the move's effect.

### What the toy computes, and what is ours

- The sun: its declination by the plain cosine model and its bearing at a given height for Abu Simbel's
  latitude (spherical astronomy, `sun.rs`). The festival dates are the two days on either side of the
  winter solstice with nearly the same declination, which is why there are two.
- The temple's rooms (`sun::ROOMS`): the order (façade doorway, great hall, doorway, second hall, doorway,
  vestibule, passage, sanctuary, its back wall 60 m in) follows the published plans; every width and
  height is **ours**, rounded, and the inner doorways were sized so that the computed light does what the
  sources say it does: on 22 February the first sun falls on Amun and moves across Ramesses to
  Re-Horakhty as it climbs, Ptah stays dark, and it is over by about 3° of sun height. The axis's bearing
  (101.6°) is **ours**, chosen for the same reason. The tests (`cargo test -p abusimbel --lib`) hold the
  story: three gods lit and Ptah not on both dates, and three weeks off, nothing reaches the gods.
  A few days off the light can fall on Ptah in this model; nothing fetched says whether it does in the
  real temple.
- Time runs at about a second for each minute of real morning (the sun climbs 0.24° a second); a morning
  takes 15.5 s and repeats, alternating the two festivals.
- The crowd's shadows on the gods are computed from their raised phones, and the sun on their backs from
  where each stands in the beam; the people, their number and where they stand (to the sides, the middle
  left to the light) are **ours**.
- The gods opening their eyes when the sun reaches their faces, and dancing to the darbuka while it is on
  them, is **ours**: a cartoon's take, not a claim. Ptah's stay shut. A morning takes 13.2 s.
- The view out of the temple each morning opens on (`outward.rs`): the rooms down the axis are `sun::ROOMS`
  and the sun's place in the doorway is its bearing off the axis; the sun is drawn three times its size and
  a degree higher than it stands, with a face, and its light is shown reaching in along the floor over the
  shot's two seconds (light arrives at once; the cartoon lets you watch it come). All of that is **ours**.
  The great hall's eight standing kings are after the plans; the far hills and the lake are drawn plain.
- The winged sun disc carved on the back wall over the gods is **ours**: a common motif of Egyptian temples,
  not a claim about this wall.

## The look: the Frenkel brothers' Mish-Mish Effendi (Cairo, 1936)

- Milton Knight, *Mish Mish and More: The Frenkel Brothers*, Cartoon Research, 17 June 2025
  (https://cartoonresearch.com/index.php/mish-mish-and-more-the-frenkel-brothers/): they "constructed their
  own camera stand courtesy of guesswork"; "Cels were painted and scrubbed"; Mish-Mish "had no formal
  character design", his proportions moving from "rubberhose" caricature to realistic; the brothers
  "planted" a fez "on the head of MISH MISH EFFENDI"; much of their animation was traced from Van Beuren,
  Fleischer, Iwerks and Disney cartoons, their model for the character Van Beuren's Tom.
- HSJE, *"Mickey Mouse" got an Egyptian brother* (https://hsje.org/Arts/MishMish/mishmish.html): Mish-Mish
  "arose from David's pencil in 1935" "in a flat in Cairo"; visitors could not tell "whether they were in a
  joinery or in a studio"; "no one knows anything about making films. So they just had to re-invent the
  technique"; Shlomo built "a shooting camera, an editing and mixing table" and did "photography,
  developing, synchronization"; "the silver nitrate film has fortunately been restored".
- Middle East Eye, *Nation-building animation* (https://www.middleeasteye.net/discover/arab-cartoons-history-nation-building-animation):
  "Frenkel Pictures debuted the suit-clad, fez-wearing Mish Mish Effendi in a four-minute episode in
  February 1936"; the brothers ran a furniture business and worked on the films after hours.
- Torino Film Festival, *Mafish Faida* (https://www.torinofilmfest.org/en/19-torino-film-festival/film/mafish-faida/249/):
  8'30", directed by Harry, Salomon and David Frenkel; the films "were re-discovered in 1995, have been
  restored and presented in various festivals".
- Wikipedia, *Frenkel brothers* (https://en.wikipedia.org/wiki/Frenkel_brothers): the filmography.

### How it is made here (`temple.rs`, `gods.rs`, `crowd.rs`, `light.rs`, `camera.wgsl`)

- A background painted once in flat horizontal gouache strokes, each a shade off the last: the passage,
  its reliefs, the sanctuary, the gods. Cels over it, inked in black and painted in flat tones: the crowd,
  the gods' eyes (round, black pupils with a wedge cut out, the pie-cut eye of the Fleischer and Van
  Beuren cartoons the brothers learned from). Twelve drawings a second, each photographed twice.
- The cels sit a pixel or two differently on the background from drawing to drawing, and the whole set-up
  on the stand: a home-built stand without precise pegs (the stand is attested; how loose it was is ours).
- The sunlight is a second exposure through a matte (a burn-in), the glow in the air a stack of gauze
  slices with brighter streaks of dust in it, drawn along the light so they all run to one vanishing point,
  and motes turning where the sun reaches them. That 1930s studios lit beams this way is general practice;
  **no source fetched says how the Frenkels did light**, so this is ours, in the period's means.
- Black-and-white nitrate: the print's curve, grain new every frame, white dust from the negative and black
  from the print, a short broken scratch now and then, the projector's fall-off, and the iris that closes
  each morning and opens the next.
- The look of the gods, the crowd and the temple's reliefs is drawn by us in that manner; the statues in
  the temple are weathered and have lost detail, and are drawn here whole, as rubber-hose characters (round
  bodies, white gloves, hose arms: the manner of the Fleischer and Van Beuren cartoons the brothers learned
  from), squashing and stretching on the beat; one of the crowd wears a fez, as Mish-Mish did. The lens
  draws everything taller than it is (`view::SY`), as a cartoon does, so the gods fill the frame.

## The sound

Attested: the takht, Egypt's ensemble of the period, is "the oud, the qanun, the kamanjah … the ney, the
riq, and the darabukkah" (Wikipedia, *Takht (music)*, https://en.wikipedia.org/wiki/Takht_(music)); the
qanun is played "by plucking the strings with two tortoise-shell picks (one for each hand)" (Wikipedia,
*Qanun (instrument)*); the Cairo Congress of Arab Music met "from 14 March to 3 April 1932" and "334
performances of Arabic music … were recorded" (Wikipedia, *Cairo Congress of Arab Music*); the brothers
did their own "synchronization" (HSJE, above) and spliced in sections of American soundtracks (Cartoon
Research, above); the festival today has drums and mizmars (CP24, above).

Ours (`sound.rs`, all made live, nothing recorded): a qanun note plucked as a quick tremolo of strokes
(Karplus–Strong strings) for each god whose eyes open, in maqam Hijaz on D (Amun A, Ramesses D, Re-Horakhty
F sharp), a short phrase of the maqam every two bars while the sun is in, and a plucked answer to every tap
(a god's own note and its octave when it is a god that is tapped); a nay breathing while the sun is in, its note picked by where the beam lies across the axis;
the crowd as filtered breath in syllables, swelling to "aah"; the festival's darbuka outside playing
maqsum, heard only in its low end through the rock; a phone's shutter for a tap; a Schroeder reverberator
for the halls; and the whole through an optical track's narrow band, its hiss and its crackle. Which
music the brothers' own films carried we could not hear: no legitimate stream was found.
