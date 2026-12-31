# Cairn: sources

The summit cairn of Cairn Gorm, 1,245 m, in the Cairngorms of Scotland (57.1171 N, 3.6423 W), printed as a
calotype of Hill & Adamson's Edinburgh (1843–48). Every page below was fetched on December 28, 2026;
quotations are verbatim. What is drawn or invented rather than measured is said under each heading.

## The place

- Wikipedia, *Cairn Gorm* (https://en.wikipedia.org/wiki/Cairn_Gorm): the height, 1,245 m; the name, "the blue
  cairn or the green cairn". The summit carries a large cairn and an automatic weather station.
- Geograph, geotrip 2196 and its photographs of the summit: a caption names the "Cairn Gorm Summit Cairn"; another,
  "Granite slabs and boulders cover the summit area of Cairn Gorm"; and of the funicular, "normally no access from
  the Ptarmigan top station to the plateau" (the museum card's walk up from the ski area).
- Heriot-Watt University's summit weather station page: its anemometer sits in a "heated cylinder to combat heavy
  icing" (why the cairn gathers rime).
- Wikipedia, *Cairngorms* (https://en.wikipedia.org/wiki/Cairngorms): a granite pluton; its screes "glow a warm
  red in the sun"; a tundra climate on the plateau.
- Wikipedia, *Cairngorms* (fetched again December 29): "an eroded peneplain based on an exposed granite pluton";
  "extensive scree produced by intense frost action"; "classic periglacial weathering"; tors are "masses of
  granite which are less closely jointed than surrounding rock", standing "on top of the boulder-strewn
  landscape". So the stones are blocks split along the granite's joints and then worn by the frost and the weather on the open plateau: sub-angular, a few flat bedding faces left between corners worn round, some much more than others (drawn from each stone's seed as a block of four to six faces whose corners are cut back into curves; lit as a rounded body, its surface turning away toward the worn edge and broad over the middle, with the weather's lumps, pits where crystals came away, grime, lichen and, in a winter's cold, hoar on the tops). Not river-rounded cobbles, and not sharp-edged facets.

- Wikipedia, *Cairn Gorm* (as above): "There is an automated weather station (AWS) controlled by Heriot-Watt
  University on the summit of the mountain"; "the barren, featureless summit which is ringed in many directions by
  precipitous drops"; "of the north-western slopes of the mountain in Coire Cas and Coire na Ciste have been
  developed for alpine skiing"; "The corrie south of Coire Cas, Coire an t-Sneachda, is separated from the ski
  area by a ridge". Its coordinates (57.1171 N, 3.6423 W), and Coire an t-Sneachda's (57.1132 N, 3.664 W), from
  Wikipedia's coordinates service.
- Wikipedia, *Loch Morlich* (https://en.wikipedia.org/wiki/Loch_Morlich): "The loch is at the foot of the
  Cairngorm mountains, just a few miles from Aviemore"; "Long stretches of its shoreline are formed of sandy
  beaches"; "At 300 metres above sea level"; its coordinates 57.1667 N, 3.7 W: from the summit, 6.5 km off at a
  bearing of 328°, 945 m down.
- Wikipedia, *Glenmore Forest Park*: "Glenmore surrounds Loch Morlich, and is below the rise of the Cairngorms to
  the south"; "the predominant tree species at Glenmore is Scots pine".
- Wikipedia, *Meall a' Bhuachaille*: "810 m", "to the north of Loch Morlich and Glenmore Forest"
  (57.1836 N, 3.6711 W: 7.6 km off at 346°, just out of the picture to the right).
- Geograph, shared description 895 (https://www.geograph.org.uk/snippet/895), by Jim Barton: the station was
  designed and built by Heriot-Watt's physics department and installed in 1977 on the roof of the mountain rescue
  radio hut; its photographs "Summit weather station and hut, Cairn Gorm" (1754586) and "Heriot-Watt weather
  station, Cairn Gorm summit" (1754571). Heriot-Watt's station page: its instruments sit in "a heated cylinder".
- EGU Imaggeo, Leon Duurkoop, "In Rare Clear Skies, the Lasting Signs of Winter on Cairn Gorm Remain"
  (https://imaggeo.egu.eu/view/19406/), January 2026: "a weather station remains locked in ice after days of cloud,
  wind, and freezing temperatures". In the photograph (looked at, not copied): a square tower with a ladder up
  it, a mast at its top, and beside it a low hut with a box on its roof, the whole of it white and lumpy with
  rime, the rime grown thickest on one side.

The camera stands a few metres from the cairn and looks north-west, so the low winter sun stands behind it on
the left and lights the stones' faces toward it and their left sides. To the left the summit's broad dome goes
on to the weather station, drawn some forty metres off (its distance from the cairn was not found; the tower
5.5 m high, the hut 4 m long, judged from the photographs); in winter it is drawn white with rime, lumped and
feathered out to windward. To the right the summit's lip, where it falls toward the north corries; past it,
between the corrie's two sides, the glen: Glenmore's pines dark, Loch Morlich in them, bright (frozen and
snowed over, or holding the sky), its east end's beach paler, the hills north of the glen beyond, the lowlands
to the horizon. Invented: the cairn's exact shape (a round heap about 2 m across and 1.2 m high of granite
blocks, with sixteen walkers' stones on top; the real cairn is larger); the corrie's sides and the hills' shapes
(noise, not a survey); and the depths beyond the lip, which are drawn about half their true angles (the loch is
8° under the horizon, where the cairn and the summit's own dome would hide it), so that the glen shows past the
cairn's shoulder. The wind is taken as westerly, from ahead on the left; the station's own wind record was not
found.

## The weather

- Met Office, Cairn Gorm Summit climate averages 1991–2020 (the station's page): each month's mean maximum and
  minimum, snowfall days, rain days and so on. `weather.rs`'s `MONTHS` is that table, month by month.
- Wikipedia, *Ben Nevis*: its summit observatory recorded "261 gales" a year, which sets how often a gale comes on
  the Scottish summits here (Cairn Gorm's own count was not found).

Invented: each day's weather is drawn from those averages by a hash of the date (the same day is the same
weather for everyone), not from the day's record. Lying snow is a degree-day model (`Lying::after`), capped at
45 cm on the summit (wind strips the plateau); rime grows in freezing fog and is capped at 12 cm, drawn as
feathers grown into the wind from the windward faces that the wind reaches. Gales move loose stones by drag
(½ρC_dAU², air at 1.1 kg/m³); a frost heaves a loose stone one to two centimetres and lets it down askew
(frost heave's size is not from a source). The day's wind gusts on a process of the toy's own (a wander of a
few seconds and now and then a gust), which the clouds, the spindrift (lifted once the wind passes about
7 m/s, an invented threshold) and the harp all follow.

## The custom

- Alexander Nicolson, *A Collection of Gaelic Proverbs and Familiar Phrases* (1881),
  https://archive.org/details/collectionofgael04maci: "Cuiridh mi clach 'ad chàrn. I'll add a stone to your
  cairn", with the note "referring to cairns erected in testimony of respect". Also: "Sìth do d' anam, 's clach air
  do chàrn! Peace to thy soul, and a stone on thy cairn!" and "Nìthear càrn mòr de chlachan beaga. A big cairn is
  made of little stones."

The saying is often written "Cuiridh mi clach air do chàrn"; Nicolson's spelling is the one used here.

## The lichen

- T. Bradwell's lichenometric growth curves for Assynt, NW Scotland (2010, in the NERC Open Research Archive):
  *Rhizocarpon* growing about 0.67 and 0.29 mm a year. Lichen on a stone spreads with its years on the cairn; the colonisation delay (about six years) is
  invented.

## The look: the calotype

- University of Glasgow Library, *Hill & Adamson* calotype pages: the process, step by step (iodised writing
  paper, sensitised with silver nitrate and gallic acid, exposed in the camera, developed, fixed, waxed, printed
  in contact on salted paper in the sun); exposures "as little as ten seconds… closer to a minute… tens of
  minutes"; prints exposed some fifteen minutes; the image held "in the surface fibers of the paper"; "rich brown
  tones, sometimes tending towards red, sometimes towards purple"; and "Hill… frequently used pencil or ink to
  retouch the negatives".
- Wikipedia, *Paper texture effects in calotypes*: Hill and Adamson "inking in the sky areas of their negatives
  to eliminate distracting mottling".
- Wikipedia, *Calotype*: Talbot's patent did not reach Scotland, which is why Edinburgh could take the process up
  freely; negatives were waxed to make them clearer.
- Wikipedia, *Orthochromasia*: early emulsions saw only blue and violet light, so blue skies and snow come out
  brightest, and red granite and yellow lichen dark.

- University of Glasgow Library (the same pages): "Virtually all the images were taken out of doors in order to
  gain as much light as possible."
- The Museum of Modern Art, press release for its Hill exhibition, September 1941
  (https://www.moma.org/documents/moma_press-release_325255.pdf), quoting Beaumont Newhall: "exposures, even in
  the bright sunlight, lasted two or three minutes"; "the fibrous structure of the paper negative was reproduced
  on the print together with its silver image"; "The lack of sharpness produced a pleasant elimination of
  details and a broadening of effect without loss of structure".

- The Metropolitan Museum of Art's open-access scans of Hill and Adamson's prints, each catalogued "Salted paper
  print from paper negative" (fetched December 29 through the Met's collection API, looked at whole and at full
  resolution, about 4,000 px a side): *The Fairy Tree at Colinton* (1846, object 282032, DT4216), *[Old Royal
  High School, Calton Hill, Edinburgh]* (1843–47, 268408, DP140467), *St. Andrews* (268366, DP140434),
  *Edinburgh. Greyfriars' Churchyard* (268401, DP140460). What they show:
  - The darks are not smooth: the Royal High School's shadowed columns and the Fairy Tree's trunk are filled
    with pale flecks and short curled threads, a fraction of a millimetre each, over the whole dark mass: the
    negative's paper fibre, printing through where the negative was thin.
  - In the light, the uninked sky of the Royal High School carries clouds of fine brown specks, a centimetre or
    more across, darker in one corner than the other: the negative's thin spots.
  - The colours, measured from the scans: the Fairy Tree's deepest shadow about RGB (56, 48, 45), a cool
    chocolate going toward purple, its middle about (104, 86, 74); the Royal High School's shaded walls about
    (129, 96, 79), a red-brown, its sky about (234, 219, 196); St Andrews, faded, a straw yellow (193, 168, 128).
  - The light is uneven over each sheet (the Royal High School darkens from left to right across its walls);
    the corners of the Royal High School and of St Andrews are rounded off, the paper bare beyond; the Fairy
    Tree's image ends in a soft, blotched edge, a margin of olive-yellow paper outside it with dark brush streaks.
  - Their skies are pale, near the paper's white: a blue-sensitive negative in sunlight takes the sky almost
    whole. Clouds barely show.

How it is followed (`gfx.rs` and its shaders): the scene is lit by full sun, as they worked, low in the south in
winter, so the stones stand in masses of light and deep shadow, the joints between them dark; it is lit as
blue-sensitive silver iodide sees it, the sky and the snow nearly white, the clouds faint in it; the negative
gathers each frame's light over a twentieth of a second, so only a stone moving fast blurs; the lens is focused
on the cairn, and what is nearer spreads into a disc (each point's own disc gathered where it reaches, so a near
boulder's blur runs out over the sharp snow behind it); the paper negative's mottling holds back light of its
own; where it is thin (the print's darks) pale flecks and fibre threads print through, in clouds; where it is
dense (the sky, the snow) clouds of fine dark specks; the light over the sheet is uneven; the print comes up in
the sun, the shadows first, through the browns measured above (paper, cream, tan, red-brown, chocolate, purple-brown), the toning uneven over the sheet in broad clouds (its darks purpler and cooler where it went further, redder where less) and the coat laid unevenly in brush strokes across it;
its corners rounded off and its edges soft and ragged where the brush's coat ran out, an olive-yellow margin
just outside. Hill inked out many of their skies; this sky is left uninked, as some of theirs were, so that the
day's weather shows. Invented: the exact curves, the flecks' size and spacing (a little larger than the
originals', so that they show on a phone), the lens's blur toward the distance (less than a real lens would
give, so the station and the glen stay legible), and the exposure, which stands far short of the minutes a
real one took (a toy's stones must be seen to move).

## The sound: the Aeolian harp

- Wikipedia, *Aeolian harp* (https://en.wikipedia.org/wiki/Aeolian_harp): its strings sound only their overtones;
  the wind's strength decides which overtones sound; the tone comes from the von Kármán vortex street behind
  each string; a household instrument of the Romantic era, set in a slightly opened window.

`sound.rs` is ten strings tuned to one note (98 Hz), each a cent or so out, unevenly, whose overtones 4 to 13
rise and fall, and swell louder, as the summit's gusts rise and fall, above the wind's lower rush; a stone's knock
on stone is the contact's crack (half a millisecond of noise near 4 kHz), three granite modes ringing, and the
low thud of its weight (near 140 Hz for a head-sized block, 300 for a fist), lower, longer and heavier for a
bigger stone. Invented: the
note, the strings' count and their detuning. No link between the harp and Scotland is documented; it is chosen
as the period's instrument of wind.
