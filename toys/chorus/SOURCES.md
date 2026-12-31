# The Chorus: sources

Every quotation below is from the page as fetched on December 28, 2026. What is drawn (made up, or chosen
by eye) is said so.

## The dawn chorus

- **Birds start singing at first light, and the bigger-eyed start first.** Thomas, Székely, Cuthill,
  Harper, Newson, Frayling and Wallis, "Eye size in birds and the timing of song at dawn", *Proceedings of
  the Royal Society B* 269 (2002), 831–837 (abstract, https://pmc.ncbi.nlm.nih.gov/articles/PMC1690967):
  "Why do different species of birds start their dawn choruses at different times?"; "songbirds with large
  eyes started to sing at lower light intensities"; the results "provide robust support for the hypothesis
  that visual capability at low light levels influences the times". The rules' "Who starts it? The birds
  with the biggest eyes, who see in the least light" is this finding.
- **What it is, and that it is fullest in spring away from the tropics.** Wikipedia, "Dawn chorus (birds)"
  (https://en.wikipedia.org/wiki/Dawn_chorus_(birds)): "The dawn chorus is the outbreak of birdsong at the
  start of a new day"; "In temperate countries, this is most noticeable in spring". The toy's `season`
  (songs.rs) follows this: the tropics sing all year at three quarters, the temperate zones peak in their
  spring (May in the north, November in the south) and fall to 15% in winter. The curve's shape and those
  numbers are drawn.
- **Civil twilight.** Wikipedia, "Twilight" (https://en.wikipedia.org/wiki/Twilight): civil twilight is "the
  period of time for which the geometric center of the Sun is between the horizon and 6° below the horizon";
  it lasts "as little as 24 minutes" at the equator and, at Greenwich, 33 to 48 minutes. Each kind of bird
  here wakes at a height of the sun from 7 to 3 degrees under the horizon (`Song::wakes`): the robins,
  blackbirds and magpies earliest, the doves last. Those heights are drawn, in the order the study's
  finding and the British accounts below give.
- **Who starts in Britain.** A Southwest Farmer article explaining the RSPB's account of the early-summer
  chorus (https://www.southwestfarmer.co.uk/news/16250237.rspb-explains-birds-singing-early-summer-dawn-chorus/):
  the blackbird is often the first singer at first light, perched high in the open, its eyes larger than
  the other singers'; the dunnock, great tit, robin and wren make up its "spring quartet". (Paraphrased: the
  page was too long to quote.) The robin is among the first in the other accounts the search turned up;
  none of those pages was fetched, so the toy claims nothing more.
- **The band's speed.** Wikipedia, "Terminator (solar)" (https://en.wikipedia.org/wiki/Terminator_(solar)):
  at the Earth's equator "the terminator moves at approximately 463 metres per second (1,040 mph)", which is
  1,667 km an hour (the code's notes round it to about 1,670). With "An hour in five seconds" on, the toy runs
  720 times faster than that.
- **The sun.** Its position from the Astronomical Almanac's low-precision formulas (declination and the
  equation of time from days since J2000; `sky.rs`), good to about a hundredth of a degree for this. Its
  test: the June solstice sun on the tropic.
- **The kinds of song by region** (`songs.rs`) are drawn: for each broad region a few kinds of bird known
  for dawn song, each sung as a short score of whistled notes in its range and pace as field guides describe
  them, not from any recording: Europe and northern Asia the robin, blackbird, song thrush and wren; East
  Asia the bush warbler; North America the American robin, cardinal, a dove and the wren; Central and South
  America the rufous-collared sparrow, a dove and a thrush; Africa a robin-chat and a dove; South Asia the
  magpie-robin (the white-rumped shama's genus, *Copsychus*) and the koel; Australia the magpie and the
  kookaburra. Of these only the kookaburra's dawn song was checked on a fetched page: Wikipedia, "Laughing
  kookaburra" (https://en.wikipedia.org/wiki/Laughing_kookaburra), "It can be heard at any time of day, but
  most frequently at dawn and dusk", and "If a rival tribe is within earshot and replies, the whole family
  soon gathers to fill the bush with ringing laughter". The regions' borders are drawn as boxes of latitude
  and longitude. A wild site stands for the birds about it (three sparks for one site), never for a person.
- **Where the wild birds are.** Every land, but not on the ice sheets: points of a Fibonacci lattice on the
  sphere on land in the globe's own coast field (Globe/geo.png), the near-white July ground and everything
  south of 60 S left out (tools/toys/chorus/earth.py).
- **Only at dawn.** A bird sings when the sun is rising there (the dusk chorus is left out) and has thinned
  out by the time the sun is 12 degrees up: drawn.

## Selborne

- Gilbert White's House & Gardens (https://gilbertwhiteshouse.org.uk/): "the house and gardens of pioneering
  naturalist and writer, Gilbert White"; "25 acres of garden and parkland restored to his designs"; The
  Wakes, High Street, Selborne, Hampshire, GU34 3JH. Its light on Terra's globe is there because White
  watched the birds of that parish for *The Natural History of Selborne*. The toy opens on the morning of
  the day it is opened when the sun is three degrees under Selborne's horizon.

## The look: Kinemacolor

- Wikipedia, "Kinemacolor" (https://en.wikipedia.org/wiki/Kinemacolor): "photographing a black-and-white
  film behind alternating red/orange and blue/green filters"; projected at "between 30 and 32 frames per
  second"; the projector "is fitted with a rotating colour filter in addition to the ordinary shutter";
  "there is no colour in the film itself"; "it was invented by George Albert Smith in 1906"; "marketed by
  Charles Urban's Natural Color Kinematograph Company"; Smith "in the English south coast town of Southwick,
  near Brighton"; "the general public first saw Kinemacolor in a programme at the Palace Theatre in London";
  its problems included "eye strain and frame parallax because it used a successive frame process" and "its
  inability to reproduce the full color spectrum due to being a two-colour process".
- The American WideScreen Museum (https://www.widescreenmuseum.com/oldcolor/kinemaco.htm): "The Kinemacolor
  camera exposed black and white film through alternating red and green filters"; "The camera speed was 32
  frames per second to achieve the normal silent projection speed of 16 color images per second"; "In
  projection, a filter wheel, similar to that in the camera, added the red and green tints to the
  successive frames"; "Kinemacolor suffered from color fringing when objects moved", "since the two color
  records were not recorded at the same time"; "None of the two-color processes could reproduce blue or pure
  white".
- The Science Museum Group, "Two Models Demonstrating Urban-Smith 'Kinemacolor' System"
  (https://collection.sciencemuseumgroup.org.uk/objects/co18503/two-models-demonstrating-urban-smith-kinemacolor-system):
  "Two models illustrating the principal of the Urban-Smith 'Kinemacolor' system of 1906"; "the first
  successful colour motion picture process"; credit line "The National Media Museum, Bradford".

How it is built (`film.rs`, `scene.wgsl`, `print.wgsl`): the scene is exposed 32 times a second, the even
exposures into a red record and the odd into a green, each the whole scene at its own instant; each frame
shows the last red record through its filter plus the last green through its own, added. Each record is grey
silver with its own grain, gate weave and arc flicker, and now and then a speck of dust that is on one record
only (so it shows red or blue-green). Things that change between the two exposures come apart into red and green: the process's
fringing. So what the toy shows moves: a bird's song is drawn as rings running out from it (one every third of
a second, out to their size in half a second), fast enough that the red exposure and the green, a thirty-second
of a second apart, catch each ring a few pixels apart, red beside blue-green; a bird in flight and its beating
wings split the same way, and so does the ring that answers a touch as it grows. A ring that appears between
two exposures is in one record only for a moment, so where the dawn wakes a bird a fleck of one colour shows
first. The rings are the toy's way of drawing a sound (invented); the fringe on them is the process's own. Blue is lost: the sea is
dark, white a warm cream.

Drawn: the filters' and lights' exact colours (no measured spectra were found), the silver's curve and the
print's contrast, the grain's size, the weave's two thirds of a record pixel, the 3–5% flicker. The shutter's 16 Hz
flicker of the original is shown only as a 1% ripple, and the records are added on the screen at once rather
than shown one after the other, as the eye fused them: the original's alternation at full strength would be a
flashing screen (the kit's flashes check). The Earth is a photograph the camera never had: NASA's Blue Marble
as Terra keeps it, its pastel key darkened and its relief brought back (tools/toys/chorus/earth.py), the sea dark
by its depth, the Black Marble's lights by night, kept faint (a camera of 1908 would hardly have caught them,
and the birds' song must never be taken for them).

The birds (drawn, `figures.rs`, `marks.rs`): every bird is a small perched silhouette on a twig, never a point
(points beside the night's towns read as town lights). Each kind has its own build (the thrush upright, the
wren's tail cocked, the dove's small head and long tail, the robin-chat's and the magpie's long tails, the
kookaburra's big head and bill, the cardinal's and the sparrow's crest; proportions drawn by eye, not measured)
and each bird its own size, lean and facing from its seed, so no two in a row are one stamp. The wild birds
show only while they sing: dark against a soft patch of the dawn's light, the head raised and the bill open,
two short arcs leaving the bill. At most 28 are drawn at once, thinned evenly past that. Mine is the largest,
in its kind's colours and its ring. Everyone else's bird is pale, with a dark edge, as if it alone caught the
light: faint while it waits for its dawn, and as the light reaches it, it sings once and blooms with light,
fading over two seconds; then it sings only now and then, so along the band the people's birds sing one after
another, west with the dawn. At most 40 others are drawn.

With the hour hurried, the green record is exposed twelve minutes of the Earth's time after the red (drawn: a
real time-lapse at this pace would put some twenty seconds between them), so the dawn's soft edge, three
degrees on, stands fringed; and the eye, turned by a drag, is shot where it was at each exposure, so the
turning land and the limb fringe as they move. The gate weave is a record pixel either way.

## The sound: an acoustic phonograph

- Wikipedia, "Ludwig Koch (sound recordist)" (https://en.wikipedia.org/wiki/Ludwig_Koch_(sound_recordist)):
  "As a child he was given an early phonograph and recorded several animals"; "His 1889 recording of the
  song of a white-rumped shama (Copsychus malabarica) is the first-known recording of bird song"; "His sound
  recordings were acquired by the BBC and established the BBC's library of natural history sound".
- Wikipedia, "Phonograph cylinder" (https://en.wikipedia.org/wiki/Phonograph_cylinder): early cylinders were
  "usually cut at a speed of 120 rpm"; "Prerecorded wax cylinders were marketed beginning in 1889".

- Wikipedia, "Sound recording and reproduction" (https://en.wikipedia.org/wiki/Sound_recording_and_reproduction):
  "Earlier, purely acoustic methods of recording had limited sensitivity and frequency range"; "Mid-frequency
  range notes could be recorded, but very low and very high frequencies could not"; electrical recording
  "eliminated the horn sound resonances characteristic of the acoustic process".
- Wikipedia, "Electrical recording" (https://en.wikipedia.org/wiki/Electrical_recording), of the Orthophonic
  Victrola of 1925, the electrical era's player: "The new machine has a range of from 100 to 5,000 [cycles per
  second], or five and a half octaves". The acoustic horn here is narrower than that.

Built (`sound.rs`, `songs.rs`): every phrase a score of notes, each a slur (gliding from pitch to pitch with an
arch over it that peaks early or late), some trilled (pulsed 20 to 60 times a second: the wren's reel, the
sparrow's closing trill), each swelling and dying away, with a little of its second and third harmonics; a
warble on some, a rasp for the kookaburra. Each kind's phrase is shaped after how its song is commonly
described: the robin's thin varied motifs, the blackbird's low fluting and squeaky end, the song thrush's
motifs said two to four times, the wren's spray of notes and hard trills, the American robin's two-note
"cheerily" syllables, the cardinal's slurred "cheer" and quicker "birdie" pairs, the rufous-collared sparrow's
two whistles and falling trill (drawn: no description was fetched for these, and no recording is used). Mixed,
then through the horn: shut under 240 Hz and over 4.5 kHz (flat to 4 kHz, about -11 dB at 6 kHz and -42 at
10, measured), the middle lifted by two resonances of its throat (950 Hz and 2.3 kHz), a soft limit and a
limiter under -1.9 dBFS. Mine is heard as it is; someone else's a little darker and softer, with a short
bloom of room after each phrase (three combs and an all-pass, drawn), at most three of theirs begun a second;
the wild birds darker still, the bed of the chorus, giving way a third while people's birds sing. So more
people is more voices heard one at a time over the bed, not more noise: the crowd's plan measures about 2.5 LU
louder than alone. The doves coo seldom and softly (many at once hummed).
The ear hears any wild bird singing on the side in view, louder the nearer the middle, at most five new
phrases a second, and never leaves the horn bare while one sings in view. The cylinder turns at 120 rpm: a 0.3% wow once a turn
and a faint thump; the wax hisses and crackles. Mono, as one horn is. Drawn: the band's edges, the
resonances, the wow's depth, the hiss and crackle (no measurement of an 1889 machine was found); that a
phonograph's horn is how these birds are heard at all is the period voice, not a claim that Koch's sounded so.

## The shared world

Drawn (the toy's own design): each person one bird, set by a tap (never the phone's location), and nothing
else of them sent: where it sits, to a hundredth of a degree, and when it sings (`world.rs`). Alone, the wild
birds are all there is, and the toy never shows a wild bird as a person.
