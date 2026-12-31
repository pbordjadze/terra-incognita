# The Gamelan: sources

A Javanese gamelan of the kind a village or a school in Yogyakarta keeps (not a kraton's heirloom sets),
playing a lancaran in slendro. Every page below was fetched on December 28, 2026; quotations are verbatim
(the Indonesian ones with our translation). What is drawn or invented rather than sourced is said under each
heading. The music is the instruments' public, secular repertoire's form only: no ritual piece, no ceremony.

## The real thing

**The lancaran's cycle.** Wikipedia, "Lancaran" (https://en.wikipedia.org/wiki/Lancaran): the basic
structure is a cycle of 16 beats (keteg), written `TWTN TPTN TPTN TPTG`, where T is the kethuk, P the
kempul, N the kenong, G the gong with the kenong, and W the wela, where the kempul is left out; "Groupings of
four are most common at all levels of this structure"; lancaran "are usually played fast, in irama lancar",
and are often written in balungan nibani (a note on every other beat). `cycle.rs` is that frame (its test
spells the frame out as the page writes it).

**Colotomy and the gong.** Wikipedia, "Colotomy" (https://en.wikipedia.org/wiki/Colotomy): the kempyang and
kethuk keep a regular beat, the larger gongs group them; each large cycle is a gongan, and the gong ageng
plays once per cycle, to mark its end; the gongan's major subunits end with a stroke on the kenong.

**Irama.** Wikipedia, "Irama" (https://en.wikipedia.org/wiki/Irama): the saron panerus (peking) plays one
note a balungan beat in irama lancar and two in irama tanggung (four in dados, eight in wilet); in slower
irama "the balungan is more spread out", leaving more room to the elaborating instruments. Each irama has its
laya (tempo): seseg (fast), sedeng (medium), tamban (slow). Wikipedia, "Kendhang"
(https://en.wikipedia.org/wiki/Kendhang): the drum keeps "the tempo (laya) while changing the density
(irama)" and signals "some of the transitions (paralihan) to sections and the end of the piece (suwuk)";
the drums lie "on stands horizontally and hit with the hands on either side".

**Slendro.** Wikipedia, "Slendro" (https://en.wikipedia.org/wiki/Slendro): "The five pitches of the Javanese
version are roughly equally spaced within the octave"; "the intervals between notes in a scale are very
close to identical for different instruments within the same gamelan"; there is no 4 in slendro; the pathet
are nem, sanga and manyura. Wikipedia, "Gamelan": "A set of gamelan instruments will be tuned to the same
set of notes, but the tuning will vary from one gamelan to the next". Bill Alves's graphs of Surjodiningrat,
Sudarjana and Susanto's measurements (Gadjah Mada University, Yogyakarta, 1972: the central-octave saron of
76 Central Javanese gamelans; https://pages.hmc.edu/alves/laras.html) show the octaves' detunings.

**The place.** UNESCO, "Gamelan" (https://ich.unesco.org/en/RL/gamelan-01607): inscribed in 2021; played by
men, women and children of all ages, passed on in formal and informal education, school and after school.

**Invented, for the toy.** The two gongan of balungan (`cycle::MLAKU`, `NIBANI`: written for the toy in the
manner of a lancaran in manyura, ending on its gong tones 6 and 2; not a named piece), the saron filling
every beat in tanggung, the kendhang's pattern and its buka, the bonang's and the peking's parts (simplified
from the ways those instruments are described, not transcribed), the tempi (a beat of 0.5 s in lancar, 0.9 s
in tanggung, 0.42 s fast), our gamelan's slendro (steps of 236, 247, 238, 251 and 240 cents, its octave 12
cents wide), and the match: a performance in three passages, each held when the seats being played struck
55% of their strokes in time (strokes missed and touches with no stroke counting against), the windows ±170,
130 and 100 ms. The cycle picks the note of every stroke; only the timing is the player's. The kempul is
drawn as two (the real set has more), its note shown on one or the other.

## The look

**Gambar kaca, painting on the back of glass, Central Java.** Akhmad Nizam and Agung Wicaksono, "Gambar Kaca,
Bercerita dalam Satu Skena", *Corak, Jurnal Seni Kriya* 3:2, ISI Yogyakarta, November 2014–April 2015
(https://journal.isi.ac.id/index.php/corak/article/download/2355/837):

- "The technique of painted glass making is very unique because it is done on the back of mirror surface.
  The result of this technique is opposite, left parts will become right parts, first color will become
  frontiest color in glass surface." (the English abstract)
- "Warna pertama yang ditorehkan akan menjadi warna paling depan, karena berada dibelakang kaca kualitas warna
  cat terlindungi, sehingga tetap cemerlang dalam waktu yang lama" (the first colour laid becomes the colour
  at the very front; behind the glass the paint is protected and stays bright a long time); "setelah 50-60
  tahun cat akan mengelupas" (after 50 to 60 years the paint peels).
- "Cat ini menggunakan pengencer yang cepat kering, sehingga cocok untuk sistem pewarnaan bertumpuk. Satu
  warna pertama telah kering ditumpuk dengan warna ke dua, ke tiga dan seterusnya." (the paint has a
  fast-drying thinner, suited to stacked colouring: one colour dry, then the second, the third laid over it);
  hence "teknik pewarnaan blok secara rata, teknik menumpuk warna demi warna" (flat block colouring, colour
  stacked on colour), carrying on "nyungging dan mbatik melalui teknik gradasi warna" (wayang's nyungging and
  batik's gradations in steps); blending wet into wet (dusel) is hard on glass "karena berlaku terbalik"
  (because it works in reverse).
- "Teknik menyungging (memberi warna gradasi) wayang ternyata juga diulang secara persis dalam gaya gambar
  kaca" (wayang's gradation technique repeated exactly in glass painting, in Yogyakarta); the motif "sorot"
  (rays) of joglo carving; the kraton's "pareanom" gradation from green to yellow.
- On the painters: in 1982, at the opening of Bentara Budaya Yogyakarta, "pameran lukisan kaca karya `Sastro
  Gambar` dari Muntilan" (an exhibition of glass paintings by Sastro Gambar of Muntilan); the oldest recorded
  pane is dated 1910, most are anonymous; the art peaked "sekitar tahun 1910 sampai 1960-an"; painted with
  "cat bubuk atau oker dan tinta" (powder paint or ochre, and ink); a picture of village people, found in
  village houses more than in the city's; its themes legends, wayang, Javanese houses; "Pemandangan gunung,
  sawah, bangunan dan manusia disusun secara bertumpuk dalam satu skena" (mountains, rice fields, buildings
  and people stacked in one scene).

As built: `pane.rs` lays every mark in the glass painter's order and keeps the first paint laid at each
point (a depth test, nothing later passes), so outlines and highlights are laid first and the background
last, as on the glass; colours are opaque flat blocks; gradations are steps of flat colour, the lightest laid
first in the middle and the darker round it (`scene::stepped_disc`, the keys' camber). `glass.wgsl` is the
front of the pane: the enamel's thickness in broad patches, pinpricks of the backing board where it is thin,
paint lifted at the edges of an old pane, the glass's faint green deepening at its edges, the lamp reflected
across it. The rays round what is about to be struck are the carvers' sorot; the night behind is rays too.

Invented: the composition (the instruments round the edges for the players at a table, each upright for its
player, rather than one stacked scene), the wheel of the gongan and its lotus and jasmine (our device for the
cycle and the score), the colours chosen (vermilion and gold as gamelan frames are commonly painted, an
indigo night), and that the picture moves at all: a glass painting is still, so every frame here is a new
pane painted in the same order. No pane by Sastro Gambar was seen; the credit names him as the one Javanese
glass painter of the region the sources name with a date.

## The sound

Each instrument is its struck body, its sound worked out the long way (`modes.rs`): a set of modes
(frequencies as ratios of the lowest, each with its loudness and how long it rings) rung by its beater's
contact, a half-sine pulse whose length sets how bright the stroke is (a wooden saron mallet about a
millisecond, the padded gong beater thirteen), so a padded beater wakes the low modes and a harder stroke is
brighter as well as louder.

- The gong ageng: Wikipedia, "Gong ageng" (https://en.wikipedia.org/wiki/Gong_ageng): one in Delft's
  Nusantara Museum "was measured to have a fundamental tone of 44.5 Hz"; "The Gong Ageng has about a dozen
  prominent exponentially decaying partials"; "Slight differences in the opposite halves of a gong create a
  desired "beating" in the sound"; struck on its boss "by a padded mallet". So: 44.5 Hz and twelve partials,
  each in a pair a hair apart (the ombak switch), the upper ones swelling after the stroke.
- Beating: the best-measured gong is Balinese. David W. Krueger (advisor Kent L. Gee), "Acoustical and
  Vibrometry Analysis of a Large Balinese Gamelan Gong", BYU, July 2009
  (https://physics.byu.edu/docs/thesis/171): "Scanning laser Doppler vibrometer results show a beat frequency
  of about 3 Hz is produced near 150 Hz and 160 Hz by closely spaced structural modes. A slightly slower beat
  frequency (around 2.5 Hz) is also produced at about 120 Hz." Our rates (gong 1.3 Hz at its lowest, rising
  in its upper modes; kempul 2.2; kenong 3.1) are chosen near those, not measured on a Javanese set.
- The keys: BYU's gamelan page (https://physics.byu.edu/faculty/gee/gamelan): the bars "are curved, with a
  trapezoidal cross section", and their mode ratios differ from a glockenspiel's "with much more variability,
  and not all modes appear on each bar". Our ratios (1, 2.71, 5.33, 8.86, each key a little its own) are a
  reading of that, not a measurement.
- The kendhang's heads: circular membranes, the ratios of the Bessel zeros (physics), the pitch dropping a
  little as the stroke's stretch eases; dhah, tak, dhung and ket as both heads, the small head slapped, the big
  head open and the small head damped.
- The damping hand (switch): a saron player damps each key as the next is struck; off, every key rings on.
- A miss is the real mistake: a stroke with no stroke of the cycle near is a dead stroke, the beater landing on
  a body still held (its modes stopped at once, the beater's knock loud), quiet and short, never a buzzer.
- The room: an open pendapa, its roof a short reverberation (four delay lines); round it the night, a field
  cricket's pulses and now and then a frog (invented, at a low level).

The style's own era (glass painting, 1910s–1960s) has no sound of its own; the instrument is the real
instrument, modelled, as this batch's brief asks, and nothing is recorded.

## Who and where

Gamelan is Indonesia's, inscribed by UNESCO in 2021 on behalf of its communities; the toy credits the
tradition, not a group, as no named village or school ensemble's own repertoire is used.
