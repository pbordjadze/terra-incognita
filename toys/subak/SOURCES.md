# Subak: sources

Everything is drawn and heard from code; nothing is bundled. Quotations are from the pages as fetched on
December 28, 2026.

## The real thing: the subaks and Lansing and Kremer's model

- J. S. Lansing and K. M. Fox, "Niche construction on Bali: the gods of the countryside", *Phil. Trans. R.
  Soc. B* 366 (2011), https://pmc.ncbi.nlm.nih.gov/articles/PMC3048997. The watershed model covers "172 subaks
  located along two Balinese rivers, the Oos and Petanu"; "each subak's choice of an irrigation schedule
  affects the availability of water for their neighbours downstream"; "The larger the area that is encompassed
  by the post-harvest flooding, the fewer the pests." Each year, subaks compare their harvests with their
  neighbours' and copy "the schedule that produced the best harvests". The acknowledgements credit James N.
  Kremer and Lansing with the simulation model. In the paper's words (paraphrased by our reading of the page):
  upstream subaks never suffer water stress but suffer pests that move upstream, so they gain from planting with
  their neighbours; downstream subaks have pest pressure as a bargaining lever for water; synchrony reduces pests
  and raises water shortage. After the Green Revolution varieties (70 per cent of the southern Balinese rice bowl
  by 1977) the subaks stopped coordinating, and planners reported "chaos in water scheduling" and "explosions of
  pest populations".
- J. S. Lansing and J. N. Kremer, "Emergent properties of Balinese water temple networks: coadaptation on a rugged
  fitness landscape", *American Anthropologist* (1993), 97–114 (cited from
  https://en.wikipedia.org/wiki/J._Stephen_Lansing; not fetched itself).
- J. S. Lansing et al., "Adaptive self-organization of Bali's ancient rice terraces", *PNAS* 114 (2017),
  https://pmc.ncbi.nlm.nih.gov/articles/PMC5488911: the harvest falls with pest damage and with water stress;
  "This schedule provides an opportunity for rice pests to migrate between the fields"; "there is no pest damage
  if the crops are planted simultaneously"; upstream farmers always have water, downstream ones plan around them.
- Subak and the place: https://en.wikipedia.org/wiki/Subak_(irrigation): "Subak is the water management
  (irrigation) system for the paddy fields on Bali island"; "all of the fields in a large area must be fallow at the
  same time" so pests cannot move between fields; listed by UNESCO on 6 July 2012 as the "Cultural Landscape of
  Bali Province"; Jatiluwih's terraces are in Tabanan Regency, within the subak landscape of Catur Angga Batukaru.
- Santa Fe Institute, https://www.santafe.edu/news-center/news/lansing-complexity-balis-rice-harvest: the model
  showed the networks "had self-organized", finding a "globally optimal scale of water use".

### What is kept and what is drawn

Kept, as the model has them: a chain of subaks on one canal, the water taken upstream first, the river following
the rains; pests breeding in growing rice, spreading between neighbours, and leaving or dying when a field is
harvested or under its flood; the harvest cut by both pest damage and water stress, so planting together starves
the pests and planting everyone at once leaves the bottom of the canal dry.

Drawn (our numbers and simplifications, `src/sim.rs`): one crop a year where the real terraces carry two or three;
a year of 72 seconds; a crop of 30 seconds (flood 5, growing 19, ripening 6); every rate (breeding, spread, dying,
drowning, harm) and the river's size are tuned so a year plays in about a minute and a newcomer's first year,
planted together, is gold (`src/sim_tests.rs` holds the balance: which plans win each kind of year). Once nothing is
left to choose (every field planted and out of its flood) the months pass three times as fast; and since a field's
harvest only ever falls, the year is decided, and stands still, the moment one field's harvest is lost, so the
cause (the canal stopped partway down, the planthoppers hopping from the field that sent them) is shown as it was. The pests are
one number per subak (the real ones are many species: brown planthoppers, rats and others), drawn as brown
planthoppers; the ones a harvested field sheds, or that spread to a neighbour's rice, are drawn hopping over the
leaf's edge onto the neighbour's leaf. A subak left untouched plants by itself at a time of
its own, as farmers out of step would. Hopperburn (the brown, collapsed patches planthoppers leave) stands for all
pest losses. The plain shrine at each leaf's weir marks where the subak takes its water; no temple, offering or rite
is shown. The barn on the top leaf is a lumbung (the rice barn on posts under a tall thatch hood, with round
guards on its posts against rats), drawn plainly; its pegs, one a subak, and the notches on its beam are ours.
The moon crossing the top leaf once a year and waxing twelve times stands for the twelve sasih of the Balinese
year, our simplification. The kite flown after a good year stands for Bali's dry-season kites (the kite season
follows the harvest); it is a plain bird-shaped kite, no real festival kite's design. Each terrace leaf's
landmark (a coconut palm, a banana, a field hut, bamboo, a heron, a duck herder's flag-pole and his ducks) is
the kind of thing seen at the terraces' edges, drawn plainly.

## The look: prasi

- I Nengah Duija, "Prasi: Karya Kreatif Estetik Unggulan Bali", *MUDRA Jurnal Seni Budaya* 34:1 (2019), 19–29,
  https://jurnal.isi-dps.ac.id/index.php/mudra/article/download/631/339/1505: prasi is "a drawing made on lontar
  leaf using a special knife (pangrupak), drawn on the media of lontar leaf which has been specially treated
  according to the lontar writing tradtion. Chared (adeng in Balinese) candlenuts (tingkih in Balinese) is used as
  the ink source". The leaf is dried a day, cut to about 4 × 60 cm (others 30, 45 or 59 cm long, 3.5 or 4 cm wide),
  soaked three to four days, scrubbed with coconut fibre, boiled with dyes until "kuning kemerah-merahan (bahasa
  Bali : gading)", pressed about ten days, and given three holes, the middle one about 2 cm off centre. The drawing
  knife is narrower than the writing knife, "hanya meliputi 0,5 Cm", "agar bisa menghasilkan garis yang sama
  (konstan)". The burnt candlenut, mixed with coconut oil, is rubbed on with a finger, and a cloth wipes the black
  away "supaya kelihatan gambar itu lebih rapi" (so the picture looks neater). A pencil sketch comes first.
- Penn Museum, lontar 92-17-1, Gianyar, Bali, "-1958", https://collections.penn.museum/collections/object/78593:
  "Ten long, narrow palm leaf pages held between flat bamboo covers"; illustrations on one side, text on the
  other; engraved and darkened with soot, "a method still used by Balinese lontar copyists". Its date is the year by
  which it was in the museum; the style's credit uses it.
- Penn Museum 89-13-222, quoting Claire Holt, *Art in Indonesia*,
  https://collections.penn.museum/collections/object/241707: lontar "are engraved on palm leaf strips with a fine
  stylus" and darkened with soot rubbed into the grooves.

As built: every line is a cut of one width (`src/knife.rs`), entering and leaving shallow; the leaves are boiled
gading, their veins along their length, three cord holes the middle one off centre (`src/layout.rs`); the soot is
rubbed and wiped in the shader (`src/leaf.wgsl`), and between years a band of it passes down the book, the old year
rubbed over below it and the new one wiped clean above: black in the grooves, a film in the grain swept by the cloth, a
a soft shadow on the far side of each cut (palm leaf has no bright lip, as metal would). Each drawing of the film is cut anew (twelve a second), and wiped anew.

Invented: prasi are not animated, and its subjects are the epics (Duija names the Mahabharata and Ramayana);
these leaves show a landscape, and the book is laid out leaf by leaf down a table rather than read leaf by leaf.
No figure, ornament or scene of a real prasi is copied. Bali's own animation history is not documentable from
fetchable sources (Indonesia's first animated film, Dukut Hendronoto's *Si Doel Memilih*, 1955, is described as
lost), so the toy takes Bali's own drawn and sequenced picture-book. The farmers' hats, the rats, the palms and the
shrine are drawn plainly, in no Balinese painting's figure style.

## The sound

- The genggong: https://en.wikipedia.org/wiki/Genggong: a Balinese jaw harp, "a wooden frame and tongue cut from a
  single piece of the leaf stem of the sugar palm"; "a string tied to the right end is jerked rhythmically to set
  the tongue into motion"; "Different harmonics are produced by pronouncing different vowel sounds"; since the
  1930s it has featured in gamelan genggong.
- The kulkul: Tokyo University of the Arts, Koizumi Fumio collection, no. 060,
  https://www.geidai.ac.jp/labs/koizumi/gcat0/english/html-text/060.html: a slit drum of jackfruit wood, struck "to
  signal people to assemble and to begin ceremonies"; "In Bali, a large version called kulkul hangs from towers
  beside assembly halls."

As built (`src/sound.rs`): the genggong is a pulse-wave tongue on one fundamental (98 Hz, our choice), its harmonic
sung out by a narrow resonance, with the second jerk of the string players give; each subak down the canal sounds
a lower harmonic. The kulkul is three wooden modes and a knock (our tuning), beating a quickening call when a year
begins and at the harvest. The water, the falls' bubbles, the rain, the frogs, the planthoppers' ticking and the
cracking mud are synthesised. Nothing is recorded; the frogs' calls are a pulse model, not any species' measured
call. No sacred gamelan is used.
