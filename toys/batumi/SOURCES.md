# Batumi: sources

Batumi (a working title) shows the autumn raptor migration through the Batumi bottleneck in Adjara,
Georgia. The view is from the count's hilltop above Sakhalvasho, looking south-west over the coastal lowland
to the Black Sea, with the Lesser Caucasus' ridges coming down on the left to Batumi. It is drawn the way
Georgia's first animated film, *Argonauts* (1935–36), was made, and it is heard as a three-voice song of
Guria and Adjara carried on a 1930s optical sound track. Every quotation below was fetched from the page
named, and all of them were fetched on 30 November 2026. Nothing is loaded at run time. Nothing here is
bundled: the toy paints and inks everything from code when it opens.

## The real thing

**The bottleneck and its count.** Wehrmann J. et al. (2019), "Batumi Raptor Count: autumn raptor migration
count data from the Batumi bottleneck, Republic of Georgia", *ZooKeys* 836: 135–157
(https://pmc.ncbi.nlm.nih.gov/articles/PMC6477827):
- the bottleneck is at "the narrowest point between the eastern coast of the Black Sea and the foothills of
  the Lesser Caucasus", just north of Batumi;
- "Station 1 … 2.4 km from the coast at 324 m, overseeing the coastal migration from the village of
  Sakhalvasho", and Station 2 is 4 km east at 414 m and "covers migration across the mountainous side of the
  bottleneck". The toy stands at Station 1: its eye is 330 m above the sea and the shore is 2.4 km off;
- "more than one million raptors have been counted annually since 2012": 1,131,520 in 2018 and 1,350,797
  in 2014. European honey buzzards were 485,917 of 2018's total (with a peak of 656,171 in 2014), steppe
  buzzards 300,757, black kites 149,077, western marsh harriers 7,334 and lesser spotted eagles 4,278;
- the count runs "daily from mid-August until mid-October";
- soaring migrants "often pass in large streams";
- harriers "rely on flapping-gliding flight during absence of favourable thermal conditions", so "a
  substantial proportion of daily harrier passage took place during early morning hours";
- "a land-sea breeze circulation produces strong cloud cover over the mountains in the afternoon".

Verhelst B., Jansen J. & Vansteelant W. (2011), "South West Georgia: an important bottleneck for raptor
migration during autumn", *Ardea* 99(2): 137–146. The toy uses only its abstract's finding that honey
buzzards and lesser spotted eagles were "more numerous than predicted" (its full text could not be fetched).

The Georgian National Tourism Administration (https://georgia.travel/birdwatching-fall-in-sakhalvasho-ajara):
"Every fall, more than a million birds of prey fly over the Sakhalvasho area from the north to the south";
"thousands of European honey buzzards in the sky every day"; and "days when more than 100,000 European honey
buzzards were recorded", and "Migration begins in the second half of August and reaches its peak in
September." Birding Places
(https://birdingplaces.eu/birdingplaces/georgia/batumi-raptor-count): Sakhalvasho "overlooks the sea and the
botanical garden on one side, and Mtirala national park on the other side", and "most years see one or two
100,000+ days".

**The brief, checked.** "About a million raptors, half of them honey buzzards": in 2018, 486 thousand of
1.13 million were honey buzzards (43%). The rules text says "a million birds of prey" and the toy's species
shares (`birds.rs` SHARES: honey buzzard 46%, steppe buzzard 30%, black kite 15%, harrier 5%, eagle 4%)
follow these totals. "Since 2008" is right.

**How they fly.** Vansteelant W. M. G. et al. (2017), "Soaring across continents: decision-making of a
soaring migrant under changing atmospheric conditions along an entire flyway", *Journal of Avian Biology*
(https://pure.uva.nl/ws/files/18179434/Vansteelant_et_al_2017_Journal_of_Avian_Biology.pdf), GPS-tracked
honey buzzards:
- "A soaring bird gains potential energy by circling upward in a thermal, and converts this potential energy
  into kinetic energy by gliding between thermals";
- "Thermal exit altitudes increased strongly with climb rates in thermals (thermal exit altitude = 247.81 +
  304.55 Vc)". The toy uses this rule as `sky.rs`'s thermal top: a thermal rising at `w` reaches 248 + 305 w
  metres, capped at the cloud base;
- "Measured gliding air speeds (Va = 13.60 m s–1)", the "minimum sink speed (Vms) was 6.50 m s–1" and "the
  best-gliding air speed … was 10.02 m s–1". The toy glides at 13.6 m/s and circles at 9.5 m/s.

**Invented, or a modeller's choice:**
- the sink rates (1.15 m/s gliding and 0.85 m/s circling), the kettle's shape: drawn as one loose corkscrew of birds turning as a whole, four turns from
  bottom to top, wide (about 125 m) and thick low over the ground and tightening upward. Real kettles are
  looser, a boil of birds each on its own circle; the corkscrew is an animator's order put on it so a still
  shows the gyre. It is drawn as two strands half a turn apart, each a crowd a sixth of a turn wide and
  spread in and out from the axis, so it churns as a crowd and the spiral still shows. A bird coming in
  settles onto it, and most newcomers come in low to the strongest kettle's bottom turns. The big kettle
  stands 850 m off, over the plain below our hill, so its lower turns are seen against the fields. When a
  kettle breaks, another starts rising elsewhere within a few seconds of the sky's time (the sun is still on
  the land); how fast a thermal
  strengthens and weakens, and the 2.5 m/s north wind;
- how far a bird sees: a kettle from 6 km, bare warm air from 800 m. The toy's own rule is that a bird sees
  ground a finger is warming from 6 km off, because that is how a finger joins in. Real raptors use other
  birds to find lift, but the toy's distances are not measured ones;
- a bird that leaves a thermal goes on to the next one and never back to the same one;
- the cumulus that grows on a strong thermal at 850 m (the kettle's top held just under it) (the cloud base is lowered from a likelier 1,300 m or
  so, to keep it in the picture over a kettle 850 m off), moving with its thermal, and the cloud shadow (about two thirds of the cloud's width) that kills the thermal under
  it. Both are textbook meteorology, but neither is measured here. The shadow falls nearly under its cloud, as
  if the sun were about 70 degrees up, higher than a September noon at Batumi has it (about 48), so that a cloud laid over a kettle shades it;
- the scene runs 8 times faster than the sky does (`view.rs` SPEED), and the birds are drawn 18 times their
  true size (EXAG), because at true size a honey buzzard over the plain would be a pixel or two. Now and
  then a bird or two glides past close to the hill, as they do over the count's stations, swinging onto its
  line and banking through the turn;
- the land is laid out by eye in the picture's own angles (`view.rs`) after the Station 1 view described
  above: sea on the right, the ridges and Batumi on the left. It is not built from a terrain model.

## The look: *Argonauts* (*Argonavtebi*, also *Kolkheti*/*Colchis*)

**What it is.** Our Mythical Childhood survey, University of Warsaw
(https://www.omc.obta.al.uw.edu.pl/myth-survey/item/60): "Georgia Film Studio / Goskinprom Gruzii",
directed by Lado Mujiri in Tbilisi in 1936, running 10 minutes. It names Lado Gudiashvili among the animators
and lists the film as hand-drawn, black-and-white, "a black and white silent film with intertitles and
music", "produced in the style of early Soviet propaganda animations". Mujiri (1907–1953) "was a pioneer of
Georgian animation". His studio was Georgia's first animation studio, at the Georgian State Film Industry
(SakhKinMretsvi). The Georgian Film Registry (https://gfr.ge/en/ისტორია/): "In 1935, the cartoon film 'The
Argonauts' began to be filmed in Sakhkinmretsvi … Lado Gudiashvili was invited as the production designer
… released in 1936". The Plex listing (https://watch.plex.tv/movie/argonavtebi-kolkheti) credits "Sound:
Vasili Dolenko, David Lomidze" and the composer Shalva Azmaiparashvili, so the film had a sound track.
Kinoglaz (https://www.kinoglaz.fr/film_ru_la_16363.html) dates it 1935, 9 minutes, with a Russian release in
1936. The date is 1935 or 1936 depending on the source. `Toy::style()` gives 1936, the release.

**What survives, and what the toy follows.** The film survives. Clips and full copies circulate. The toy's
design follows five frames of it: the thumbnails of three video copies (fetched from i.ytimg.com) and The
Movie Database's still (https://image.tmdb.org/t/p/original/gGy9oW9aefoOrJ70XKlcynU6rEn.jpg). In them:
1. **The backgrounds are airbrushed.** Their greys fall away softly from one hard, cut edge: hills,
   tree trunks and rocks each have a crisp top and a spray that fades below it. Flowers and stems are drawn in
   a fine grey pen over the spray. The toy's board (`airbrush.rs`) is painted that way. Each land layer is a
   paper mask (a frisket) cut along its contour, with the nearer layers masked off, and is sprayed along that
   edge. Each pixel's droplets are counted as a Poisson draw of the sweep's density, and each droplet darkens
   the board by a fixed amount, so the spray's grain is made of droplets, not a filter. Pen work goes on top:
   the sea's ripples, houses and grass.
2. **The figures are inked and painted cels.** Their outline is black, swelling and thinning, in
   Gudiashvili's long sinuous line. Their clothes and skin are painted flat in a few separate greys, with small
   patterns painted on (dots on a dress). The toy's birds (`drawings.rs`, `raster.rs`) are inked with a
   pressed pen and filled with a few cel greys, the darker marks (fingers, carpal patches, tail bars) painted
   on. Each species is a model turned to 12 headings and 4 poses and seen from below, the way an animator
   draws from a model sheet, from two heights below it (near our eye's level and well below). A bird circling
   the other way uses the same drawing with the cel turned over. Seen from near our level, a banked bird crossing
   our view would truly show its wings tipped up into an upright bar; the sheet banks it only as far as keeps
   the wings a thin line or a shallow V (a soaring raptor's slight dihedral), and a bird flying straight at us
   or away is drawn a step turned, as a cartoonist cheats a model sheet so each drawing reads.
3. **The trees carry white five-petalled blossoms with dark hearts**, and their branches curl. A framing
   tree drawn after them was tried and taken out: in pen over the spray it read as clip-art, not as the film.
4. **Black and white on 35 mm**, with the grain and gate weave of an old print. The toy's camera
   (`camera.rs`, `camera.wgsl`) photographs the board and its cels together into an exposure only when a new
   drawing is due, 12 a second (on twos). The projector then shows that exposure 24 times a second through a
   print curve, with grain (soft clumps a few pixels across, strongest in the middle greys, little in the
   blacks' dense silver), gate weave, lamp flicker and vignette, dust specks, a scratch now and then, and the
   gate's rounded corners.

**Invented, or not documented in fetchable sources:**
- How the film was actually made in Tbilisi: paper or celluloid, the airbrush, the cameras and stock. No
  fetched source says. Everything here is read from the surviving frames.
- Shooting on twos. Many studios worked this way in the 1930s, but it is not documented for this film.
- The cloud cels: rounds cut by hand, heaped, and airbrushed white, with a soft grey at the rim of each front
  round and a flat base sprayed grey along a straight frisket.
- The cloud shadows: a grey cel sprayed soft at its rim.
- The heat shimmer: three wavy pen lines, a cartoon convention, stacked up a warmed thermal's leaning core.
- The birds themselves. *Argonauts* has mosquitoes, frogs and people; its birds are not modelled here.
  The model sheet's proportions (the body and tail about 0.4 of the span, the hand's chord under a quarter
  of it) and markings are drawn from general field knowledge, not a fetched source.
- The rounded corners and the very slight warmth of the print.

Fallback not needed. *Argonauts* survives and could be seen, so Kote Mikaberidze's *My Grandmother* (1929)
was not used.

## The sound

**Gurian and Adjaran three-voice song with krimanchuli.** Lomsadze T. (2021), "Krimanchuli: a yodeling
phenomenon in Georgian traditional polyphony", *AAWM Music & Nature* 1 (https://zenodo.org/records/5608208):
- krimanchuli is "a certain kind of high-pitched top voice in Georgian traditional polyphonic singing (songs
  with three or four voices)". The word means "twisted falsetto";
- "Krimanchuli is mainly found in traditional polyphonic songs from the Guria and Achara regions". "The
  Kobuleti district in Achara … is the only place where krimanchuli is as actively performed as in Guria".
  Kobuleti is the coast just north of the toy's view;
- one possible origin is "imitating birds' 'whistling, twittering and chanting'";
- the technique is "a rhythmic, often syncopated (and often improvised) pattern of breaking the voice through
  rapidly alternating falsetto … and chest voice, usually in fifths, often going down a third below the
  break" (Kaganova, quoted there);
- "The most common formula is a repeated movement from the upper to the lower pitch of a perfect fifth". The
  second formula adds "a downwards motion of a minor third and a return to the initial tone";
- it is sung on syllables such as "i-a, u-a, iri-a, uru-a".

UNESCO (https://ich.unesco.org/en/RL/georgian-polyphonic-singing-00008) describes "contrasted polyphony with
three partially improvised sung parts, characteristic of western Georgia".

**The tuning.** Scherbaum F. et al. (2022), "Tuning Systems of Traditional Georgian Singing"
(https://www.uni-potsdam.de/fileadmin/projects/soundscapelab/PapersMusic/2022/Scherbaum_2022_AnalysisGVM2016Dataset_Submitted.pdf):
the systems "show a strong presence of pure fourths (500 cents) and fifths (700 cents), and 'neutral' thirds
(peaking around 350 cents) as well as 'neutral' sixths", with melodic seconds "often between 150 and 180
cents". The toy's scale (`sound.rs` SCALE) is 0, 165, 350, 500, 700, 865, 1050 and 1200 cents.

**How the toy sings.** Three formant voices are each built from a glottal pulse and three vowel formants. The
bass is on "o" and the upper voices on "a". While birds circle, the bass and the top voice hold the chord,
and the middle voice leads: a tune that steps up and down the scale in long and short notes, no fixed beat,
phrases of five to nine notes coming home to the fifth, with a breath between, livelier the fuller the
kettles. The loudness follows how many birds are circling. The bass steps up the scale as the leading kettle climbs, and the chord closes on a
fifth and an octave near the top. Birds peeling off the top set off krimanchuli figures on the top voice (one at a time, with a rest of a
couple of seconds between, not one for every bird):
falsetto "i" on a note a fifth above the chord's top, then a break to the chest on "a" a fifth down, and
sometimes on down a minor third ("u") and back. A thermal dying under a cloud lets the voices slide down and
fall silent. A finger warming the ground is a hum that rises with the warmth, with breath over it. Wind and
the sea are filtered noise far below. Each voice has breath in it, a vibrato of its own (about 5 to 6 a second) that comes in once a note is
held, and a slow wander of a few cents. A real ensemble's singing is not sampled. The chord progression and the
figure's timing are invented within the rules quoted above.

**The optical track.** The film's sound credits (above) show it had one. Which Soviet system Tbilisi used in
1935 is not documented in fetchable sources. Andrey Smirnov's history of Soviet sound film
(https://asmir.info/graphical_sound.htm) describes Tager's "intensive variable density" and Shorin's
"transversal variable area" recording. Wikipedia's *Optical sound*
(https://en.wikipedia.org/wiki/Optical_sound) describes "an electric lamp, called an 'exciter', shining
through a translucent waveform printed on the edge of a film strip", and notes that "optical sound could be
noisy or have crackling sounds, especially when projecting worn release prints". The toy models a
variable-area track. The mix is band-limited to roughly 80 Hz–5 kHz (the band's edges are invented, after the
era's narrow response). The trace clips softly when it is driven loud, and the track adds hiss, dust's
crackle, a faint 96 Hz hum from the sprocket holes (24 frames × 4 perforations a second) and the sound drum's
flutter on every voice. It is mono, as an optical track is.
