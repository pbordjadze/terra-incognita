# Silbo: sources

A toy of Silbo Gomero, Spanish whistled across the ravines of La Gomera, in the Canary Islands. Nothing is
recorded or bundled: the barranco is painted by a shader, the cels drawn from code, the whistles made live.
Every page below was fetched on December 28, 2026; quotations are as fetched.

## The real thing: Silbo Gomero

- Wikipedia, "Silbo Gomero" (https://en.wikipedia.org/wiki/Silbo_Gomero): "Silbo replaces each vowel or
  consonant with a whistling sound. Whistles are distinguished according to pitch and continuity." After
  Trujillo (1978): "The "high" vowel represents the /i/, /e/ spoken vowels, and the "low" vowel represents the
  /a/, /o/, /u/ spoken vowels." "According to different studies, Silbo Gomero has between two and five vowels
  and between four and ten consonants." Its table sorts the consonants into four whistles: continuous high
  (l, ll, n, ñ, r, rr, d, y), broken high (ch, t, s), continuous low (g, b, m, y, j) and broken low (k, p);
  consonants "can rise or fall and be modified by being broken, continuous or occlusive", changes to the
  vowels' "melody line". "The whistling mechanism, in contrast, is limited to a single basic pitch between
  1,000 and 3,000 hertz." It was used "to communicate across the deep ravines and narrow valleys that radiate
  through the island", and "enabled messages to be exchanged over a distance of up to five kilometres". "In
  2009, UNESCO declared it a Masterpiece of the Oral and Intangible Heritage of Humanity." "Silbo Gomero then
  became a mandatory subject in primary and secondary education, as of July 1999."
- Wikipedia, "Whistled language" (https://en.wikipedia.org/wiki/Whistled_language): in a language like
  Spanish, "Vowels are replaced by a set of relative pitch ranges generally tracking the f2 formant of spoken
  language", and "Consonants are produced by pitch transitions of different lengths and height, plus the
  presence or absence of occlusion." For long distances, "one or two fingers introduced in the mouth". The
  range is "typically 1–2 kilometres (0.62–1.24 mi) but up to 5 km (3.1 mi) in mountains", and "the
  transmission range can reach up to 10 km (as verified in La Gomera, Canary Island)".
- UNESCO, Intangible Cultural Heritage, "Whistled language of the island of La Gomera (Canary Islands), the
  Silbo Gomero" (https://ich.unesco.org/en/RL/whistled-language-of-the-island-of-la-gomera-canary-islands-the-silbo-gomero-00172):
  it "replicates the islanders' habitual language (Castilian Spanish) with whistling"; "two distinct whistles
  replace the five Spanish vowels, and there are four whistles for consonants"; "with practice, whistlers can
  convey any message"; "Taught in schools since 1999"; used "during festivities and ceremonies"; "Inscribed in
  2009".
- University of Washington News, "Shepherds whistle while they work and brains process sounds as language"
  (January 5, 2005, on Carreiras and others, "Neural processing of a whistled language", Nature 433, 2005;
  https://www.washington.edu/news/2005/01/05/shepherds-whistle-while-they-work-and-brains-process-sounds-as-language/):
  "It is primarily used by shepherds to communicate with each other over long distances"; "the researchers
  recruited five silbadors, or speakers of Silbo, who also were fluent in Spanish", and five Spanish speakers who
  did not understand it; "left hemisphere language regions are uniquely adapted for communicative purposes".

### What the toy takes, and what it invents

- From the sources: one whistled pitch between 1 and 3 kHz; the vowels as heights, i and e high, a, o and u
  low; the consonants as bends between them, up or down, continuous or broken, sorted by the table above (y,
  which it puts in both rows, is taken as high; f, v and w, which it doesn't list, go with the continuous low; x as k then
  s; z and c before e or i as s, as La Gomera's Spanish says them); a whistle carried across a ravine; fingers
  in the mouth.
- Ours: the heights within each class (i above e, a above o above u: the studies that hear more than two
  vowels, after the second formant the whistle tracks, but not measured), every duration and how far a bend
  reaches, the stressed vowel held longer, and the shepherd's way of saying each word (a little faster or
  slower, a little off each height). The words and their English are ours. The shepherd's ear, which lines a
  whistle up against the three cards' book lines (dynamic time warping) and picks the nearest, is a game's
  stand-in for a listener. The whistle from across arrives 0.45 s late; a real two kilometres takes about six
  seconds at the speed of sound, shortened here so a turn doesn't drag. The game itself (cards, turns, a
  goat for each message understood, a day of six messages) is invented.
- The place is a barranco of La Gomera's north side drawn from no one view: terraces, white houses with tiled
  roofs, palms on the ravine's floor, the sea beyond. Nothing in it is measured.

## The look: Garbancito de la Mancha (Barcelona, 1945)

- Wikipedia (Spanish), "Garbancito de la Mancha" (https://es.wikipedia.org/wiki/Garbancito_de_la_Mancha): "una
  película de animación española dirigida por Arturo Moreno"; "el primero europeo que utilizó la técnica de
  animación con celuloide"; "fue la primera película de animación en color rodada fuera de Estados Unidos";
  "Realizada en el barrio de Vallcarca de Barcelona, se estrenó en 1945 en el cine Femina de la ciudad condal";
  its print was "en DufayChrome", and "8 de las 10 bobinas Dufay originales fueron descubiertas en dos ventas
  de garaje distintas en Nueva York". Producer Balet y Blay; music Jacinto Guerrero.
- Wikipedia (English), "Garbancito de la Mancha" (https://en.wikipedia.org/wiki/Garbancito_de_la_Mancha): "the
  first cel-animated feature film produced in Europe", "directed by José María Blay and Arturo Moreno", music
  "Jacinto Guerrero" and "Joaquín Bisbe", released "23 November 1945" (it gives Madrid; the Spanish page gives
  Barcelona's cine Femina).
- Wikipedia, "Dufaycolor" (https://en.wikipedia.org/wiki/Dufaycolor): a filter layer of "alternating green and
  blue squares between red lines", "roughly one million colour filter elements per square inch", the red lines
  at right angles to the blue and green; light reached the emulsion through the base and the mosaic, and it
  was "normally a reversal film"; the réseau "absorbs most of the viewing or projection light"; magnified too
  much, "the individual colour filter elements become disruptively visible". (The pages call Garbancito's
  print "DufayChrome" and its reels "dufay reels"; that it carried Dufaycolor's réseau is our reading of the
  name, not stated in them.)

### What is built, and what is ours

- The process: a background painted once (`land.wgsl`, flat washes graded into each other, brush streaks
  along the land, the board's tooth, the paint pooling darker at a skyline), and everything that moves on cels
  over it (`cels.rs`, `ink.rs`, `scene.rs`): each part of a figure or a goat its own shape (a limb's taper, a
  shirt, a waistcoat, a hat's brim and crown, a goat's barrel, its horns' curve), painted flat in two tones,
  the shadow side darker as the light comes from the upper left, then inked round with a pen that swells on
  the shadow side and thins toward the light; parts are laid back to front, so an arm over the body keeps
  its own line. Drawings change twelve times a second, each held for two frames. The whistle's line is drawn in the air: it rises off the whistler's fingers, crosses the ravine with the word's pitch riding on it (higher or lower across its way), and falls to the listener's ear, where it lands with three short inked arcs, the sound marks of a period cartoon. The word as the book has it is drawn under the whistler's line as an animator's rough, thin and unsteady in light blue pencil. Each drawing is inked anew, so the ink line wanders a little from one to the next (the "boil" of hand-traced cels), and it thins nearly to nothing on the light side and swells on the shadow side. A whistler whose word was understood swings his hat. The
  camera (`camera.wgsl`) photographs the stack through Dufaycolor's mosaic: red lines, then rows of green and
  blue squares across them, each patch passing its own colour, the eye adding them back up; the picture a
  little soft and dim for the mosaic's light, the frame weaving in the gate, the lamp flickering, the grain new
  each frame. The cards are lettered by a brush in strokes of our own design (`letters.rs`).
- Ours: no frame of Garbancito was looked at for this; the palette, the figures (a white shirt, a dark waistcoat, a sash, a straw hat, a long pole: our picture of a shepherd, not taken from a source), their gestures (the hat swung, the cupped ear, the start when a whistle lands), the sound marks, the blue-pencil rough and the boil (practices of cel studios generally, not documented for this film in the pages above), the goats, the lettering and
  the composition are ours, painted in the manner the sources describe (cels over a painted ground, on a
  mosaic colour film), not copied from the film. The mosaic is drawn at about a point a cell, larger than the
  real one (about a thousand to the inch), as a projected print enlarges it; the dye's colours and the softness
  are guesses.

## The sound

Attested: Jacinto Guerrero scored Garbancito (both Wikipedia pages above); Wikipedia (Spanish), "Jacinto
Guerrero" (https://es.wikipedia.org/wiki/Jacinto_Guerrero): "fue un músico español y compositor de zarzuelas",
born in Ajofrín in 1895, died in Madrid in 1951, and wrote "la banda sonora de uno de los primeros largometrajes
del cine sonoro en español: *La canción del día*".

What is drawn (ours, not from those pages): everything is heard as off a 1940s film's optical track
(`toy_kit::voice::optical::Track`: its highs rolled off and the grain's faint hiss). The whistles are made live
from the lines: a sine at the line's height (1 to 3 kHz), gliding, a slight vibrato, the breath through the
fingers as noise tuned to the pitch; the pitch slides from height to height (a tenth of a second's running mean over the line, and a 45 ms glide in
the voice), never stepping; the far one duller; both come back four times off the ravine's walls (0.42, 0.93,
1.47 and 2.05 s, each echo sent back again more softly, so a word's last sound hangs in the barranco: our
choice). With "Whistled, not spoken" off, the far side speaks instead: a voice's buzz near 140 Hz with its
second formant moving as the line does, quiet under a louder wind. A guitar in the pit is strummed (Karplus and
Strong's plucked string) when a message is understood (G major) or not (E minor); the goats' bells are a few
inharmonic partials of a small beaten bell, struck twice as it swings; a card laid down is a soft wooden tock;
the wind is pink noise, low. Guerrero's score is not quoted or imitated.

## Licence

All code and its drawings and sounds are the repository's (MIT). Nothing from the sources is bundled.
