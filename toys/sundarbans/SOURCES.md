# The Sundarbans: sources

A honey collectors' boat in the Sundarbans' tidal creeks south of Khulna, Bangladesh, painted as a Gazir
pat. Every page below was fetched while the toy was built (December 28, 2026); quotes are as fetched,
paraphrase is marked.

## The real thing

### The tide

- R. P. Hale, C. A. Wilson and E. J. Bomer, "Seasonal Variability of Forces Controlling Sedimentation in
  the Sundarbans National Forest, Bangladesh", *Frontiers in Earth Science* 7 (2019),
  https://www.frontiersin.org/articles/10.3389/feart.2019.00211/full. Measured at the Sutarkhali forestry
  station in the Bangladesh Sundarbans (paraphrased): the water depth shows a strong semi-diurnal tide
  with clear spring–neap variability; the tidal range at their two sites was 4.14–4.48 m; the
  Sorbathkhali channel is about 90 m wide where it leaves the Sutarkhali River, narrows to about 15 m
  inland, and in most interior reaches falls to about 0 m deep at spring low tide; the forest platform is
  flooded only for some two to five hours of a tide, and the channel at one site drains completely at
  spring low water.
- Wikipedia, "Sundarbans", https://en.wikipedia.org/wiki/Sundarbans: "The tides are so large that
  approximately one third of the land disappears and reappears every day"; pneumatophores "grow upward
  from the anaerobic mud to get the supply of oxygen"; the most abundant trees are sundri and gewa; the
  West Wildlife Sanctuary has "dense stands of Goran (*Ceriops tagal*)"; the forest's fauna includes
  "small fish, crabs, shrimps"; a mudskipper is pictured; tigers "are known to attack and kill humans who
  venture into the forest".

What the toy keeps: a semidiurnal tide, one low water to the next in a go (`go::PERIOD`, 88 s for the real
12 h 25 min); a spring range of 4.4 m (amplitude 2.2 m), the measured 4.1–4.5 m; neaps smaller as the moon
reaches its quarters (1.2 m amplitude, our number: the paper shows the spring–neap cycle but we did not
take a neap range from it); creeks whose beds rise inland, so the upper reaches drain to mud at low water
while the river stays deep; the forest floor above all but the highest tides; the flood's stream up the
creeks and the ebb's down. Each go is 3.7 days of the moon on from the last (ours), so goes pass through
springs and neaps.

Simplified or invented: the creeks' plan and depths are laid out from a seed (`creeks.rs`), not mapped; the
tide is one sine (no M2/S2 beat within a tide, no river discharge, no seasonal shift); the stream is a
fixed fraction of the rise; the boat's draught (0.45 m) and speed are ours; a stranded boat's hours on the
mud are told quickly, three times faster, as a story is.

### The honey collectors

- The Business Standard, "Honey hunting in the Sundarbans",
  https://www.tbsnews.net/feature/focus/honey-hunting-sundarbans-232387: "For generations, villagers
  living around the Sundarbans have been collecting wild honey from April to June every year"; "About
  200 boats collected pass, each boat consisting of seven to eight people"; "The honey collectors gathered
  some leaves and made torches out of them to generate smoke"; "one of them quickly climbed the tree and
  started cutting the honeycombs"; "The biggest danger in the mangroves is the Bengal tiger."
- Search summaries pointed to accounts naming the leaves (golpata or hental) and the giant honey bee,
  *Apis dorsata*; those pages were not fetched, so the toy names neither species of leaf, and its combs
  are simply large single combs hung under branches, as giant honey bees build them.
- Wikipedia, "Bonbibi", https://en.wikipedia.org/wiki/Bonbibi (from search, its sentence as the search
  quoted it): she "is called upon mostly by the honey-collectors and the woodcutters before entering the
  forest for protection against the attacks from the tigers". Drawn, not sourced: home with honey, two of the
  crew stand with hands joined and raised to her (the source speaks of calling on her before going in).

What the toy keeps: a crew in a country boat, rowing in on the flood, a torch's smoke that drives the
bees off, the comb cut and carried home in pots. Drawn, not sourced: two of the crew shown (of seven or
eight), the boat's thatched shelter, its painted band and eye, the time a smoking takes (2.4 s).

The tiger is kept gentle, as asked: pugmarks on the upper creeks' mud, a large painted tiger lying in the
forest above the creeks, watching. When a boat sits on the mud it walks out over the mud, slowly, sits a
little way off and watches, and goes back into the trees when the water lifts the boat; a low call as it
gets up. It never touches the boat. Drawn as a story's danger, not as a tiger's real behaviour.

## The look: the Gazir pat

- Banglapedia, "Gazir Pat", https://en.banglapedia.org/index.php/Gazir_Pat (fetched): a scroll of "various
  incidents in the life of Gazi Pir"; "a Gazir pat also depicts a number of tigers"; "generally painted on
  coarse cotton cloth"; the cloth sized with tamarind-seed size mixed with "fine brick powder" and with
  wood-apple size, and chalk powder mixed with wood-apple size used to divide it into panels; pigments
  originally natural, among them earthen soot, conch-shell white and indigo; brushes once of "sheep or
  goat hair"; "The entire scroll is divided into 25 panels"; "Red and blue are the two pigments mainly
  used", with crimson, pink, grey and sky-blue; "Every figure is flat and two-dimensional"; lines and
  small circles for variety; the performer "gradually unrolls the scroll, pointing to different
  illustrations with a thin bamboo staff".
- The Financial Express (Dhaka), "Gazir pat: a defunct form of scroll painting",
  https://www.thefinancialexpress.com.bd/print/gazir-pat-a-defunct-form-of-scroll-painting-1512058840
  (fetched; paraphrased): Gazi sits on a tiger in the central panel, with many tigers elsewhere; the scroll
  is about 4'8" by 1'10"; performances in rural courtyards; the form said to be extinct by the
  mid-twentieth century, though carried on by the Bedey community.
- The Daily Star, "The Hive and The Hymn",
  https://www.thedailystar.net/campus/campus/news/the-hive-and-the-hymn-tracing-roots-resilience-and-culture-4112891
  (fetched): a project on the Malancha River in Satkhira, at the Sundarbans' edge, made four patachitro
  scrolls, among them a traditional Gazir pat and "a contemporary rendering of the honey collection
  cycle". So the honey collectors have been painted in this very form.
- Search summaries also gave the pigments' other sources (vermilion from sindur, yellow from turmeric, dull
  yellow from gopimati clay, black from a plate held over a flame) from Banglapedia's text; the fetched
  answer confirmed soot, conch white and indigo.

Done the long way, as built:
- **The cloth** (`cloth.wgsl`): coarse cotton, warp and weft with their slubs, under a chalk ground whose
  sizing is patchy; the pigment is laid on it thin and sinks into the weave, lighter where it rides the
  threads, the soot densest; a little cracking in thick paint.
- **The panel and its bands**: each go is one panel; between panels the bands are ruled as the patua
  divides the cloth, black rules, a vermilion stripe and a row of small circles, and the panel's own
  border of black and vermilion lines down each side.
- **The figures** (`figures.rs`, `crew.rs`, `tiger.rs`): every figure flat and in profile (the boat, its
  crew, the trees, the deer, the tiger), even on a ground seen from above, as a scroll mixes them; the
  story's figures (the boat and its three men, each with the pat's one big almond eye; the comb; the
  tiger) drawn large, the creeks' map only their ground, and acting the go out (rowing; the torch held up
  to the comb while its curtain of bees peels off and the honey shows; the comb held up going home; the
  steersman pointing back to the river on the ebb; heads down on the mud); each drawn first as its
  outline in soot and then filled in flat pigment over it, so the black remains only at the edges.
- **The ground** (`panel.wgsl`): the creeks painted flat, indigo where deep and sky-blue where shallow,
  with rows of little painted waves, the mud in gopimati, the forest floor green, every edge between
  them drawn black with the hand's wander; the breathing roots dashed in as short black strokes.
- **The palette**: soot black, conch white, vermilion, indigo, turmeric and gopimati, and the mixes the
  page names (crimson, pink, grey, sky-blue) plus green from indigo and turmeric (ours).
- **The scroll's turn**: when a go ends the scroll moves on to the next panel, as the performer unrolls it.
- **The bamboo staff**: the reader's finger is the performer's pointer; a short bamboo stick is laid on
  the panel to it, kept inside the panel, and the boat rows where it points.
- **The tally**: the honey brought home stands as clay pots on a shelf across the band below, one a comb,
  the same pots the boat carries on its roof.
- **The tide in the band above**: the day's tide painted as a hill of water (indigo, with the pat's
  waves), the sun riding its top at the go's hour; where the water would be too low for the boat to get
  home from where it is (its creek's shallowest bed on the way to the river, plus its draught; in the
  river, the first comb's), the hill is mud, with a vermilion dashed line at that depth. So the sun
  walking toward the mud is the time left, and the farther up a creek, the sooner it comes. Ours.

Invented: the scene (no Gazir pat we found shows this exact panel), the tide's hill and the sun on it,
the moon in its phase, the gold of the evening, the deer.

## The sound

The pat was sung as it was unrolled.
- Banglapedia, "Gazir Pat" (above): percussionists accompany on "the judi, dhol and chati"; the text is
  "orally composed in rhymed metrical verse".
- Banglapedia, "Gazir Gan", https://en.banglapedia.org/index.php/Gazir_Gan (fetched): "songs to a
  legendary saint popularly known as Gazi Pir"; "The lead singer or gain, wearing a long robe and a
  turban, would twirl an asa and move about in the performance area and sing. He would be accompanied by
  drummers, flautists and four or five dohars or choral singers, who would sing the refrain"; "Gazi songs
  would be presented while unfurling a scroll depicting different events in the life of Gazi Pir."

So every sound is the performance's own, made live from the go (`sound.rs`):
- the gayen (a formant voice: a reed-like source through the vowel's three formants, sliding between
  notes) sings a line as each panel opens, a short rising call when a comb is cut, a long falling line
  when the boat sits on the mud, a rising one when it is home and a short one when the flood lifts it;
  and hums the bees, closer the nearer the boat is to a comb;
- the dhol's bass head keeps the oars' stroke, louder the harder they pull; its treble head answers a
  touch at once;
- the judi's small cymbals ring when a comb is cut and when the boat is home;
- a low groan for the tiger, once, as it gets up to walk out to a boat on the mud;
- at high water the gayen's call that the tide has turned, over a roll on the dhol: time to turn back.

And between them the water, drawn: the flood's wash while the tide rises, the ebb's trickle and plips while
it falls, a mudskipper's plip as one comes out, a scrape when the boat runs against the mud, a
kingfisher's whistle at the homecoming.

Drawn, not attested: every melody (the notes are ours, on D), the voice's vowels, the dhol's and judi's
tunings and envelopes. The chati is not heard: we found no description of what it is.
