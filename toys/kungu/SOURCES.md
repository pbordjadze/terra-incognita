# Kungu: sources

Every page below was fetched on 3 December 2026; quotations are from those pages. What the toy draws or
plays that no source gives is said under "Invented".

## The place

- Wikipedia, *Bukakata* (https://en.wikipedia.org/wiki/Bukakata): "a lakeside town in Masaka District,
  Central Uganda"; "This location is on the western shores of Lake Victoria"; coordinates "00 18 18S, 32 02
  24E (Latitude:-0.3050; Longitude:32.0400)"; the port is "A landing site for the ferry that travels daily,
  between Bukakkata and Kalangala". The toy's `PLACE` is (32.04, -0.305). Looking out from the western shore
  is looking east, so at evening the sun is down behind the viewer and the sky over the lake darkens first
(drawn as McCay darkened a sky, by ruling it from the top); the islands on the horizon stand for the Ssese
  islands toward Kalangala (their outline is drawn, not surveyed).

## The phenomenon: lake flies

- J. Okedi (1992), *Lake flies in Lake Victoria: their biomass and potential for use in animal feeds*,
  International Journal of Tropical Insect Science 13(1), 137–144 (abstract,
  https://www.cambridge.org/core/journals/international-journal-of-tropical-insect-science/article/lake-flies-in-lake-victoria-their-biomass-and-potential-for-use-in-animal-feeds/006AD8D17284DE446884BE76AA1846F2):
  the main swarming insects are the Chironomidae, the Chaoboridae and the mayfly *Povilla adusta*; their
  adult swarming "closely correlated with lunar phases", the adults "easily trapped at night using kerosene
  lamps"; the larvae sampled in Murchison Bay; "Biochemical tests of the nutrient value of lakefly showed
  high levels of protein content (62%)".
- P. S. Corbet (1958), *Lunar periodicity of aquatic insects in Lake Victoria*, Nature 182, 330–331 (East
  African Fisheries Research Organization, Jinja). Nature's page would not load without a sign-in; its
  listing, as a search returned it, says that "despite the constancy of their environment, certain aquatic
  insects in Lake Victoria exhibit periodic emergence", and that most swarms of "lake-flies" are reported
  shortly after new moon. Not fetched whole: the toy says only "a few days after the new moon".
- Wikipedia, *Kunga cake* (https://en.wikipedia.org/wiki/Kunga_cake): its picture's caption, "Huge swarms of
  *Chaoborus edulis*, resembling distant plumes of smoke, over Lake Malawi's water"; "at specifics Moon
  phases, some insects come out in massive swarms"; "a frying pan can be coated in cooking oil and then
  wafted through a swarm"; "The harvested insects can be compressed into small masses after boiling";
  "These masses are shaped into cakes and may be dried for later consumption"; Livingstone found they
  "tasted not unlike caviar".
- Rhett A. Butler, *Clouds of lake flies on the edge of Lake Victoria*, photographed in Uganda,
  2006-Jun-26 (https://pictures.butlernature.com/uganda/images/ug1_2956.html): the clouds are seen from the
  Ugandan shore of Lake Victoria.
- Discover Wildlife, on *Chaoborus* larvae (https://www.discoverwildlife.com/wildlife/insects-invertebrates/lake-fly-larvae-survive-deep-water):
  the larvae "descended more than 200 metres to the lake's oxygen-free bottom layer during the day" in Lake
  Malawi and "returned to the lake's surface waters to feed at night"; Lake Victoria is named among the
  "shallower lakes" compared. (Background only.)

What the toy follows: columns that rise off the water like smoke, the flies' swarming timed by the moon
(the toy is set a few days after a new moon), the flies caught out of the air and pressed into cakes after
boiling (the pot on the hearth), dried on a mat.

## The look: Winsor McCay's *How a Mosquito Operates* (1912)

- Wikipedia, *How a Mosquito Operates* (https://en.wikipedia.org/wiki/How_a_Mosquito_Operates): "McCay made
  the 6 000 drawings on translucent rice paper"; "On each drawing McCay had to redraw the background", which
  is why it appears to waver; the first filming flickered from the studio's arc lighting and was reshot;
  it opened in January 1912 in McCay's vaudeville act.
- The San Francisco Silent Film Festival's essay on McCay (https://silentfilm.org/?p=1292): McCay and his
  assistant worked "with rice paper rather than transparent cels" and "were obliged to provide those
  backgrounds in each of the drawings", "retracing them somewhere between 2,500 and 3,500 times"; of the
  mosquito film, "the only background is the body of the sleeping victim".
- Wikipedia, *Gertie the Dinosaur* (https://en.wikipedia.org/wiki/Gertie_the_Dinosaur), McCay's next film
  (1914), for the method he used again: the drawings "marked with registration marks in the corners to
  reduce jittering of the images when filmed"; "photographed mounted on large pieces of stiff cardboard";
  backgrounds traced by "art student neighbor John A. Fitzsimmons".
- Cartoon Research, *Gertie the Dinosaur, part one* (https://cartoonresearch.com/index.php/gertie-the-dinosaur-part-one/):
  Fitzsimmons traced backgrounds onto "thousands and thousands of pieces of rice paper in Higgins black
  ink"; "The rice paper was thin enough so that Fitzsimmons could easily see through it to trace."

How the toy makes a frame, the long way (`ink.rs`, `scene.rs`, `swarm.rs`, `camera.wgsl`): every drawing is a
new sheet, the whole picture inked on it, background included, with a pen whose line swells and tapers and
wanders a little differently each time, so the still lake and shore boil as McCay's backgrounds do; the harvester is drawn whole on every sheet as a pose
drawing, in curves of one pen movement each: her weight shifting, her body leaning into the sweep, her shoulders
and head turning after the basket, and her skirt and sash trailing and settling (springs, `figure.rs`); the
flies are inked from where they are on that drawing as hatching that runs the way they go, cross-hatched
where thick, a broken outline at the edge and specks for the near ones; the sky's ruling and the water's
dashes are set down by hand, each pass its own spacing, slope and pressure. (Registration marks were left
off the sheet: on a phone they read as the app's chrome, not as the drawing's.) Sixteen drawings a second, each
photographed once (four a second with Reduce Motion, the sheet's hand held still). The camera's shader puts
the sheet on translucent rice paper over card, lit by arc lamps that flicker a little, on a hard
black-and-white print with grain, dust and the odd scratch.

## The sound

Attested:
- Wikipedia, *Baganda music* (https://en.wikipedia.org/wiki/Baganda_music): "the octave (mwànjo, plural
  myanjo) is divided into five intervals of approximately 240 cents (2.4 semitones)"; "Much of the music is
  based on playing parallel octaves"; on the amadinda, "The part of the omunazi is called okunaga", the
  other player's okwawula sitting between its notes.
- Wikipedia, *Amadinda* (https://en.wikipedia.org/wiki/Amadinda): "The amadinda is made of twelve logs which
  are tuned in a pentatonic scale"; "Two players sit opposite of each other and play the same logs in an
  interlocking technique in a fast tempo"; it "was an important instrument at the royal court in Buganda".
- Wikipedia, *How a Mosquito Operates*: the film was shown in McCay's vaudeville act, that is, in halls
  where a pianist or pit band played to the screen. (The page names no music for it.)

Drawn (`sound.rs`, `pianist.rs`, `piano.rs`, `shore.rs`): a cinema pianist of 1912 on a tired upright retuned
to five equal steps of 240 cents (the piano model is Tisza Blooming's, its tuning changed), playing in the
amadinda's manner: two parts of twelve strokes interlocking into one fast stream, doubled in octaves when the
swarm is thick. The tunes are ours, not transcriptions. Over it the pianist follows the screen as silent-film
pianists did: a tremolo on the stirred column's note, a run that follows the basket, soft bass notes as flies
are caught, a rolled chord in octaves for each cake, a rumble for a gust, a grace note when a column comes up.
Under the piano, the lake: the swarm's whine (six buzzing tones near 450–510 Hz beating together; the pitch
is ours, not measured), waves on the sand, a two-stroke outboard on the fishing boat, the gust's rush.

## Invented

- The harvester's basket on a pole: the brief asked for a basket swept through the flies; the fetched sources
  name oiled frying pans (on Lake Malawi) and kerosene lamps at night (Okedi). The way she holds it is drawn.
- The columns' sizes, lives and drift, the flies' rise and churn, the wind's strength: tuned by eye to read
  as the photographs' smoke, not measured.
- How many caught puffs make a cake (ninety), the mat, the hearth, the boat and its course.
- The hour: evening. The sources tie the swarms to the moon's phase (and trapping to the night), not to an
  hour; Butler's photograph is by day. A waxing moon a few days old sets in the west after the sun, behind
  the viewer here, so it is not drawn.
- The gomesi: the high pointed sleeves and sash of Buganda's women's dress, drawn from general knowledge,
  not from a fetched source.

## Facts in the brief that the research qualified

- "Lake flies (Chaoborus)": on Lake Victoria the swarms are chiefly midges (Chironomidae) with phantom midges
  (Chaoboridae) and a mayfly (Okedi 1992); *Chaoborus edulis* and the best-known kungu are Lake Malawi's.
  The toy says "lake flies" and never names the genus.
- "India ink": Higgins black ink is attested for Gertie's backgrounds (1914), not for the mosquito film;
  "registration crosshairs" are attested as corner registration marks on Gertie; the assistant who traced backgrounds is attested for Gertie. In the
  mosquito film itself, "the only background is the body of the sleeping victim". The toy uses McCay's
  1911–14 method as a whole.
