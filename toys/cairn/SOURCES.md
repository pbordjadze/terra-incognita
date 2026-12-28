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

Invented: the cairn's exact shape. It is drawn as a round heap about 2 m across and 1.2 m high, laid of granite
blocks weathered round, with sixteen walkers' stones on top, looking east along the plateau. The real cairn is
larger and the weather station stands in it; neither is drawn. The boulder field is noise, not a survey.

## The weather

- Met Office, Cairn Gorm Summit climate averages 1991–2020 (the station's page): each month's mean maximum and
  minimum, snowfall days, rain days and so on. `weather.rs`'s `MONTHS` is that table, month by month.
- Wikipedia, *Ben Nevis*: its summit observatory recorded "261 gales" a year, which sets how often a gale comes on
  the Scottish summits here (Cairn Gorm's own count was not found).

Invented: each day's weather is drawn from those averages by a hash of the date (the same day is the same
weather for everyone), not from the day's record. Lying snow is a degree-day model (`Lying::after`), capped at
45 cm on the summit (wind strips the plateau); rime grows in freezing fog and is capped at 12 cm. Gales move
loose stones by drag (½ρC_dAU², air at 1.1 kg/m³); frosts lift a stone a few millimetres and set it down askew.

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

How it is followed (`gfx.rs` and its shaders): the scene is lit as blue-sensitive silver iodide sees it; the
negative is an exposure that gathers light over about half a second, so a falling stone leaves a ghost (the lens
switch); the paper negative's mottling and fibres hold back light of their own; the sky is inked on the negative
down to the hills, with a brush, so it prints as paper; the print comes up in the sun, the shadows first, in the
browns of salted paper; the sensitiser's brushed edges show round the sheet. Invented: the exact curves, and the
half second, which stands in for the minutes a real plate took.

## The sound: the Aeolian harp

- Wikipedia, *Aeolian harp* (https://en.wikipedia.org/wiki/Aeolian_harp): its strings sound only their overtones;
  the wind's strength decides which overtones sound; the tone comes from the von Kármán vortex street behind
  each string; a household instrument of the Romantic era, set in a slightly opened window.

`sound.rs` is ten strings tuned to one note (98 Hz), a little out with one another, whose overtones 2 to 13 rise
and fall as the summit's wind rises and falls, over the wind's rush; a stone's knock on stone is a short burst
through three granite modes, its pitch by its size. Invented: the note and the strings' count. No link between
the harp and Scotland is documented; it is chosen as the period's instrument of wind.
